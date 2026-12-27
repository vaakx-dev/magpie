use serde::Serialize;
use url::Url;

use crate::storage::session::{Tab, TabId};

#[derive(Serialize)]
pub(super) struct Shortcut<'a> {
    id: TabId,
    url: &'a str,
    title: &'a str,
    host: String,
}

pub(super) fn host(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_owned))
        .unwrap_or_else(|| url.to_owned())
}

pub(super) fn shortcuts(tabs: &[Tab]) -> Vec<Shortcut<'_>> {
    tabs.iter()
        .map(|tab| Shortcut {
            id: tab.id,
            url: tab.root_url(),
            title: tab.title(),
            host: host(tab.root_url()),
        })
        .collect()
}
