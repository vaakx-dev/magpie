use std::collections::{BTreeMap, VecDeque};

use magpie_shield::Decision;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::{telemetry::BlockCategory, web_engine::OriginRelation};

use super::{Resource, origin};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockOutcome {
    pub decision: Decision,
    pub category: Option<BlockCategory>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockedCounts {
    total: u64,
    by_category: BTreeMap<BlockCategory, u64>,
    by_site: BTreeMap<String, u64>,
}

pub(super) fn classify(resource: Resource, url: &Url, page: &Url) -> BlockCategory {
    match resource {
        Resource::Ping => BlockCategory::Tracker,
        Resource::Font => BlockCategory::WebFont,
        Resource::Subdocument
            if matches!(
                OriginRelation::between(url, page),
                OriginRelation::ThirdParty
            ) =>
        {
            BlockCategory::ThirdPartyFrame
        }
        _ => BlockCategory::Ad,
    }
}

impl BlockOutcome {
    pub fn blocked(&self) -> bool {
        !matches!(self.decision, Decision::Allow)
    }
}

impl BlockedCounts {
    pub fn record(&mut self, site: Option<&str>, category: BlockCategory) {
        self.total = self.total.saturating_add(1);
        let category_count = self.by_category.entry(category).or_insert(0);
        *category_count = category_count.saturating_add(1);
        if let Some(site) = site.map(str::trim).filter(|site| !site.is_empty()) {
            let site_count = self.by_site.entry(site.to_owned()).or_insert(0);
            *site_count = site_count.saturating_add(1);
        }
    }

    pub const fn total(&self) -> u64 {
        self.total
    }

    pub fn for_site(&self, site: &str) -> u64 {
        self.by_site.get(site).copied().unwrap_or(0)
    }

    pub fn for_category(&self, category: BlockCategory) -> u64 {
        self.by_category.get(&category).copied().unwrap_or(0)
    }

    pub fn by_category(&self) -> &BTreeMap<BlockCategory, u64> {
        &self.by_category
    }

    pub fn by_site(&self) -> &BTreeMap<String, u64> {
        &self.by_site
    }

    pub fn reset_site(&mut self, site: &str) {
        self.by_site.remove(site);
    }

    pub fn reset(&mut self) {
        self.total = 0;
        self.by_category.clear();
        self.by_site.clear();
    }
}

const MAX_ORIGINS: usize = 128;
const MAX_RECENT: usize = 24;
const MAX_RULE_CHARS: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BlockedRequest {
    pub category: BlockCategory,
    pub domain: String,
    pub rule: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Breakdown {
    pub total: u64,
    pub by_category: BTreeMap<BlockCategory, u64>,
    pub recent: VecDeque<BlockedRequest>,
}

#[derive(Default)]
pub(super) struct Activity(VecDeque<(String, Breakdown)>);

impl Activity {
    pub fn summaries(&self) -> impl Iterator<Item = (&String, &Breakdown)> {
        self.0.iter().map(|(origin, report)| (origin, report))
    }

    pub fn for_page(&self, page: &Url) -> Option<Breakdown> {
        let key = origin(page)?;
        self.0
            .iter()
            .find(|(site, _)| *site == key)
            .map(|(_, report)| report.clone())
    }

    pub fn record(&mut self, page: &Url, url: &Url, category: BlockCategory, rule: Option<String>) {
        let (Some(key), Some(domain)) = (origin(page), url.host_str()) else {
            return;
        };
        let mut report = self
            .0
            .iter()
            .position(|(site, _)| *site == key)
            .and_then(|index| self.0.remove(index))
            .map(|(_, report)| report)
            .unwrap_or_default();
        report.total = report.total.saturating_add(1);
        let count = report.by_category.entry(category).or_default();
        *count = count.saturating_add(1);
        report.recent.push_front(BlockedRequest {
            category,
            domain: domain.chars().take(255).collect(),
            rule: rule.map(|text| text.chars().take(MAX_RULE_CHARS).collect()),
        });
        report.recent.truncate(MAX_RECENT);
        self.0.push_front((key, report));
        self.0.truncate(MAX_ORIGINS);
    }
}
