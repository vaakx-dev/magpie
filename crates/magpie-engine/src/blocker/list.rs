use std::{
    fs, io,
    path::Path,
    thread,
    time::{Duration, SystemTime},
};

use magpie_shield::{List, Trust};
use ureq::Agent;

use crate::file;

pub(super) struct Source {
    pub file: &'static str,
    pub address: &'static str,
    pub trust: Trust,
}

const EASY_PRIVACY: &str = "easyprivacy.txt";
const UBLOCK_PRIVACY: &str = "ublock-privacy.min.txt";

pub(super) const SUBSCRIPTIONS: [Source; 9] = [
    Source {
        file: "easylist.txt",
        address: "https://easylist.to/easylist/easylist.txt",
        trust: Trust::Untrusted,
    },
    Source {
        file: EASY_PRIVACY,
        address: "https://easylist.to/easylist/easyprivacy.txt",
        trust: Trust::Untrusted,
    },
    Source {
        file: "ublock-filters.min.txt",
        address: "https://ublockorigin.github.io/uAssets/filters/filters.min.txt",
        trust: Trust::Trusted,
    },
    Source {
        file: "ublock-badware.min.txt",
        address: "https://ublockorigin.github.io/uAssets/filters/badware.min.txt",
        trust: Trust::Trusted,
    },
    Source {
        file: UBLOCK_PRIVACY,
        address: "https://ublockorigin.github.io/uAssets/filters/privacy.min.txt",
        trust: Trust::Trusted,
    },
    Source {
        file: "ublock-quick-fixes.min.txt",
        address: "https://ublockorigin.github.io/uAssets/filters/quick-fixes.min.txt",
        trust: Trust::Trusted,
    },
    Source {
        file: "ublock-unbreak.min.txt",
        address: "https://ublockorigin.github.io/uAssets/filters/unbreak.min.txt",
        trust: Trust::Trusted,
    },
    Source {
        file: "peter-lowe.txt",
        address: "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=adblockplus&showintro=1&mimetype=plaintext",
        trust: Trust::Untrusted,
    },
    Source {
        file: "oisd-small.txt",
        address: "https://small.oisd.nl/",
        trust: Trust::Untrusted,
    },
];
const FRESH_FOR: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_LIST_BYTES: u64 = 16 * 1024 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(60);
const MARKUP_START: char = '<';

pub(super) struct Subscriptions {
    pub lists: Vec<List>,
    pub trackers: Vec<List>,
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

    fn text(self) -> Option<String> {
        match self {
            Fetched::Current(text) | Fetched::Stale(text) => Some(text),
            Fetched::Missing => None,
        }
    }
}

pub fn filter_list(text: &str) -> bool {
    let start = text.trim_start_matches('\u{feff}').trim_start();
    !start.is_empty() && !start.starts_with(MARKUP_START)
}

pub(super) fn subscriptions(folder: &Path, sources: &[Source]) -> Subscriptions {
    let owned: Vec<(String, String, Trust)> = sources
        .iter()
        .map(|source| {
            (
                source.file.to_owned(),
                source.address.to_owned(),
                source.trust,
            )
        })
        .collect();
    subscriptions_for(folder, &owned)
}

pub(super) fn subscriptions_for(
    folder: &Path,
    sources: &[(String, String, Trust)],
) -> Subscriptions {
    let agent = agent();
    let fetched: Vec<Fetched> = thread::scope(|scope| {
        let loading: Vec<_> = sources
            .iter()
            .map(|(file, address, _)| {
                let path = folder.join(file);
                let agent = &agent;
                let address = address.as_str();
                scope.spawn(move || subscription(agent, &path, address))
            })
            .collect();
        loading
            .into_iter()
            .map(|load| load.join().unwrap_or(Fetched::Missing))
            .collect()
    });
    let mut loaded = Subscriptions {
        complete: fetched.iter().all(Fetched::current),
        lists: Vec::new(),
        trackers: Vec::new(),
    };
    for (fetched, (file, _, trust)) in fetched.into_iter().zip(sources) {
        let Some(text) = fetched.text() else {
            continue;
        };
        let list = List {
            text,
            trust: *trust,
        };
        match file.as_str() {
            EASY_PRIVACY | UBLOCK_PRIVACY => loaded.trackers.push(list),
            _ => loaded.lists.push(list),
        }
    }
    loaded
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
