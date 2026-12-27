use std::{fs, io, path::Path};

use magpie_shield::{BASELINE, Blocker, List, TRACKERS, Trust};

use super::{
    custom::{CustomFilters, subscription_cache_file},
    list::{SUBSCRIPTIONS, Source, Subscriptions, fresh, save, subscriptions, subscriptions_for},
};

const FILE: &str = "engine-v5.dat";

fn serialized(mut loaded: Subscriptions, rules: String) -> Vec<u8> {
    if loaded.lists.is_empty() {
        loaded.lists.push(List::from(BASELINE.to_owned()));
    }
    if loaded.trackers.is_empty() {
        loaded.trackers.push(List::from(TRACKERS.to_owned()));
    }
    if !rules.is_empty() {
        loaded.lists.push(List::from(rules));
    }
    Blocker::with_trackers(loaded.lists, loaded.trackers).serialize()
}

pub fn cached(folder: &Path) -> Option<Vec<u8>> {
    fs::read(folder.join(FILE)).ok()
}

pub fn discard(folder: &Path) -> io::Result<()> {
    fs::remove_file(folder.join(FILE))
}

pub fn refreshed(folder: &Path) -> Option<Vec<u8>> {
    refreshed_from(folder, &SUBSCRIPTIONS)
}

fn combined_sources(sources: &[Source], custom: &CustomFilters) -> Vec<(String, String, Trust)> {
    let mut all: Vec<(String, String, Trust)> = sources
        .iter()
        .map(|source| {
            (
                source.file.to_owned(),
                source.address.to_owned(),
                source.trust,
            )
        })
        .collect();
    for url in custom.enabled_urls() {
        all.push((
            subscription_cache_file(url),
            url.to_owned(),
            Trust::Untrusted,
        ));
    }
    all
}

fn build_with_custom(folder: &Path, sources: &[Source], custom: &CustomFilters) -> (Vec<u8>, bool) {
    let combined = combined_sources(sources, custom);
    let loaded = subscriptions_for(folder, &combined);
    let complete = loaded.complete;
    (serialized(loaded, custom.rules_text()), complete)
}

pub fn refreshed_with_custom(folder: &Path, custom: &CustomFilters) -> Option<Vec<u8>> {
    let path = folder.join(FILE);
    if fresh(&path) {
        return None;
    }
    let (snapshot, complete) = build_with_custom(folder, &SUBSCRIPTIONS, custom);
    if complete {
        save(&path, &snapshot);
    }
    Some(snapshot)
}

pub fn rebuild_with_custom(folder: &Path, custom: &CustomFilters) -> Vec<u8> {
    let path = folder.join(FILE);
    let (snapshot, complete) = build_with_custom(folder, &SUBSCRIPTIONS, custom);
    if complete {
        save(&path, &snapshot);
    }
    snapshot
}

fn refreshed_from(folder: &Path, sources: &[Source]) -> Option<Vec<u8>> {
    let path = folder.join(FILE);
    if fresh(&path) {
        return None;
    }
    let subscriptions = subscriptions(folder, sources);
    let complete = subscriptions.complete;
    let snapshot = serialized(subscriptions, String::new());
    if complete {
        save(&path, &snapshot);
    }
    Some(snapshot)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{FILE, refreshed_from};

    use magpie_shield::Trust;

    use super::Source;

    const CACHED: Source = Source {
        file: "cached.txt",
        address: "http://127.0.0.1:9/cached.txt",
        trust: Trust::Untrusted,
    };
    const UNREACHABLE: Source = Source {
        file: "unreachable.txt",
        address: "http://127.0.0.1:9/unreachable.txt",
        trust: Trust::Untrusted,
    };

    fn folder_with_cached_list() -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join(CACHED.file), "||ads.example^\n").unwrap();
        folder
    }

    #[test]
    fn a_complete_set_of_lists_is_saved_as_the_snapshot() {
        let folder = folder_with_cached_list();
        assert!(refreshed_from(folder.path(), &[CACHED]).is_some());
        assert!(folder.path().join(FILE).exists());
    }

    #[test]
    fn a_partial_download_is_used_but_never_saved_as_fresh() {
        let folder = folder_with_cached_list();
        assert!(refreshed_from(folder.path(), &[CACHED, UNREACHABLE]).is_some());
        assert!(!folder.path().join(FILE).exists());
        assert!(refreshed_from(folder.path(), &[CACHED, UNREACHABLE]).is_some());
    }
}
