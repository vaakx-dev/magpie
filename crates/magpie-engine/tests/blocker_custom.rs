use magpie_engine::{
    blocker::{BlockedCounts, CustomFilters, Resource, Shield, snapshot},
    telemetry::BlockCategory,
};
use url::Url;

#[test]
fn custom_filters_validate_deduplicate_and_persist() {
    let folder = tempfile::tempdir().unwrap();
    let mut filters = CustomFilters::default();

    assert!(filters.add_rule("  ||tracker.example^  "));
    assert!(!filters.add_rule("||tracker.example^"));
    assert!(!filters.add_rule("   "));

    assert!(filters.add_subscription("My List", "https://lists.example/rules.txt"));
    assert!(!filters.add_subscription("Dup", "HTTPS://LISTS.EXAMPLE/rules.txt"));
    assert!(!filters.add_subscription("Bad", "javascript:alert(1)"));
    assert!(!filters.add_subscription("Relative", "/local.txt"));

    filters.save(folder.path()).unwrap();
    let loaded = CustomFilters::load(folder.path()).unwrap();
    assert_eq!(loaded, filters);
    assert_eq!(loaded.rules_text(), "||tracker.example^");
    assert_eq!(
        loaded.enabled_urls(),
        vec!["https://lists.example/rules.txt"]
    );

    assert!(filters.remove_rule("||tracker.example^"));
    assert!(!filters.remove_rule("||tracker.example^"));
    assert!(filters.remove_subscription("https://lists.example/rules.txt"));
    assert!(filters.subscriptions.is_empty());
}

#[test]
fn shield_evaluates_custom_rules_and_counts_blocks_by_site_and_category() {
    let mut filters = CustomFilters::default();
    filters.add_rule("||custom-ad.example^");
    filters.add_rule("||fonts.example^$font");
    filters.add_rule("||embed.third.example^$subdocument");

    let shield = Shield::new([filters.rules_text()]);
    let page = Url::parse("https://news.example/article").unwrap();
    let ad = Url::parse("https://custom-ad.example/banner.js").unwrap();
    let font = Url::parse("https://fonts.example/display.woff2").unwrap();
    let frame = Url::parse("https://embed.third.example/widget").unwrap();
    let allowed = Url::parse("https://news.example/app.js").unwrap();

    let mut counts = BlockedCounts::default();

    for (url, resource, expected_category) in [
        (&ad, Resource::Script, Some(BlockCategory::Ad)),
        (&font, Resource::Font, Some(BlockCategory::WebFont)),
        (
            &frame,
            Resource::Subdocument,
            Some(BlockCategory::ThirdPartyFrame),
        ),
        (&allowed, Resource::Script, None),
    ] {
        let outcome = shield.evaluate(url, &page, resource, "get");
        assert_eq!(outcome.category, expected_category);
        if let Some(category) = outcome.category {
            assert!(outcome.blocked());
            counts.record(Some("news.example"), category);
        } else {
            assert!(!outcome.blocked());
        }
    }

    assert_eq!(counts.total(), 3);
    assert_eq!(counts.for_site("news.example"), 3);
    assert_eq!(counts.for_category(BlockCategory::Ad), 1);
    assert_eq!(counts.for_category(BlockCategory::WebFont), 1);
    assert_eq!(counts.for_category(BlockCategory::ThirdPartyFrame), 1);

    counts.reset_site("news.example");
    assert_eq!(counts.for_site("news.example"), 0);
    assert_eq!(counts.total(), 3);

    counts.reset();
    assert_eq!(counts.total(), 0);
}

#[test]
fn snapshot_rebuild_with_custom_includes_user_rules_in_deserialized_shield() {
    let folder = tempfile::tempdir().unwrap();
    let mut custom = CustomFilters::default();
    custom.add_rule("||only-my-custom-rule.example^");

    let bytes = snapshot::rebuild_with_custom(folder.path(), &custom);
    let shield = Shield::default();
    shield.load(&bytes).unwrap();

    let page = Url::parse("https://site.example/").unwrap();
    let blocked = Url::parse("https://only-my-custom-rule.example/ad.js").unwrap();
    assert!(shield.blocks(&blocked, &page, Resource::Script));
}
