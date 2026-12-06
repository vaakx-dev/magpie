use magpie_engine::{
    blocker::Resource,
    telemetry::BlockCategory,
    web_engine::{
        FormField, FormState, HibernationPolicy, HibernationSnapshot, ImageFormat, OriginRelation,
        ScrollOffset, SpacePolicy, TabState, Thumbnail,
    },
};
use url::Url;

fn parse(address: &str) -> Url {
    Url::parse(address).expect("valid url")
}

#[test]
fn origin_relation_uses_registrable_domain() {
    let page = parse("https://app.example.co.uk/home");
    let same_site = parse("https://cdn.example.co.uk/frame");
    let other_site = parse("https://ads.other.co.uk/frame");

    assert_eq!(
        OriginRelation::between(&same_site, &page),
        OriginRelation::FirstParty
    );
    assert_eq!(
        OriginRelation::between(&other_site, &page),
        OriginRelation::ThirdParty
    );
}

#[test]
fn space_policy_blocks_configured_bloat_resources() {
    let page = parse("https://news.example.com/article");
    let first_party_frame = parse("https://embed.example.com/chart");
    let third_party_frame = parse("https://widget.tracker.net/frame");
    let font = parse("https://news.example.com/font.woff2");

    let default_policy = SpacePolicy::default();
    assert!(!default_policy.blocks_url(Resource::Font, &font, &page));
    assert!(!default_policy.blocks_url(Resource::Subdocument, &third_party_frame, &page));

    let strict = SpacePolicy::strict();
    assert_eq!(
        strict.block_reason_for_url(Resource::Font, &font, &page),
        Some(BlockCategory::WebFont)
    );
    assert_eq!(
        strict.block_reason_for_url(Resource::Subdocument, &third_party_frame, &page),
        Some(BlockCategory::ThirdPartyFrame)
    );
    assert_eq!(
        strict.block_reason_for_url(Resource::Subdocument, &first_party_frame, &page),
        None
    );
    assert!(!strict.blocks_url(Resource::Document, &third_party_frame, &page));
    assert!(!strict.blocks_url(Resource::Script, &third_party_frame, &page));
}

#[test]
fn hibernation_policy_transitions_through_three_states() {
    let policy = HibernationPolicy::default();
    assert_eq!(
        policy.target_state(policy.soft_sleep_after_secs - 1),
        TabState::Active
    );
    assert_eq!(
        policy.target_state(policy.soft_sleep_after_secs),
        TabState::Suspended
    );
    assert_eq!(
        policy.target_state(policy.hibernate_after_secs),
        TabState::Hibernated
    );

    let json = serde_json::to_string(&policy).expect("serialize policy");
    let decoded: HibernationPolicy = serde_json::from_str(&json).expect("deserialize policy");
    assert_eq!(decoded, policy);
}

#[test]
fn hibernation_snapshot_round_trips_json() {
    let snapshot = HibernationSnapshot {
        url: parse("https://example.com/form"),
        title: "Checkout".to_owned(),
        scroll: ScrollOffset { x: 12.5, y: 840.0 },
        form: FormState {
            fields: vec![FormField {
                selector: "#note".to_owned(),
                name: Some("note".to_owned()),
                value: "leave at door".to_owned(),
            }],
        },
        thumbnail: Some(Thumbnail {
            format: ImageFormat::Jpeg,
            bytes: vec![0xff, 0xd8, 0xff, 0xd9],
        }),
        policy: SpacePolicy {
            block_autoplay: true,
            block_web_fonts: false,
            block_third_party_frames: true,
        },
    };

    let json = serde_json::to_string(&snapshot).expect("serialize snapshot");
    let decoded: HibernationSnapshot = serde_json::from_str(&json).expect("deserialize snapshot");

    assert_eq!(decoded, snapshot);
    assert!(!decoded.form.is_empty());
}
