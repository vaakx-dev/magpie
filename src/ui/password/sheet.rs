use gpui::{
    AnyElement, App, Context, Div, Entity, EventEmitter, Focusable, Stateful, Subscription, Window,
    div, prelude::*, px, rgba,
};
use url::Url;

use super::{
    draft::{Done, Draft},
    fill,
    gate::Gate,
    keyring::{Keyring, Phase},
    look::{Emphasis, Look},
    rank::ranked,
    settings::copy,
};
use crate::{
    address::display,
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

pub enum Outcome {
    Close,
    Manage,
}

pub struct Options {
    pub keyring: Entity<Keyring>,
    pub page: Option<Entity<WebView>>,
    pub look: Look,
}

struct Drafting {
    draft: Entity<Draft>,
    _done: Subscription,
}

pub struct Sheet {
    keyring: Entity<Keyring>,
    page: Option<Entity<WebView>>,
    look: Look,
    gate: Entity<Gate>,
    search: Entity<Field>,
    drafting: Option<Drafting>,
    _subscriptions: [Subscription; 2],
}

const WIDTH_PX: f32 = 360.0;
const LIST_MAX_HEIGHT_PX: f32 = 320.0;
const RESULT_LIMIT: usize = 50;
const COPIES: [(&str, Part, Icon); 3] = [
    ("copy-username", Part::Username, Icon::User),
    ("copy-password", Part::Password, Icon::KeyRound),
    ("copy-code", Part::Code, Icon::Timer),
];

fn has(login: &Login, part: Part) -> bool {
    match part {
        Part::Username => login
            .username
            .as_deref()
            .is_some_and(|name| !name.is_empty()),
        Part::Password => login.password.is_some(),
        Part::Code => login.totp.is_some(),
    }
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
        let sheet = Self {
            keyring,
            page: options.page,
            look,
            gate,
            search,
            drafting: None,
            _subscriptions: subscriptions,
        };
        sheet.focus(window, cx);
        sheet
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

    fn fill(&mut self, id: &CipherId, cx: &mut Context<Self>) {
        let Some(view) = self.page.clone() else {
            return;
        };
        let login = self
            .keyring
            .read(cx)
            .phase()
            .vault()
            .and_then(|vault| vault.login(id))
            .cloned();
        let Some(login) = login else {
            return;
        };
        fill::sign_in(&view, &login, cx);
        cx.emit(Outcome::Close);
    }

    fn start_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let page = self.page_url(cx);
        let keyring = self.keyring.clone();
        let look = self.look;
        let draft = cx.new(|cx| Draft::new(keyring, look, page.as_ref(), window, cx));
        draft.read(cx).focus(window, cx);
        let done = cx.subscribe_in(&draft, window, |sheet, _, _: &Done, window, cx| {
            sheet.drafting = None;
            sheet.search.focus_handle(cx).focus(window);
            cx.notify();
        });
        self.drafting = Some(Drafting { draft, _done: done });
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

    fn header(&self, phase: &Phase, cx: &Context<Self>) -> Div {
        let look = self.look;
        let muted = rgba(look.colors.muted);
        let title = self
            .page_url(cx)
            .as_ref()
            .and_then(site)
            .unwrap_or_else(|| look.text(Text::Passwords).to_owned());
        let controls = phase.vault().is_some().then(|| {
            [
                look.icon_button("sync", Icon::RotateCw.tinted(muted))
                    .on_click(
                        cx.listener(|sheet, _, _, cx| sheet.keyring.update(cx, Keyring::sync)),
                    ),
                look.icon_button("lock", Icon::Lock.tinted(muted)).on_click(
                    cx.listener(|sheet, _, _, cx| sheet.keyring.update(cx, Keyring::lock)),
                ),
            ]
        });
        look.header()
            .child(look.avatar(Icon::KeyRound.tinted(rgba(look.colors.text))))
            .child(look.titled(title, self.status(phase)))
            .children(controls.into_iter().flatten())
            .child(
                look.icon_button("close", Icon::X.tinted(muted))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Outcome::Close))),
            )
    }

    fn copy_buttons(&self, index: usize, login: &Login, cx: &Context<Self>) -> Div {
        let look = self.look;
        let buttons = COPIES
            .into_iter()
            .filter(|(_, part, _)| has(login, *part))
            .map(|(name, part, icon)| {
                let id = login.id.clone();
                look.icon_button((name, index), icon.tinted(rgba(look.colors.muted)))
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.stop_propagation();
                        copy(&id, part, cx);
                    }))
            });
        div().flex().flex_none().children(buttons)
    }

    fn login_row(
        &self,
        index: usize,
        login: &Login,
        page: Option<&Page>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let look = self.look;
        let id = login.id.clone();
        let fills = page.is_some_and(|page| login.matches(page));
        look.row(("login", index))
            .py_1p5()
            .gap_2p5()
            .child(look.initial(&login.name))
            .child(look.titled(login.name.clone(), detail(login)))
            .child(self.copy_buttons(index, login, cx))
            .when(fills, |row| {
                row.child(look.button(("fill", index), look.text(Text::Fill), Emphasis::Primary))
                    .on_click(cx.listener(move |sheet, _, _, cx| sheet.fill(&id, cx)))
            })
    }

    fn logins(&self, vault: &Vault, cx: &Context<Self>) -> Vec<AnyElement> {
        let look = self.look;
        let query = self.search.read(cx).text().trim();
        let url = self.page_url(cx);
        let page = url.as_ref().and_then(|url| Page::parse(url.as_str()));
        let found = match query.is_empty() {
            true => vault.logins().iter().collect(),
            false => vault.search(query),
        };
        let rows: Vec<AnyElement> = ranked(found, page.as_ref())
            .into_iter()
            .take(RESULT_LIMIT)
            .enumerate()
            .map(|(index, login)| {
                self.login_row(index, login, page.as_ref(), cx)
                    .into_any_element()
            })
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

    fn vault(&self, vault: &Vault, cx: &Context<Self>) -> Div {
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
                    .py_0p5()
                    .flex()
                    .flex_col()
                    .children(self.logins(vault, cx)),
            )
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
                    .on_click(cx.listener(|sheet, _, window, cx| sheet.start_draft(window, cx))),
            )
            .child(
                look.link("manage", look.text(Text::ManagePasswords))
                    .child(Icon::ChevronRight.tinted(muted))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Outcome::Manage))),
            )
    }

    fn body(&self, phase: &Phase, cx: &Context<Self>) -> Vec<AnyElement> {
        let look = self.look;
        let gated = !matches!(phase, Phase::Unlocked(_) | Phase::Unavailable(_));
        let gate = gated.then(|| self.gate.clone().into_any_element());
        let Some(vault) = phase.vault() else {
            return gate.into_iter().collect();
        };
        let contents = match &self.drafting {
            Some(drafting) => drafting.draft.clone().into_any_element(),
            None => self.vault(vault, cx).into_any_element(),
        };
        let problem = (!gated)
            .then(|| look.problem(self.keyring.read(cx).problem()))
            .flatten()
            .map(IntoElement::into_any_element);
        gate.into_iter()
            .chain(problem)
            .chain([
                contents,
                look.separator().into_any_element(),
                self.footer(cx).into_any_element(),
            ])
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
