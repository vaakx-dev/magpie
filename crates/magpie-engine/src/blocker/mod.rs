pub use magpie_shield::captcha;
mod list;
pub mod snapshot;

use std::{
    collections::{BTreeSet, HashSet},
    sync::{
        Arc, RwLock, RwLockWriteGuard,
        atomic::{AtomicBool, Ordering},
    },
};

use adblock::{Engine, engine::DeserializationError};
use url::Url;

use crate::host::within;

pub use list::filter_list;
pub use magpie_shield::{
    Decision, DecodedDataUri, List, PageCosmetics, ProceduralOrActionFilter, Trust,
    decode_data_uri, stylesheet,
};

pub const YOUTUBE_SCRIPT: &str = include_str!("youtube.js");
pub const HIDER_SCRIPT: &str = include_str!("hider.js");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    Document,
    Subdocument,
    Stylesheet,
    Image,
    Media,
    Font,
    Script,
    Fetch,
    WebSocket,
    Ping,
    Other,
}

impl Resource {
    fn kind(self) -> &'static str {
        match self {
            Resource::Document => "document",
            Resource::Subdocument => "sub_frame",
            Resource::Stylesheet => "stylesheet",
            Resource::Image => "image",
            Resource::Media => "media",
            Resource::Font => "font",
            Resource::Script => "script",
            Resource::Fetch => "xmlhttprequest",
            Resource::WebSocket => "websocket",
            Resource::Ping => "ping",
            Resource::Other => "other",
        }
    }
}

pub struct Shield {
    engine: Arc<RwLock<Engine>>,
    paused: RwLock<BTreeSet<String>>,
    enabled: AtomicBool,
}

#[derive(Clone, Copy, Debug)]
pub struct Frame<'a> {
    pub url: &'a Url,
    pub page: &'a Url,
}

impl<'a> Frame<'a> {
    pub fn top(page: &'a Url) -> Self {
        Self { url: page, page }
    }
}

pub fn site(url: &Url) -> Option<String> {
    url.host_str()
        .map(|host| host.trim_start_matches("www.").to_owned())
}

pub fn web_site(url: &Url) -> Option<String> {
    matches!(url.scheme(), "http" | "https")
        .then(|| site(url))
        .flatten()
}

impl Default for Shield {
    fn default() -> Self {
        Self {
            engine: Arc::new(RwLock::new(magpie_shield::baseline_engine())),
            paused: RwLock::default(),
            enabled: AtomicBool::new(true),
        }
    }
}

impl Shield {
    pub fn new(lists: impl IntoIterator<Item = impl Into<List>>) -> Self {
        Self {
            engine: Arc::new(RwLock::new(magpie_shield::engine(lists))),
            paused: RwLock::default(),
            enabled: AtomicBool::new(true),
        }
    }

    pub fn private(&self) -> Self {
        Self {
            engine: Arc::clone(&self.engine),
            paused: RwLock::new(self.paused_sites()),
            enabled: AtomicBool::new(self.enabled()),
        }
    }

    pub fn enable(&self) {
        self.enabled.store(true, Ordering::Relaxed);
    }

    pub fn disable(&self) {
        self.enabled.store(false, Ordering::Relaxed);
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn pause(&self, site: &str) {
        self.paused_mut().insert(site.to_owned());
    }

    pub fn resume(&self, site: &str) {
        self.paused_mut().retain(|paused| !within(site, paused));
    }

    pub fn paused_sites(&self) -> BTreeSet<String> {
        self.paused.read().expect("shield lock poisoned").clone()
    }

    pub fn active_on(&self, page: &Url) -> bool {
        self.enabled() && !self.paused_on(page)
    }

    pub fn paused_on(&self, page: &Url) -> bool {
        site(page).is_some_and(|site| {
            self.paused
                .read()
                .expect("shield lock poisoned")
                .iter()
                .any(|paused| within(&site, paused))
        })
    }

    fn engine_mut(&self) -> RwLockWriteGuard<'_, Engine> {
        self.engine.write().expect("shield lock poisoned")
    }

    fn paused_mut(&self) -> RwLockWriteGuard<'_, BTreeSet<String>> {
        self.paused.write().expect("shield lock poisoned")
    }

    pub fn load(&self, snapshot: &[u8]) -> Result<(), DeserializationError> {
        let mut fresh = Engine::default();
        magpie_shield::attach_resources(&mut fresh);
        fresh.deserialize(snapshot)?;
        let replaced = std::mem::replace(&mut *self.engine_mut(), fresh);
        drop(replaced);
        Ok(())
    }

    pub fn decide(&self, url: &Url, page: &Url, resource: Resource, method: &str) -> Decision {
        if !self.active_on(page) {
            return Decision::Allow;
        }
        let engine = self.engine.read().expect("shield lock poisoned");
        magpie_shield::check(
            &engine,
            url.as_str(),
            page.as_str(),
            resource.kind(),
            method,
        )
    }

    pub fn blocks(&self, url: &Url, page: &Url, resource: Resource) -> bool {
        !matches!(self.decide(url, page, resource, "get"), Decision::Allow)
    }

    pub fn page_cosmetics(&self, frame: Frame) -> PageCosmetics {
        if !self.active_on(frame.page) {
            return PageCosmetics::default();
        }
        let engine = self.engine.read().expect("shield lock poisoned");
        magpie_shield::page_cosmetics(&engine, frame.url.as_str())
    }

    pub fn page_selectors(&self, page: &Url) -> Vec<String> {
        if !self.active_on(page) || captcha::exempt(page.as_str()) {
            return Vec::new();
        }
        let engine = self.engine.read().expect("shield lock poisoned");
        engine
            .url_cosmetic_resources(page.as_str())
            .hide_selectors
            .into_iter()
            .collect()
    }

    pub fn class_id_selectors(
        &self,
        frame: Frame,
        classes: &HashSet<String>,
        ids: &HashSet<String>,
    ) -> Vec<String> {
        if !self.active_on(frame.page) {
            return Vec::new();
        }
        let engine = self.engine.read().expect("shield lock poisoned");
        magpie_shield::class_id_selectors(&engine, frame.url.as_str(), classes, ids)
    }
}
