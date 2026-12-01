use magpie::ui::password::{Gating, Phase, gating, ranked};
use magpie_engine::bitwarden::{CipherId, Login, LoginUri, MatchRule, Page, Vault};

fn vault() -> (tempfile::TempDir, Vault) {
    let folder = tempfile::tempdir().unwrap();
    let vault = Vault::open(folder.path()).unwrap();
    (folder, vault)
}

#[test]
fn a_locked_or_expired_vault_asks_once_a_login_field_is_focused() {
    let (_folder, vault) = vault();
    assert_eq!(gating(false, &Phase::Locked(&vault)), Gating::Ask);
    assert_eq!(gating(false, &Phase::Expired(&vault)), Gating::Ask);
}

#[test]
fn a_signed_out_or_open_vault_never_asks_at_login_fields() {
    let (_folder, vault) = vault();
    for phase in [Phase::SignedOut, Phase::Unlocked(&vault), Phase::Busy] {
        assert_eq!(gating(false, &phase), Gating::Close);
    }
}

#[test]
fn a_shown_gate_stays_while_unlocking_and_closes_once_unlocked() {
    let (_folder, vault) = vault();
    assert_eq!(gating(true, &Phase::Locked(&vault)), Gating::Keep);
    assert_eq!(gating(true, &Phase::Busy), Gating::Keep);
    assert_eq!(gating(true, &Phase::Unlocked(&vault)), Gating::Close);
    assert_eq!(gating(true, &Phase::SignedOut), Gating::Close);
}

fn login(name: &str, uri: &str) -> Login {
    Login {
        id: CipherId(name.to_owned()),
        name: name.to_owned(),
        username: None,
        password: None,
        totp: None,
        notes: None,
        uris: vec![LoginUri {
            uri: uri.to_owned(),
            rule: MatchRule::Domain,
        }],
        favorite: false,
    }
}

fn names(logins: Vec<&Login>) -> Vec<&str> {
    logins
        .into_iter()
        .map(|login| login.name.as_str())
        .collect()
}

#[test]
fn logins_for_the_current_site_come_first_in_vault_order() {
    let logins = [
        login("mail", "https://mail.example.org"),
        login("shop", "https://shop.example.com/cart"),
        login("forum", "https://forum.example.net"),
        login("shop admin", "https://example.com"),
    ];
    let page = Page::parse("https://example.com/sign-in").unwrap();
    let ranked = ranked(logins.iter().collect(), Some(&page));
    assert_eq!(names(ranked), ["shop", "shop admin", "mail", "forum"]);
}

#[test]
fn logins_keep_vault_order_without_a_page() {
    let logins = [login("b", "https://b.test"), login("a", "https://a.test")];
    assert_eq!(names(ranked(logins.iter().collect(), None)), ["b", "a"]);
}
