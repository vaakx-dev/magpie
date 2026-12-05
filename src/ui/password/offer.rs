use gpui::{App, Context, Entity, IntoElement, WeakEntity, Window, div, prelude::*, px, rgba};

use super::{
    keyring::{Entry, Form, Keyring, Phase, Revision, page_name},
    look::Emphasis,
    submit::{CONTEXT, Submit},
};
use crate::{
    locale::{Locale, Text},
    ui::{browser::Browser, field::Field, icon::Icon, surface::PANEL_CORNER_PX, window},
    webview::{WebView, autofill::Submission},
};
use magpie_engine::{
    bitwarden::{CipherId, Login},
    blocker::site,
};

#[derive(Clone)]
enum Change {
    New,
    Password(CipherId),
    Unknown,
}

pub struct Offer {
    view: WeakEntity<WebView>,
    submission: Submission,
    change: Change,
    name: Entity<Field>,
    username: Entity<Field>,
    password: Entity<Field>,
}

const WIDTH_PX: f32 = 336.0;

fn same_password(login: &Login, submission: &Submission) -> bool {
    login.password.as_deref() == Some(submission.password.as_str())
}

fn change_for(logins: &[&Login], submission: &Submission) -> Option<Change> {
    let unnamed = submission.username.is_empty();
    let owner = |login: &&&Login| {
        let username = login.username.as_deref().unwrap_or_default();
        username == submission.username || (unnamed && logins.len() == 1)
    };
    match logins.iter().find(owner) {
        Some(login) if same_password(login, submission) => None,
        Some(login) => Some(Change::Password(login.id.clone())),
        None if unnamed && logins.iter().any(|login| same_password(login, submission)) => None,
        None => Some(Change::New),
    }
}

impl Offer {
    pub fn on(&self, view: &Entity<WebView>) -> bool {
        self.view == view.downgrade()
    }

    fn repeats(&self, view: &Entity<WebView>, submission: &Submission) -> bool {
        self.on(view)
            && self.submission.page.origin() == submission.page.origin()
            && self.submission.username == submission.username
            && self.submission.password == submission.password
    }

    fn revision(&self, cx: &mut App) -> Revision {
        let form = Form {
            name: &self.name,
            username: &self.username,
            password: &self.password,
        };
        Revision::taken(form, cx)
    }

    fn entry(&self, cx: &mut App) -> Entry {
        Entry::for_page(&self.submission.page, self.revision(cx))
    }

    fn title(&self) -> Text {
        match self.change {
            Change::Password(_) => Text::UpdatePassword,
            Change::New | Change::Unknown => Text::SaveLogin,
        }
    }

    fn action(&self) -> Text {
        match self.change {
            Change::Password(_) => Text::Update,
            Change::New | Change::Unknown => Text::Save,
        }
    }
}

fn field(locale: Locale, placeholder: Text, content: &str, cx: &mut App) -> Entity<Field> {
    cx.new(|cx| Field::new(locale.text(placeholder), content, cx))
}

fn offered_name(
    change: &Change,
    submission: &Submission,
    keyring: &Entity<Keyring>,
    cx: &App,
) -> String {
    let existing = match change {
        Change::Password(id) => keyring
            .read(cx)
            .phase()
            .vault()
            .and_then(|vault| vault.login(id))
            .map(|login| login.name.clone()),
        Change::New | Change::Unknown => None,
    };
    existing.unwrap_or_else(|| page_name(&submission.page))
}

impl Browser {
    pub(in crate::ui) fn offer_to_save(
        &mut self,
        view: &Entity<WebView>,
        submission: &Submission,
        cx: &mut Context<Self>,
    ) {
        if self
            .offer
            .as_ref()
            .is_some_and(|offer| offer.repeats(view, submission))
        {
            return;
        }
        let keyring = window::keyring(cx);
        let phase = keyring.read(cx).phase();
        let change = match (phase.vault(), phase) {
            (Some(vault), _) => {
                change_for(&vault.matches_for_url(submission.page.as_str()), submission)
            }
            (None, Phase::Locked(_)) => Some(Change::Unknown),
            (None, _) => None,
        };
        let Some(change) = change else {
            return;
        };
        let name = offered_name(&change, submission, &keyring, cx);
        let locale = self.locale();
        self.offer = Some(Offer {
            view: view.downgrade(),
            submission: submission.clone(),
            change,
            name: field(locale, Text::Name, &name, cx),
            username: field(locale, Text::Username, &submission.username, cx),
            password: cx
                .new(|cx| Field::secret(locale.text(Text::Password), &submission.password, cx)),
        });
        cx.notify();
    }

    fn save(&mut self, offer: Offer, cx: &mut Context<Self>) {
        let keyring = window::keyring(cx);
        let change = match (&offer.change, keyring.read(cx).phase().vault()) {
            (Change::Unknown, Some(vault)) => change_for(
                &vault.matches_for_url(offer.submission.page.as_str()),
                &offer.submission,
            ),
            (change, _) => Some(change.clone()),
        };
        match change {
            Some(Change::New) => {
                let entry = offer.entry(cx);
                keyring.update(cx, |keyring, cx| keyring.create_login(entry, cx))
            }
            Some(Change::Password(id)) => {
                let revision = offer.revision(cx);
                keyring.update(cx, |keyring, cx| keyring.update_login(id, revision, cx))
            }
            Some(Change::Unknown) | None => {}
        }
    }

    fn accept_offer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(offer) = self.offer.take() else {
            return;
        };
        let blocked = window::keyring(cx).read(cx).phase().asks_at_login_field();
        match blocked {
            true => {
                self.save_after_unlock = Some(offer);
                self.show_passwords(window, cx);
            }
            false => self.save(offer, cx),
        }
        cx.notify();
    }

    pub(in crate::ui) fn continue_after_unlock(&mut self, cx: &mut Context<Self>) {
        let unlocked = matches!(window::keyring(cx).read(cx).phase(), Phase::Unlocked(_));
        if !unlocked {
            return;
        }
        if let Some(offer) = self.save_after_unlock.take() {
            self.save(offer, cx);
        }
    }

    pub(in crate::ui) fn dismiss_offer(&mut self, cx: &mut Context<Self>) {
        self.offer = None;
        cx.notify();
    }

    pub(in crate::ui) fn save_toast(
        &self,
        view: &Entity<WebView>,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        let offer = self.offer.as_ref().filter(|offer| offer.on(view))?;
        let look = self.look();
        let colors = look.colors;
        let place = site(&offer.submission.page).unwrap_or_default();
        let heading = div()
            .flex()
            .items_center()
            .gap_3()
            .child(look.avatar(Icon::KeyRound.tinted(rgba(colors.text))))
            .child(look.titled(look.text(offer.title()), place))
            .child(
                look.icon_button("offer-close", Icon::X.tinted(rgba(colors.muted)))
                    .on_click(cx.listener(|browser, _, _, cx| browser.dismiss_offer(cx))),
            );
        let actions = div()
            .flex()
            .justify_end()
            .gap_2()
            .child(
                look.button(
                    "offer-not-now",
                    look.text(Text::NotNow),
                    Emphasis::Secondary,
                )
                .on_click(cx.listener(|browser, _, _, cx| browser.dismiss_offer(cx))),
            )
            .child(
                look.button("offer-save", look.text(offer.action()), Emphasis::Primary)
                    .on_click(
                        cx.listener(|browser, _, window, cx| browser.accept_offer(window, cx)),
                    ),
            );
        let card = look
            .float()
            .key_context(CONTEXT)
            .on_action(
                cx.listener(|browser, _: &Submit, window, cx| browser.accept_offer(window, cx)),
            )
            .w(px(WIDTH_PX))
            .p_3p5()
            .gap_2()
            .child(heading)
            .child(look.label(Text::Name))
            .child(look.input(&offer.name, cx))
            .child(look.label(Text::Username))
            .child(look.input(&offer.username, cx))
            .child(look.label(Text::Password))
            .child(look.secret_input(&offer.password, cx))
            .child(actions.mt_1());
        Some(self.cutouts.see_through(PANEL_CORNER_PX).child(card))
    }
}
