use std::collections::HashSet;

use magpie_engine::blocker::{Decision, Frame, Resource, Shield, decode_data_uri, filter_list};
use url::Url;

fn url(text: &str) -> Url {
    Url::parse(text).unwrap()
}

#[test]
fn captive_portal_pages_are_not_mistaken_for_filter_lists() {
    let portals = [
        "<!DOCTYPE html><html><body>Sign in to Hotel Wi-Fi</body></html>",
        "\n  <html lang=\"en\"><head><title>Airport Wi-Fi</title></head></html>",
        "\u{feff}<!doctype html>\n<title>Accept terms</title>",
        "<?xml version=\"1.0\"?><WISPAccessGatewayParam/>",
        "",
        "  \n",
    ];
    for portal in portals {
        assert!(!filter_list(portal), "{portal:?}");
    }
    assert!(filter_list(
        "[Adblock Plus 2.0]\n! Title: EasyList\n||ads.example^"
    ));
    assert!(filter_list("! Title: uBlock filters\nexample.com##.ad"));
}

#[test]
fn blocks_third_party_ad_script() {
    let shield = Shield::default();
    let page = url("https://news.example/article");
    let ad = url("https://securepubads.g.doubleclick.net/tag/js/gpt.js");
    assert!(shield.blocks(&ad, &page, Resource::Script));
}

#[test]
fn allows_first_party_content() {
    let shield = Shield::default();
    let page = url("https://news.example/article");
    let image = url("https://news.example/images/photo.jpg");
    assert!(!shield.blocks(&image, &page, Resource::Image));
}

#[test]
fn allows_captcha_and_payment_scripts() {
    let shield = Shield::default();
    let page = url("https://shop.example/checkout");
    let allowed = [
        "https://challenges.cloudflare.com/turnstile/v0/api.js",
        "https://www.google.com/recaptcha/api.js",
        "https://www.gstatic.com/recaptcha/releases/abc/recaptcha__en.js",
        "https://js.hcaptcha.com/1/api.js",
        "https://client-api.arkoselabs.com/v2/api.js",
        "https://js.stripe.com/v3/",
    ];
    for script in allowed {
        assert_eq!(
            shield.decide(&url(script), &page, Resource::Script, "get"),
            Decision::Allow,
            "{script}"
        );
    }
}

#[test]
fn honours_exception_rules() {
    let shield = Shield::new(["||ads.example^\n@@||ads.example/allowed^".to_owned()]);
    let page = url("https://site.example/");
    assert!(shield.blocks(
        &url("https://ads.example/banner.png"),
        &page,
        Resource::Image
    ));
    assert!(!shield.blocks(
        &url("https://ads.example/allowed/x.png"),
        &page,
        Resource::Image
    ));
}

#[test]
fn serves_redirect_surrogates_and_decodes_data_uri() {
    let shield = Shield::new([
        "||pagead2.googlesyndication.com/pagead/js/adsbygoogle.js$script,redirect=googlesyndication_adsbygoogle.js"
            .to_owned(),
    ]);
    let page = url("https://news.example/article");
    let ad = url("https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js");
    let Decision::Redirect(uri) = shield.decide(&ad, &page, Resource::Script, "get") else {
        panic!("expected redirect surrogate");
    };
    let decoded = decode_data_uri(&uri).expect("valid base64 data uri");
    assert_eq!(decoded.mime, "application/javascript");
    let body = String::from_utf8(decoded.body).expect("utf-8 script");
    assert!(body.contains("adsbygoogle"));
}

#[test]
fn emits_style_css_procedural_filters_and_scriptlets() {
    let shield = Shield::new(["site.example##.ad-slot\n\
         site.example##body:style(overflow: auto !important)\n\
         site.example##article:has-text(Sponsored):remove()\n\
         site.example##+js(set, canRunAds, true)"
        .to_owned()]);
    let cosmetics = shield.page_cosmetics(Frame::top(&url("https://site.example/post")));
    assert!(cosmetics.css.contains(".ad-slot{display:none !important}"));
    assert!(cosmetics.css.contains("body{overflow: auto !important}"));
    assert_eq!(cosmetics.procedural.len(), 1);
    assert!(cosmetics.script.contains("setConstant"));
    assert!(cosmetics.script.contains("canRunAds"));
}

#[test]
fn snapshot_load_preserves_resources_for_redirects_and_scriptlets() {
    let serialized = magpie_shield::Blocker::new([
        "||ads.example/gpt.js$script,redirect=googletagservices_gpt.js\n\
         site.example##+js(aopr, adBlockDetected)"
            .to_owned(),
    ])
    .serialize();
    let shield = Shield::default();
    shield.load(&serialized).expect("deserialize snapshot");

    let page = url("https://site.example/");
    let decision = shield.decide(
        &url("https://ads.example/gpt.js"),
        &page,
        Resource::Script,
        "get",
    );
    assert!(matches!(decision, Decision::Redirect(_)));

    let cosmetics = shield.page_cosmetics(Frame::top(&page));
    assert!(cosmetics.script.contains("abortOnPropertyRead"));
    assert!(cosmetics.script.contains("adBlockDetected"));
}

#[test]
fn generichide_suppresses_class_id_selectors() {
    let shield = Shield::new(["##.adsbygoogle\n@@||site.example^$generichide".to_owned()]);
    let classes = HashSet::from(["adsbygoogle".to_owned()]);
    let suppressed = shield.class_id_selectors(
        Frame::top(&url("https://site.example/")),
        &classes,
        &HashSet::new(),
    );
    let active = shield.class_id_selectors(
        Frame::top(&url("https://other.example/")),
        &classes,
        &HashSet::new(),
    );
    assert!(suppressed.is_empty());
    assert!(active.iter().any(|selector| selector == ".adsbygoogle"));
}

#[test]
fn pausing_a_site_allows_its_requests_and_cosmetics_until_resumed() {
    let shield = Shield::default();
    let page = url("https://www.news.example/article");
    let other = url("https://other.example/");
    let ad = url("https://securepubads.g.doubleclick.net/tag/js/gpt.js");
    let classes = HashSet::from(["adsbygoogle".to_owned()]);
    shield.pause("news.example");
    assert!(!shield.blocks(&ad, &page, Resource::Script));
    assert!(
        shield
            .class_id_selectors(Frame::top(&page), &classes, &HashSet::new())
            .is_empty()
    );
    assert!(shield.page_cosmetics(Frame::top(&page)).is_empty());
    assert!(shield.blocks(&ad, &other, Resource::Script));
    shield.resume("news.example");
    assert!(shield.blocks(&ad, &page, Resource::Script));
}

#[test]
fn frames_get_their_own_cosmetics_until_the_page_around_them_is_paused() {
    let shield = Shield::new(["widget.example##.promo\n\
         widget.example##+js(set, canRunAds, true)\n\
         ##.adsbygoogle"
        .to_owned()]);
    let page = url("https://news.example/article");
    let widget = url("https://widget.example/embed");
    let frame = Frame {
        url: &widget,
        page: &page,
    };
    let classes = HashSet::from(["adsbygoogle".to_owned()]);

    shield.pause("widget.example");
    let cosmetics = shield.page_cosmetics(frame);
    assert!(cosmetics.css.contains(".promo"));
    assert!(cosmetics.script.contains("canRunAds"));
    assert!(
        !shield
            .page_cosmetics(Frame::top(&page))
            .css
            .contains(".promo")
    );
    assert!(
        !shield
            .class_id_selectors(frame, &classes, &HashSet::new())
            .is_empty()
    );

    shield.pause("news.example");
    assert!(shield.page_cosmetics(frame).is_empty());
    assert!(
        shield
            .class_id_selectors(frame, &classes, &HashSet::new())
            .is_empty()
    );
}

#[test]
fn pausing_a_site_covers_its_subdomains_but_not_lookalike_domains() {
    let shield = Shield::default();
    let mobile = url("https://m.example.com/article");
    let lookalike = url("https://notexample.com/");
    shield.pause("example.com");

    assert!(shield.paused_on(&url("https://example.com/")));
    assert!(shield.paused_on(&mobile));
    assert!(!shield.paused_on(&lookalike));

    shield.resume("m.example.com");
    assert!(!shield.paused_on(&mobile));
}

#[test]
fn captcha_pages_get_no_cosmetics_even_from_matching_filters() {
    let shield = Shield::new(["recaptcha.net##.rc-anchor\n\
         recaptcha.net##+js(set, canRunAds, true)\n\
         ##.adsbygoogle"
        .to_owned()]);
    let captcha = url("https://www.recaptcha.net/recaptcha/api2/anchor?k=test");
    let classes = HashSet::from(["adsbygoogle".to_owned()]);

    assert!(shield.page_cosmetics(Frame::top(&captcha)).is_empty());
    assert!(
        shield
            .class_id_selectors(Frame::top(&captcha), &classes, &HashSet::new())
            .is_empty()
    );
}

#[test]
fn reports_cosmetic_hide_selectors_for_present_classes() {
    let shield = Shield::default();
    let page = url("https://site.example/");
    let classes = HashSet::from(["adsbygoogle".to_owned()]);
    let selectors = shield.class_id_selectors(Frame::top(&page), &classes, &HashSet::new());
    assert!(selectors.iter().any(|selector| selector == ".adsbygoogle"));
}

#[test]
fn reports_site_specific_hide_selectors_only_on_that_site() {
    let shield = Shield::new(["site.example##.promo-rail".to_owned()]);
    let selectors = shield.page_selectors(&url("https://site.example/news"));
    assert_eq!(selectors, [".promo-rail"]);
    assert!(
        shield
            .page_selectors(&url("https://other.example/"))
            .is_empty()
    );
}

#[test]
fn blocks_tracker_fetches_from_the_page() {
    let shield = Shield::new(["||telemetry.example^$xmlhttprequest".to_owned()]);
    let page = url("https://site.example/");
    let beacon = url("https://telemetry.example/collect");
    assert!(shield.blocks(&beacon, &page, Resource::Fetch));
    assert!(!shield.blocks(&beacon, &page, Resource::Image));
}

#[test]
fn shield_is_active_on_youtube_unless_disabled_or_paused_there() {
    let shield = Shield::default();
    let video = url("https://www.youtube.com/watch?v=abc");
    let other = url("https://news.example/article");
    assert!(shield.active_on(&video));

    shield.pause("youtube.com");
    assert!(!shield.active_on(&video));
    assert!(shield.active_on(&other));
    shield.resume("youtube.com");

    shield.disable();
    assert!(!shield.active_on(&video));
    assert!(!shield.active_on(&other));
}

#[test]
fn disabled_shield_blocks_nothing_until_enabled_again() {
    let shield = Shield::default();
    let page = url("https://news.example/article");
    let ad = url("https://securepubads.g.doubleclick.net/tag/js/gpt.js");

    shield.disable();
    assert!(!shield.blocks(&ad, &page, Resource::Script));
    shield.enable();
    assert!(shield.blocks(&ad, &page, Resource::Script));
}

#[test]
fn captcha_providers_are_never_blocked_or_hidden_even_by_aggressive_filter_lists() {
    let aggressive_lists = ["||recaptcha.net^$important\n\
         ||google.com/recaptcha/^$important\n\
         ||gstatic.com/recaptcha/^$important\n\
         ||a.hcaptcha.com^\n\
         ||hcaptcha.com^$third-party\n\
         ||challenges.cloudflare.com^$important\n\
         /cdn-cgi/challenge-platform/$script\n\
         ||arkoselabs.com/metrics/\n\
         ||arkoselabs.com^$third-party\n\
         ||funcaptcha.com^$third-party\n\
         ||friendlycaptcha.com^$third-party\n\
         ||friendlycaptcha.eu^$third-party\n\
         ||frcapi.com^$third-party\n\
         ||cdn.jsdelivr.net/npm/friendly-challenge\n\
         ||geetest.com^$third-party\n\
         ||datadome.co^$third-party\n\
         ||captcha-delivery.com^$third-party\n\
         ||awswaf.com^*/telemetry\n\
         ||google.com/pagead/\n\
         ||evil-hcaptcha.com^\n\
         ||cloudflareinsights.com^\n\
         recaptcha.net##.rc-anchor\n\
         hcaptcha.com##.challenge\n\
         challenges.cloudflare.com##.cf-turnstile"
        .to_owned()];
    let shields = [Shield::default(), Shield::new(aggressive_lists)];
    let page = url("https://www.vintagestory.at/register/");

    let captcha_requests = [
        (
            "https://www.recaptcha.net/recaptcha/api.js?hl=en_US&render=explicit",
            Resource::Script,
        ),
        (
            "https://www.recaptcha.net/recaptcha/api2/anchor?k=test",
            Resource::Subdocument,
        ),
        (
            "https://www.recaptcha.net/recaptcha/api2/reload?k=test",
            Resource::Fetch,
        ),
        ("https://www.google.com/recaptcha/api.js", Resource::Script),
        (
            "https://www.google.com/recaptcha/enterprise.js",
            Resource::Script,
        ),
        (
            "https://www.gstatic.com/recaptcha/releases/abc/recaptcha__en.js",
            Resource::Script,
        ),
        ("https://js.hcaptcha.com/1/api.js", Resource::Script),
        (
            "https://newassets.hcaptcha.com/captcha/v1/abc/static/hcaptcha.html",
            Resource::Subdocument,
        ),
        ("https://a.hcaptcha.com/checksiteconfig", Resource::Fetch),
        (
            "https://challenges.cloudflare.com/turnstile/v0/api.js",
            Resource::Script,
        ),
        (
            "https://challenges.cloudflare.com/cdn-cgi/challenge-platform/h/b/turnstile/if/ov2",
            Resource::Subdocument,
        ),
        (
            "https://www.vintagestory.at/cdn-cgi/challenge-platform/h/g/orchestrate/chl_page/v1",
            Resource::Script,
        ),
        (
            "https://client-api.arkoselabs.com/v2/test/api.js",
            Resource::Script,
        ),
        (
            "https://client-api.arkoselabs.com/metrics/event",
            Resource::Fetch,
        ),
        (
            "https://api.funcaptcha.com/fc/api/?onload=cb",
            Resource::Script,
        ),
        (
            "https://cdn.jsdelivr.net/npm/friendly-challenge@0.9.14/widget.module.min.js",
            Resource::Script,
        ),
        (
            "https://api.friendlycaptcha.com/api/v1/puzzle",
            Resource::Fetch,
        ),
        (
            "https://eu-api.friendlycaptcha.eu/api/v1/puzzle",
            Resource::Fetch,
        ),
        ("https://global.frcapi.com/api/v2/captcha", Resource::Fetch),
        ("https://static.geetest.com/v4/gt4.js", Resource::Script),
        ("https://js.datadome.co/tags.js", Resource::Script),
        (
            "https://geo.captcha-delivery.com/captcha/?initialCid=abc",
            Resource::Subdocument,
        ),
        ("https://edge.sdk.awswaf.com/abc/telemetry", Resource::Fetch),
    ];

    for shield in &shields {
        for (request_url, kind) in captcha_requests {
            assert!(
                !shield.blocks(&url(request_url), &page, kind),
                "CAPTCHA request should not be blocked: {request_url}"
            );
        }
    }

    let aggressive = &shields[1];
    assert!(
        aggressive
            .page_selectors(&url(
                "https://www.recaptcha.net/recaptcha/api2/anchor?k=test"
            ))
            .is_empty()
    );
    assert!(
        aggressive
            .page_selectors(&url(
                "https://newassets.hcaptcha.com/captcha/v1/hcaptcha.html"
            ))
            .is_empty()
    );
    assert!(
        aggressive
            .page_selectors(&url(
                "https://challenges.cloudflare.com/turnstile/v0/widget"
            ))
            .is_empty()
    );

    assert!(aggressive.blocks(
        &url("https://www.google.com/pagead/js/test.js"),
        &page,
        Resource::Script,
    ));
    assert!(aggressive.blocks(
        &url("https://evil-hcaptcha.com/ad.js"),
        &page,
        Resource::Script,
    ));
    assert!(aggressive.blocks(
        &url("https://static.cloudflareinsights.com/beacon.min.js"),
        &page,
        Resource::Script,
    ));
}

#[test]
fn loading_a_snapshot_swaps_the_engine_for_every_shield_sharing_it() {
    let shield = Shield::default();
    let private = shield.private();
    let ad = url("https://ads.example/banner.js");
    let page = url("https://site.example/");
    assert_eq!(
        private.decide(&ad, &page, Resource::Script, "get"),
        Decision::Allow
    );

    let snapshot = magpie_shield::Blocker::new(["||ads.example^".to_owned()]).serialize();
    shield.load(&snapshot).expect("deserialize snapshot");
    assert_eq!(
        private.decide(&ad, &page, Resource::Script, "get"),
        Decision::Block
    );

    assert!(shield.load(b"not a snapshot").is_err());
    assert_eq!(
        shield.decide(&ad, &page, Resource::Script, "get"),
        Decision::Block
    );
}

#[test]
fn procedural_operators_reach_the_page_in_order() {
    let shield = Shield::new(["site.example##.card:has-text(/sponsor/i):upward(2)\n\
         site.example##aside:matches-css(position: fixed):remove()\n\
         site.example##:matches-path(/video) div:matches-attr(data-ad)\n\
         site.example##:xpath(//section[@data-promo])"
        .to_owned()]);
    let page = url("https://site.example/video");
    let procedural = shield.page_cosmetics(Frame::top(&page)).procedural;
    let operators: HashSet<String> = serde_json::to_value(&procedural)
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| {
            let steps = rule["selector"].as_array().unwrap();
            let names: Vec<&str> = steps
                .iter()
                .map(|step| step["type"].as_str().unwrap())
                .collect();
            names.join(" ")
        })
        .collect();

    let expected = [
        "css-selector has-text upward",
        "css-selector matches-css",
        "matches-path css-selector matches-attr",
        "xpath",
    ];
    assert_eq!(operators, expected.map(str::to_owned).into());
}

#[test]
fn tiktok_ads_hosts_are_blocked_from_other_sites_but_ads_manager_opens() {
    let shield = Shield::new(Vec::<String>::new());
    let pixel = url("https://ads.tiktok.com/i18n/pixel/events.js");

    assert!(!matches!(
        shield.decide(
            &pixel,
            &url("https://shop.example/"),
            Resource::Script,
            "get"
        ),
        Decision::Allow
    ));
    assert!(matches!(
        shield.decide(
            &url("https://ads.tiktok.com/"),
            &url("https://ads.tiktok.com/"),
            Resource::Document,
            "get"
        ),
        Decision::Allow
    ));
}

#[test]
fn popups_are_blocked_only_where_the_shield_is_active() {
    let shield = Shield::new(["||popads.example^$popup".to_owned()]);
    let popup = url("https://popads.example/go");
    let page = url("https://www.stream.example/watch");
    assert!(shield.blocks_popup(&popup, &page));
    assert!(!shield.blocks_popup(&url("https://accounts.example/oauth"), &page));

    shield.pause("stream.example");
    assert!(!shield.blocks_popup(&popup, &page));
    shield.resume("stream.example");
    shield.disable();
    assert!(!shield.blocks_popup(&popup, &page));
}

#[test]
fn loading_a_snapshot_brings_its_popup_rules() {
    let shield = Shield::default();
    let popup = url("https://popads.example/go");
    let page = url("https://stream.example/");
    assert!(!shield.blocks_popup(&popup, &page));

    let snapshot = magpie_shield::Blocker::new(["||popads.example^$popup".to_owned()]).serialize();
    shield.load(&snapshot).expect("deserialize snapshot");
    assert!(shield.blocks_popup(&popup, &page));
}
