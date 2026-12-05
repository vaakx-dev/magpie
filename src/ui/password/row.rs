use gpui::{Div, ElementId, SharedString, Stateful, prelude::*};

use super::look::Look;
use crate::address::display;
use magpie_engine::bitwarden::{CipherId, Code, Login};

pub fn element_id(prefix: &str, id: &CipherId) -> ElementId {
    ElementId::Name(SharedString::from(format!("{prefix}-{}", id.0)))
}

pub fn code(login: &Login) -> Option<Code> {
    login.authenticator().map(|totp| totp.code())
}

fn detail(login: &Login) -> String {
    let username = login
        .username
        .clone()
        .filter(|username| !username.is_empty());
    let address = login.uris.first().map(|uri| display(&uri.uri));
    [username, address]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
}

pub fn login_row(look: Look, login: &Login) -> Stateful<Div> {
    look.row(element_id("login", &login.id))
        .py_1p5()
        .gap_2p5()
        .child(look.initial(&login.name))
        .child(look.titled(login.name.clone(), detail(login)))
}
