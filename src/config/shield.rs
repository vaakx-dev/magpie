use std::collections::BTreeMap;

use super::Choosable;
use magpie_engine::{
    blocker::{Preset, Protection, Shield},
    telemetry::BlockCategory,
};
use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ShieldSite {
    preset: Option<Preset>,
    blocked: String,
}

fn preset(settings: Protection) -> Option<Preset> {
    Preset::ALL
        .iter()
        .copied()
        .find(|level| level.protection() == settings)
}

pub fn breakdown(counts: &BTreeMap<BlockCategory, u64>) -> String {
    counts
        .iter()
        .map(|(category, count)| {
            let label = match category {
                BlockCategory::Ad => "Ads",
                BlockCategory::Tracker => "Trackers",
                BlockCategory::Autoplay => "Autoplay",
                BlockCategory::WebFont => "Fonts",
                BlockCategory::ThirdPartyFrame => "Frames",
                BlockCategory::Popup => "Popups",
                BlockCategory::Speculation => "Preloads",
            };
            format!("{label}: {count}")
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

pub fn sites(shield: &Shield) -> BTreeMap<String, ShieldSite> {
    let mut sites = BTreeMap::<String, ShieldSite>::new();
    for (origin, settings) in shield.overrides() {
        sites.entry(origin).or_default().preset = preset(settings);
    }
    for (origin, counts) in shield.activity() {
        sites.entry(origin).or_default().blocked = breakdown(&counts);
    }
    sites
}
