mod legacy;

use std::{collections::BTreeSet, fmt};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{blocker::CustomFilters, import::BookmarkItem};

pub const BACKUP_APP: &str = "magpie";
pub const BACKUP_FORMAT: u32 = 2;

const BYTE_ORDER_MARK: char = '\u{feff}';

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupPlatform {
    Windows,
    Android,
    #[default]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupSpace {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    #[serde(default)]
    pub private: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupFavorite {
    pub title: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortableSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_engine: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shield_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub https_only: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strip_tracking: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub global_privacy_control: Option<bool>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub paused_sites: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub focus_rules: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sponsorblock: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrossPlatformBackup {
    pub app: String,
    pub format: u32,
    #[serde(default)]
    pub source_platform: BackupPlatform,
    #[serde(default)]
    pub spaces: Vec<BackupSpace>,
    #[serde(default)]
    pub favorites: Vec<BackupFavorite>,
    #[serde(default)]
    pub bookmarks: Vec<BookmarkItem>,
    #[serde(default)]
    pub settings: PortableSettings,
    #[serde(default)]
    pub custom_filters: CustomFilters,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform_data: Option<Value>,
}

#[derive(Debug)]
pub enum BackupError {
    Unreadable(serde_json::Error),
    NotMagpie,
    NewerFormat(u32),
    UnsupportedLegacy,
}

impl fmt::Display for BackupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(error) => {
                write!(formatter, "This file isn't a readable backup: {error}")
            }
            Self::NotMagpie => formatter.write_str("This file isn't a Magpie backup"),
            Self::NewerFormat(format) => write!(
                formatter,
                "This backup is from a newer Magpie (format {format}). Update Magpie to restore it"
            ),
            Self::UnsupportedLegacy => {
                formatter.write_str("This legacy Magpie backup format isn't recognized")
            }
        }
    }
}

impl std::error::Error for BackupError {}

impl CrossPlatformBackup {
    pub fn new(source_platform: BackupPlatform) -> Self {
        Self {
            app: BACKUP_APP.to_owned(),
            format: BACKUP_FORMAT,
            source_platform,
            spaces: Vec::new(),
            favorites: Vec::new(),
            bookmarks: Vec::new(),
            settings: PortableSettings::default(),
            custom_filters: CustomFilters::default(),
            platform_data: None,
        }
    }

    pub fn parse(json: &str) -> Result<Self, BackupError> {
        let text = json.strip_prefix(BYTE_ORDER_MARK).unwrap_or(json);
        let value: Value = serde_json::from_str(text).map_err(BackupError::Unreadable)?;
        let Some(root) = value.as_object() else {
            return Err(BackupError::NotMagpie);
        };
        if root.get("app").and_then(Value::as_str) != Some(BACKUP_APP) {
            return Err(BackupError::NotMagpie);
        }
        let format = root
            .get("format")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .ok_or(BackupError::NotMagpie)?;
        if format > BACKUP_FORMAT {
            return Err(BackupError::NewerFormat(format));
        }
        if format == 1 {
            return legacy::parse_v1(root);
        }
        serde_json::from_value(value).map_err(BackupError::Unreadable)
    }

    pub fn to_json_pretty(&self) -> Result<String, BackupError> {
        serde_json::to_string_pretty(self).map_err(BackupError::Unreadable)
    }
}
