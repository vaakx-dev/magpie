use magpie::{
    ui::password::{Phase, copied_on_fill, offered},
    webview::autofill::Role,
};
use magpie_engine::bitwarden::{CipherId, Login, Vault};

const ROLES: [Role; 3] = [Role::Username, Role::Password, Role::NewPassword];
const RFC_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

fn vault() -> (tempfile::TempDir, Vault) {
    let folder = tempfile::tempdir().unwrap();
    let vault = Vault::open(folder.path()).unwrap();
    (folder, vault)
}

fn login(totp: Option<&str>) -> Login {
    Login {
        id: CipherId("mail".to_owned()),
        name: "Mail".to_owned(),
        username: Some("sam".to_owned()),
        password: Some("hunter2".to_owned()),
        totp: totp.map(str::to_owned),
        notes: None,
        uris: Vec::new(),
        favorite: false,
    }
}

#[test]
fn a_locked_expired_or_open_vault_offers_the_dropdown_at_every_login_field() {
    let (_folder, vault) = vault();
    for phase in [
        Phase::Locked(&vault),
        Phase::Expired(&vault),
        Phase::Unlocked(&vault),
        Phase::Busy,
    ] {
        assert!(ROLES.into_iter().all(|role| offered(&phase, role)));
    }
}

#[test]
fn a_signed_out_vault_only_offers_password_generation_at_password_fields() {
    for phase in [Phase::SignedOut, Phase::Unavailable("no disk")] {
        assert!(!offered(&phase, Role::Username));
        assert!(offered(&phase, Role::Password));
        assert!(offered(&phase, Role::NewPassword));
    }
}

#[test]
fn filling_a_login_with_two_step_codes_copies_its_current_code() {
    let copied = copied_on_fill(&login(Some(RFC_SECRET))).unwrap();
    assert_eq!(copied.len(), 6);
    assert!(copied.chars().all(|character| character.is_ascii_digit()));

    assert!(copied_on_fill(&login(None)).is_none());
    assert!(copied_on_fill(&login(Some("not base32 !"))).is_none());
}
