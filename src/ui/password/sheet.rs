use std::mem;

use gpui::{
    AnyElement, App, Context, Div, Entity, EventEmitter, Focusable, FontWeight, Subscription, Task,
    Window, div, prelude::*, px, rgba,
};
use url::Url;

use super::{
    copy::{copy, value},
    detail::{self, Detail},
    draft::Draft,
    fill::{self, belongs},
    gate::Gate,
    generator::Generator,
    keyring::{Keyring, Phase},
    look::{Look, Selection},
    outcome::{Event, Outcome},
    row::{code, element_id, login_row},
    ticker::tick,
};
use crate::{
    internal::settings::Part,
    locale::Text,
    ui::{
        field::{Changed, Field},
        icon::Icon,
    },
    webview::{WebView, autofill::fillable},
};
use magpie_engine::{
    bitwarden::{CipherId, Login, Page, Vault},
    blocker::site,
};

pub enum Start {
    List,
    Draft,
    Detail(CipherId),
}

pub struct Options {
    pub keyring: Entity<Keyring>,
    pub page: Option<Entity<WebView>>,
    pub look: Look,
    pub start: Start,
}

struct Panel<T> {
    entity: Entity<T>,
    _events: Subscription,
}

enum View {
    List,
    Draft(Panel<Draft>),
    Generator {
        generator: Panel<Generator>,
        draft: Option<Panel<Draft>>,
    },
    Detail(Panel<Detail>),
}

#[derive(Clone, PartialEq, Eq)]
enum Menu {
    Vault,
    Login(CipherId),
}

pub struct Sheet {
    keyring: Entity<Keyring>,
    page: Option<Entity<WebView>>,
    look: Look,
    gate: Entity<Gate>,
    search: Entity<Field>,
    view: View,
    menu: Option<Menu>,
    _subscriptions: [Subscription; 2],
    _ticker: Task<()>,
}

const WIDTH_PX: f32 = 368.0;
const LIST_MAX_HEIGHT_PX: f32 = 340.0;
const COPIES: [(Part, Icon, Text); 3] = [
    (Part::Username, Icon::User, Text::CopyUsername),
    (Part::Password, Icon::KeyRound, Text::CopyPassword),
    (Part::Code, Icon::Timer, Text::CopyCode),
];

impl EventEmitter<Outcome> for Sheet {}

impl Sheet {
    pub fn new(options: Options, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let look = options.look;
        let keyring = options.keyring;
        let gate = cx.new(|cx| Gate::new(keyring.clone(), look, window, cx));
        let search = cx.new(|cx| Field::new(look.text(Text::SearchVault), "", cx));
        let subscriptions = [
            cx.observe_in(&keyring, window, |sheet, _, window, cx| {
                sheet.follow(window, cx)
            }),
            cx.subscribe(&search, |_, _, _: &Changed, cx| cx.notify()),
        ];
        let mut sheet = Self {
            keyring,
            page: options.page,
            look,
            gate,
            search,
            view: View::List,
            menu: None,
            _subscriptions: subscriptions,
            _ticker: tick(cx),
        };
        sheet.start(options.start, window, cx);
        sheet
    }

    fn start(&mut self, start: Start, window: &mut Window, cx: &mut Context<Self>) {
        match start {
            Start::List => self.focus(window, cx),
            Start::Draft => self.open_draft(window, cx),
            Start::Detail(id) => self.open_detail(&id, window, cx),
        }
    }

    fn focus(&self, window: &mut Window, cx: &App) {
        match self.keyring.read(cx).phase() {
            Phase::Unlocked(_) => self.search.focus_handle(cx).focus(window),
            _ => self.gate.read(cx).focus(window, cx),
        }
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let opened = matches!(self.keyring.read(cx).phase(), Phase::Unlocked(_));
        if opened && self.gate.read(cx).holds_focus(window, cx) {
            self.search.focus_handle(cx).focus(window);
        }
    }

    fn page_url(&self, cx: &App) -> Option<Url> {
        let url = self.page.as_ref()?.read(cx).url()?;
        fillable(url).then(|| url.clone())
    }

    fn login<'a>(&self, id: &CipherId, cx: &'a App) -> Option<&'a Login> {
        self.keyring.read(cx).phase().vault()?.login(id)
    }

    fn fills(&self, login: &Login, cx: &App) -> bool {
        self.page
            .as_ref()
            .is_some_and(|page| belongs(login, page.read(cx)))
    }

    fn panel<T: EventEmitter<Event>>(
        &self,
        entity: Entity<T>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Panel<T> {
        let events = cx.subscribe_in(&entity, window, |sheet, _, event: &Event, window, cx| {
            sheet.follow_panel(event, window, cx)
        });
        Panel {
            entity,
            _events: events,
        }
    }

    fn follow_panel(&mut self, event: &Event, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            Event::Done => self.close_panel(window, cx),
            Event::Fill(id) => self.fill(id, cx),
            Event::Generate => self.open_generator(window, cx),
            Event::Generated(password) => self.use_generated(password, window, cx),
            Event::Said(notice) => cx.emit(Outcome::Said(notice.clone())),
        }
        cx.notify();
    }

    fn close_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.view = View::List;
        self.search.focus_handle(cx).focus(window);
        cx.notify();
    }

    fn fill(&mut self, id: &CipherId, cx: &mut Context<Self>) {
        let (Some(view), Some(login)) = (self.page.clone(), self.login(id, cx).cloned()) else {
            return;
        };
        let Some(notice) = fill::sign_in(&view, &login, cx) else {
            return;
        };
        cx.emit(Outcome::Said(notice));
        cx.emit(Outcome::Close);
    }

    fn copy(&mut self, id: &CipherId, part: Part, cx: &mut Context<Self>) {
        self.menu = None;
        if let Some(notice) = copy(id, part, cx) {
            cx.emit(Outcome::Said(notice));
        }
        cx.notify();
    }

    fn choose(&mut self, id: &CipherId, window: &mut Window, cx: &mut Context<Self>) {
        let fills = self
            .login(id, cx)
            .is_some_and(|login| self.fills(login, cx));
        match fills {
            true => self.fill(id, cx),
            false => self.open_detail(id, window, cx),
        }
    }

    fn toggle_menu(&mut self, menu: Menu, cx: &mut Context<Self>) {
        self.menu = match self.menu.as_ref() == Some(&menu) {
            true => None,
            false => Some(menu),
        };
        cx.notify();
    }

    fn new_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Panel<Draft> {
        let page = self.page_url(cx);
        let keyring = self.keyring.clone();
        let look = self.look;
        let entity = cx.new(|cx| Draft::new(keyring, look, page.as_ref(), cx));
        self.panel(entity, window, cx)
    }

    fn open_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let draft = self.new_draft(window, cx);
        draft.entity.read(cx).focus(window, cx);
        self.view = View::Draft(draft);
        cx.notify();
    }

    fn open_generator(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let look = self.look;
        let entity = cx.new(|cx| Generator::new(look, Text::UsePassword, cx));
        let generator = self.panel(entity, window, cx);
        let draft = match mem::replace(&mut self.view, View::List) {
            View::Draft(draft) => Some(draft),
            View::List | View::Generator { .. } | View::Detail(_) => None,
        };
        self.view = View::Generator { generator, draft };
        cx.notify();
    }

    fn use_generated(&mut self, password: &str, window: &mut Window, cx: &mut Context<Self>) {
        let waiting = match mem::replace(&mut self.view, View::List) {
            View::Generator { draft, .. } => draft,
            View::List | View::Draft(_) | View::Detail(_) => None,
        };
        let draft = match waiting {
            Some(draft) => draft,
            None => self.new_draft(window, cx),
        };
        draft
            .entity
            .update(cx, |draft, cx| draft.use_password(password, cx));
        self.view = View::Draft(draft);
    }

    fn open_detail(&mut self, id: &CipherId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(login) = self.login(id, cx).cloned() else {
            return;
        };
        self.menu = None;
        let options = detail::Options {
            login: &login,
            keyring: self.keyring.clone(),
            page: self.page.clone(),
            look: self.look,
        };
        let entity = cx.new(|cx| Detail::new(options, cx));
        self.view = View::Detail(self.panel(entity, window, cx));
        cx.notify();
    }

    fn status(&self, phase: &Phase) -> String {
        let look = self.look;
        match phase {
            Phase::Unlocked(vault) => vault.email().unwrap_or_default().to_owned(),
            Phase::Expired(_) => look.text(Text::SessionExpired).to_owned(),
            Phase::Locked(_) => look.text(Text::VaultLocked).to_owned(),
            Phase::Busy => look.text(Text::Working).to_owned(),
            Phase::SignedOut | Phase::Challenged(_) => {
                look.text(Text::SignInToBitwarden).to_owned()
            }
            Phase::Unavailable(reason) => (*reason).to_owned(),
        }
    }

    fn site(&self, cx: &App) -> Option<String> {
        self.page_url(cx).as_ref().and_then(site)
    }

    fn header(&self, phase: &Phase, cx: &Context<Self>) -> Div {
        let look = self.look;
        let muted = rgba(look.colors.muted);
        let title = self
            .site(cx)
            .unwrap_or_else(|| look.text(Text::Passwords).to_owned());
        let vault_menu = Selection::from(self.menu == Some(Menu::Vault));
        let controls = phase.vault().is_some().then(|| {
            [
                look.icon_button("sync", Icon::RotateCw.tinted(muted))
                    .on_click(
                        cx.listener(|sheet, _, _, cx| sheet.keyring.update(cx, Keyring::sync)),
                    ),
                look.icon_button("lock", Icon::Lock.tinted(muted)).on_click(
                    cx.listener(|sheet, _, _, cx| sheet.keyring.update(cx, Keyring::lock)),
                ),
                look.toggle_button("vault-menu", Icon::MoreHorizontal, vault_menu)
                    .on_click(cx.listener(|sheet, _, _, cx| sheet.toggle_menu(Menu::Vault, cx))),
            ]
        });
        look.header()
            .child(look.avatar(Icon::KeyRound.tinted(rgba(look.colors.text))))
            .child(look.titled(title, self.status(phase)))
            .children(controls.into_iter().flatten())
    }

    fn vault_menu(&self, cx: &Context<Self>) -> Div {
        let look = self.look;
        look.menu()
            .child(
                look.menu_item("manage", Icon::Settings, Text::ManagePasswords)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Outcome::Manage))),
            )
            .child(look.separator())
            .child(
                look.menu_item("sign-out", Icon::LogOut, Text::SignOut)
                    .on_click(cx.listener(|sheet, _, _, cx| {
                        sheet.menu = None;
                        sheet.keyring.update(cx, Keyring::sign_out);
                    })),
            )
    }

    fn login_menu(&self, login: &Login, fills: bool, cx: &Context<Self>) -> Div {
        let look = self.look;
        let id = login.id.clone();
        let fill = fills.then(|| {
            let id = id.clone();
            look.menu_item("menu-fill", Icon::KeyRound, Text::Fill)
                .on_click(cx.listener(move |sheet, _, _, cx| sheet.fill(&id, cx)))
        });
        let copies = COPIES
            .into_iter()
            .filter(|(part, _, _)| value(login, *part).is_some())
            .map(|(part, icon, label)| {
                let id = id.clone();
                look.menu_item(("menu-copy", part as usize), icon, label)
                    .on_click(cx.listener(move |sheet, _, _, cx| sheet.copy(&id, part, cx)))
            })
            .collect::<Vec<_>>();
        let view = look
            .menu_item("menu-view", Icon::Pencil, Text::ViewAndEdit)
            .on_click(cx.listener(move |sheet, _, window, cx| sheet.open_detail(&id, window, cx)));
        look.menu()
            .children(fill)
            .children(copies)
            .child(look.separator())
            .child(view)
    }

    fn login_row(&self, login: &Login, fills: bool, cx: &Context<Self>) -> Vec<AnyElement> {
        let look = self.look;
        let id = login.id.clone();
        let menu = Menu::Login(id.clone());
        let opened = self.menu.as_ref() == Some(&menu);
        let pill = code(login).map(|code| {
            let id = id.clone();
            look.code_pill(element_id("code", &login.id), &code)
                .on_click(cx.listener(move |sheet, _, _, cx| {
                    cx.stop_propagation();
                    sheet.copy(&id, Part::Code, cx);
                }))
        });
        let more = look
            .toggle_button(
                element_id("more", &login.id),
                Icon::MoreHorizontal,
                Selection::from(opened),
            )
            .on_click(cx.listener(move |sheet, _, _, cx| {
                cx.stop_propagation();
                sheet.toggle_menu(menu.clone(), cx);
            }));
        let chosen = id.clone();
        let row = login_row(look, login)
            .children(pill)
            .when(fills, |row| {
                row.child(look.fill_chip(element_id("fill", &id)))
            })
            .child(more)
            .on_click(cx.listener(move |sheet, _, window, cx| sheet.choose(&chosen, window, cx)));
        let menu = opened.then(|| self.login_menu(login, fills, cx).into_any_element());
        [row.into_any_element()].into_iter().chain(menu).collect()
    }

    fn section(
        &self,
        label: String,
        logins: &[&Login],
        fills: bool,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        if logins.is_empty() {
            return Vec::new();
        }
        let heading = self.look.section(label, logins.len()).into_any_element();
        let rows = logins
            .iter()
            .flat_map(|login| self.login_row(login, fills, cx));
        [heading].into_iter().chain(rows).collect()
    }

    fn logins(&self, vault: &Vault, cx: &Context<Self>) -> Vec<AnyElement> {
        let look = self.look;
        let query = self.search.read(cx).text().trim();
        let url = self.page_url(cx);
        let page = url.as_ref().and_then(|url| Page::parse(url.as_str()));
        let listing = vault.listing(query, page.as_ref());
        let site_label = look.fill(Text::ForSite, &self.site(cx).unwrap_or_default());
        let others_label = match query.is_empty() {
            true => Text::AllLogins,
            false => Text::OtherResults,
        };
        let rows: Vec<AnyElement> = self
            .section(site_label, &listing.site, true, cx)
            .into_iter()
            .chain(self.section(
                look.text(others_label).to_owned(),
                &listing.others,
                false,
                cx,
            ))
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

    fn list(&self, vault: &Vault, cx: &Context<Self>) -> Div {
        let look = self.look;
        div()
            .flex()
            .flex_col()
            .child(div().px_3().py_1().child(look.input(&self.search, cx)))
            .child(
                div()
                    .id("logins")
                    .max_h(px(LIST_MAX_HEIGHT_PX))
                    .overflow_y_scroll()
                    .pb_1()
                    .flex()
                    .flex_col()
                    .children(self.logins(vault, cx)),
            )
            .child(look.separator())
            .child(self.footer(cx))
    }

    fn footer(&self, cx: &Context<Self>) -> Div {
        let look = self.look;
        let muted = rgba(look.colors.muted);
        div()
            .px_4()
            .flex()
            .items_center()
            .justify_between()
            .child(
                look.link("add-login", look.text(Text::AddLogin))
                    .child(Icon::Plus.tinted(muted))
                    .flex_row_reverse()
                    .on_click(cx.listener(|sheet, _, window, cx| sheet.open_draft(window, cx))),
            )
            .child(
                look.link("generator", look.text(Text::Generator))
                    .child(Icon::Sparkle.tinted(muted))
                    .flex_row_reverse()
                    .on_click(cx.listener(|sheet, _, window, cx| sheet.open_generator(window, cx))),
            )
    }

    fn titled_panel(&self, title: Text, panel: impl IntoElement, cx: &Context<Self>) -> Div {
        let look = self.look;
        let back = look
            .icon_button("back", Icon::ChevronLeft.tinted(rgba(look.colors.muted)))
            .on_click(cx.listener(|sheet, _, window, cx| sheet.close_panel(window, cx)));
        let heading = div()
            .px_3()
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .child(back)
            .child(look.text(title));
        div().flex().flex_col().child(heading).child(panel)
    }

    fn contents(&self, vault: &Vault, cx: &Context<Self>) -> AnyElement {
        match &self.view {
            View::List => self.list(vault, cx).into_any_element(),
            View::Draft(draft) => self
                .titled_panel(Text::AddLogin, draft.entity.clone(), cx)
                .into_any_element(),
            View::Generator { generator, .. } => self
                .titled_panel(Text::Generator, generator.entity.clone(), cx)
                .into_any_element(),
            View::Detail(panel) => panel.entity.clone().into_any_element(),
        }
    }

    fn body(&self, phase: &Phase, cx: &Context<Self>) -> Vec<AnyElement> {
        let look = self.look;
        let gated = !matches!(phase, Phase::Unlocked(_) | Phase::Unavailable(_));
        let gate = gated.then(|| self.gate.clone().into_any_element());
        let Some(vault) = phase.vault() else {
            return gate.into_iter().collect();
        };
        let menu = (self.menu == Some(Menu::Vault)).then(|| self.vault_menu(cx).into_any_element());
        let problem = (!gated)
            .then(|| look.problem(self.keyring.read(cx).problem()))
            .flatten()
            .map(IntoElement::into_any_element);
        menu.into_iter()
            .chain(gate)
            .chain(problem)
            .chain([self.contents(vault, cx)])
            .collect()
    }
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phase = self.keyring.read(cx).phase();
        let look = self.look;
        look.float()
            .w(px(WIDTH_PX))
            .child(self.header(&phase, cx))
            .child(look.separator())
            .children(self.body(&phase, cx))
    }
}
