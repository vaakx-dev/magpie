use serde::{Deserialize, Serialize};
use url::{Host, Url};

use crate::{blocker::Resource, telemetry::BlockCategory};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OriginRelation {
    FirstParty,
    ThirdParty,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpacePolicy {
    pub block_autoplay: bool,
    pub block_web_fonts: bool,
    pub block_third_party_frames: bool,
}

fn site_key(url: &Url) -> Option<String> {
    match url.host()? {
        Host::Domain(domain) => Some(
            psl::domain_str(domain)
                .unwrap_or(domain)
                .to_ascii_lowercase(),
        ),
        Host::Ipv4(address) => Some(address.to_string()),
        Host::Ipv6(address) => Some(address.to_string()),
    }
}

impl OriginRelation {
    pub fn between(request: &Url, page: &Url) -> Self {
        match (site_key(request), site_key(page)) {
            (Some(request_site), Some(page_site)) if request_site == page_site => Self::FirstParty,
            _ => Self::ThirdParty,
        }
    }
}

impl SpacePolicy {
    pub const fn strict() -> Self {
        Self {
            block_autoplay: true,
            block_web_fonts: true,
            block_third_party_frames: true,
        }
    }

    pub const fn block_reason(
        &self,
        resource: Resource,
        relation: OriginRelation,
    ) -> Option<BlockCategory> {
        match resource {
            Resource::Font if self.block_web_fonts => Some(BlockCategory::WebFont),
            Resource::Subdocument
                if self.block_third_party_frames
                    && matches!(relation, OriginRelation::ThirdParty) =>
            {
                Some(BlockCategory::ThirdPartyFrame)
            }
            _ => None,
        }
    }

    pub fn block_reason_for_url(
        &self,
        resource: Resource,
        request: &Url,
        page: &Url,
    ) -> Option<BlockCategory> {
        self.block_reason(resource, OriginRelation::between(request, page))
    }

    pub const fn blocks_request(&self, resource: Resource, relation: OriginRelation) -> bool {
        self.block_reason(resource, relation).is_some()
    }

    pub fn blocks_url(&self, resource: Resource, request: &Url, page: &Url) -> bool {
        self.block_reason_for_url(resource, request, page).is_some()
    }
}
