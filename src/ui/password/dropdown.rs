use gpui::{
    AnyElement, App, Context, Entity, IntoElement, WeakEntity, Window, prelude::*, px, rgba,
};
use url::Url;

use super::{
    fill,
    gate::Gate,
    keyring::Phase,
    look::{MASKED_PASSWORD, login_name},
};
use crate::{
    locale::Text,
    ui::{browser::Browser, icon::Icon, surface::PANEL_CORNER_PX, window},
    webview::{
        WebView,
        autofill::{Field, Role},
    },
};
use magpie_engine::{
    bitwarden::{CipherId, Login, password},
    blocker::site,
};

pub struct Inline {
    view: WeakEntity<WebView>,
    gate: Entity<Gate>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Gating {
    Keep,
    Ask,
    Close,
}

pub fn gating(shown: bool, phase: &Phase) -> Gating {
    match shown {
        true if phase.awaits_user() => Gating::Keep,
        false if phase.asks_at_login_field() => Gating::Ask,
        _ => Gating::Close,
    }
}

enum Step {
    Keep,
    Ask(Entity<WebView>),
    Close,
}

const MIN_WIDTH_PX: f32 = 300.0;
const GAP_PX: f32 = 6.0;

fn asks_for_password(role: Role) -> bool {
    matches!(role, Role::Password | Role::NewPassword)
}

impl Inline {
    fn on(&self, view: &Entity<WebView>) -> bool {
        self.view == view.downgrade()
    }
}

impl Browser {
    fn login_view(&self, cx: &App) -> Option<&Entity<WebView>> {
        self.active_view()
            .filter(|view| view.read(cx).login_field().is_some())
    }

    fn step(&self, cx: &App) -> Step {
        if self.popover.is_some() {
            return Step::Keep;
        }
        let Some(view) = self.login_view(cx) else {
            return Step::Close;
        };
        let shown = self.gate.as_ref().is_some_and(|inline| inline.on(view));
        match gating(shown, &window::keyring(cx).read(cx).phase()) {
            Gating::Keep => Step::Keep,
            Gating::Ask => Step::Ask(view.clone()),
            Gating::Close => Step::Close,
        }
    }

    fn ask_at(&mut self, view: Entity<WebView>, window: &mut Window, cx: &mut Context<Self>) {
        let keyring = window::keyring(cx);
        let look = self.look();
        let gate = cx.new(|cx| Gate::new(keyring, look, window, cx));
        view.read(cx).blur();
        gate.read(cx).focus(window, cx);
        self.gate = Some(Inline {
            view: view.downgrade(),
            gate,
        });
    }

    pub(in crate::ui) fn follow_login_field(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.step(cx) {
            Step::Keep => {}
            Step::Ask(view) => self.ask_at(view, window, cx),
            Step::Close => self.gate = None,
        }
    }

    pub(in crate::ui) fn dismiss_gate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.gate.take().and_then(|inline| inline.view.upgrade());
        if let Some(view) = view {
            view.update(cx, WebView::forget_login_field);
        }
        self.focus.focus(window);
        cx.notify();
    }

    fn fill_from_dropdown(
        &mut self,
        view: &Entity<WebView>,
        id: &CipherId,
        cx: &mut Context<Self>,
    ) {
        let login = window::keyring(cx)
            .read(cx)
            .phase()
            .vault()
            .and_then(|vault| vault.login(id))
            .cloned();
        if let Some(login) = login {
            fill::sign_in(view, &login, cx);
        }
    }

    fn generate_into(&mut self, view: &Entity<WebView>, cx: &mut Context<Self>) {
        if let Ok(generated) = password::generate() {
            fill::new_password(view, &generated, cx);
        }
    }

    fn login_rows(
        &self,
        view: &Entity<WebView>,
        logins: &[&Login],
        place: &str,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let look = self.look();
        logins
            .iter()
            .enumerate()
            .map(|(index, login)| {
                let id = login.id.clone();
                let view = view.clone();
                look.row(("autofill-login", index))
                    .child(look.initial(login_name(login)))
                    .child(look.titled(
                        login_name(login).to_owned(),
                        format!("{MASKED_PASSWORD} · {place}"),
                    ))
                    .on_click(cx.listener(move |browser, _, _, cx| {
                        browser.fill_from_dropdown(&view, &id, cx)
                    }))
                    .into_any_element()
            })
            .collect()
    }

    fn gate_rows(&self, inline: &Inline, phase: &Phase) -> Vec<AnyElement> {
        let look = self.look();
        let (title, vault) = match phase {
            Phase::Expired(vault) => (Text::SessionExpired, Some(vault)),
            Phase::Locked(vault) => (Text::UnlockToFill, Some(vault)),
            _ => (Text::UnlockToFill, None),
        };
        let email = vault.and_then(|vault| vault.email()).unwrap_or_default();
        let heading = look
            .header()
            .child(look.avatar(Icon::Lock.tinted(rgba(look.colors.text))))
            .child(look.titled(look.text(title), email.to_owned()));
        vec![
            heading.into_any_element(),
            inline.gate.clone().into_any_element(),
        ]
    }

    fn generate_row(&self, view: &Entity<WebView>, cx: &Context<Self>) -> AnyElement {
        let look = self.look();
        let view = view.clone();
        look.row("autofill-generate")
            .child(look.avatar(Icon::Sparkle.tinted(rgba(look.colors.text))))
            .child(look.titled(
                look.text(Text::GenerateStrongPassword),
                look.text(Text::SavedAfterSignIn),
            ))
            .on_click(cx.listener(move |browser, _, _, cx| browser.generate_into(&view, cx)))
            .into_any_element()
    }

    fn manage_row(&self, cx: &Context<Self>) -> AnyElement {
        let look = self.look();
        look.row("autofill-manage")
            .justify_between()
            .text_xs()
            .text_color(rgba(look.colors.muted))
            .child(look.text(Text::ManagePasswords))
            .child(Icon::ChevronRight.tinted(rgba(look.colors.muted)))
            .on_click(cx.listener(|browser, _, window, cx| browser.show_passwords(window, cx)))
            .into_any_element()
    }

    fn dropdown_rows(
        &self,
        view: &Entity<WebView>,
        field: Field,
        page: &Url,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let phase = window::keyring(cx).read(cx).phase();
        let gate = self
            .gate
            .as_ref()
            .filter(|inline| inline.on(view))
            .map(|inline| self.gate_rows(inline, &phase));
        let place = site(page).unwrap_or_default();
        let saved = phase
            .vault()
            .map(|vault| self.login_rows(view, &vault.matches_for_url(page.as_str()), &place, cx))
            .unwrap_or_default();
        let generated: Vec<AnyElement> = asks_for_password(field.role)
            .then(|| self.generate_row(view, cx))
            .into_iter()
            .collect();
        let managed = gate.is_some() || phase.vault().is_some();
        let gate = gate.unwrap_or_default();
        if gate.is_empty() && saved.is_empty() && generated.is_empty() {
            return Vec::new();
        }
        let ordered = match field.role {
            Role::NewPassword => [gate, generated, saved],
            Role::Username | Role::Password => [gate, saved, generated],
        };
        let manage = managed.then(|| vec![self.manage_row(cx)]);
        let look = self.look();
        ordered
            .into_iter()
            .chain(manage)
            .filter(|section| !section.is_empty())
            .enumerate()
            .flat_map(|(index, section)| {
                let separator = (index > 0).then(|| look.separator().into_any_element());
                separator.into_iter().chain(section)
            })
            .collect()
    }

    pub(in crate::ui) fn login_dropdown(
        &self,
        view: &Entity<WebView>,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        if self.popover.is_some() {
            return None;
        }
        let (field, page) = {
            let page = view.read(cx);
            (page.login_field()?, page.url()?.clone())
        };
        let rows = self.dropdown_rows(view, field, &page, cx);
        if rows.is_empty() {
            return None;
        }
        let width = field.bounds.size.width.max(px(MIN_WIDTH_PX));
        let top = field.bounds.bottom() + px(GAP_PX);
        Some(
            self.cutouts
                .see_through(PANEL_CORNER_PX)
                .absolute()
                .left(field.bounds.left())
                .top(top)
                .child(self.look().float().w(width).children(rows)),
        )
    }
}
