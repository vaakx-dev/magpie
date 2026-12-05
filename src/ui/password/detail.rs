use gpui::{App, Context, Div, Entity, EventEmitter, Task, Window, div, prelude::*, rgba};

use super::{
    copy::{copy, value},
    fill::belongs,
    keyring::{Form, Keyring, Revision},
    look::{Emphasis, Look, grouped_code},
    outcome::Event,
    submit::{CONTEXT, Submit},
    ticker::tick,
};
use crate::{
    address::display,
    internal::settings::Part,
    locale::Text,
    ui::{field::Field, icon::Icon},
    webview::WebView,
};
use magpie_engine::bitwarden::{CipherId, Login};

pub struct Detail {
    id: CipherId,
    keyring: Entity<Keyring>,
    page: Option<Entity<WebView>>,
    look: Look,
    name: Entity<Field>,
    username: Entity<Field>,
    password: Entity<Field>,
    _ticker: Task<()>,
}

pub struct Options<'a> {
    pub login: &'a Login,
    pub keyring: Entity<Keyring>,
    pub page: Option<Entity<WebView>>,
    pub look: Look,
}

impl EventEmitter<Event> for Detail {}

impl Detail {
    pub fn new(options: Options, cx: &mut Context<Self>) -> Self {
        let Options {
            login,
            keyring,
            page,
            look,
        } = options;
        let username = value(login, Part::Username).unwrap_or_default();
        let password = value(login, Part::Password).unwrap_or_default();
        Self {
            id: login.id.clone(),
            keyring,
            page,
            look,
            name: cx.new(|cx| Field::new(look.text(Text::Name), &login.name, cx)),
            username: cx.new(|cx| Field::new(look.text(Text::Username), &username, cx)),
            password: cx.new(|cx| Field::secret(look.text(Text::Password), &password, cx)),
            _ticker: tick(cx),
        }
    }

    fn login<'a>(&self, cx: &'a App) -> Option<&'a Login> {
        self.keyring.read(cx).phase().vault()?.login(&self.id)
    }

    fn copy(&self, part: Part, cx: &mut Context<Self>) {
        if let Some(notice) = copy(&self.id, part, cx) {
            cx.emit(Event::Said(notice));
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        if self.password.read(cx).text().is_empty() {
            return;
        }
        let form = Form {
            name: &self.name,
            username: &self.username,
            password: &self.password,
        };
        let revision = Revision::taken(form, cx);
        let id = self.id.clone();
        self.keyring
            .update(cx, |keyring, cx| keyring.update_login(id, revision, cx));
        cx.emit(Event::Done);
    }

    fn submit(&mut self, _: &Submit, _: &mut Window, cx: &mut Context<Self>) {
        self.save(cx);
    }

    fn copy_button(&self, part: Part, cx: &Context<Self>) -> impl IntoElement {
        let look = self.look;
        look.icon_button(
            ("copy", part as usize),
            Icon::Copy.tinted(rgba(look.colors.muted)),
        )
        .on_click(cx.listener(move |detail, _, _, cx| detail.copy(part, cx)))
    }

    fn header(&self, login: &Login, cx: &Context<Self>) -> Div {
        let look = self.look;
        let site = login
            .uris
            .first()
            .map(|uri| display(&uri.uri))
            .unwrap_or_default();
        let fills = self
            .page
            .as_ref()
            .is_some_and(|page| belongs(login, page.read(cx)));
        let id = self.id.clone();
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                look.icon_button("back", Icon::ChevronLeft.tinted(rgba(look.colors.muted)))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Event::Done))),
            )
            .child(look.titled(login.name.clone(), site))
            .when(fills, |header| {
                header.child(
                    look.button("detail-fill", look.text(Text::Fill), Emphasis::Primary)
                        .on_click(cx.listener(move |_, _, _, cx| cx.emit(Event::Fill(id.clone())))),
                )
            })
    }

    fn labelled(&self, label: Text, input: Div, part: Part, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(self.look.label(label))
            .child(
                div()
                    .flex()
                    .gap_1p5()
                    .child(input.flex_1())
                    .child(self.copy_button(part, cx)),
            )
    }

    fn code(&self, login: &Login, cx: &Context<Self>) -> Option<Div> {
        let look = self.look;
        let code = login.authenticator()?.code();
        let shown = look
            .input_frame()
            .justify_between()
            .child(look.mono(grouped_code(&code.digits)))
            .child(
                div()
                    .text_xs()
                    .text_color(rgba(look.colors.muted))
                    .child(format!("{}s", code.remaining_secs)),
            );
        Some(self.labelled(Text::VerificationCode, shown, Part::Code, cx))
    }
}

impl Render for Detail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = self.look;
        let Some(login) = self.login(cx) else {
            return div();
        };
        let save = div().flex().justify_end().child(
            look.button("detail-save", look.text(Text::Save), Emphasis::Primary)
                .on_click(cx.listener(|detail, _, _, cx| detail.save(cx))),
        );
        div()
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::submit))
            .px_3()
            .py_1()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.header(login, cx))
            .child(look.input(&self.name, cx))
            .child(self.labelled(
                Text::Username,
                look.input(&self.username, cx),
                Part::Username,
                cx,
            ))
            .child(self.labelled(
                Text::Password,
                look.secret_input(&self.password, cx),
                Part::Password,
                cx,
            ))
            .children(self.code(login, cx))
            .child(save)
    }
}
