use gpui::{App, Context, Entity, EventEmitter, Focusable, Window, div, prelude::*, rgba};
use url::Url;

use super::{
    generator::generate,
    keyring::{Entry, Form, Keyring, Revision},
    look::{Emphasis, Look},
    outcome::Event,
    submit::{CONTEXT, Submit},
};
use crate::{
    locale::Text,
    ui::{field::Field, icon::Icon},
};
use magpie_engine::blocker::site;

pub struct Draft {
    keyring: Entity<Keyring>,
    look: Look,
    website: Entity<Field>,
    name: Entity<Field>,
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

impl EventEmitter<Event> for Draft {}

impl Draft {
    pub fn new(
        keyring: Entity<Keyring>,
        look: Look,
        page: Option<&Url>,
        cx: &mut Context<Self>,
    ) -> Self {
        let origin = page
            .map(|page| page.origin().ascii_serialization())
            .unwrap_or_default();
        let title = page.and_then(site).unwrap_or_default();
        let website = cx.new(|cx| Field::new(look.text(Text::Website), &origin, cx));
        let name = cx.new(|cx| Field::new(look.text(Text::Name), &title, cx));
        let username = cx.new(|cx| Field::new(look.text(Text::Username), "", cx));
        let password = cx.new(|cx| Field::secret(look.text(Text::Password), "", cx));
        Self {
            keyring,
            look,
            website,
            name,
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

    pub fn use_password(&mut self, password: &str, cx: &mut Context<Self>) {
        self.password.update(cx, |field, cx| {
            field.set(password, cx);
            if !field.revealed() {
                field.toggle_reveal(cx);
            }
        });
    }

    fn generate(&mut self, cx: &mut Context<Self>) {
        if let Some(generated) = generate(cx) {
            self.use_password(&generated, cx);
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(page) = website(self.website.read(cx).text()) else {
            return;
        };
        if self.password.read(cx).text().is_empty() {
            return;
        }
        let form = Form {
            name: &self.name,
            username: &self.username,
            password: &self.password,
        };
        let revision = Revision::taken(form, cx);
        let entry = Entry::for_page(&page, revision);
        self.keyring
            .update(cx, |keyring, cx| keyring.create_login(entry, cx));
        cx.emit(Event::Done);
    }

    fn submit(&mut self, _: &Submit, _: &mut Window, cx: &mut Context<Self>) {
        self.save(cx);
    }
}

impl Render for Draft {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = self.look;
        let muted = rgba(look.colors.muted);
        let password = div()
            .flex()
            .gap_1p5()
            .child(look.secret_input(&self.password, cx).flex_1())
            .child(
                look.icon_button("generate", Icon::Sparkle.tinted(muted))
                    .on_click(cx.listener(|draft, _, _, cx| draft.generate(cx))),
            );
        let actions = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                look.link("generator-options", look.text(Text::Generator))
                    .child(Icon::Settings.tinted(muted))
                    .flex_row_reverse()
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Event::Generate))),
            )
            .child(div().flex_1())
            .child(
                look.button("draft-cancel", look.text(Text::Cancel), Emphasis::Secondary)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Event::Done))),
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
            .child(look.input(&self.website, cx))
            .child(look.input(&self.name, cx))
            .child(look.input(&self.username, cx))
            .child(password)
            .child(actions)
    }
}
