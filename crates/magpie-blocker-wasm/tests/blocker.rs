use magpie_blocker::{
    blocks_popup, check_request, class_id_css, exchange, load_snapshot, page_cosmetics,
};
use magpie_shield::PageCosmetics;

const PAGE: &str = "https://news.example.com/";

fn write_exchange(bytes: &[u8]) -> usize {
    let buffer = exchange(bytes.len());
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer, bytes.len()) };
    bytes.len()
}

fn read_exchange(length: usize) -> String {
    let buffer = exchange(length);
    let slice = unsafe { std::slice::from_raw_parts(buffer, length) };
    String::from_utf8(slice.to_vec()).expect("utf-8 exchange")
}

fn decide(url: &str, page: &str, kind: &str) -> String {
    let request = [url, page, kind, "GET"].join("\n");
    let len = check_request(write_exchange(request.as_bytes()));
    read_exchange(len)
}

#[test]
fn blocks_known_ads_before_any_snapshot_loads() {
    assert_eq!(
        decide(
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            PAGE,
            "script"
        ),
        "B"
    );
    assert_eq!(
        decide(
            "https://securepubads.doubleclick.net/tag/js/gpt.js",
            PAGE,
            "script"
        ),
        "B"
    );
    assert_eq!(
        decide("https://news.example.com/app.js", PAGE, "script"),
        ""
    );
}

#[test]
fn snapshot_supports_redirects_scriptlets_and_class_id_cosmetics() {
    let snapshot = magpie_shield::Blocker::new(["||ads.example/ads.js$script,redirect=noopjs\n\
         ##.ad-banner\n\
         site.example##.promo\n\
         site.example##body:style(overflow: auto !important)\n\
         site.example##+js(set, canRunAds, true)"
        .to_owned()])
    .serialize();
    assert!(load_snapshot(write_exchange(&snapshot)));

    let redirect = decide(
        "https://ads.example/ads.js",
        "https://site.example/",
        "script",
    );
    assert!(redirect.starts_with("Rdata:application/javascript;base64,"));

    let cos_len = page_cosmetics(write_exchange(b"https://site.example/article"));
    let cosmetics: PageCosmetics =
        serde_json::from_str(&read_exchange(cos_len)).expect("valid cosmetics json");
    assert!(cosmetics.css.contains(".promo{display:none !important}"));
    assert!(cosmetics.css.contains("body{overflow: auto !important}"));
    assert!(cosmetics.script.contains("setConstant"));

    let names = serde_json::json!({
        "page": "https://site.example/article",
        "classes": ["ad-banner"],
        "ids": []
    })
    .to_string();
    let css_len = class_id_css(write_exchange(names.as_bytes()));
    assert!(read_exchange(css_len).contains(".ad-banner{display:none !important}"));

    let baseline = magpie_shield::Blocker::baseline().serialize();
    assert!(load_snapshot(write_exchange(&baseline)));
}

#[test]
fn lengths_past_the_exchange_buffer_are_refused_without_trapping() {
    let ad = "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js";
    let request = [ad, PAGE, "script", "GET"].join("\n");
    let oversized = write_exchange(request.as_bytes()) + 1;
    assert_eq!(check_request(oversized), 0);

    let oversized = write_exchange(PAGE.as_bytes()) + 1;
    assert_eq!(page_cosmetics(oversized), 0);

    let names = serde_json::json!({ "page": PAGE, "classes": ["adsbygoogle"], "ids": [] });
    let oversized = write_exchange(names.to_string().as_bytes()) + 1;
    assert_eq!(class_id_css(oversized), 0);

    let snapshot = magpie_shield::Blocker::baseline().serialize();
    assert!(!load_snapshot(write_exchange(&snapshot) + 1));
}

fn cosmetics_for(page: &str) -> PageCosmetics {
    let len = page_cosmetics(write_exchange(page.as_bytes()));
    serde_json::from_str(&read_exchange(len)).expect("valid cosmetics json")
}

#[test]
fn allows_captchas_across_baseline_and_loaded_snapshots() {
    assert_eq!(
        decide("https://www.recaptcha.net/recaptcha/api.js", PAGE, "script"),
        ""
    );

    let snapshot = magpie_shield::Blocker::new(["||doubleclick.net^\n\
         ||recaptcha.net^$important\n\
         ||a.hcaptcha.com^\n\
         ||challenges.cloudflare.com^$important\n\
         ||arkoselabs.com/metrics/\n\
         ||friendlycaptcha.com^\n\
         ||geetest.com^\n\
         ||datadome.co^$third-party\n\
         recaptcha.net##.rc-anchor\n\
         news.example.com##.ad-slot"
        .to_owned()])
    .serialize();
    assert!(load_snapshot(write_exchange(&snapshot)));

    assert_eq!(
        decide(
            "https://securepubads.doubleclick.net/tag/js/gpt.js",
            PAGE,
            "script"
        ),
        "B"
    );
    for (url, kind) in [
        ("https://www.recaptcha.net/recaptcha/api.js", "script"),
        ("https://www.google.com/recaptcha/api.js", "script"),
        (
            "https://www.gstatic.com/recaptcha/releases/abc/recaptcha__en.js",
            "script",
        ),
        ("https://a.hcaptcha.com/checksiteconfig", "xmlhttprequest"),
        (
            "https://challenges.cloudflare.com/turnstile/v0/api.js",
            "script",
        ),
        (
            "https://client-api.arkoselabs.com/metrics/event",
            "xmlhttprequest",
        ),
        (
            "https://api.friendlycaptcha.com/api/v1/puzzle",
            "xmlhttprequest",
        ),
        ("https://static.geetest.com/v4/gt4.js", "script"),
        ("https://js.datadome.co/tags.js", "script"),
    ] {
        assert_eq!(
            decide(url, PAGE, kind),
            "",
            "CAPTCHA should not be blocked: {url}"
        );
    }

    assert!(
        cosmetics_for("https://www.recaptcha.net/recaptcha/api2/anchor?k=test")
            .css
            .is_empty()
    );
    assert!(
        cosmetics_for("https://news.example.com/article")
            .css
            .contains(".ad-slot")
    );
}

fn popup_blocked(target: &str, opener: &str) -> bool {
    blocks_popup(write_exchange([target, opener].join("\n").as_bytes()))
}

#[test]
fn loaded_snapshots_block_matching_popups() {
    let snapshot =
        magpie_shield::Blocker::new(["||popads.example^$popup,third-party".to_owned()]).serialize();
    assert!(load_snapshot(write_exchange(&snapshot)));

    assert!(popup_blocked("https://popads.example/go", PAGE));
    assert!(!popup_blocked(
        "https://popads.example/account",
        "https://popads.example/"
    ));
    assert!(!popup_blocked("https://accounts.example/oauth", PAGE));
}
