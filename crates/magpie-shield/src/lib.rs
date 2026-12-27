pub mod captcha;
pub mod host;
mod popup;
mod resources;
mod snapshot;

use std::collections::HashSet;

pub use adblock::cosmetic_filter_cache::ProceduralOrActionFilter;
use adblock::{
    Engine, FilterSet,
    cosmetic_filter_cache::UrlSpecificResources,
    lists::{ParseOptions, RuleTypes},
    request::Request,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
pub use popup::Popups;
use serde::{Deserialize, Serialize};
pub use snapshot::SnapshotError;

pub const BASELINE: &str = include_str!("baseline.txt");
pub const TRACKERS: &str = include_str!("trackers.txt");
const OWN: &str = include_str!("own.txt");

const DATA_URI_PREFIX: &str = "data:";
const BASE64_MARKER: &str = ";base64,";
const HIDDEN: &str = "display:none !important";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Block,
    Redirect(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedDataUri {
    pub mime: String,
    pub body: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    Untrusted,
    Trusted,
}

pub struct List {
    pub text: String,
    pub trust: Trust,
}

impl From<String> for List {
    fn from(text: String) -> Self {
        Self {
            text,
            trust: Trust::Untrusted,
        }
    }
}

impl List {
    fn options(&self) -> ParseOptions {
        match self.trust {
            Trust::Trusted => ParseOptions {
                permissions: resources::TRUSTED,
                ..ParseOptions::default()
            },
            Trust::Untrusted => ParseOptions::default(),
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct PageCosmetics {
    pub css: String,
    pub script: String,
    pub procedural: Vec<ProceduralOrActionFilter>,
    pub generichide: bool,
}

impl PageCosmetics {
    pub fn is_empty(&self) -> bool {
        self.css.is_empty() && self.script.is_empty() && self.procedural.is_empty()
    }
}

pub struct Blocker {
    engine: Engine,
    trackers: Engine,
    popups: Popups,
}

fn with_resources(mut engine: Engine) -> Engine {
    engine.use_resources(resources::bundle());
    engine
}

fn css_rule(selector: &str, style: &str) -> String {
    format!("{selector}{{{style}}}\n")
}

pub fn stylesheet(selectors: &[String]) -> String {
    selectors
        .iter()
        .map(|selector| css_rule(selector, HIDDEN))
        .collect()
}

fn isolated(script: String) -> String {
    match script.is_empty() {
        true => script,
        false => format!(
            "(() => {{
{script}}})();
"
        ),
    }
}

pub struct NetworkMatch {
    pub decision: Decision,
    pub tracker: bool,
    pub rule: Option<String>,
}

fn deserialize_engine(bytes: &[u8]) -> Result<Engine, SnapshotError> {
    let mut engine = Engine::default();
    engine.deserialize(bytes).map_err(SnapshotError::Engine)?;
    Ok(engine)
}

impl Blocker {
    pub fn new(lists: impl IntoIterator<Item = impl Into<List>>) -> Self {
        Self::with_trackers(lists.into_iter().map(Into::into).collect(), Vec::new())
    }

    pub fn with_trackers(mut lists: Vec<List>, privacy: Vec<List>) -> Self {
        let mut trackers = FilterSet::new(true);
        for list in &privacy {
            let mut options = list.options();
            options.rule_types = RuleTypes::NetworkOnly;
            trackers.add_filter_list(list.text.clone(), options);
        }
        lists.extend(privacy);
        let own = List::from(OWN.to_owned());
        lists.push(own);
        let popups = Popups::extract(lists.iter().map(|list| list.text.as_str()));
        let mut filters = FilterSet::new(true);
        for list in lists {
            let options = list.options();
            filters.add_filter_list(list.text, options);
        }
        Self {
            engine: with_resources(Engine::new_with_filter_set(filters)),
            trackers: Engine::new_with_filter_set(trackers),
            popups,
        }
    }

    pub fn baseline() -> Self {
        Self::with_trackers(
            vec![BASELINE.to_owned().into()],
            vec![TRACKERS.to_owned().into()],
        )
    }

    pub fn serialize(&self) -> Vec<u8> {
        snapshot::join(
            self.popups.source(),
            &self.engine.serialize(),
            &self.trackers.serialize(),
        )
    }

    pub fn deserialize(snapshot: &[u8]) -> Result<Self, SnapshotError> {
        let (popups, serialized, trackers) = snapshot::split(snapshot)?;
        Ok(Self {
            engine: with_resources(deserialize_engine(serialized)?),
            trackers: deserialize_engine(trackers)?,
            popups: Popups::parse(popups),
        })
    }

    pub fn check(&self, url: &str, source: &str, kind: &str, method: &str) -> Decision {
        self.network_match(url, source, kind, method)
            .map_or(Decision::Allow, |matched| matched.decision)
    }

    pub fn network_match(
        &self,
        url: &str,
        source: &str,
        kind: &str,
        method: &str,
    ) -> Option<NetworkMatch> {
        if captcha::exempt(url) {
            return None;
        }
        let request = Request::new(url, source, kind, method).ok()?;
        let result = self.engine.check_network_request(&request);
        let decision = if let Some(redirect) = result.redirect {
            Decision::Redirect(redirect)
        } else if result.should_block() {
            Decision::Block
        } else {
            return None;
        };
        let privacy = self.trackers.check_network_request(&request);
        let tracker = privacy.should_block();
        let filter = if tracker {
            privacy.filter
        } else {
            result.filter
        };
        Some(NetworkMatch {
            decision,
            tracker,
            rule: filter.and_then(|rule| rule.raw_line),
        })
    }

    pub fn blocks_popup(&self, target: &str, opener: &str) -> bool {
        self.popups.blocks(target, opener)
    }

    fn cosmetic_resources(&self, page: &str) -> Option<UrlSpecificResources> {
        (!captcha::exempt(page)).then(|| self.engine.url_cosmetic_resources(page))
    }

    pub fn hide_selectors(&self, page: &str) -> Vec<String> {
        self.cosmetic_resources(page)
            .map(|resources| resources.hide_selectors.into_iter().collect())
            .unwrap_or_default()
    }

    pub fn page_cosmetics(&self, page: &str) -> PageCosmetics {
        let Some(resources) = self.cosmetic_resources(page) else {
            return PageCosmetics::default();
        };
        let mut css: String = resources
            .hide_selectors
            .iter()
            .map(|selector| css_rule(selector, HIDDEN))
            .collect();
        let mut procedural = Vec::new();
        let filters = resources
            .procedural_actions
            .iter()
            .filter_map(|raw| serde_json::from_str::<ProceduralOrActionFilter>(raw).ok());
        for filter in filters {
            match filter.as_css() {
                Some((selector, style)) => css.push_str(&css_rule(&selector, &style)),
                None => procedural.push(filter),
            }
        }
        PageCosmetics {
            css,
            script: isolated(resources.injected_script),
            procedural,
            generichide: resources.generichide,
        }
    }

    pub fn class_id_selectors(
        &self,
        page: &str,
        classes: &HashSet<String>,
        ids: &HashSet<String>,
    ) -> Vec<String> {
        match self.cosmetic_resources(page) {
            Some(resources) if !resources.generichide => {
                self.engine
                    .hidden_class_id_selectors(classes, ids, &resources.exceptions)
            }
            _ => Vec::new(),
        }
    }

    pub fn class_id_css(
        &self,
        page: &str,
        classes: &HashSet<String>,
        ids: &HashSet<String>,
    ) -> String {
        stylesheet(&self.class_id_selectors(page, classes, ids))
    }
}

pub fn decode_data_uri(uri: &str) -> Option<DecodedDataUri> {
    let rest = uri.strip_prefix(DATA_URI_PREFIX)?;
    let (mime, payload) = rest.split_once(BASE64_MARKER)?;
    let body = STANDARD.decode(payload).ok()?;
    Some(DecodedDataUri {
        mime: mime.to_owned(),
        body,
    })
}
