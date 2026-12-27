use super::origin;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use url::Url;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Preset {
    Off,
    Light,
    #[default]
    Strong,
    Aggressive,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Protection {
    pub ads: bool,
    pub trackers: bool,
    pub cookie_banners: bool,
    pub annoyances: bool,
}

impl Preset {
    pub const fn protection(self) -> Protection {
        Protection {
            ads: matches!(self, Self::Strong | Self::Aggressive),
            trackers: !matches!(self, Self::Off),
            cookie_banners: matches!(self, Self::Aggressive),
            annoyances: matches!(self, Self::Aggressive),
        }
    }
}

impl Protection {
    pub(super) fn hide_selectors(self) -> Vec<String> {
        let mut hide = Vec::new();
        if self.cookie_banners {
            hide.extend(include_str!("banners.txt").lines().map(String::from));
        }
        if self.annoyances {
            hide.extend(include_str!("annoyances.txt").lines().map(String::from));
        }
        hide
    }
}

#[derive(Default, Clone)]
pub(super) struct Policy {
    pub preset: Preset,
    pub overrides: BTreeMap<String, Protection>,
}

impl Policy {
    pub fn for_page(&self, page: &Url) -> Protection {
        if !self.overrides.is_empty()
            && let Some(key) = origin(page)
            && let Some(settings) = self.overrides.get(&key)
        {
            return *settings;
        }
        self.preset.protection()
    }
}
