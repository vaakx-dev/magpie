use std::{borrow::Cow, collections::BTreeSet, path::PathBuf, time::Duration};

use url::{Url, form_urlencoded};

use super::{Choosable, Language, Switch};

const QUERY: &str = "%s";
const MINUTE_SECS: u64 = 60;
const HOUR_SECS: u64 = 60 * 60;
const DEFAULT_HOME_PAGE: &str = "https://duckduckgo.com/";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Engine {
    #[default]
    DuckDuckGo,
    Google,
    Brave,
    Bing,
    Kagi,
    Custom,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Search {
    pub engine: Engine,
    pub custom: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Startup {
    #[default]
    Restore,
    HomePage,
    NewTab,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArchiveAfter {
    Off,
    #[default]
    TwelveHours,
    OneDay,
    OneWeek,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SleepAfter {
    Off,
    FiveMinutes,
    FifteenMinutes,
    #[default]
    ThirtyMinutes,
    OneHour,
    TwoHours,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hibernation {
    pub enabled: Switch,
    pub after: SleepAfter,
    pub never_sleep: BTreeSet<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Downloads {
    pub folder: Option<PathBuf>,
    pub ask: Switch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct General {
    pub language: Language,
    pub search: Search,
    pub startup: Startup,
    pub home_page: String,
    pub quick_window: Switch,
    pub auto_pip: Switch,
    pub archive_after: ArchiveAfter,
    pub hibernation: Hibernation,
    pub downloads: Downloads,
}

impl Choosable for Engine {
    const ALL: &'static [Self] = &[
        Self::DuckDuckGo,
        Self::Google,
        Self::Brave,
        Self::Bing,
        Self::Kagi,
        Self::Custom,
    ];

    fn label(self) -> Cow<'static, str> {
        Cow::Borrowed(match self {
            Self::DuckDuckGo => "DuckDuckGo",
            Self::Google => "Google",
            Self::Brave => "Brave",
            Self::Bing => "Bing",
            Self::Kagi => "Kagi",
            Self::Custom => "Custom",
        })
    }
}

impl Choosable for Startup {
    const ALL: &'static [Self] = &[Self::Restore, Self::HomePage, Self::NewTab];

    fn label(self) -> Cow<'static, str> {
        Cow::Borrowed(match self {
            Self::Restore => "Restore session",
            Self::HomePage => "Home page",
            Self::NewTab => "New tab",
        })
    }
}

impl Choosable for ArchiveAfter {
    const ALL: &'static [Self] = &[Self::Off, Self::TwelveHours, Self::OneDay, Self::OneWeek];

    fn label(self) -> Cow<'static, str> {
        Cow::Borrowed(match self {
            Self::Off => "Off",
            Self::TwelveHours => "12 hours",
            Self::OneDay => "24 hours",
            Self::OneWeek => "7 days",
        })
    }
}

impl Choosable for SleepAfter {
    const ALL: &'static [Self] = &[
        Self::Off,
        Self::FiveMinutes,
        Self::FifteenMinutes,
        Self::ThirtyMinutes,
        Self::OneHour,
        Self::TwoHours,
    ];

    fn label(self) -> Cow<'static, str> {
        Cow::Borrowed(match self {
            Self::Off => "Off",
            Self::FiveMinutes => "5 minutes",
            Self::FifteenMinutes => "15 minutes",
            Self::ThirtyMinutes => "30 minutes",
            Self::OneHour => "1 hour",
            Self::TwoHours => "2 hours",
        })
    }
}

impl Engine {
    fn template(self) -> Option<&'static str> {
        match self {
            Self::DuckDuckGo => Some("https://duckduckgo.com/?q=%s"),
            Self::Google => Some("https://www.google.com/search?q=%s"),
            Self::Brave => Some("https://search.brave.com/search?q=%s"),
            Self::Bing => Some("https://www.bing.com/search?q=%s"),
            Self::Kagi => Some("https://kagi.com/search?q=%s"),
            Self::Custom => None,
        }
    }
}

fn fill(template: &str, query: &str) -> Option<Url> {
    let terms: String = form_urlencoded::byte_serialize(query.as_bytes()).collect();
    let url = Url::parse(&template.replace(QUERY, &terms)).ok()?;
    let web = matches!(url.scheme(), "http" | "https");
    (template.contains(QUERY) && web).then_some(url)
}

impl Search {
    pub fn custom_valid(&self) -> bool {
        fill(&self.custom, "").is_some()
    }

    pub fn url(&self, query: &str) -> Url {
        let template = self.engine.template().unwrap_or(&self.custom);
        fill(template, query)
            .or_else(|| fill(Engine::default().template()?, query))
            .expect("the built-in search templates are valid")
    }
}

impl ArchiveAfter {
    pub fn idle(self) -> Option<Duration> {
        let hours = match self {
            Self::Off => return None,
            Self::TwelveHours => 12,
            Self::OneDay => 24,
            Self::OneWeek => 7 * 24,
        };
        Some(Duration::from_secs(hours * HOUR_SECS))
    }
}

impl SleepAfter {
    pub fn idle(self) -> Option<Duration> {
        let secs = match self {
            Self::Off => return None,
            Self::FiveMinutes => 5 * MINUTE_SECS,
            Self::FifteenMinutes => 15 * MINUTE_SECS,
            Self::ThirtyMinutes => 30 * MINUTE_SECS,
            Self::OneHour => HOUR_SECS,
            Self::TwoHours => 2 * HOUR_SECS,
        };
        Some(Duration::from_secs(secs))
    }
}

pub fn normalize_site(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let host = Url::parse(trimmed)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_else(|| {
            trimmed
                .split('/')
                .next()
                .unwrap_or_default()
                .split(':')
                .next()
                .unwrap_or_default()
                .to_owned()
        });
    let clean = host
        .trim()
        .trim_start_matches("www.")
        .trim_matches('.')
        .to_ascii_lowercase();
    (!clean.is_empty() && !clean.contains(char::is_whitespace)).then_some(clean)
}

impl Default for Hibernation {
    fn default() -> Self {
        Self {
            enabled: Switch::On,
            after: SleepAfter::default(),
            never_sleep: BTreeSet::new(),
        }
    }
}

impl Hibernation {
    pub fn idle_for(&self, host: Option<&str>) -> Option<Duration> {
        if !self.enabled.on() {
            return None;
        }
        if let Some(host) = host.and_then(normalize_site)
            && self
                .never_sleep
                .iter()
                .any(|site| host == *site || host.ends_with(&format!(".{site}")))
        {
            return None;
        }
        self.after.idle()
    }

    pub fn add_never_sleep(&mut self, raw: &str) {
        if let Some(site) = normalize_site(raw) {
            self.never_sleep.insert(site);
        }
    }

    pub fn remove_never_sleep(&mut self, raw: &str) {
        if let Some(site) = normalize_site(raw) {
            self.never_sleep.remove(&site);
        }
    }
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: Language::default(),
            search: Search::default(),
            startup: Startup::default(),
            home_page: DEFAULT_HOME_PAGE.to_owned(),
            quick_window: Switch::Off,
            auto_pip: Switch::Off,
            archive_after: ArchiveAfter::default(),
            hibernation: Hibernation::default(),
            downloads: Downloads::default(),
        }
    }
}
