pub mod captcha;
mod resources;

use std::collections::HashSet;

pub use adblock::cosmetic_filter_cache::ProceduralOrActionFilter;
use adblock::{Engine, FilterSet, lists::ParseOptions, request::Request};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};

pub const BASELINE: &str = include_str!("baseline.txt");

const DATA_URI_PREFIX: &str = "data:";
const BASE64_MARKER: &str = ";base64,";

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

pub fn attach_resources(engine: &mut Engine) {
    engine.use_resources(resources::bundle());
}

pub fn engine(lists: impl IntoIterator<Item = String>) -> Engine {
    let mut filters = FilterSet::new(false);
    for list in lists {
        filters.add_filter_list(list, ParseOptions::default());
    }
    let mut built = Engine::new_with_filter_set(filters);
    attach_resources(&mut built);
    built
}

pub fn baseline_engine() -> Engine {
    engine([BASELINE.to_owned()])
}

pub fn stylesheet(selectors: &[String]) -> String {
    selectors
        .iter()
        .map(|selector| format!("{selector}{{display:none !important}}\n"))
        .collect()
}

pub fn check(engine: &Engine, url: &str, source: &str, kind: &str, method: &str) -> Decision {
    if captcha::exempt(url) {
        return Decision::Allow;
    }
    let Ok(request) = Request::new(url, source, kind, method) else {
        return Decision::Allow;
    };
    let result = engine.check_network_request(&request);
    if let Some(redirect) = result.redirect {
        return Decision::Redirect(redirect);
    }
    match result.should_block() {
        true => Decision::Block,
        false => Decision::Allow,
    }
}

pub fn page_cosmetics(engine: &Engine, page: &str) -> PageCosmetics {
    if captcha::exempt(page) {
        return PageCosmetics::default();
    }
    let resources = engine.url_cosmetic_resources(page);
    let mut css = String::new();
    for selector in resources.hide_selectors {
        css.push_str(&selector);
        css.push_str("{display:none !important}\n");
    }
    let mut procedural = Vec::new();
    for raw in resources.procedural_actions {
        let Ok(filter) = serde_json::from_str::<ProceduralOrActionFilter>(&raw) else {
            continue;
        };
        match filter.as_css() {
            Some((selector, style)) => {
                css.push_str(&selector);
                css.push('{');
                css.push_str(&style);
                css.push_str("}\n");
            }
            None => procedural.push(filter),
        }
    }
    PageCosmetics {
        css,
        script: resources.injected_script,
        procedural,
        generichide: resources.generichide,
    }
}

pub fn class_id_selectors(
    engine: &Engine,
    page: &str,
    classes: &HashSet<String>,
    ids: &HashSet<String>,
) -> Vec<String> {
    if captcha::exempt(page) {
        return Vec::new();
    }
    let resources = engine.url_cosmetic_resources(page);
    match resources.generichide {
        true => Vec::new(),
        false => engine.hidden_class_id_selectors(classes, ids, &resources.exceptions),
    }
}

pub fn class_id_css(
    engine: &Engine,
    page: &str,
    classes: &HashSet<String>,
    ids: &HashSet<String>,
) -> String {
    stylesheet(&class_id_selectors(engine, page, classes, ids))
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
