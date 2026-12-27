use magpie::{
    config::{Settings, Side, Theme, blueprint::Draft, desktop::Action, shield},
    storage::Store,
};
use magpie_engine::blocker::{Preset, Resource, Shield};
use serde_json::json;
use url::Url;

#[test]
fn blueprint_applies_only_portable_choices_and_rolls_back_as_one_change() {
    let mut source = Settings {
        theme: Theme::Dark,
        ..Settings::default()
    };
    source.layout.sidebar_side = Side::Right;
    source.desktop.actions.toggle(Action::Reader);
    source.desktop.actions.move_by(Action::Reader, -1);
    source.general.search.custom = "https://canary.example/{query}".into();
    source
        .desktop
        .input
        .keys
        .insert("ctrl-t".into(), "canary-secret".into());
    source.privacy.shield = Preset::Aggressive;
    let bytes = Draft::new(&source).export().unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("canary"));
    let mut document: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    document["values"]["shield.enabled"] = json!(false);
    document["history"] = json!(["canary.example"]);
    document["cookies"] = json!({"canary":"secret"});
    document["logins"] = json!([{"password":"canary-password"}]);
    let mut settings = Settings::default();
    let original = settings.clone();
    let previous = Draft::new(&settings);
    let preview = previous
        .preview(&serde_json::to_vec(&document).unwrap())
        .unwrap();
    assert_eq!(settings, original);
    assert_eq!(preview.export().unwrap(), bytes);
    preview.apply(&mut settings);
    let mut expected = original.clone();
    expected.theme = Theme::Dark;
    expected.layout.sidebar_side = Side::Right;
    expected.desktop.actions = source.desktop.actions;
    assert_eq!(settings, expected);
    previous.apply(&mut settings);
    assert_eq!(settings, original);
}

#[test]
fn global_changes_and_exact_origin_reset_reach_the_same_request_filter() {
    let shield = Shield::default();
    let page = Url::parse("https://news.example/story?secret").unwrap();
    let other = Url::parse("https://news.example:8443/").unwrap();
    let ad = Url::parse("https://doubleclick.net/secret.js").unwrap();
    let tracker = Url::parse("https://google-analytics.com/secret").unwrap();
    let mut settings = Settings::parse("shield=On");
    settings.privacy.apply_shield(&shield);
    assert!(shield.blocks(&ad, &page, Resource::Script));
    shield.set_override(&page, Some(Preset::Off.protection()));
    settings.set("shield", "Light");
    Settings::parse(&settings.text())
        .privacy
        .apply_shield(&shield);
    assert!(!shield.blocks(&tracker, &page, Resource::Script));
    assert!(!shield.blocks(&ad, &other, Resource::Script));
    assert!(shield.blocks(&tracker, &other, Resource::Script));
    assert_eq!(
        serde_json::to_value(shield::sites(&shield)).unwrap(),
        json!({
            "https://news.example": {"blocked":"Ads: 1","preset":"Off"},
            "https://news.example:8443": {"blocked":"Trackers: 1","preset":null}
        })
    );
    shield.set_override(&page, None);
    assert!(shield.blocks(&tracker, &page, Resource::Script));
    assert!(!shield.blocks(&ad, &page, Resource::Script));
    assert_eq!(shield.breakdown(&page).total, 2);
    shield.clear_activity();
    assert!(shield::sites(&shield).is_empty());
}

#[test]
fn overrides_survive_restart_without_persisting_private_changes_or_activity() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(folder.path()).unwrap();
    let page = Url::parse("https://news.example/story").unwrap();
    let shield = Shield::default();
    shield.set_override(&page, Some(Preset::Aggressive.protection()));
    let tracker = Url::parse("https://google-analytics.com/secret").unwrap();
    assert!(shield.blocks(&tracker, &page, Resource::Script));
    store.save_shield_overrides(&shield);
    let private = shield.private();
    private.set_override(&page, None);
    store.new_private_window().save_shield_overrides(&private);
    store.flush().unwrap();
    let restored = Shield::default();
    store.load_shield_overrides(&restored).unwrap();
    assert_eq!(restored.protection(&page), Preset::Aggressive.protection());
    assert_eq!(restored.breakdown(&page).total, 0);
    restored.set_override(&page, None);
    store.save_shield_overrides(&restored);
    store.flush().unwrap();
    let reset = Shield::default();
    store.load_shield_overrides(&reset).unwrap();
    assert!(!reset.has_override(&page));
}
