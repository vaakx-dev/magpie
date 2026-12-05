use std::{mem, path::Path, sync::Arc};

use gpui::{App, AppContext, Context, Entity};
use url::Url;
use zeroize::Zeroizing;

use crate::{ui::field::Field, vault_key::VaultKey};
use magpie_engine::{
    bitwarden::{
        Challenge, CipherId, Credentials, Edit, Error, Fetched, Method, NewLogin, Proof, Server,
        SignIn, Status, Vault,
    },
    blocker::site,
};

struct Account {
    server: Server,
    email: String,
    password: Zeroizing<String>,
}

pub struct Entry {
    pub name: String,
    pub username: String,
    pub password: Zeroizing<String>,
    pub uri: String,
}

pub struct Revision {
    pub name: String,
    pub username: String,
    pub password: Zeroizing<String>,
}

pub struct Pending {
    challenge: Arc<Challenge>,
    email_sent: bool,
}

pub enum Problem {
    Failed(String),
    WrongCode,
}

pub enum Phase<'a> {
    Busy,
    Unavailable(&'a str),
    SignedOut,
    Challenged(&'a Pending),
    Locked(&'a Vault),
    Expired(&'a Vault),
    Unlocked(&'a Vault),
}

enum Slot {
    Ready(Box<Vault>),
    Busy,
    Unavailable(String),
}

pub struct Keyring {
    slot: Slot,
    pending: Option<Pending>,
    problem: Option<Problem>,
    expired: bool,
    key: VaultKey,
}

fn remembered(key: &VaultKey, vault: &Vault, outcome: SignIn) -> Result<SignIn, Error> {
    if matches!(outcome, SignIn::Unlocked) {
        key.save(vault)?;
    }
    Ok(outcome)
}

pub struct Form<'a> {
    pub name: &'a Entity<Field>,
    pub username: &'a Entity<Field>,
    pub password: &'a Entity<Field>,
}

impl Revision {
    pub fn taken(form: Form, cx: &mut App) -> Self {
        let text = |field: &Entity<Field>, cx: &App| field.read(cx).text().trim().to_owned();
        Self {
            name: text(form.name, cx),
            username: text(form.username, cx),
            password: form.password.update(cx, Field::take),
        }
    }
}

pub fn page_name(page: &Url) -> String {
    site(page).unwrap_or_else(|| page.host_str().unwrap_or_default().to_owned())
}

impl Entry {
    pub fn for_page(page: &Url, revision: Revision) -> Self {
        let Revision {
            name,
            username,
            password,
        } = revision;
        Self {
            name: match name.is_empty() {
                true => page_name(page),
                false => name,
            },
            username,
            password,
            uri: page.origin().ascii_serialization(),
        }
    }
}

impl<'a> Phase<'a> {
    pub fn vault(&self) -> Option<&'a Vault> {
        match self {
            Phase::Unlocked(vault) | Phase::Expired(vault) => Some(vault),
            _ => None,
        }
    }

    pub fn asks_at_login_field(&self) -> bool {
        matches!(self, Phase::Locked(_) | Phase::Expired(_))
    }
}

impl Pending {
    fn new(challenge: Challenge) -> Self {
        Self {
            challenge: Arc::new(challenge),
            email_sent: false,
        }
    }

    pub fn methods(&self) -> &[Method] {
        self.challenge.methods()
    }

    pub fn email_sent(&self) -> bool {
        self.email_sent
    }
}

impl Keyring {
    pub fn open(folder: &Path, cx: &mut Context<Self>) -> Self {
        let slot = match Vault::open(folder) {
            Ok(vault) => Slot::Ready(Box::new(vault)),
            Err(error) => Slot::Unavailable(error.to_string()),
        };
        let key = VaultKey::in_folder(folder);
        let problem = key
            .adopt_hello_key()
            .err()
            .map(|error| Problem::Failed(error.to_string()));
        let mut keyring = Self {
            slot,
            pending: None,
            problem,
            expired: false,
            key,
        };
        if keyring.key.saved() {
            keyring.unlock_with_saved_key(cx);
        }
        keyring
    }

    pub fn phase(&self) -> Phase<'_> {
        match (&self.slot, &self.pending) {
            (Slot::Busy, _) => Phase::Busy,
            (Slot::Unavailable(message), _) => Phase::Unavailable(message),
            (Slot::Ready(_), Some(pending)) => Phase::Challenged(pending),
            (Slot::Ready(vault), None) => match (vault.status(), self.expired) {
                (Status::SignedOut, _) => Phase::SignedOut,
                (Status::Locked, _) => Phase::Locked(vault),
                (Status::Unlocked, true) => Phase::Expired(vault),
                (Status::Unlocked, false) => Phase::Unlocked(vault),
            },
        }
    }

    pub fn problem(&self) -> Option<&Problem> {
        self.problem.as_ref()
    }

    fn fail(&mut self, error: Error) {
        match error {
            Error::Expired => self.expired = true,
            other => self.problem = Some(Problem::Failed(other.to_string())),
        }
    }

    fn run<T: Send + 'static>(
        &mut self,
        job: impl FnOnce(&mut Vault) -> Result<T, Error> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let slot = mem::replace(&mut self.slot, Slot::Busy);
        let Slot::Ready(mut vault) = slot else {
            self.slot = slot;
            return;
        };
        self.problem = None;
        let work = cx.background_spawn(async move {
            let result = job(&mut vault);
            (vault, result)
        });
        cx.spawn(async move |keyring, cx| {
            let (vault, result) = work.await;
            keyring
                .update(cx, |keyring, cx| {
                    keyring.slot = Slot::Ready(vault);
                    match result {
                        Ok(value) => done(keyring, value, cx),
                        Err(error) => keyring.fail(error),
                    }
                    cx.notify();
                })
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn signed_in(&mut self, outcome: SignIn) {
        match outcome {
            SignIn::Unlocked => {
                self.pending = None;
                self.expired = false;
            }
            SignIn::Challenged(challenge) => self.pending = Some(Pending::new(challenge)),
        }
    }

    fn answered(&mut self, outcome: SignIn) {
        if matches!(outcome, SignIn::Challenged(_)) {
            self.problem = Some(Problem::WrongCode);
        }
        self.signed_in(outcome);
    }

    pub fn sign_in_to(
        &mut self,
        server: Result<Server, Error>,
        email: &str,
        password: Zeroizing<String>,
        cx: &mut Context<Self>,
    ) {
        let email = email.trim();
        if email.is_empty() || password.is_empty() {
            return;
        }
        match server {
            Ok(server) => {
                let account = Account {
                    server,
                    email: email.to_owned(),
                    password,
                };
                self.sign_in(account, cx);
            }
            Err(error) => {
                self.fail(error);
                cx.notify();
            }
        }
    }

    pub fn sign_in_again(&mut self, password: Zeroizing<String>, cx: &mut Context<Self>) {
        let Slot::Ready(vault) = &self.slot else {
            return;
        };
        let (Some(server), Some(email)) = (vault.server().cloned(), vault.email()) else {
            return;
        };
        let email = email.to_owned();
        self.sign_in_to(Ok(server), &email, password, cx);
    }

    fn sign_in(&mut self, account: Account, cx: &mut Context<Self>) {
        let key = self.key.clone();
        let job = move |vault: &mut Vault| {
            let outcome = vault.sign_in(&Credentials {
                server: account.server,
                email: &account.email,
                password: &account.password,
            })?;
            remembered(&key, vault, outcome)
        };
        self.run(job, |keyring, outcome, _| keyring.signed_in(outcome), cx);
    }

    pub fn answer(&mut self, proof: Proof, cx: &mut Context<Self>) {
        let Some(pending) = &self.pending else {
            return;
        };
        let challenge = Arc::clone(&pending.challenge);
        let key = self.key.clone();
        let job = move |vault: &mut Vault| {
            let outcome = vault.answer(&challenge, &proof)?;
            remembered(&key, vault, outcome)
        };
        self.run(job, |keyring, outcome, _| keyring.answered(outcome), cx);
    }

    pub fn send_email_code(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = &self.pending else {
            return;
        };
        let challenge = Arc::clone(&pending.challenge);
        let job = move |vault: &mut Vault| vault.send_email_code(&challenge);
        let sent = |keyring: &mut Self, (), _: &mut Context<Self>| {
            if let Some(pending) = &mut keyring.pending {
                pending.email_sent = true;
            }
        };
        self.run(job, sent, cx);
    }

    pub fn cancel_sign_in(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.problem = None;
        cx.notify();
    }

    pub fn unlock(&mut self, password: Zeroizing<String>, cx: &mut Context<Self>) {
        let key = self.key.clone();
        let job = move |vault: &mut Vault| {
            vault.unlock(&password)?;
            key.save(vault)
        };
        self.run(job, |keyring, (), cx| keyring.sync_quietly(cx), cx);
    }

    fn unlock_with_saved_key(&mut self, cx: &mut Context<Self>) {
        let key = self.key.clone();
        let job = move |vault: &mut Vault| Ok(key.unlock(vault).is_ok());
        let opened = |keyring: &mut Self, opened: bool, cx: &mut Context<Self>| {
            if opened {
                keyring.sync_quietly(cx);
            }
        };
        self.run(job, opened, cx);
    }

    pub fn sync(&mut self, cx: &mut Context<Self>) {
        self.run(Vault::sync, |_, (), _| {}, cx);
    }

    fn sync_quietly(&mut self, cx: &mut Context<Self>) {
        let Slot::Ready(vault) = &self.slot else {
            return;
        };
        let Ok(pull) = vault.pull() else {
            return;
        };
        let work = cx.background_spawn(async move { pull.fetch() });
        cx.spawn(async move |keyring, cx| {
            let fetched = work.await;
            keyring
                .update(cx, |keyring, cx| match fetched {
                    Ok(fetched) => keyring.absorb(fetched, cx),
                    Err(Error::Expired) => keyring.expire(cx),
                    Err(_) => {}
                })
                .ok();
        })
        .detach();
    }

    fn absorb(&mut self, fetched: Fetched, cx: &mut Context<Self>) {
        let Slot::Ready(vault) = &mut self.slot else {
            return;
        };
        if vault.absorb(fetched).is_ok() {
            self.expired = false;
            cx.notify();
        }
    }

    fn expire(&mut self, cx: &mut Context<Self>) {
        self.expired = true;
        cx.notify();
    }

    pub fn create_login(&mut self, entry: Entry, cx: &mut Context<Self>) {
        let job = move |vault: &mut Vault| {
            vault.create_login(&NewLogin {
                name: &entry.name,
                username: &entry.username,
                password: &entry.password,
                uri: &entry.uri,
            })
        };
        self.run(job, |_, (), _| {}, cx);
    }

    pub fn update_login(&mut self, id: CipherId, revision: Revision, cx: &mut Context<Self>) {
        let job = move |vault: &mut Vault| {
            vault.update_login(
                &id,
                &Edit {
                    name: &revision.name,
                    username: &revision.username,
                    password: &revision.password,
                },
            )
        };
        self.run(job, |_, (), _| {}, cx);
    }

    pub fn lock(&mut self, cx: &mut Context<Self>) {
        let Slot::Ready(vault) = &mut self.slot else {
            return;
        };
        self.problem = self
            .key
            .lock(vault)
            .err()
            .map(|error| Problem::Failed(error.to_string()));
        cx.notify();
    }

    pub fn sign_out(&mut self, cx: &mut Context<Self>) {
        let Slot::Ready(vault) = &mut self.slot else {
            return;
        };
        self.problem = self
            .key
            .sign_out(vault)
            .err()
            .map(|error| Problem::Failed(error.to_string()));
        self.pending = None;
        self.expired = false;
        cx.notify();
    }
}
