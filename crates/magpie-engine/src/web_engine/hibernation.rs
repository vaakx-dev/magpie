use serde::{Deserialize, Serialize};
use url::Url;

use super::{ImageFormat, SpacePolicy, TabState};

pub const DEFAULT_SOFT_SLEEP_AFTER_SECS: u64 = 30 * 60;
pub const DEFAULT_HIBERNATE_AFTER_SECS: u64 = 2 * 60 * 60;
pub const DEFAULT_MAX_ACTIVE_RENDERERS: u32 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HibernationPolicy {
    pub soft_sleep_after_secs: u64,
    pub hibernate_after_secs: u64,
    pub max_active_renderers: u32,
}

impl Default for HibernationPolicy {
    fn default() -> Self {
        Self {
            soft_sleep_after_secs: DEFAULT_SOFT_SLEEP_AFTER_SECS,
            hibernate_after_secs: DEFAULT_HIBERNATE_AFTER_SECS,
            max_active_renderers: DEFAULT_MAX_ACTIVE_RENDERERS,
        }
    }
}

impl HibernationPolicy {
    pub const fn target_state(&self, idle_secs: u64) -> TabState {
        if idle_secs >= self.hibernate_after_secs {
            TabState::Hibernated
        } else if idle_secs >= self.soft_sleep_after_secs {
            TabState::Suspended
        } else {
            TabState::Active
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ScrollOffset {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormField {
    pub selector: String,
    pub name: Option<String>,
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormState {
    pub fields: Vec<FormField>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Thumbnail {
    pub format: ImageFormat,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HibernationSnapshot {
    pub url: Url,
    pub title: String,
    pub scroll: ScrollOffset,
    pub form: FormState,
    pub thumbnail: Option<Thumbnail>,
    pub policy: SpacePolicy,
}

impl FormState {
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }
}
