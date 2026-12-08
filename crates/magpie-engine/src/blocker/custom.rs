use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use url::Url;

use crate::file;

const CUSTOM_FILE: &str = "custom-filters.json";
const WEB_SCHEMES: [&str; 2] = ["http", "https"];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomSubscription {
    pub name: String,
    pub url: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomFilters {
    #[serde(default)]
    pub rules: Vec<String>,
    #[serde(default)]
    pub subscriptions: Vec<CustomSubscription>,
}

fn valid_subscription_url(address: &str) -> bool {
    Url::parse(address)
        .ok()
        .is_some_and(|url| WEB_SCHEMES.contains(&url.scheme()) && url.has_host())
}

pub(super) fn subscription_cache_file(url: &str) -> String {
    let digest = Sha256::digest(url.as_bytes());
    let mut hex = String::with_capacity(16);
    for byte in &digest[..8] {
        use std::fmt::Write;
        let _ = write!(hex, "{byte:02x}");
    }
    format!("custom-{hex}.txt")
}

impl CustomFilters {
    pub fn load(folder: &Path) -> io::Result<Self> {
        file::load(&folder.join(CUSTOM_FILE))
    }

    pub fn save(&self, folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        file::save(&folder.join(CUSTOM_FILE), self)
    }

    pub fn add_rule(&mut self, rule: &str) -> bool {
        let trimmed = rule.trim();
        if trimmed.is_empty() || self.rules.iter().any(|existing| existing == trimmed) {
            return false;
        }
        self.rules.push(trimmed.to_owned());
        true
    }

    pub fn remove_rule(&mut self, rule: &str) -> bool {
        let trimmed = rule.trim();
        let before = self.rules.len();
        self.rules.retain(|existing| existing != trimmed);
        self.rules.len() != before
    }

    pub fn add_subscription(&mut self, name: &str, url: &str) -> bool {
        let trimmed_url = url.trim();
        if !valid_subscription_url(trimmed_url) {
            return false;
        }
        if self
            .subscriptions
            .iter()
            .any(|existing| existing.url.eq_ignore_ascii_case(trimmed_url))
        {
            return false;
        }
        let label = match name.trim() {
            "" => trimmed_url.to_owned(),
            non_empty => non_empty.to_owned(),
        };
        self.subscriptions.push(CustomSubscription {
            name: label,
            url: trimmed_url.to_owned(),
            enabled: true,
        });
        true
    }

    pub fn remove_subscription(&mut self, url: &str) -> bool {
        let trimmed = url.trim();
        let before = self.subscriptions.len();
        self.subscriptions
            .retain(|existing| !existing.url.eq_ignore_ascii_case(trimmed));
        self.subscriptions.len() != before
    }

    pub fn rules_text(&self) -> String {
        self.rules
            .iter()
            .map(|rule| rule.trim())
            .filter(|rule| !rule.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn enabled_urls(&self) -> Vec<&str> {
        self.subscriptions
            .iter()
            .filter(|subscription| {
                subscription.enabled && valid_subscription_url(&subscription.url)
            })
            .map(|subscription| subscription.url.as_str())
            .collect()
    }
}
