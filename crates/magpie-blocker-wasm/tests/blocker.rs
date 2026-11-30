use adblock::{Engine, FilterSet, lists::ParseOptions};
use magpie_blocker::{cosmetic_css, exchange, load_snapshot, should_block};

const PAGE: &str = "https://news.example.com/";

fn write_exchange(bytes: &[u8]) -> usize {
    let length = bytes.len();
    let buffer = exchange(length);
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer, length) };
    length
}

fn blocked(url: &str, kind: &str) -> bool {
    let request = [url, PAGE, kind, "GET"].join("\n");
    should_block(write_exchange(request.as_bytes()))
}

fn css_for(url: &str) -> String {
    let out_len = cosmetic_css(write_exchange(url.as_bytes()));
    let buffer = exchange(out_len);
    let bytes = unsafe { std::slice::from_raw_parts(buffer, out_len) };
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn blocks_known_ads_and_allows_captchas_across_baseline_and_loaded_snapshots() {
    assert!(blocked(
        "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
        "script"
    ));
    assert!(blocked(
        "https://securepubads.doubleclick.net/tag/js/gpt.js",
        "script"
    ));
    assert!(!blocked("https://news.example.com/app.js", "script"));
    assert!(!blocked(
        "https://www.recaptcha.net/recaptcha/api.js",
        "script"
    ));

    let mut filters = FilterSet::new(false);
    filters.add_filter_list(
        "||doubleclick.net^\n\
         ||recaptcha.net^$important\n\
         ||a.hcaptcha.com^\n\
         ||challenges.cloudflare.com^$important\n\
         ||arkoselabs.com/metrics/\n\
         ||friendlycaptcha.com^\n\
         ||geetest.com^\n\
         ||datadome.co^$third-party\n\
         recaptcha.net##.rc-anchor\n\
         news.example.com##.ad-slot"
            .to_owned(),
        ParseOptions::default(),
    );
    let snapshot = Engine::new_with_filter_set(filters).serialize();
    assert!(load_snapshot(write_exchange(&snapshot)));

    assert!(blocked(
        "https://securepubads.doubleclick.net/tag/js/gpt.js",
        "script"
    ));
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
        assert!(!blocked(url, kind), "CAPTCHA should not be blocked: {url}");
    }

    assert!(css_for("https://www.recaptcha.net/recaptcha/api2/anchor?k=test").is_empty());
    assert!(css_for("https://news.example.com/article").contains(".ad-slot"));
}
