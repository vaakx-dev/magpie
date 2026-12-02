use std::{fs, io, path::Path};

use magpie_shield::{BASELINE, Blocker, List};

use super::list::{SUBSCRIPTIONS, Source, fresh, save, subscriptions};

const FILE: &str = "engine-v4.dat";

fn serialized(lists: impl IntoIterator<Item = impl Into<List>>) -> Vec<u8> {
    Blocker::new(lists).serialize()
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

fn refreshed_from(folder: &Path, sources: &[Source]) -> Option<Vec<u8>> {
    let path = folder.join(FILE);
    if fresh(&path) {
        return None;
    }
    let subscriptions = subscriptions(folder, sources);
    if subscriptions.lists.is_empty() {
        return Some(serialized([BASELINE.to_owned()]));
    }
    let snapshot = serialized(subscriptions.lists);
    if subscriptions.complete {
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
