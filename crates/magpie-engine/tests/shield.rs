use magpie_engine::{
    blocker::{BoostError, Font, Frame, Preset, Resource, Shield, SiteBoost, SiteBoosts},
    telemetry::BlockCategory,
};
use url::Url;

fn url(text: &str) -> Url {
    Url::parse(text).unwrap()
}

#[test]
fn presets_change_real_network_decisions_and_hide_only_cosmetics() {
    let shield = Shield::default();
    let page = url("https://news.example/story");
    for (preset, ads, trackers, hide) in [
        (Preset::Off, false, false, false),
        (Preset::Light, false, true, false),
        (Preset::Strong, true, true, false),
        (Preset::Aggressive, true, true, true),
    ] {
        shield.set_preset(preset);
        assert_eq!(
            shield.blocks(
                &url("https://doubleclick.net/ad.js"),
                &page,
                Resource::Script
            ),
            ads
        );
        assert_eq!(
            shield.blocks(
                &url("https://google-analytics.com/tag.js"),
                &page,
                Resource::Script
            ),
            trackers
        );
        let cosmetics = shield.page_cosmetics(Frame::top(&page));
        assert_eq!(
            cosmetics
                .css
                .contains("#onetrust-banner-sdk{display:none !important}"),
            hide
        );
        assert_eq!(cosmetics.css.contains(".newsletter-popup"), hide);
        assert!(cosmetics.script.is_empty() && cosmetics.procedural.is_empty());
    }
}

#[test]
fn exact_origin_override_rolls_back_to_current_default() {
    let shield = Shield::default();
    let site = url("https://NEWS.example:443/story");
    let same = url("https://news.example/other");
    let mut settings = Preset::Aggressive.protection();
    settings.cookie_banners = false;
    assert!(shield.set_override(&site, Some(settings)));
    shield.set_preset(Preset::Off);
    for other in [
        "http://news.example",
        "https://www.news.example",
        "https://news.example:444",
    ] {
        assert!(!shield.active_on(&url(other)));
    }
    let css = shield.page_cosmetics(Frame::top(&same)).css;
    assert!(css.contains(".newsletter-popup") && !css.contains(".cookie-banner"));
    shield.pause("news.example");
    assert!(!shield.active_on(&same));
    shield.resume("news.example");
    assert!(shield.active_on(&same));
    assert!(shield.set_override(&same, None));
    assert!(!shield.active_on(&site));
}

#[test]
fn reports_attribute_only_blocked_requests_after_snapshot_load() {
    let shield = Shield::default();
    let blocker = magpie_shield::Blocker::with_trackers(
        vec![
            "||ads.example^\n@@||tracker.example/allow"
                .to_owned()
                .into(),
        ],
        vec!["||tracker.example^".to_owned().into()],
    );
    shield.load(&blocker.serialize()).unwrap();
    let page = url("https://news.example/story");
    let ad = url("https://ads.example/a");
    for _ in 0..30 {
        shield.decide(&ad, &page, Resource::Image, "get");
    }
    shield.set_preset(Preset::Light);
    assert!(!shield.blocks(&ad, &page, Resource::Image));
    assert!(!shield.blocks(
        &url("https://tracker.example/allow"),
        &page,
        Resource::Fetch
    ));
    let outcome = shield.evaluate(
        &url("https://tracker.example/log?token=private"),
        &page,
        Resource::Script,
        "get",
    );
    assert_eq!(outcome.category, Some(BlockCategory::Tracker));
    let report = shield.breakdown(&url("https://news.example/"));
    assert_eq!(report.total, 31);
    assert_eq!(report.by_category[&BlockCategory::Ad], 30);
    assert_eq!(report.by_category[&BlockCategory::Tracker], 1);
    assert_eq!(report.recent.len(), 24);
    let latest = &report.recent[0];
    assert_eq!(latest.domain, "tracker.example");
    assert_eq!(latest.rule.as_deref(), Some("||tracker.example^"));
    assert!(!serde_json::to_string(&report).unwrap().contains("token"));
    assert_eq!(
        shield.breakdown(&url("https://news.example:8443/")).total,
        0
    );
    assert_eq!(shield.private().breakdown(&page).total, 0);
}

#[test]
fn invalid_edits_and_imports_cannot_replace_a_valid_boost() {
    let page = url("https://news.example");
    let store = SiteBoosts::default();
    let valid = SiteBoost {
        hide: vec!["#feed > article.promo".into()],
        ..SiteBoost::default()
    };
    store.restore(&page, valid.clone()).unwrap();
    for selector in [
        "",
        "@import 'a'",
        "a{background:url(http://example.org)}",
        "url(http://example.org)",
        "div:expression(x)",
        "#x; color:red",
        "div/**/body",
        "a[href^=x]",
        "a,body",
        ".x\\7b",
        "</style><script>",
        "div >",
        "a\nbody",
    ] {
        let invalid = SiteBoost {
            hide: vec!["#safe".into(), selector.into()],
            ..SiteBoost::default()
        };
        let json = serde_json::json!({"https://news.example":invalid}).to_string();
        assert!(
            matches!(
                SiteBoosts::from_json(&json),
                Err(BoostError::InvalidSelector)
            ),
            "{selector}"
        );
        assert_eq!(
            store.restore(&page, invalid),
            Err(BoostError::InvalidSelector)
        );
    }
    assert_eq!(store.get(&page), Some(valid));
    assert!(store.undo(&page).unwrap());
    assert_eq!(store.get(&page), None);
}

#[test]
fn boosts_round_trip_and_undo_as_a_single_origin_scoped_edit() {
    let page = url("https://news.example/article");
    let other = url("https://news.example:444/");
    let boost = SiteBoost {
        hide: vec!["#sponsor .banner".into()],
        font: Some(Font::SansSerif),
        zoom_percent: Some(125),
        tint_rgb: Some([1, 2, 3]),
    };
    let store = SiteBoosts::default();
    store.restore(&page, boost.clone()).unwrap();
    let mut shield = Shield::default();
    shield.boosts = SiteBoosts::from_json(&store.to_json().unwrap()).unwrap();
    let css = shield.page_cosmetics(Frame::top(&page)).css;
    for expected in [
        "#sponsor .banner{display:none",
        "font-family:sans-serif",
        "zoom:125%",
        "rgb(1 2 3)",
    ] {
        assert!(css.contains(expected));
    }
    assert!(
        !shield
            .page_cosmetics(Frame {
                page: &page,
                url: &other
            })
            .css
            .contains("#sponsor")
    );
    assert!(shield.boosts.zap(&page, "aside.promo").unwrap());
    assert!(!shield.boosts.zap(&page, "aside.promo").unwrap());
    assert!(shield.boosts.zap(&other, "#modal").unwrap());
    assert!(shield.boosts.undo(&page).unwrap());
    assert_eq!(shield.boosts.get(&page), Some(boost.clone()));
    assert_eq!(shield.boosts.get(&other).unwrap().hide, ["#modal"]);
    assert!(shield.boosts.undo(&other).unwrap());
    shield.boosts.reset(&page).unwrap();
    assert_eq!(shield.boosts.get(&page), None);
    assert!(shield.boosts.undo(&page).unwrap());
    assert_eq!(shield.boosts.get(&page), Some(boost));
    assert_eq!(shield.boosts.get(&other), None);
}

#[test]
fn bounded_store_refuses_excess_without_evicting_live_rules() {
    let store = SiteBoosts::default();
    let page = url("https://news.example");
    let mut boost = SiteBoost {
        hide: vec![".ad".into(); 65],
        ..SiteBoost::default()
    };
    assert_eq!(
        store.restore(&page, boost.clone()),
        Err(BoostError::Capacity)
    );
    boost.hide = vec!["a".repeat(257)];
    assert_eq!(
        store.restore(&page, boost.clone()),
        Err(BoostError::InvalidSelector)
    );
    boost.hide.clear();
    boost.zoom_percent = Some(301);
    assert_eq!(
        store.restore(&page, boost.clone()),
        Err(BoostError::InvalidZoom)
    );
    boost.zoom_percent = Some(150);
    for index in 0..128 {
        store
            .restore(&url(&format!("https://site{index}.example")), boost.clone())
            .unwrap();
    }
    assert_eq!(
        store.restore(&page, boost.clone()),
        Err(BoostError::Capacity)
    );
    assert_eq!(store.get(&url("https://site0.example")), Some(boost));
}
