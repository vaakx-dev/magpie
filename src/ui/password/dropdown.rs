use gpui::{
    AnyElement, App, Context, Div, Entity, EventEmitter, Focusable, IntoElement, Subscription,
    Task, WeakEntity, Window, div, prelude::*, px, rgba,
};
use url::Url;

use super::{
    copy::copy,
    fill,
    gate::Gate,
    generator::{Generator, generate},
    keyring::{Keyring, Phase},
    look::{Look, Selection},
    outcome::{Event, Outcome},
    row::{code, element_id, login_row},
    sheet::Start,
    ticker::tick,
};
use crate::{
    internal::settings::Part,
    locale::Text,
    ui::{
        browser::Browser,
        field::{Changed, Field},
        icon::Icon,
        surface::PANEL_CORNER_PX,
        window,
    },
    webview::{
        WebView,
        autofill::{self, Role},
    },
};
use magpie_engine::bitwarden::{CipherId, Login, Page, Vault};

pub struct Inline {
    view: WeakEntity<WebView>,
    dropdown: Entity<Dropdown>,
    _outcome: Subscription,
}

struct Options {
    generator: Entity<Generator>,
    _events: Subscription,
}

pub struct Dropdown {
    view: WeakEntity<WebView>,
    keyring: Entity<Keyring>,
    look: Look,
    gate: Entity<Gate>,
    search: Entity<Field>,
    options: Option<Options>,
    _subscriptions: [Subscription; 2],
    _ticker: Task<()>,
}

const MIN_WIDTH_PX: f32 = 316.0;
const GAP_PX: f32 = 6.0;
const LIST_MAX_HEIGHT_PX: f32 = 260.0;

fn asks_for_password(role: Role) -> bool {
    matches!(role, Role::Password | Role::NewPassword)
}

pub fn offered(phase: &Phase, role: Role) -> bool {
    match phase {
        Phase::SignedOut | Phase::Unavailable(_) => asks_for_password(role),
        Phase::Busy
        | Phase::Challenged(_)
        | Phase::Locked(_)
        | Phase::Expired(_)
        | Phase::Unlocked(_) => true,
    }
}

impl EventEmitter<Outcome> for Dropdown {}

impl Dropdown {
    fn new(
        view: &Entity<WebView>,
        keyring: Entity<Keyring>,
        look: Look,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let gate = cx.new(|cx| Gate::new(keyring.clone(), look, window, cx));
        let search = cx.new(|cx| Field::new(look.text(Text::SearchVault), "", cx));
        let subscriptions = [
            cx.observe_in(&keyring, window, |dropdown, _, window, cx| {
                dropdown.follow(window, cx)
            }),
            cx.subscribe(&search, |_, _, _: &Changed, cx| cx.notify()),
        ];
        Self {
            view: view.downgrade(),
            keyring,
            look,
            gate,
            search,
            options: None,
            _subscriptions: subscriptions,
            _ticker: tick(cx),
        }
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let opened = matches!(self.keyring.read(cx).phase(), Phase::Unlocked(_));
        if opened && self.gate.read(cx).holds_focus(window, cx) {
            self.search.focus_handle(cx).focus(window);
        }
    }

    fn spot(&self, cx: &App) -> Option<(autofill::Field, Url)> {
        let view = self.view.upgrade()?;
        let page = view.read(cx);
        Some((page.login_field()?, page.url()?.clone()))
    }

    fn fill(&mut self, id: &CipherId, cx: &mut Context<Self>) {
        let login = self
            .keyring
            .read(cx)
            .phase()
            .vault()
            .and_then(|vault| vault.login(id))
            .cloned();
        let (Some(view), Some(login)) = (self.view.upgrade(), login) else {
            return;
        };
        if let Some(notice) = fill::sign_in(&view, &login, cx) {
            cx.emit(Outcome::Said(notice));
        }
    }

    fn fill_generated(&mut self, password: &str, cx: &mut Context<Self>) {
        if let Some(view) = self.view.upgrade() {
            fill::new_password(&view, password, cx);
        }
    }

    fn generate_into(&mut self, cx: &mut Context<Self>) {
        if let Some(generated) = generate(cx) {
            self.fill_generated(&generated, cx);
        }
    }

    fn toggle_options(&mut self, cx: &mut Context<Self>) {
        self.options = match self.options.take() {
            Some(_) => None,
            None => {
                let look = self.look;
                let generator = cx.new(|cx| Generator::new(look, Text::Fill, cx));
                let events = cx.subscribe(&generator, |dropdown, _, event: &Event, cx| {
                    dropdown.follow_generator(event, cx)
                });
                Some(Options {
                    generator,
                    _events: events,
                })
            }
        };
        cx.notify();
    }

    fn follow_generator(&mut self, event: &Event, cx: &mut Context<Self>) {
        match event {
            Event::Generated(password) => self.fill_generated(password, cx),
            Event::Said(notice) => cx.emit(Outcome::Said(notice.clone())),
            Event::Done | Event::Fill(_) | Event::Generate => {}
        }
    }

    fn copy_code(&mut self, id: &CipherId, cx: &mut Context<Self>) {
        if let Some(notice) = copy(id, Part::Code, cx) {
            cx.emit(Outcome::Said(notice));
        }
    }

    fn login_row(&self, login: &Login, fills: bool, cx: &Context<Self>) -> AnyElement {
        let look = self.look;
        let id = login.id.clone();
        let pill = code(login).map(|code| {
            let id = id.clone();
            look.code_pill(element_id("code", &id), &code)
                .on_click(cx.listener(move |dropdown, _, _, cx| {
                    cx.stop_propagation();
                    dropdown.copy_code(&id, cx);
                }))
        });
        login_row(look, login)
            .children(pill)
            .when(fills, |row| {
                row.child(look.fill_chip(element_id("fill", &id)))
            })
            .on_click(cx.listener(move |dropdown, _, _, cx| match fills {
                true => dropdown.fill(&id, cx),
                false => cx.emit(Outcome::View(id.clone())),
            }))
            .into_any_element()
    }

    fn logins(&self, vault: &Vault, url: &Url, cx: &Context<Self>) -> Vec<AnyElement> {
        let look = self.look;
        let query = self.search.read(cx).text().trim();
        let page = Page::parse(url.as_str());
        let listing = vault.listing(query, page.as_ref());
        let others = match query.is_empty() {
            true => Vec::new(),
            false => listing.others,
        };
        let rows: Vec<AnyElement> = listing
            .site
            .iter()
            .map(|login| self.login_row(login, true, cx))
            .chain(others.iter().map(|login| self.login_row(login, false, cx)))
            .collect();
        if !rows.is_empty() {
            return rows;
        }
        let empty = match query.is_empty() {
            true => Text::NoLoginsForSite,
            false => Text::NoMatchingLogins,
        };
        vec![look.note(look.text(empty)).into_any_element()]
    }

    fn vault(&self, vault: &Vault, url: &Url, cx: &Context<Self>) -> Div {
        let look = self.look;
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .px_2()
                    .pt_1()
                    .pb_0p5()
                    .child(look.input(&self.search, cx)),
            )
            .child(
                div()
                    .id("autofill-logins")
                    .max_h(px(LIST_MAX_HEIGHT_PX))
                    .overflow_y_scroll()
                    .py_0p5()
                    .flex()
                    .flex_col()
                    .children(self.logins(vault, url, cx)),
            )
    }

    fn gate(&self, phase: &Phase) -> Div {
        let look = self.look;
        let (title, email) = match phase {
            Phase::Expired(vault) => (Text::SessionExpired, vault.email()),
            Phase::Locked(vault) => (Text::UnlockToFill, vault.email()),
            _ => (Text::UnlockToFill, None),
        };
        let heading = look
            .header()
            .child(look.avatar(Icon::Lock.tinted(rgba(look.colors.text))))
            .child(look.titled(look.text(title), email.unwrap_or_default().to_owned()));
        div()
            .flex()
            .flex_col()
            .child(heading)
            .child(self.gate.clone())
    }

    fn footer(&self, vault: Option<&Vault>, cx: &Context<Self>) -> Div {
        let look = self.look;
        let muted = rgba(look.colors.muted);
        let new_login = vault.map(|_| {
            look.link("autofill-new-login", look.text(Text::AddLogin))
                .child(Icon::Plus.tinted(muted))
                .flex_row_reverse()
                .on_click(cx.listener(|_, _, _, cx| cx.emit(Outcome::AddLogin)))
        });
        let options = Selection::from(self.options.is_some());
        div()
            .px_3()
            .flex()
            .items_center()
            .gap_1()
            .child(
                look.link("autofill-generate", look.text(Text::GenerateStrongPassword))
                    .child(Icon::Sparkle.tinted(muted))
                    .flex_row_reverse()
                    .on_click(cx.listener(|dropdown, _, _, cx| dropdown.generate_into(cx))),
            )
            .child(
                look.toggle_button("autofill-generator-options", Icon::Settings, options)
                    .on_click(cx.listener(|dropdown, _, _, cx| dropdown.toggle_options(cx))),
            )
            .child(div().flex_1())
            .children(new_login)
    }

    fn sections(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let phase = self.keyring.read(cx).phase();
        let Some((_, url)) = self.spot(cx) else {
            return Vec::new();
        };
        let gated = !matches!(
            phase,
            Phase::Unlocked(_) | Phase::SignedOut | Phase::Unavailable(_)
        );
        let gate = gated.then(|| self.gate(&phase).into_any_element());
        let vault = phase.vault();
        let logins = vault.map(|vault| self.vault(vault, &url, cx).into_any_element());
        let options = self
            .options
            .as_ref()
            .map(|options| options.generator.clone().into_any_element());
        let footer = (!gated || vault.is_some()).then(|| self.footer(vault, cx).into_any_element());
        let look = self.look;
        [gate, logins, options, footer]
            .into_iter()
            .flatten()
            .enumerate()
            .flat_map(|(index, section)| {
                let separator = (index > 0).then(|| look.separator().into_any_element());
                separator.into_iter().chain([section])
            })
            .collect()
    }
}

impl Render for Dropdown {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = self
            .spot(cx)
            .map(|(field, _)| field.bounds.size.width.max(px(MIN_WIDTH_PX)))
            .unwrap_or(px(MIN_WIDTH_PX));
        self.look.float().w(width).children(self.sections(cx))
    }
}

impl Inline {
    fn on(&self, view: &Entity<WebView>) -> bool {
        self.view == view.downgrade()
    }
}

impl Browser {
    fn dropdown_view(&self, cx: &App) -> Option<Entity<WebView>> {
        let view = self.active_view()?;
        let role = view.read(cx).login_field()?.role;
        let phase = window::keyring(cx);
        offered(&phase.read(cx).phase(), role).then(|| view.clone())
    }

    fn open_dropdown(
        &mut self,
        view: Entity<WebView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keyring = window::keyring(cx);
        let look = self.look();
        let dropdown = cx.new(|cx| Dropdown::new(&view, keyring, look, window, cx));
        let outcome = cx.subscribe_in(
            &dropdown,
            window,
            |browser, _, outcome: &Outcome, window, cx| {
                browser.follow_dropdown(outcome, window, cx)
            },
        );
        self.inline = Some(Inline {
            view: view.downgrade(),
            dropdown,
            _outcome: outcome,
        });
    }

    fn follow_dropdown(&mut self, outcome: &Outcome, window: &mut Window, cx: &mut Context<Self>) {
        match outcome {
            Outcome::Said(notice) => self.say(notice, cx),
            Outcome::AddLogin => self.show_passwords_at(Start::Draft, window, cx),
            Outcome::View(id) => self.show_passwords_at(Start::Detail(id.clone()), window, cx),
            Outcome::Manage | Outcome::Close => self.dismiss_dropdown(window, cx),
        }
    }

    pub(in crate::ui) fn follow_login_field(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.popover.is_some() {
            return;
        }
        match self.dropdown_view(cx) {
            None => self.inline = None,
            Some(view) if self.inline.as_ref().is_some_and(|inline| inline.on(&view)) => {}
            Some(view) => self.open_dropdown(view, window, cx),
        }
    }

    pub(in crate::ui) fn dismiss_dropdown(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.inline.take().and_then(|inline| inline.view.upgrade());
        if let Some(view) = view {
            view.update(cx, WebView::forget_login_field);
        }
        self.focus.focus(window);
        cx.notify();
    }

    pub(in crate::ui) fn login_dropdown(
        &self,
        view: &Entity<WebView>,
        cx: &App,
    ) -> Option<impl IntoElement> {
        if self.popover.is_some() {
            return None;
        }
        let inline = self.inline.as_ref().filter(|inline| inline.on(view))?;
        let field = view.read(cx).login_field()?;
        let top = field.bounds.bottom() + px(GAP_PX);
        Some(
            self.cutouts
                .see_through(PANEL_CORNER_PX)
                .absolute()
                .left(field.bounds.left())
                .top(top)
                .child(inline.dropdown.clone()),
        )
    }
}
