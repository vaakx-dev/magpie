use std::collections::BTreeMap;

use magpie_shield::Decision;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::{telemetry::BlockCategory, web_engine::OriginRelation};

use super::Resource;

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
