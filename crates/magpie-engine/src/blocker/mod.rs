pub use magpie_shield::captcha;
mod boost;
mod counts;
mod custom;
mod list;
mod protection;
pub mod snapshot;

use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    sync::{
        Arc, RwLock, RwLockReadGuard, RwLockWriteGuard,
        atomic::{AtomicBool, Ordering},
    },
};

use magpie_shield::{Blocker, host::within};
use url::Url;

use crate::telemetry::BlockCategory;
pub use boost::{BoostError, Font, SiteBoost, SiteBoosts};
pub use counts::{BlockOutcome, BlockedCounts, BlockedRequest, Breakdown};
pub use custom::{CustomFilters, CustomSubscription};
pub use list::filter_list;
pub use magpie_shield::{
    Decision, DecodedDataUri, List, PageCosmetics, Popups, ProceduralOrActionFilter, SnapshotError,
    Trust, decode_data_uri, stylesheet,
};
pub use protection::{Preset, Protection};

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
    blocker: Arc<RwLock<Blocker>>,
    paused: RwLock<BTreeSet<String>>,
    enabled: AtomicBool,
    policy: RwLock<protection::Policy>,
    activity: RwLock<counts::Activity>,
    pub boosts: SiteBoosts,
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

fn origin(page: &Url) -> Option<String> {
    if !matches!(page.scheme(), "http" | "https") || page.host_str()?.len() > 255 {
        return None;
    }
    Some(page.origin().ascii_serialization())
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
        Self::from_blocker(Blocker::baseline())
    }
}

impl Shield {
    pub fn new(lists: impl IntoIterator<Item = impl Into<List>>) -> Self {
        Self::from_blocker(Blocker::new(lists))
    }

    fn from_blocker(blocker: Blocker) -> Self {
        Self {
            blocker: Arc::new(RwLock::new(blocker)),
            policy: RwLock::default(),
            activity: RwLock::default(),
            boosts: SiteBoosts::default(),
            paused: RwLock::default(),
            enabled: AtomicBool::new(true),
        }
    }

    pub fn private(&self) -> Self {
        Self {
            blocker: Arc::clone(&self.blocker),
            paused: RwLock::new(self.paused_sites()),
            policy: RwLock::new(self.policy().clone()),
            activity: RwLock::default(),
            boosts: SiteBoosts::default(),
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
        self.paused
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub fn active_on(&self, page: &Url) -> bool {
        self.protection(page) != Protection::default()
    }

    pub fn set_preset(&self, preset: Preset) {
        self.policy
            .write()
            .unwrap_or_else(|error| error.into_inner())
            .preset = preset;
    }

    pub fn set_override(&self, page: &Url, settings: Option<Protection>) -> bool {
        let Some(key) = origin(page) else {
            return false;
        };
        let mut policy = self
            .policy
            .write()
            .unwrap_or_else(|error| error.into_inner());
        match settings {
            Some(settings) => policy.overrides.insert(key, settings) != Some(settings),
            None => policy.overrides.remove(&key).is_some(),
        }
    }

    fn policy(&self) -> RwLockReadGuard<'_, protection::Policy> {
        self.policy
            .read()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub fn overrides(&self) -> BTreeMap<String, Protection> {
        self.policy().overrides.clone()
    }

    pub fn has_override(&self, page: &Url) -> bool {
        origin(page).is_some_and(|key| self.policy().overrides.contains_key(&key))
    }

    fn reports(&self) -> RwLockReadGuard<'_, counts::Activity> {
        self.activity
            .read()
            .unwrap_or_else(|error| error.into_inner())
    }

    fn reports_mut(&self) -> RwLockWriteGuard<'_, counts::Activity> {
        self.activity
            .write()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub fn clear_activity(&self) {
        *self.reports_mut() = counts::Activity::default();
    }

    pub fn activity(&self) -> BTreeMap<String, BTreeMap<BlockCategory, u64>> {
        self.reports()
            .summaries()
            .map(|(origin, report)| (origin.clone(), report.by_category.clone()))
            .collect()
    }

    pub fn protection(&self, page: &Url) -> Protection {
        if !self.enabled() || self.paused_on(page) {
            return Protection::default();
        }
        self.policy().for_page(page)
    }

    pub fn breakdown(&self, page: &Url) -> Breakdown {
        self.reports().for_page(page).unwrap_or_default()
    }

    pub fn paused_on(&self, page: &Url) -> bool {
        site(page).is_some_and(|site| {
            self.paused
                .read()
                .unwrap_or_else(|error| error.into_inner())
                .iter()
                .any(|paused| within(&site, paused))
        })
    }

    fn blocker(&self) -> RwLockReadGuard<'_, Blocker> {
        self.blocker
            .read()
            .unwrap_or_else(|error| error.into_inner())
    }

    fn blocker_mut(&self) -> RwLockWriteGuard<'_, Blocker> {
        self.blocker
            .write()
            .unwrap_or_else(|error| error.into_inner())
    }

    fn paused_mut(&self) -> RwLockWriteGuard<'_, BTreeSet<String>> {
        self.paused
            .write()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub fn load(&self, snapshot: &[u8]) -> Result<(), SnapshotError> {
        let fresh = Blocker::deserialize(snapshot)?;
        let replaced = std::mem::replace(&mut *self.blocker_mut(), fresh);
        drop(replaced);
        Ok(())
    }

    pub fn decide(&self, url: &Url, page: &Url, resource: Resource, method: &str) -> Decision {
        self.evaluate(url, page, resource, method).decision
    }

    pub fn evaluate(
        &self,
        url: &Url,
        page: &Url,
        resource: Resource,
        method: &str,
    ) -> BlockOutcome {
        let protection = self.protection(page);
        let allowed = BlockOutcome {
            decision: Decision::Allow,
            category: None,
        };
        if !protection.ads && !protection.trackers {
            return allowed;
        }
        let Some(matched) =
            self.blocker()
                .network_match(url.as_str(), page.as_str(), resource.kind(), method)
        else {
            return allowed;
        };
        let category = if matched.tracker {
            BlockCategory::Tracker
        } else {
            counts::classify(resource, url, page)
        };
        let enabled = match category {
            BlockCategory::Tracker => protection.trackers,
            _ => protection.ads,
        };
        if !enabled {
            return allowed;
        }
        self.reports_mut().record(page, url, category, matched.rule);
        BlockOutcome {
            decision: matched.decision,
            category: Some(category),
        }
    }

    pub fn blocks(&self, url: &Url, page: &Url, resource: Resource) -> bool {
        !matches!(self.decide(url, page, resource, "get"), Decision::Allow)
    }

    pub fn blocks_popup(&self, target: &Url, opener: &Url) -> bool {
        self.protection(opener).ads
            && self
                .blocker()
                .blocks_popup(target.as_str(), opener.as_str())
    }

    pub fn page_cosmetics(&self, frame: Frame) -> PageCosmetics {
        let settings = self.protection(frame.page);
        if settings == Protection::default() || captcha::exempt(frame.url.as_str()) {
            return PageCosmetics::default();
        }
        let mut cosmetics = if settings.ads {
            self.blocker().page_cosmetics(frame.url.as_str())
        } else {
            PageCosmetics::default()
        };
        cosmetics
            .css
            .push_str(&stylesheet(&settings.hide_selectors()));
        if frame.url.origin() == frame.page.origin() {
            cosmetics.css.push_str(&self.boosts.css(frame.page));
        }
        cosmetics
    }

    pub fn page_selectors(&self, page: &Url) -> Vec<String> {
        let settings = self.protection(page);
        if settings == Protection::default() || captcha::exempt(page.as_str()) {
            return Vec::new();
        }
        let mut selectors = settings.hide_selectors();
        if settings.ads {
            selectors.extend(self.blocker().hide_selectors(page.as_str()));
        }
        if let Some(boost) = self.boosts.get(page) {
            selectors.extend(boost.hide);
        }
        selectors
    }

    pub fn class_id_selectors(
        &self,
        frame: Frame,
        classes: &HashSet<String>,
        ids: &HashSet<String>,
    ) -> Vec<String> {
        if !self.protection(frame.page).ads {
            return Vec::new();
        }
        self.blocker()
            .class_id_selectors(frame.url.as_str(), classes, ids)
    }
}
