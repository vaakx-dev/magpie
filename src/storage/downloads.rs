use std::{
    io,
    path::{Path, PathBuf},
};

use magpie_engine::file;
use serde::{Deserialize, Serialize};

use crate::download::{Download, State};

const MAX_RECORDS: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum StoredState {
    Completed,
    Interrupted,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Record {
    url: String,
    path: PathBuf,
    received_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    total_bytes: Option<u64>,
    state: StoredState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Stored {
    downloads: Vec<Record>,
}

fn stored_state(state: State) -> StoredState {
    match state {
        State::Completed => StoredState::Completed,
        State::Cancelled => StoredState::Cancelled,
        State::InProgress | State::Paused | State::Interrupted => StoredState::Interrupted,
    }
}

fn live_state(state: StoredState) -> State {
    match state {
        StoredState::Completed => State::Completed,
        StoredState::Interrupted => State::Interrupted,
        StoredState::Cancelled => State::Cancelled,
    }
}

impl From<&Download> for Record {
    fn from(download: &Download) -> Self {
        Self {
            url: download.url.clone(),
            path: download.path.clone(),
            received_bytes: download.received_bytes,
            total_bytes: download.total_bytes,
            state: stored_state(download.state),
            note: download.note.clone(),
        }
    }
}

impl From<Record> for Download {
    fn from(record: Record) -> Self {
        Self {
            url: record.url,
            path: record.path,
            received_bytes: record.received_bytes,
            total_bytes: record.total_bytes,
            state: live_state(record.state),
            pausable: false,
            speed: None,
            note: record.note,
        }
    }
}

pub fn load(path: &Path) -> io::Result<Vec<Download>> {
    let stored: Stored = file::load(path)?;
    Ok(stored.downloads.into_iter().map(Download::from).collect())
}

pub fn save(path: &Path, downloads: &[Download]) -> io::Result<()> {
    let records = downloads
        .iter()
        .take(MAX_RECORDS)
        .map(Record::from)
        .collect();
    file::save(path, &Stored { downloads: records })
}
