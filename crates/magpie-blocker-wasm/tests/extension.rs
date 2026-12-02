use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use serde_json::{Value, json};

fn extension() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../android/app/src/main/assets/extension")
}

fn seen(probe: &str) -> Value {
    let background = fs::read_to_string(extension().join("background.js")).unwrap();
    let harness = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/extension/background.cjs");
    let mut node = Command::new("node")
        .arg(harness)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("node runs the extension background");
    let input = json!({ "background": background, "probe": probe }).to_string();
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
fn navigation_waits_until_scriptlets_are_registered_for_document_start() {
    let registered = seen(
        r#"loadSnapshot()
            .then(() => request({ type: "main_frame", url: PAGE, documentUrl: undefined }))
            .then(() => calls
                .filter(({ api }) => api === "contentScripts.register")
                .map(({ details: [options] }) => ({
                    matches: options.matches,
                    runAt: options.runAt,
                    allFrames: options.allFrames,
                    carriesScriptlet: options.js[0].code.includes(JSON.stringify(SCRIPTLET)),
                })))"#,
    );

    assert_eq!(
        registered,
        json!([{
            "matches": ["*://site.example/*"],
            "runAt": "document_start",
            "allFrames": true,
            "carriesScriptlet": true,
        }])
    );
}

#[test]
fn blocked_elements_are_collapsed_in_the_frame_that_shows_them() {
    let collapsed = seen(
        r#"loadSnapshot()
            .then(() => Promise.all([
                request({ type: "image", url: "https://ads.example/banner.png", frameId: 3 }),
                request({ type: "sub_frame", url: "https://ads.example/slot.html", frameId: 5, parentFrameId: 3 }),
                request({ type: "script", url: "https://ads.example/tag.js", frameId: 3 }),
                request({ type: "image", url: "https://site.example/logo.png", frameId: 3 }),
            ]))
            .then((decisions) => ({
                decisions,
                messages: calls
                    .filter(({ api, details: [, message] }) => api === "tabs.sendMessage" && message.kind === "cosmetic:collapse")
                    .map(({ details: [tabId, message, { frameId }] }) => ({ tabId, message, frameId })),
            }))"#,
    );

    assert_eq!(
        collapsed,
        json!({
            "decisions": [{ "cancel": true }, { "cancel": true }, { "cancel": true }, {}],
            "messages": [
                { "tabId": 1, "message": { "kind": "cosmetic:collapse", "url": "https://ads.example/banner.png" }, "frameId": 3 },
                { "tabId": 1, "message": { "kind": "cosmetic:collapse", "url": "https://ads.example/slot.html" }, "frameId": 3 },
            ],
        })
    );
}

#[test]
fn elements_blocked_before_the_frame_listens_are_collapsed_once_it_asks() {
    let blocked = seen(
        r#"loadSnapshot()
            .then(() => request({ type: "image", url: "https://ads.example/early.png" }))
            .then(() => ask({ kind: "cosmetic:init" }))
            .then((first) => request({ type: "main_frame", url: PAGE, documentUrl: undefined })
                .then(() => ask({ kind: "cosmetic:init" }))
                .then((next) => [first.blocked, next.blocked]))"#,
    );

    assert_eq!(blocked, json!([["https://ads.example/early.png"], []]));
}

#[test]
fn a_snapshot_that_arrives_after_the_startup_fallback_refreshes_open_pages() {
    let refreshed = seen(
        r#"settle()
            .then(() => commit({}))
            .then(() => { calls.length = 0; })
            .then(loadSnapshot)
            .then(() => calls
                .filter(({ api }) => ["tabs.insertCSS", "tabs.executeScript", "tabs.sendMessage"].includes(api))
                .map(({ api, details: [, options, target] }) => ({
                    api,
                    frameId: target?.frameId ?? options.frameId,
                    refresh: options.kind === "cosmetic:refresh",
                    css: options.code?.includes(".ad") ?? false,
                    scriptlet: options.code?.includes(JSON.stringify(SCRIPTLET)) ?? false,
                }))
                .sort((left, right) => left.api.localeCompare(right.api)))"#,
    );

    assert_eq!(
        refreshed,
        json!([
            { "api": "tabs.executeScript", "frameId": 0, "refresh": false, "css": false, "scriptlet": true },
            { "api": "tabs.insertCSS", "frameId": 0, "refresh": false, "css": true, "scriptlet": false },
            { "api": "tabs.sendMessage", "frameId": 0, "refresh": true, "css": false, "scriptlet": false },
        ])
    );
}

#[test]
fn packaged_extension_scripts_parse() {
    let hider = Path::new(env!("CARGO_MANIFEST_DIR")).join("../magpie-engine/src/blocker/hider.js");
    let scripts = ["background.js", "cosmetic.js", "page.js"]
        .map(|name| extension().join(name))
        .into_iter()
        .chain([hider]);
    for script in scripts {
        let status = Command::new("node")
            .arg("--check")
            .arg(&script)
            .status()
            .unwrap();
        assert!(status.success(), "{} parses", script.display());
    }
}
