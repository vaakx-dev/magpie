use gpui::{App, Entity};
use zeroize::Zeroizing;

use super::{clipboard, copy::value, notice::Notice};
use crate::{
    internal::settings::Part,
    webview::{
        WebView,
        autofill::{Fill, Purpose},
    },
};
use magpie_engine::bitwarden::{Login, Page};

pub fn belongs(login: &Login, view: &WebView) -> bool {
    view.url()
        .and_then(|url| Page::parse(url.as_str()))
        .is_some_and(|page| login.matches(&page))
}

pub fn copied_on_fill(login: &Login) -> Option<Zeroizing<String>> {
    value(login, Part::Code)
}

pub fn sign_in(view: &Entity<WebView>, login: &Login, cx: &mut App) -> Option<Notice> {
    if !belongs(login, view.read(cx)) {
        return None;
    }
    let fill = Fill {
        username: login.username.as_deref(),
        password: login.password.as_deref(),
        purpose: Purpose::SignIn,
    };
    view.update(cx, |view, cx| view.autofill(&fill, cx));
    let name = login.name.clone();
    Some(match copied_on_fill(login) {
        Some(code) => {
            clipboard::copy_secret(code, cx);
            Notice::FilledCodeCopied(name)
        }
        None => Notice::Filled(name),
    })
}

pub fn new_password(view: &Entity<WebView>, password: &str, cx: &mut App) {
    let fill = Fill {
        username: None,
        password: Some(password),
        purpose: Purpose::NewPassword,
    };
    view.update(cx, |view, cx| view.autofill(&fill, cx));
}
