use std::{fmt, io, path::Path};

use crate::file;

use super::{
    TelemetryReport,
    summary::format_summary,
    zip::{Entry, archive},
};

pub const JSON_ENTRY: &str = "telemetry.json";
pub const SUMMARY_ENTRY: &str = "summary.txt";

#[derive(Debug)]
pub enum ExportError {
    Disabled,
    Io(io::Error),
    Serialize(serde_json::Error),
}

impl fmt::Display for ExportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disabled => write!(formatter, "telemetry is disabled"),
            Self::Io(error) => write!(formatter, "telemetry export io error: {error}"),
            Self::Serialize(error) => write!(formatter, "telemetry serialization error: {error}"),
        }
    }
}

impl std::error::Error for ExportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Disabled => None,
            Self::Io(error) => Some(error),
            Self::Serialize(error) => Some(error),
        }
    }
}

impl From<io::Error> for ExportError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for ExportError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialize(error)
    }
}

pub fn bundle_bytes(report: &TelemetryReport) -> Result<Vec<u8>, ExportError> {
    let json = serde_json::to_vec_pretty(report)?;
    let summary = format_summary(report);
    let entries = [
        Entry {
            name: JSON_ENTRY,
            data: &json,
        },
        Entry {
            name: SUMMARY_ENTRY,
            data: summary.as_bytes(),
        },
    ];
    archive(&entries).map_err(ExportError::from)
}

pub fn write_bundle(report: &TelemetryReport, path: &Path) -> Result<(), ExportError> {
    let bytes = bundle_bytes(report)?;
    file::replace(path, &bytes).map_err(ExportError::from)
}
