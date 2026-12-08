use std::{
    fmt, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError},
    thread,
};

use magpie_engine::bitwarden::{
    Challenge, CipherId, Credentials, DeleteMode, Edit, Error, Fetched, Login, Method, NewLogin,
    Proof, Pull, Server, SignIn, Status, SymmetricKey, Totp, Vault,
};
use serde::Serialize;
use zeroize::Zeroizing;

#[derive(Serialize)]
#[serde(untagged)]
enum Reply<T> {
    Done(T),
    Failed { error: String },
}

#[derive(Serialize)]
struct Account<'a> {
    state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    server: Option<String>,
    methods: &'a [&'static str],
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
struct Entry<'a> {
    id: &'a str,
    name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    username: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    password: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    totp: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    uri: Option<&'a str>,
}

#[derive(Serialize)]
struct Code {
    code: String,
    remaining: u64,
}

struct Keyring {
    vault: Vault,
    challenge: Option<Arc<Pending>>,
    generation: u64,
}

struct Pending {
    challenge: Challenge,
    methods: Vec<&'static str>,
}

enum Problem {
    Failed(Error),
    WrongCode,
}

const WRONG_CODE: &str = "That code didn't work. Check it and try again.";
const SIGNED_OUT: Account<'static> = Account {
    state: "signedOut",
    email: None,
    server: None,
    methods: &[],
    error: None,
};
const NOT_STARTED: &str = "Magpie's core wasn't started";

static FOLDER: OnceLock<PathBuf> = OnceLock::new();
static KEYRING: Mutex<Option<Keyring>> = Mutex::new(None);
static ACCOUNT: Mutex<()> = Mutex::new(());

fn slot() -> MutexGuard<'static, Option<Keyring>> {
    KEYRING.lock().unwrap_or_else(PoisonError::into_inner)
}

fn turn() -> MutexGuard<'static, ()> {
    ACCOUNT.lock().unwrap_or_else(PoisonError::into_inner)
}

fn folder() -> Result<&'static Path, Error> {
    FOLDER
        .get()
        .map(PathBuf::as_path)
        .ok_or_else(|| Error::Storage(io::Error::other(NOT_STARTED)))
}

fn opened(slot: &mut Option<Keyring>) -> Result<&mut Keyring, Error> {
    let keyring = match slot.take() {
        Some(keyring) => keyring,
        None => Keyring {
            vault: Vault::open(folder()?)?,
            challenge: None,
            generation: 0,
        },
    };
    Ok(slot.insert(keyring))
}

fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("replies always serialize")
}

fn reply<T: Serialize>(result: Result<T, Error>) -> String {
    json(&match result {
        Ok(value) => Reply::Done(value),
        Err(error) => Reply::Failed {
            error: error.to_string(),
        },
    })
}

fn state_name(status: Status) -> &'static str {
    match status {
        Status::SignedOut => "signedOut",
        Status::Locked => "locked",
        Status::Unlocked => "unlocked",
    }
}

fn method_name(method: &Method) -> &'static str {
    match method {
        Method::Authenticator => "authenticator",
        Method::Email => "email",
        Method::YubiKey => "yubiKey",
        Method::NewDevice => "newDevice",
    }
}

fn method_named(name: &str) -> Result<Method, Error> {
    match name {
        "authenticator" => Ok(Method::Authenticator),
        "email" => Ok(Method::Email),
        "yubiKey" => Ok(Method::YubiKey),
        "newDevice" => Ok(Method::NewDevice),
        _ => Err(Error::Unsupported(format!("two-step method {name}"))),
    }
}

fn current_challenge() -> Result<Arc<Pending>, Error> {
    slot()
        .as_ref()
        .and_then(|keyring| keyring.challenge.clone())
        .ok_or(Error::SignedOut)
}

fn detached_vault() -> Result<Vault, Error> {
    Vault::open(folder()?)
}

fn signed_in(server: &str, email: &str, password: &str) -> Result<(Vault, SignIn), Error> {
    let server = Server::parse(server)?;
    let mut vault = detached_vault()?;
    let result = vault.sign_in(&Credentials {
        server,
        email,
        password,
    })?;
    Ok((vault, result))
}

fn answered(pending: &Pending, method: &str, code: &str) -> Result<(Vault, SignIn), Error> {
    let proof = Proof {
        method: method_named(method)?,
        code: Zeroizing::new(code.trim().to_owned()),
    };
    let mut vault = detached_vault()?;
    let result = vault.answer(&pending.challenge, &proof)?;
    Ok((vault, result))
}

fn unlocked_vault(unlock: impl FnOnce(&mut Vault) -> Result<(), Error>) -> Result<Vault, Error> {
    let mut vault = detached_vault()?;
    unlock(&mut vault)?;
    Ok(vault)
}

fn unlocked() -> bool {
    slot()
        .as_ref()
        .is_some_and(|keyring| keyring.vault.status() == Status::Unlocked)
}

fn pending(challenge: Challenge) -> Pending {
    Pending {
        methods: challenge.methods().iter().map(method_name).collect(),
        challenge,
    }
}

impl From<Error> for Problem {
    fn from(error: Error) -> Self {
        Self::Failed(error)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Failed(error) => error.fmt(formatter),
            Self::WrongCode => formatter.write_str(WRONG_CODE),
        }
    }
}

impl Keyring {
    fn account(&self, error: Option<String>) -> String {
        let (state, methods) = match &self.challenge {
            Some(pending) => ("challenged", pending.methods.as_slice()),
            None => (state_name(self.vault.status()), &[][..]),
        };
        json(&Account {
            state,
            email: self.vault.email(),
            server: self.vault.server().map(Server::address),
            methods,
            error,
        })
    }

    fn install(&mut self, vault: Vault) {
        self.vault = vault;
        self.challenge = None;
        self.generation += 1;
    }

    fn adopt(&mut self, outcome: Result<(Vault, SignIn), Error>) -> Result<(), Error> {
        match outcome? {
            (vault, SignIn::Unlocked) => self.install(vault),
            (_, SignIn::Challenged(challenge)) => {
                self.challenge = Some(Arc::new(pending(challenge)))
            }
        }
        Ok(())
    }

    fn adopt_answer(&mut self, outcome: Result<(Vault, SignIn), Error>) -> Result<(), Problem> {
        self.adopt(outcome)?;
        match self.challenge {
            Some(_) => Err(Problem::WrongCode),
            None => Ok(()),
        }
    }

    fn lock(&mut self) {
        self.challenge = None;
        self.generation += 1;
        self.vault.lock();
    }

    fn sign_out(&mut self) -> Result<(), Error> {
        self.challenge = None;
        self.generation += 1;
        self.vault.sign_out()
    }
}

fn account_after<P: fmt::Display>(action: impl FnOnce(&mut Keyring) -> Result<(), P>) -> String {
    let mut slot = slot();
    match opened(&mut slot) {
        Ok(keyring) => {
            let problem = action(keyring).err().map(|problem| problem.to_string());
            keyring.account(problem)
        }
        Err(error) => json(&Account {
            error: Some(error.to_string()),
            ..SIGNED_OUT
        }),
    }
}

fn entry(login: &Login) -> Entry<'_> {
    Entry {
        id: &login.id.0,
        name: &login.name,
        username: login.username.as_deref(),
        password: login.password.as_deref(),
        totp: login.totp.as_deref(),
        uri: login.uris.first().map(|uri| uri.uri.as_str()),
    }
}

fn entries(find: impl Fn(&Vault) -> Vec<&Login>) -> String {
    let slot = slot();
    let logins = slot
        .as_ref()
        .map(|keyring| find(&keyring.vault))
        .unwrap_or_default();
    let listed: Vec<Entry> = logins.into_iter().map(entry).collect();
    json(&listed)
}

fn pull() -> Result<(u64, Pull), Error> {
    let slot = slot();
    let keyring = slot.as_ref().ok_or(Error::SignedOut)?;
    Ok((keyring.generation, keyring.vault.pull()?))
}

fn absorb(generation: u64, fetched: Fetched) {
    let _turn = turn();
    let mut slot = slot();
    let current = slot
        .as_mut()
        .filter(|keyring| keyring.generation == generation);
    if let Some(keyring) = current {
        keyring.vault.absorb(fetched).ok();
    }
}

fn sync_quietly() {
    thread::spawn(|| {
        let Ok((generation, pull)) = pull() else {
            return;
        };
        let Ok(fetched) = pull.fetch() else {
            return;
        };
        absorb(generation, fetched);
    });
}

fn unlock_with(unlock: impl FnOnce(&mut Vault) -> Result<(), Error>) -> String {
    let _turn = turn();
    if unlocked() {
        return status();
    }
    let outcome = unlocked_vault(unlock);
    account_after(|keyring| {
        keyring.install(outcome?);
        sync_quietly();
        Ok::<(), Error>(())
    })
}

pub fn locate(folder: PathBuf) {
    FOLDER.set(folder).ok();
}

pub fn status() -> String {
    account_after(|_| Ok::<(), Error>(()))
}

pub fn sign_in(server: &str, email: &str, password: &str) -> String {
    let _turn = turn();
    let outcome = signed_in(server, email, password);
    account_after(|keyring| keyring.adopt(outcome))
}

pub fn answer(method: &str, code: &str) -> String {
    let _turn = turn();
    let outcome = current_challenge().and_then(|pending| answered(&pending, method, code));
    account_after(|keyring| keyring.adopt_answer(outcome))
}

pub fn send_email_code() -> String {
    let _turn = turn();
    let outcome = current_challenge()
        .and_then(|pending| detached_vault()?.send_email_code(&pending.challenge));
    account_after(|_| outcome)
}

pub fn unlock(password: &str) -> String {
    unlock_with(|vault| vault.unlock(password))
}

pub fn unlock_with_key(key: &[u8]) -> String {
    unlock_with(|vault| vault.unlock_with_key(SymmetricKey::from_bytes(key)?))
}

pub fn key() -> Option<Zeroizing<Vec<u8>>> {
    let slot = slot();
    let vault = &slot.as_ref()?.vault;
    vault.key().ok().map(SymmetricKey::bytes)
}

pub fn sign_out() -> String {
    let _turn = turn();
    account_after(Keyring::sign_out)
}

pub fn lock() -> String {
    let _turn = turn();
    account_after(|keyring| {
        keyring.lock();
        Ok::<(), Error>(())
    })
}

pub fn matches(address: &str) -> String {
    entries(|vault| vault.matches_for_url(address))
}

pub fn search(query: &str) -> String {
    entries(|vault| vault.search(query))
}

pub fn sync() -> String {
    let _turn = turn();
    let fetched = pull().and_then(|(_, pull)| pull.fetch());
    account_after(|keyring| keyring.vault.absorb(fetched?))
}

pub fn create(login: &NewLogin) -> String {
    let _turn = turn();
    account_after(|keyring| keyring.vault.create_login(login))
}

pub fn change_password(id: &str, password: &str) -> String {
    let _turn = turn();
    account_after(|keyring| {
        let id = CipherId(id.to_owned());
        let login = keyring
            .vault
            .login(&id)
            .ok_or(Error::Malformed("unknown login"))?;
        let name = Zeroizing::new(login.name.clone());
        let username = Zeroizing::new(login.username.clone().unwrap_or_default());
        let edit = Edit {
            name: &name,
            username: &username,
            password,
        };
        keyring.vault.update_login(&id, &edit)
    })
}

pub fn delete(id: &str, mode: DeleteMode) -> String {
    let _turn = turn();
    account_after(|keyring| keyring.vault.delete_login(&CipherId(id.to_owned()), mode))
}

pub fn totp(secret: &str) -> String {
    reply(Totp::parse(secret).map(|totp| {
        let code = totp.code();
        Code {
            code: code.digits,
            remaining: code.remaining_secs,
        }
    }))
}
