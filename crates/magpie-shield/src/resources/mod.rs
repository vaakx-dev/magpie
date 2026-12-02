use adblock::resources::{MimeType, PermissionMask, Resource, ResourceType};
use base64::{Engine as _, engine::general_purpose::STANDARD};

pub const TRUSTED: PermissionMask = PermissionMask::from_bits(1);

const TRUSTED_PREFIX: &str = "trusted-";
const FUNCTION_PREFIX: &str = "function ";
const HELPER_SUFFIX: &str = ".fn";

struct Redirect {
    name: &'static str,
    aliases: &'static [&'static str],
    content: &'static [u8],
}

struct Scriptlet {
    name: &'static str,
    aliases: &'static [&'static str],
    source: &'static str,
}

macro_rules! redirect {
    ($name:literal $(, $alias:literal)*) => {
        Redirect {
            name: $name,
            aliases: &[$($alias),*],
            content: include_bytes!(concat!("redirect/", $name)),
        }
    };
}

macro_rules! scriptlet {
    ($name:literal $(, $alias:literal)*) => {
        Scriptlet {
            name: concat!($name, ".js"),
            aliases: &[$(concat!($alias, ".js")),*],
            source: include_str!(concat!("scriptlet/", $name, ".js")),
        }
    };
}

macro_rules! helpers {
    ($($name:literal),* $(,)?) => {
        [$(include_str!(concat!("helper/", $name, ".js"))),*]
    };
}

const REDIRECTS: &[Redirect] = &[
    redirect!("1x1.gif", "1x1-transparent.gif"),
    redirect!(
        "2x2.png",
        "2x2-transparent.png",
        "3x2.png",
        "3x2-transparent.png",
        "32x32.png",
        "32x32-transparent.png"
    ),
    redirect!("noop-0.1s.mp3", "noopmp3-0.1s", "abp-resource:blank-mp3"),
    redirect!("noop-1s.mp4", "noopmp4-1s", "abp-resource:blank-mp4"),
    redirect!("noop.js", "noopjs", "abp-resource:blank-js"),
    redirect!("noop.txt", "nooptext", "empty"),
    redirect!("noop.css", "noopcss"),
    redirect!("noop.json", "noopjson"),
    redirect!("noop.html", "noopframe"),
    redirect!("noop-vast2.xml", "noopvast-2.0"),
    redirect!("noop-vast3.xml", "noopvast-3.0"),
    redirect!("noop-vast4.xml", "noopvast-4.0"),
    redirect!("noop-vmap1.xml", "noop-vmap1.0.xml", "noopvmap-1.0"),
    redirect!("adthrive_abd.js"),
    redirect!("amazon_ads.js", "amazon-adsystem.com/aax2/amzn_ads.js"),
    redirect!("amazon_apstag.js"),
    redirect!("chartbeat.js", "static.chartbeat.com/chartbeat.js"),
    redirect!(
        "doubleclick_instream_ad_status.js",
        "doubleclick.net/instream/ad_status.js"
    ),
    redirect!("fingerprint2.js", "fingerprint3.js"),
    redirect!(
        "google-analytics_analytics.js",
        "google-analytics.com/analytics.js",
        "google-analytics_ga.js",
        "google-analytics.com/ga.js"
    ),
    redirect!(
        "google-analytics_cx_api.js",
        "google-analytics.com/cx/api.js"
    ),
    redirect!(
        "google-ima.js",
        "google-ima3",
        "imasdk.googleapis.com/js/sdkloader/ima3.js"
    ),
    redirect!(
        "googlesyndication_adsbygoogle.js",
        "googlesyndication.com/adsbygoogle.js",
        "googlesyndication-adsbygoogle"
    ),
    redirect!("googletagmanager_gtm.js", "googletagmanager.com/gtm.js"),
    redirect!(
        "googletagservices_gpt.js",
        "googletagservices.com/gpt.js",
        "googletagservices-gpt"
    ),
    redirect!("hd-main.js"),
    redirect!("nitropay_ads.js"),
    redirect!("noeval-silent.js", "noeval.js", "silent-noeval.js"),
    redirect!("nofab.js", "fuckadblock.js-3.2.0", "nobab.js", "nobab2.js"),
    redirect!("optimizely.js"),
    redirect!("outbrain-widget.js", "widgets.outbrain.com/outbrain.js"),
    redirect!("popads.js", "popads.net.js", "prevent-popads-net.js"),
    redirect!("popads-dummy.js"),
    redirect!("prebid-ads.js"),
    redirect!(
        "scorecardresearch_beacon.js",
        "scorecardresearch.com/beacon.js"
    ),
    redirect!("sensors-analytics.js"),
];

const SCRIPTLETS: &[Scriptlet] = &[
    scriptlet!(
        "abort-current-script",
        "abort-current-inline-script",
        "acis",
        "acs"
    ),
    scriptlet!("abort-on-property-read", "aopr"),
    scriptlet!("abort-on-property-write", "aopw"),
    scriptlet!("abort-on-stack-trace", "aost"),
    scriptlet!("adjust-setInterval", "nano-setInterval-booster", "nano-sib"),
    scriptlet!("adjust-setTimeout", "nano-setTimeout-booster", "nano-stb"),
    scriptlet!("alert-buster"),
    scriptlet!("close-window", "window-close-if"),
    scriptlet!("disable-newtab-links"),
    scriptlet!("edit-object-on-setter"),
    scriptlet!("href-sanitizer", "urlskip"),
    scriptlet!("json-edit-fetch-request"),
    scriptlet!("json-edit-fetch-response"),
    scriptlet!("json-edit-xhr-response"),
    scriptlet!("json-edit"),
    scriptlet!("json-prune-fetch-response"),
    scriptlet!("json-prune-xhr-response"),
    scriptlet!("json-prune"),
    scriptlet!("jsonl-edit-xhr-response"),
    scriptlet!("m3u-prune"),
    scriptlet!("mpegdash-prune"),
    scriptlet!("multiup"),
    scriptlet!("noeval-if", "prevent-eval-if"),
    scriptlet!("nowebrtc"),
    scriptlet!(
        "prevent-addEventListener",
        "addEventListener-defuser",
        "aeld"
    ),
    scriptlet!("prevent-canvas"),
    scriptlet!("prevent-clipboard-write"),
    scriptlet!("prevent-fetch", "no-fetch-if"),
    scriptlet!("prevent-innerHTML"),
    scriptlet!("prevent-navigation"),
    scriptlet!("prevent-refresh", "refresh-defuser"),
    scriptlet!(
        "prevent-requestAnimationFrame",
        "no-requestAnimationFrame-if",
        "norafif"
    ),
    scriptlet!(
        "prevent-setInterval",
        "no-setInterval-if",
        "nosiif",
        "setInterval-defuser"
    ),
    scriptlet!(
        "prevent-setTimeout",
        "no-setTimeout-if",
        "nostif",
        "setTimeout-defuser"
    ),
    scriptlet!(
        "prevent-window-open",
        "nowoif",
        "no-window-open-if",
        "window.open-defuser"
    ),
    scriptlet!("prevent-xhr", "no-xhr-if"),
    scriptlet!("remove-attr", "ra"),
    scriptlet!("remove-class", "rc"),
    scriptlet!("remove-cookie", "cookie-remover"),
    scriptlet!("remove-node-text", "rmnt"),
    scriptlet!("set-attr"),
    scriptlet!("set-constant", "set"),
    scriptlet!("set-cookie-reload"),
    scriptlet!("set-cookie"),
    scriptlet!("set-local-storage-item"),
    scriptlet!("set-session-storage-item"),
    scriptlet!("spoof-css"),
    scriptlet!("trusted-click-element"),
    scriptlet!("trusted-create-html"),
    scriptlet!("trusted-edit-inbound-object"),
    scriptlet!("trusted-json-edit-fetch-request"),
    scriptlet!("trusted-json-edit-fetch-response"),
    scriptlet!("trusted-json-edit-xhr-response"),
    scriptlet!("trusted-json-edit"),
    scriptlet!("trusted-override-element-method"),
    scriptlet!("trusted-prevent-dom-bypass"),
    scriptlet!("trusted-prevent-fetch"),
    scriptlet!("trusted-prevent-xhr"),
    scriptlet!("trusted-replace-argument"),
    scriptlet!("trusted-replace-fetch-response", "trusted-rpfr"),
    scriptlet!(
        "trusted-replace-node-text",
        "trusted-rpnt",
        "replace-node-text",
        "rpnt"
    ),
    scriptlet!("trusted-replace-outbound-text"),
    scriptlet!("trusted-replace-xhr-response"),
    scriptlet!("trusted-set-attr"),
    scriptlet!("trusted-set-constant", "trusted-set"),
    scriptlet!("trusted-set-cookie-reload"),
    scriptlet!("trusted-set-cookie"),
    scriptlet!("trusted-set-local-storage-item"),
    scriptlet!("trusted-set-session-storage-item"),
    scriptlet!("trusted-suppress-native-method"),
    scriptlet!("xml-prune"),
];

const HELPERS: &[&str] = &helpers![
    "aborter",
    "boost-timer",
    "constant",
    "cookie",
    "define-constant",
    "dom-ready",
    "dynamic-value",
    "edit-fetch-request",
    "edit-inbound-object",
    "edit-json-parse",
    "edit-on-setter",
    "fetch-details",
    "fetch-response",
    "json-editor",
    "json-lines-editor",
    "json-path",
    "json-pruner",
    "json-text-editor",
    "matcher",
    "native-json",
    "negatable-matcher",
    "node-text",
    "owner",
    "prevent-fetch",
    "prevent-timer",
    "prevent-xhr",
    "proxy-apply",
    "reachable",
    "request-matcher",
    "responses",
    "safe-storage-value",
    "scriptlet-options",
    "set-attributes",
    "storage",
    "text-replacer",
    "trap-chain",
    "trusted-constant",
    "trusted-json-editor",
    "trusted-script",
    "xhr-response",
    "xml-pruner",
];

fn redirect_resource(redirect: &Redirect) -> Resource {
    Resource {
        name: redirect.name.to_owned(),
        aliases: redirect
            .aliases
            .iter()
            .map(|alias| (*alias).to_owned())
            .collect(),
        kind: ResourceType::Mime(MimeType::from_extension(redirect.name)),
        content: STANDARD.encode(redirect.content),
        dependencies: Vec::new(),
        permission: PermissionMask::default(),
    }
}

fn function_name(source: &str) -> &str {
    let signature = source.strip_prefix(FUNCTION_PREFIX).unwrap_or_default();
    signature.split('(').next().unwrap_or_default()
}

fn calls(source: &str, function: &str) -> bool {
    let call = format!("{function}(");
    source.match_indices(&call).any(|(index, _)| {
        !source[..index]
            .ends_with(|previous: char| previous.is_alphanumeric() || "_$.".contains(previous))
    })
}

fn helper_name(source: &str) -> String {
    format!("{}{HELPER_SUFFIX}", function_name(source))
}

fn dependencies(source: &str) -> Vec<String> {
    let own = function_name(source);
    HELPERS
        .iter()
        .map(|helper| function_name(helper))
        .filter(|function| *function != own && calls(source, function))
        .map(|function| format!("{function}{HELPER_SUFFIX}"))
        .collect()
}

fn permission(name: &str) -> PermissionMask {
    match name.starts_with(TRUSTED_PREFIX) {
        true => TRUSTED,
        false => PermissionMask::default(),
    }
}

fn script_resource(name: String, aliases: Vec<String>, kind: MimeType, source: &str) -> Resource {
    Resource {
        permission: permission(&name),
        name,
        aliases,
        kind: ResourceType::Mime(kind),
        content: STANDARD.encode(source),
        dependencies: dependencies(source),
    }
}

fn scriptlet_resource(scriptlet: &Scriptlet) -> Resource {
    let aliases = scriptlet
        .aliases
        .iter()
        .map(|alias| (*alias).to_owned())
        .collect();
    script_resource(
        scriptlet.name.to_owned(),
        aliases,
        MimeType::ApplicationJavascript,
        scriptlet.source,
    )
}

fn helper_resource(source: &&str) -> Resource {
    script_resource(
        helper_name(source),
        Vec::new(),
        MimeType::FnJavascript,
        source,
    )
}

pub fn bundle() -> Vec<Resource> {
    let redirects = REDIRECTS.iter().map(redirect_resource);
    let scriptlets = SCRIPTLETS.iter().map(scriptlet_resource);
    let helpers = HELPERS.iter().map(helper_resource);
    redirects.chain(scriptlets).chain(helpers).collect()
}
