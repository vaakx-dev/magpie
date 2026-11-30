use std::{
    fs, io,
    path::Path,
    thread,
    time::{Duration, SystemTime},
};

use ureq::Agent;

use crate::file;

pub(super) type Source = (&'static str, &'static str);

pub(super) const SUBSCRIPTIONS: [Source; 8] = [
    ("easylist.txt", "https://easylist.to/easylist/easylist.txt"),
    (
        "easyprivacy.txt",
        "https://easylist.to/easylist/easyprivacy.txt",
    ),
    (
        "ublock-filters.min.txt",
        "https://ublockorigin.github.io/uAssets/filters/filters.min.txt",
    ),
    (
        "ublock-badware.min.txt",
        "https://ublockorigin.github.io/uAssets/filters/badware.min.txt",
    ),
    (
        "ublock-privacy.min.txt",
        "https://ublockorigin.github.io/uAssets/filters/privacy.min.txt",
    ),
    (
        "ublock-quick-fixes.min.txt",
        "https://ublockorigin.github.io/uAssets/filters/quick-fixes.min.txt",
    ),
    (
        "ublock-unbreak.min.txt",
        "https://ublockorigin.github.io/uAssets/filters/unbreak.min.txt",
    ),
    (
        "peter-lowe.txt",
        "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=adblockplus&showintro=1&mimetype=plaintext",
    ),
];
const FRESH_FOR: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_LIST_BYTES: u64 = 16 * 1024 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(60);
const MARKUP_START: char = '<';

pub(super) struct Subscriptions {
    pub lists: Vec<String>,
    pub complete: bool,
}

enum Fetched {
    Current(String),
    Stale(String),
    Missing,
}

impl Fetched {
    fn current(&self) -> bool {
        matches!(self, Fetched::Current(_))
    }

    fn list(self) -> Option<String> {
        match self {
            Fetched::Current(list) | Fetched::Stale(list) => Some(list),
            Fetched::Missing => None,
        }
    }
}

pub fn filter_list(text: &str) -> bool {
    let start = text.trim_start_matches('\u{feff}').trim_start();
    !start.is_empty() && !start.starts_with(MARKUP_START)
}

pub(super) fn subscriptions(folder: &Path, sources: &[Source]) -> Subscriptions {
    let agent = agent();
    let fetched: Vec<Fetched> = thread::scope(|scope| {
        let loading: Vec<_> = sources
            .iter()
            .map(|(file, address)| {
                let path = folder.join(file);
                let agent = &agent;
                scope.spawn(move || subscription(agent, &path, address))
            })
            .collect();
        loading
            .into_iter()
            .map(|load| load.join().unwrap_or(Fetched::Missing))
            .collect()
    });
    Subscriptions {
        complete: fetched.iter().all(Fetched::current),
        lists: fetched.into_iter().filter_map(Fetched::list).collect(),
    }
}

fn agent() -> Agent {
    Agent::config_builder()
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_global(Some(DOWNLOAD_TIMEOUT))
        .build()
        .new_agent()
}

fn subscription(agent: &Agent, path: &Path, address: &str) -> Fetched {
    let cached = fs::read_to_string(path)
        .ok()
        .filter(|list| filter_list(list));
    match cached {
        Some(list) if fresh(path) => Fetched::Current(list),
        cached => refetched(downloaded(agent, path, address), cached),
    }
}

fn downloaded(agent: &Agent, path: &Path, address: &str) -> Option<String> {
    download(agent, address).inspect(|list| save(path, list))
}

fn refetched(downloaded: Option<String>, cached: Option<String>) -> Fetched {
    match (downloaded, cached) {
        (Some(list), _) => Fetched::Current(list),
        (None, Some(list)) => Fetched::Stale(list),
        (None, None) => Fetched::Missing,
    }
}

pub(super) fn fresh(path: &Path) -> bool {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age < FRESH_FOR)
}

fn download(agent: &Agent, address: &str) -> Option<String> {
    agent
        .get(address)
        .call()
        .ok()?
        .body_mut()
        .with_config()
        .limit(MAX_LIST_BYTES)
        .read_to_string()
        .ok()
        .filter(|list| filter_list(list))
}

fn write(path: &Path, contents: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    file::replace(path, contents)
}

pub(super) fn save(path: &Path, contents: impl AsRef<[u8]>) {
    if let Err(error) = write(path, contents.as_ref()) {
        eprintln!(
            "magpie: could not cache filters {}: {error}",
            path.display()
        );
    }
}
