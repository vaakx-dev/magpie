use gpui::{App, ClipboardItem};
use zeroize::Zeroizing;

use super::{clipboard, notice::Notice};
use crate::{internal::settings::Part, ui::window};
use magpie_engine::bitwarden::{CipherId, Login};

pub fn value(login: &Login, part: Part) -> Option<Zeroizing<String>> {
    match part {
        Part::Username => login
            .username
            .clone()
            .filter(|username| !username.is_empty())
            .map(Zeroizing::new),
        Part::Password => login.password.clone().map(Zeroizing::new),
        Part::Code => login
            .authenticator()
            .map(|totp| Zeroizing::new(totp.code().digits)),
    }
}

pub fn put(value: Zeroizing<String>, part: Part, cx: &mut App) -> Notice {
    match part {
        Part::Username => cx.write_to_clipboard(ClipboardItem::new_string(value.to_string())),
        Part::Password | Part::Code => clipboard::copy_secret(value, cx),
    }
    Notice::Copied(part)
}

pub fn copy(id: &CipherId, part: Part, cx: &mut App) -> Option<Notice> {
    let value = window::keyring(cx)
        .read(cx)
        .phase()
        .vault()
        .and_then(|vault| vault.login(id))
        .and_then(|login| value(login, part))?;
    Some(put(value, part, cx))
}
