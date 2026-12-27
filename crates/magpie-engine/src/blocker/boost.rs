use std::{
    collections::{BTreeMap, VecDeque},
    sync::RwLock,
};

use serde::{Deserialize, Serialize};
use url::Url;

use super::{origin, stylesheet};

const MAX_SITES: usize = 128;
const MAX_SELECTORS: usize = 64;
const MAX_SELECTOR_BYTES: usize = 256;
const MAX_JSON_BYTES: usize = 3 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Font {
    Serif,
    SansSerif,
    Monospace,
    SystemUi,
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SiteBoost {
    pub hide: Vec<String>,
    pub font: Option<Font>,
    pub zoom_percent: Option<u16>,
    pub tint_rgb: Option<[u8; 3]>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BoostError {
    InvalidOrigin,
    InvalidSelector,
    InvalidZoom,
    Capacity,
    InvalidJson,
}

fn compound(mut text: &str) -> bool {
    let mut first = true;
    while !text.is_empty() {
        if let Some(rest) = text.strip_prefix(['.', '#']) {
            text = rest;
        } else if !first {
            return false;
        }
        if !text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
            return false;
        }
        text =
            text.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'));
        first = false;
    }
    !first
}

fn safe_selector(selector: &str) -> bool {
    if selector.len() > MAX_SELECTOR_BYTES || selector.trim() != selector {
        return false;
    }
    let mut depth = 0;
    for group in selector.split('>') {
        let group = group.trim_matches(' ');
        if group.is_empty() {
            return false;
        }
        for part in group.split(' ') {
            depth += 1;
            if depth > 12 || !compound(part) {
                return false;
            }
        }
    }
    true
}

impl SiteBoost {
    fn validate(&self) -> Result<(), BoostError> {
        if self.hide.len() > MAX_SELECTORS {
            return Err(BoostError::Capacity);
        }
        if self.hide.iter().any(|selector| !safe_selector(selector)) {
            return Err(BoostError::InvalidSelector);
        }
        if self
            .zoom_percent
            .is_some_and(|zoom| !(50..=300).contains(&zoom))
        {
            return Err(BoostError::InvalidZoom);
        }
        Ok(())
    }

    fn css(&self) -> String {
        let mut css = stylesheet(&self.hide);
        if let Some(font) = self.font {
            let family = match font {
                Font::Serif => "serif",
                Font::SansSerif => "sans-serif",
                Font::Monospace => "monospace",
                Font::SystemUi => "system-ui",
            };
            css.push_str(&format!("body,body *{{font-family:{family} !important}}\n"));
        }
        if let Some(zoom) = self.zoom_percent {
            css.push_str(&format!(":root{{zoom:{zoom}% !important}}\n"));
        }
        if let Some([red, green, blue]) = self.tint_rgb {
            css.push_str(&format!(
                ":root{{background-color:rgb({red} {green} {blue}) !important}}\n"
            ));
        }
        css
    }
}

#[derive(Default)]
struct Sites {
    active: BTreeMap<String, SiteBoost>,
    previous: VecDeque<(String, Option<SiteBoost>)>,
}

impl Sites {
    fn apply(
        &mut self,
        key: &str,
        next: Option<SiteBoost>,
    ) -> Result<Option<SiteBoost>, BoostError> {
        if next.is_some() && self.active.len() >= MAX_SITES && !self.active.contains_key(key) {
            return Err(BoostError::Capacity);
        }
        Ok(match next {
            Some(boost) => self.active.insert(key.to_owned(), boost),
            None => self.active.remove(key),
        })
    }

    fn replace(&mut self, key: String, next: Option<SiteBoost>) -> Result<(), BoostError> {
        if next.as_ref() == self.active.get(&key) {
            return Ok(());
        }
        let previous = self.apply(&key, next)?;
        self.previous.push_front((key, previous));
        self.previous.truncate(MAX_SITES);
        Ok(())
    }
}

#[derive(Default)]
pub struct SiteBoosts(RwLock<Sites>);

impl SiteBoosts {
    pub fn get(&self, page: &Url) -> Option<SiteBoost> {
        self.0
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .active
            .get(&origin(page)?)
            .cloned()
    }

    pub(super) fn css(&self, page: &Url) -> String {
        self.get(page).map_or_else(String::new, |boost| boost.css())
    }

    pub fn zap(&self, page: &Url, selector: &str) -> Result<bool, BoostError> {
        let key = origin(page).ok_or(BoostError::InvalidOrigin)?;
        if !safe_selector(selector) {
            return Err(BoostError::InvalidSelector);
        }
        let mut sites = self.0.write().unwrap_or_else(|error| error.into_inner());
        let mut boost = sites.active.get(&key).cloned().unwrap_or_default();
        if boost.hide.iter().any(|existing| existing == selector) {
            return Ok(false);
        }
        if boost.hide.len() >= MAX_SELECTORS {
            return Err(BoostError::Capacity);
        }
        boost.hide.push(selector.to_owned());
        sites.replace(key, Some(boost))?;
        Ok(true)
    }

    pub fn restore(&self, page: &Url, boost: SiteBoost) -> Result<(), BoostError> {
        let key = origin(page).ok_or(BoostError::InvalidOrigin)?;
        boost.validate()?;
        let next = (boost != SiteBoost::default()).then_some(boost);
        self.0
            .write()
            .unwrap_or_else(|error| error.into_inner())
            .replace(key, next)
    }

    pub fn reset(&self, page: &Url) -> Result<(), BoostError> {
        self.restore(page, SiteBoost::default())
    }

    pub fn undo(&self, page: &Url) -> Result<bool, BoostError> {
        let key = origin(page).ok_or(BoostError::InvalidOrigin)?;
        let mut sites = self.0.write().unwrap_or_else(|error| error.into_inner());
        let Some((index, (_, previous))) = sites
            .previous
            .iter()
            .enumerate()
            .find(|(_, (origin, _))| *origin == key)
        else {
            return Ok(false);
        };
        let previous = previous.clone();
        sites.apply(&key, previous)?;
        sites.previous.remove(index);
        Ok(true)
    }

    pub fn to_json(&self) -> Result<String, BoostError> {
        let sites = self.0.read().unwrap_or_else(|error| error.into_inner());
        serde_json::to_string(&sites.active).map_err(|_| BoostError::InvalidJson)
    }

    pub fn from_json(json: &str) -> Result<Self, BoostError> {
        if json.len() > MAX_JSON_BYTES {
            return Err(BoostError::Capacity);
        }
        let active: BTreeMap<String, SiteBoost> =
            serde_json::from_str(json).map_err(|_| BoostError::InvalidJson)?;
        if active.len() > MAX_SITES {
            return Err(BoostError::Capacity);
        }
        for (key, boost) in &active {
            let page = Url::parse(key).map_err(|_| BoostError::InvalidOrigin)?;
            if origin(&page).as_ref() != Some(key) {
                return Err(BoostError::InvalidOrigin);
            }
            boost.validate()?;
        }
        Ok(Self(RwLock::new(Sites {
            active,
            ..Sites::default()
        })))
    }
}
