use std::collections::BTreeMap;

use url::Url;

use crate::{blocker::Resource, telemetry::BlockCategory};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestInfo {
    pub url: Url,
    pub page: Url,
    pub resource: Resource,
    pub method: String,
    pub headers: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InterceptDecision {
    Allow,
    Block(BlockCategory),
    Redirect(Url),
    Fulfill {
        status: u16,
        mime: String,
        body: Vec<u8>,
    },
}

pub trait RequestInterceptor: Send + Sync {
    fn intercept(&self, request: &RequestInfo) -> InterceptDecision;
}
