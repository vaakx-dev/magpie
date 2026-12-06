use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TelemetryConsent {
    #[default]
    Disabled,
    Enabled,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartupTiming {
    pub process_to_window_ms: Option<u64>,
    pub engine_ready_ms: Option<u64>,
    pub first_paint_ms: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessKind {
    Browser,
    Gpu,
    Utility,
    Renderer,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessMemory {
    pub pid: u32,
    pub kind: ProcessKind,
    pub private_bytes: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemorySnapshot {
    pub elapsed_ms: u64,
    pub total_bytes: u64,
    pub tab_bytes: Vec<u64>,
    pub active_tabs: u32,
    pub hibernated_tabs: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub processes: Vec<ProcessMemory>,
}

impl MemorySnapshot {
    pub fn unique_process_bytes(&self) -> u64 {
        let mut seen = HashSet::with_capacity(self.processes.len());
        self.processes
            .iter()
            .filter(|process| seen.insert(process.pid))
            .map(|process| process.private_bytes)
            .fold(0u64, u64::saturating_add)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockCategory {
    Ad,
    Tracker,
    Autoplay,
    WebFont,
    ThirdPartyFrame,
    Popup,
    Speculation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    TabHibernation,
    SplitView,
    ReaderMode,
    FocusMode,
    DarkMode,
    SponsorBlock,
    VaultAutofill,
    FindInPage,
    Zoom,
    SpaceSwitch,
    Capture,
    TelemetryExport,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetryReport {
    pub schema_version: u32,
    pub platform: String,
    pub app_version: String,
    pub startup: StartupTiming,
    pub memory_snapshots: Vec<MemorySnapshot>,
    pub hibernated_tabs_current: u32,
    pub hibernated_tabs_peak: u32,
    pub hibernation_events: u64,
    pub wake_events: u64,
    pub blocked_requests: BTreeMap<BlockCategory, u64>,
    pub feature_usage: BTreeMap<Feature, u64>,
}

impl BlockCategory {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ad => "ad",
            Self::Tracker => "tracker",
            Self::Autoplay => "autoplay",
            Self::WebFont => "web_font",
            Self::ThirdPartyFrame => "third_party_frame",
            Self::Popup => "popup",
            Self::Speculation => "speculation",
        }
    }
}

impl Feature {
    pub const fn label(self) -> &'static str {
        match self {
            Self::TabHibernation => "tab_hibernation",
            Self::SplitView => "split_view",
            Self::ReaderMode => "reader_mode",
            Self::FocusMode => "focus_mode",
            Self::DarkMode => "dark_mode",
            Self::SponsorBlock => "sponsorblock",
            Self::VaultAutofill => "vault_autofill",
            Self::FindInPage => "find_in_page",
            Self::Zoom => "zoom",
            Self::SpaceSwitch => "space_switch",
            Self::Capture => "capture",
            Self::TelemetryExport => "telemetry_export",
        }
    }
}

impl TelemetryReport {
    pub fn total_blocked(&self) -> u64 {
        self.blocked_requests
            .values()
            .copied()
            .fold(0u64, u64::saturating_add)
    }

    pub fn peak_total_memory_bytes(&self) -> u64 {
        self.memory_snapshots
            .iter()
            .map(|snapshot| snapshot.total_bytes)
            .max()
            .unwrap_or(0)
    }

    pub fn average_tab_memory_bytes(&self) -> Option<u64> {
        let mut sum = 0u128;
        let mut count = 0u128;
        for snapshot in &self.memory_snapshots {
            for bytes in &snapshot.tab_bytes {
                sum += u128::from(*bytes);
                count += 1;
            }
        }
        (count > 0).then(|| (sum / count) as u64)
    }
}
