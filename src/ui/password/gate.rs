use gpui::{
    App, Context, Div, Entity, Focusable, FontWeight, Subscription, Window, div, prelude::*, rgba,
};
use zeroize::Zeroizing;

use super::{
    keyring::{Keyring, Pending, Phase},
    look::{Emphasis, Look, Selection},
    settings::method_name,
    submit::{CONTEXT, Submit},
};
use crate::{locale::Text, ui::field::Field};
use magpie_engine::bitwarden::{Method, Proof, Region, Server};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    SignIn,
    TwoStep,
    Unlock,
    SignInAgain,
}

pub struct Gate {
    keyring: Entity<Keyring>,
    look: Look,
    email: Entity<Field>,
    password: Entity<Field>,
    server: Entity<Field>,
    code: Entity<Field>,
    region: Region,
    method: Option<Method>,
    screen: Option<Screen>,
    _keyring: Subscription,
}

fn screen(phase: &Phase) -> Option<Screen> {
    match phase {
        Phase::SignedOut => Some(Screen::SignIn),
        Phase::Challenged(_) => Some(Screen::TwoStep),
        Phase::Locked(_) => Some(Screen::Unlock),
        Phase::Expired(_) => Some(Screen::SignInAgain),
        Phase::Busy | Phase::Unavailable(_) | Phase::Unlocked(_) => None,
    }
}

const REGIONS: [Region; 3] = [Region::UnitedStates, Region::Europe, Region::SelfHosted];
const VAULT_ADDRESS_PLACEHOLDER: &str = "https://vault.example.com";

fn region_name(region: Region, look: Look) -> &'static str {
    match region {
        Region::UnitedStates => "bitwarden.com",
        Region::Europe => "bitwarden.eu",
        Region::SelfHosted => look.text(Text::SelfHosted),
    }
}

fn hint(method: Method) -> Text {
    match method {
        Method::Authenticator => Text::AuthenticatorHint,
        Method::Email | Method::NewDevice => Text::EmailCodeHint,
        Method::YubiKey => Text::YubiKeyHint,
    }
}

impl Gate {
    pub fn new(
        keyring: Entity<Keyring>,
        look: Look,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let email = cx.new(|cx| Field::new(look.text(Text::Email), "", cx));
        let password = cx.new(|cx| Field::secret(look.text(Text::MasterPassword), "", cx));
        let server = cx.new(|cx| Field::new(VAULT_ADDRESS_PLACEHOLDER, "", cx));
        let code = cx.new(|cx| Field::new(look.text(Text::VerificationCode), "", cx));
        let observer = cx.observe_in(&keyring, window, |gate, _, window, cx| {
            gate.follow(window, cx)
        });
        let screen = screen(&keyring.read(cx).phase());
        Self {
            keyring,
            look,
            email,
            password,
            server,
            code,
            region: Region::UnitedStates,
            method: None,
            screen,
            _keyring: observer,
        }
    }

    fn first_field(&self, screen: Screen) -> &Entity<Field> {
        match screen {
            Screen::SignIn => &self.email,
            Screen::TwoStep => &self.code,
            Screen::Unlock | Screen::SignInAgain => &self.password,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &App) {
        if let Some(screen) = self.screen {
            self.first_field(screen).focus_handle(cx).focus(window);
        }
    }

    pub fn holds_focus(&self, window: &Window, cx: &App) -> bool {
        [&self.email, &self.password, &self.server, &self.code]
            .into_iter()
            .any(|field| field.focus_handle(cx).is_focused(window))
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let current = screen(&self.keyring.read(cx).phase());
        if current.is_none() || current == self.screen {
            return;
        }
        let refocus = self.holds_focus(window, cx);
        self.screen = current;
        if refocus {
            self.focus(window, cx);
        }
    }

    fn password(&self, cx: &mut Context<Self>) -> Option<Zeroizing<String>> {
        if self.password.read(cx).text().is_empty() {
            return None;
        }
        Some(self.password.update(cx, Field::take))
    }

    fn sign_in(&mut self, cx: &mut Context<Self>) {
        let email = self.email.read(cx).text().trim().to_owned();
        if email.is_empty() {
            return;
        }
        let Some(password) = self.password(cx) else {
            return;
        };
        let server = Server::in_region(self.region, self.server.read(cx).text());
        self.keyring.update(cx, |keyring, cx| {
            keyring.sign_in_to(server, &email, password, cx)
        });
    }

    fn sign_in_again(&mut self, cx: &mut Context<Self>) {
        if let Some(password) = self.password(cx) {
            self.keyring
                .update(cx, |keyring, cx| keyring.sign_in_again(password, cx));
        }
    }

    fn unlock(&mut self, cx: &mut Context<Self>) {
        if let Some(password) = self.password(cx) {
            self.keyring
                .update(cx, |keyring, cx| keyring.unlock(password, cx));
        }
    }

    fn chosen(&self, methods: &[Method]) -> Option<Method> {
        self.method
            .filter(|method| methods.contains(method))
            .or_else(|| methods.first().copied())
    }

    fn answer(&mut self, cx: &mut Context<Self>) {
        let method = match self.keyring.read(cx).phase() {
            Phase::Challenged(pending) => self.chosen(pending.methods()),
            _ => None,
        };
        let Some(method) = method else {
            return;
        };
        if self.code.read(cx).text().trim().is_empty() {
            return;
        }
        let code = self.code.update(cx, Field::take);
        self.keyring
            .update(cx, |keyring, cx| keyring.answer(Proof { method, code }, cx));
    }

    fn proceed(&mut self, cx: &mut Context<Self>) {
        match screen(&self.keyring.read(cx).phase()) {
            Some(Screen::SignIn) => self.sign_in(cx),
            Some(Screen::TwoStep) => self.answer(cx),
            Some(Screen::Unlock) => self.unlock(cx),
            Some(Screen::SignInAgain) => self.sign_in_again(cx),
            None => {}
        }
    }

    fn submit(&mut self, _: &Submit, _: &mut Window, cx: &mut Context<Self>) {
        self.proceed(cx);
    }

    fn choose(&mut self, method: Method, cx: &mut Context<Self>) {
        self.method = Some(method);
        cx.notify();
    }

    fn pick_region(&mut self, region: Region, window: &mut Window, cx: &mut Context<Self>) {
        self.region = region;
        if region == Region::SelfHosted {
            self.server.focus_handle(cx).focus(window);
        }
        cx.notify();
    }

    fn regions(&self, cx: &Context<Self>) -> Div {
        let look = self.look;
        let segments = REGIONS.into_iter().map(|region| {
            let chosen = Selection::from(self.region == region);
            look.segment(
                ("region", region as usize),
                region_name(region, look),
                chosen,
            )
            .on_click(cx.listener(move |gate, _, window, cx| gate.pick_region(region, window, cx)))
        });
        look.segments().children(segments)
    }

    fn proceed_button(&self, label: Text, cx: &Context<Self>) -> impl IntoElement {
        let look = self.look;
        look.button("proceed", look.text(label), Emphasis::Primary)
            .on_click(cx.listener(|gate, _, _, cx| gate.proceed(cx)))
    }

    fn account(&self, cx: &Context<Self>) -> Div {
        let look = self.look;
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.regions(cx))
            .when(self.region == Region::SelfHosted, |account| {
                account.child(look.input(&self.server, cx))
            })
            .child(look.input(&self.email, cx))
            .child(look.secret_input(&self.password, cx))
            .child(self.proceed_button(Text::SignIn, cx))
    }

    fn master_password(&self, label: Text, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .gap_2()
            .child(self.look.secret_input(&self.password, cx).flex_1())
            .child(self.proceed_button(label, cx))
    }

    fn methods(&self, methods: &[Method], chosen: Option<Method>, cx: &Context<Self>) -> Div {
        let look = self.look;
        let choices = methods.iter().copied().enumerate().map(|(index, method)| {
            look.segment(
                ("method", index),
                method_name(method, look.locale),
                Selection::from(Some(method) == chosen),
            )
            .on_click(cx.listener(move |gate, _, _, cx| gate.choose(method, cx)))
        });
        look.segments().children(choices)
    }

    fn two_step(&self, pending: &Pending, cx: &Context<Self>) -> Div {
        let look = self.look;
        let methods = pending.methods();
        let chosen = self.chosen(methods);
        let email_label = match pending.email_sent() {
            true => Text::EmailCodeSent,
            false => Text::SendEmailCode,
        };
        let send_code = (chosen == Some(Method::Email)).then(|| {
            look.link("send-code", look.text(email_label)).on_click(
                cx.listener(|gate, _, _, cx| gate.keyring.update(cx, Keyring::send_email_code)),
            )
        });
        let cancel = look
            .link("cancel-sign-in", look.text(Text::Cancel))
            .on_click(
                cx.listener(|gate, _, _, cx| gate.keyring.update(cx, Keyring::cancel_sign_in)),
            );
        let hint = chosen.map(|method| look.label(hint(method)));
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(look.text(Text::TwoStepLogin)),
            )
            .when(methods.len() > 1, |step| {
                step.child(self.methods(methods, chosen, cx))
            })
            .children(hint)
            .child(look.input(&self.code, cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .children(send_code)
                    .child(div().flex_1())
                    .child(cancel)
                    .child(self.proceed_button(Text::Continue, cx)),
            )
    }
}

impl Render for Gate {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = self.look;
        let keyring = self.keyring.read(cx);
        let body = match keyring.phase() {
            Phase::SignedOut => self.account(cx),
            Phase::Challenged(pending) => self.two_step(pending, cx),
            Phase::Locked(_) => self.master_password(Text::Unlock, cx),
            Phase::Expired(_) => self.master_password(Text::SignIn, cx),
            Phase::Busy => div()
                .py_1()
                .text_xs()
                .text_color(rgba(look.colors.muted))
                .child(look.text(Text::Working)),
            Phase::Unavailable(_) | Phase::Unlocked(_) => div(),
        };
        div()
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::submit))
            .px_3()
            .py_1()
            .flex()
            .flex_col()
            .gap_2()
            .child(body)
            .children(look.problem(keyring.problem()))
    }
}
