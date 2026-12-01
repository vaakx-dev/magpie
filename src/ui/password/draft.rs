use gpui::{App, Context, Entity, EventEmitter, Focusable, Window, div, prelude::*, rgba};
use url::Url;

use super::{
    keyring::{Entry, Keyring},
    look::{Emphasis, Look},
    submit::{CONTEXT, Submit},
};
use crate::{
    locale::Text,
    ui::{field::Field, icon::Icon},
};
use magpie_engine::bitwarden::password;

pub struct Done;

pub struct Draft {
    keyring: Entity<Keyring>,
    look: Look,
    website: Entity<Field>,
    username: Entity<Field>,
    password: Entity<Field>,
}

const SCHEME_SEPARATOR: &str = "://";

fn website(address: &str) -> Option<Url> {
    let address = address.trim();
    let full = match address.contains(SCHEME_SEPARATOR) {
        true => address.to_owned(),
        false => format!("https://{address}"),
    };
    Url::parse(&full)
        .ok()
        .filter(|url| url.host_str().is_some())
}

impl EventEmitter<Done> for Draft {}

impl Draft {
    pub fn new(
        keyring: Entity<Keyring>,
        look: Look,
        page: Option<&Url>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let origin = page
            .map(|page| page.origin().ascii_serialization())
            .unwrap_or_default();
        let website = cx.new(|cx| Field::new(look.text(Text::Website), &origin, cx));
        let username = cx.new(|cx| Field::new(look.text(Text::Username), "", cx));
        let password = cx.new(|cx| Field::secret(look.text(Text::Password), window, cx));
        Self {
            keyring,
            look,
            website,
            username,
            password,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &App) {
        let first = match self.website.read(cx).text().is_empty() {
            true => &self.website,
            false => &self.username,
        };
        first.focus_handle(cx).focus(window);
    }

    fn generate(&mut self, cx: &mut Context<Self>) {
        if let Ok(generated) = password::generate() {
            self.password
                .update(cx, |field, cx| field.set(&generated, cx));
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(page) = website(self.website.read(cx).text()) else {
            return;
        };
        if self.password.read(cx).text().is_empty() {
            return;
        }
        let username = self.username.read(cx).text().trim().to_owned();
        let password = self.password.update(cx, Field::take);
        let entry = Entry::for_page(&page, username, password);
        self.keyring
            .update(cx, |keyring, cx| keyring.create_login(entry, cx));
        cx.emit(Done);
    }

    fn submit(&mut self, _: &Submit, _: &mut Window, cx: &mut Context<Self>) {
        self.save(cx);
    }
}

impl Render for Draft {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = self.look;
        let password = div()
            .flex()
            .gap_1p5()
            .child(look.input(&self.password, cx).flex_1())
            .child(
                look.icon_button("generate", Icon::Sparkle.tinted(rgba(look.colors.muted)))
                    .on_click(cx.listener(|draft, _, _, cx| draft.generate(cx))),
            );
        let actions = div()
            .flex()
            .justify_end()
            .gap_2()
            .child(
                look.button("draft-cancel", look.text(Text::Cancel), Emphasis::Secondary)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Done))),
            )
            .child(
                look.button("draft-save", look.text(Text::Save), Emphasis::Primary)
                    .on_click(cx.listener(|draft, _, _, cx| draft.save(cx))),
            );
        div()
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::submit))
            .px_3()
            .py_1()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .text_color(rgba(look.colors.muted))
                    .child(look.text(Text::AddLogin)),
            )
            .child(look.input(&self.website, cx))
            .child(look.input(&self.username, cx))
            .child(password)
            .child(actions)
    }
}
