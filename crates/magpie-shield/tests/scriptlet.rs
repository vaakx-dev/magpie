use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

use magpie_shield::{Blocker, List, Trust};
use serde_json::{Value, json};

const PAGE: &str = "https://site.example/page";

fn trusted(text: &str) -> List {
    List {
        text: text.to_owned(),
        trust: Trust::Trusted,
    }
}

fn untrusted(text: &str) -> List {
    List::from(text.to_owned())
}

fn seen(list: List, setup: &str, probe: &str) -> Value {
    let script = Blocker::new([list]).page_cosmetics(PAGE).script;
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scriptlet/page.cjs");
    let mut node = Command::new("node")
        .arg(page)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("node runs the scriptlet page");
    let input = json!({ "setup": setup, "script": script, "probe": probe }).to_string();
    node.stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = node.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn trusted_scriptlets_run_only_from_trusted_lists() {
    let rule = "site.example##+js(trusted-set, ads.limit, 4000000)";
    let setup = "window.ads = { limit: 1 };";

    assert_eq!(seen(trusted(rule), setup, "ads.limit"), json!(4000000));
    assert_eq!(seen(untrusted(rule), setup, "ads.limit"), json!(1));
}

#[test]
fn set_constant_refuses_values_outside_the_safe_set() {
    let rules = "site.example##+js(set, ads.enabled, false)\n\
                 site.example##+js(set, ads.limit, 4000000)";
    let setup = "window.ads = { enabled: true, limit: 1 };";

    assert_eq!(
        seen(untrusted(rules), setup, "[ads.enabled, ads.limit]"),
        json!([false, 1])
    );
}

#[test]
fn cookie_and_storage_setters_write_only_consent_values() {
    let rules = "site.example##+js(set-cookie, consent, accepted)\n\
                 site.example##+js(set-cookie, tracker, a81f3c)\n\
                 site.example##+js(set-session-storage-item, consent, accepted)\n\
                 site.example##+js(set-local-storage-item, visitor, a81f3c)";
    let probe =
        "[document.cookie, sessionStorage.getItem('consent'), localStorage.getItem('visitor')]";

    assert_eq!(
        seen(untrusted(rules), "", probe),
        json!(["consent=accepted", "accepted", null])
    );
}

#[test]
fn trusted_cookie_setter_writes_any_value() {
    let rule = "site.example##+js(trusted-set-cookie, session, a81f3c)";

    assert_eq!(
        seen(trusted(rule), "", "document.cookie"),
        json!("session=a81f3c")
    );
}

#[test]
fn timer_and_eval_defusers_skip_only_matching_code() {
    let rules = "site.example##+js(nostif, adblock)\n\
                 site.example##+js(noeval-if, popunder)";
    let setup = "window.ran = [];";
    let probe = "(async () => {\n\
                   await new Promise((resolve) => {\n\
                     setTimeout(() => ran.push('adblock wall'), 0);\n\
                     setTimeout(() => { ran.push('content'); resolve(); }, 5);\n\
                   });\n\
                   eval(\"ran.push('popunder')\");\n\
                   eval(\"ran.push('widget')\");\n\
                   return ran;\n\
                 })()";

    assert_eq!(
        seen(untrusted(rules), setup, probe),
        json!(["content", "widget"])
    );
}

#[test]
fn timer_booster_shortens_matching_delays() {
    let rule = "site.example##+js(nano-stb, countdown, 2000, 0.02)";
    let probe = "await new Promise((resolve) => {\n\
                   const started = Date.now();\n\
                   setTimeout(function countdown() { resolve(Date.now() - started < 1000); }, 2000);\n\
                 })";

    assert_eq!(seen(untrusted(rule), "", probe), json!(true));
}

#[test]
fn abort_on_stack_trace_stops_only_matching_callers() {
    let rule = "site.example##+js(aost, Math.random, adLoader)";
    let probe = "(() => {\n\
                   function adLoader() { return Math.random(); }\n\
                   function render() { return Math.random(); }\n\
                   const outcome = (load) => { try { return typeof load(); } catch { return 'aborted'; } };\n\
                   return [outcome(render), outcome(adLoader)];\n\
                 })()";

    assert_eq!(
        seen(untrusted(rule), "", probe),
        json!(["number", "aborted"])
    );
}

#[test]
fn trusted_replace_argument_rewrites_matching_calls() {
    let rule = "site.example##+js(trusted-replace-argument, track, 0, json:\"blocked\", condition, ad-impression)";
    let setup = "window.track = (event) => event;";
    let probe = "[track('ad-impression'), track('page-view')]";

    assert_eq!(
        seen(trusted(rule), setup, probe),
        json!(["blocked", "page-view"])
    );
}

#[test]
fn json_edits_remove_and_trusted_edits_assign() {
    let removal = "site.example##+js(json-edit, ..items.*[?.kind==\"ad\"])";
    let assignment = "site.example##+js(trusted-json-edit, .config.ads=false)";
    let probe = "JSON.parse('{\"config\":{\"ads\":true},\"feed\":{\"items\":[{\"kind\":\"ad\"},{\"kind\":\"post\"}]}}')";

    assert_eq!(
        seen(untrusted(removal), "", probe),
        json!({ "config": { "ads": true }, "feed": { "items": [{ "kind": "post" }] } })
    );
    assert_eq!(
        seen(trusted(assignment), "", probe),
        json!({ "config": { "ads": false }, "feed": { "items": [{ "kind": "ad" }, { "kind": "post" }] } })
    );
    assert_eq!(
        seen(untrusted(&assignment.replace("trusted-", "")), "", probe)["config"],
        json!({ "ads": true })
    );
}

#[test]
fn fetch_response_editors_change_only_matching_requests() {
    let rules = "site.example##+js(json-prune-fetch-response, ads, , propsToMatch, /player)\n\
                 site.example##+js(trusted-rpfr, \"adSlots\", \"no_ads\", /next)";
    let setup =
        "window.fetch = async () => new Response('{\"video\":1,\"ads\":[1],\"adSlots\":[2]}');";
    let probe = "Promise.all(['/player', '/next', '/other'].map(async (path) => (await fetch(path)).text()))";

    assert_eq!(
        seen(trusted(rules), setup, probe),
        json!([
            "{\"video\":1,\"adSlots\":[2]}",
            "{\"video\":1,\"ads\":[1],\"no_ads\":[2]}",
            "{\"video\":1,\"ads\":[1],\"adSlots\":[2]}"
        ])
    );
}

#[test]
fn trusted_edit_inbound_object_edits_only_matching_arguments_without_recursing() {
    let rule =
        "site.example##+js(trusted-edit-inbound-object, JSON.stringify, 0, .context.adSignals)";
    let probe = "(() => {\n\
                   const request = { context: { adSignals: 1, client: 'web' } };\n\
                   return [JSON.stringify({ a: 1 }), JSON.stringify(request), request.context.adSignals];\n\
                 })()";

    assert_eq!(
        seen(trusted(rule), "", probe),
        json!(["{\"a\":1}", "{\"context\":{\"client\":\"web\"}}", 1])
    );
}

#[test]
fn set_constants_on_one_pending_root_all_apply() {
    let rules = "site.example##+js(set, ytInitialPlayerResponse.adPlacements, undefined)\n\
                 site.example##+js(set, ytInitialPlayerResponse.playerAds, undefined)";
    let probe = "(window.ytInitialPlayerResponse = { adPlacements: [1], playerAds: [2], videoDetails: 'abc' })\n\
                 && ytInitialPlayerResponse";

    assert_eq!(
        seen(untrusted(rules), "", probe),
        json!({ "videoDetails": "abc" })
    );
}

#[test]
fn json_prune_item_remover_drops_array_items_holding_the_path() {
    let rule =
        "site.example##+js(json-prune, entries.[-].command.reelWatchEndpoint.adClientParams.isAd)";
    let probe = "JSON.parse('{\"entries\":[\
                   {\"command\":{\"reelWatchEndpoint\":{\"adClientParams\":{\"isAd\":true}}}},\
                   {\"command\":{\"reelWatchEndpoint\":{\"videoId\":\"abc\"}}}\
                 ]}')";

    assert_eq!(
        seen(untrusted(rule), "", probe),
        json!({ "entries": [{ "command": { "reelWatchEndpoint": { "videoId": "abc" } } }] })
    );
}

#[test]
fn node_text_editors_write_trusted_script_text_and_honor_excludes() {
    let rules = "site.example##+js(rmnt, script, adConfig, excludes, keep)\n\
                 site.example##+js(trusted-rpnt, script, player, viewer)";
    let setup = "class TrustedScript { constructor(text) { this.text = text; } toString() { return this.text; } }\n\
                 const policies = new Set();\n\
                 window.trustedTypes = { createPolicy(name, rules) {\n\
                   if (policies.has(name)) throw new TypeError('duplicate policy');\n\
                   policies.add(name);\n\
                   return { createScript: (text) => new TrustedScript(rules.createScript(text)) };\n\
                 } };\n\
                 const script = (text) => ({ nodeName: 'SCRIPT', get textContent() { return text; }, set textContent(value) {\n\
                   if (!(value instanceof TrustedScript)) throw new TypeError('script text needs a TrustedScript');\n\
                   text = String(value);\n\
                 } });\n\
                 window.nodes = [script('adConfig = 1;'), script('adConfig = 2; keep'), script('player = 3;')];\n\
                 window.NodeFilter = { SHOW_ELEMENT: 1, SHOW_TEXT: 4 };\n\
                 window.MutationObserver = class { observe() {} };\n\
                 document.nodeName = '#document';\n\
                 document.createTreeWalker = () => { let index = 0; return { nextNode: () => nodes[index++] ?? null }; };";

    assert_eq!(
        seen(
            trusted(rules),
            setup,
            "nodes.map((node) => node.textContent)"
        ),
        json!(["", "adConfig = 2; keep", "viewer = 3;"])
    );
}
