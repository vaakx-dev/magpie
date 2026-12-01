use magpie::webview::script::Latest;

#[test]
fn a_script_registered_after_a_newer_toggle_is_handed_back_for_removal() {
    let mut slot = Latest::default();
    let first = slot.ticket();
    assert_eq!(slot.clear(), None);
    let second = slot.ticket();

    assert_eq!(slot.settle(first, "dark-on"), Some("dark-on"));
    assert_eq!(slot.settle(second, "dark-off"), None);
    assert_eq!(slot.clear(), Some("dark-off"));
}

#[test]
fn clearing_before_a_registration_lands_discards_it() {
    let mut slot = Latest::default();
    let pending = slot.ticket();
    assert_eq!(slot.clear(), None);

    assert_eq!(slot.settle(pending, "focus"), Some("focus"));
    assert_eq!(slot.clear(), None);
}
