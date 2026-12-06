use std::{collections::BTreeMap, path::Path};

use super::{
    BlockCategory, ExportError, Feature, MemorySnapshot, SCHEMA_VERSION, StartupTiming,
    TelemetryConsent, TelemetryReport,
    export::{bundle_bytes, write_bundle},
};

pub const MAX_MEMORY_SNAPSHOTS: usize = 512;

#[derive(Clone, Debug, Default)]
pub struct TelemetryCollector {
    consent: TelemetryConsent,
    platform: String,
    app_version: String,
    startup: StartupTiming,
    memory_snapshots: Vec<MemorySnapshot>,
    hibernated_tabs_current: u32,
    hibernated_tabs_peak: u32,
    hibernation_events: u64,
    wake_events: u64,
    blocked_requests: BTreeMap<BlockCategory, u64>,
    feature_usage: BTreeMap<Feature, u64>,
}

impl TelemetryCollector {
    pub fn new(app_version: impl Into<String>) -> Self {
        Self::with_platform(app_version, std::env::consts::OS)
    }

    pub fn with_platform(app_version: impl Into<String>, platform: impl Into<String>) -> Self {
        Self {
            consent: TelemetryConsent::Disabled,
            platform: platform.into(),
            app_version: app_version.into(),
            ..Self::default()
        }
    }

    pub const fn consent(&self) -> TelemetryConsent {
        self.consent
    }

    pub const fn enabled(&self) -> bool {
        matches!(self.consent, TelemetryConsent::Enabled)
    }

    pub fn enable(&mut self) {
        self.consent = TelemetryConsent::Enabled;
    }

    pub fn disable(&mut self) {
        self.consent = TelemetryConsent::Disabled;
        self.reset();
    }

    pub fn reset(&mut self) {
        self.startup = StartupTiming::default();
        self.memory_snapshots.clear();
        self.hibernated_tabs_current = 0;
        self.hibernated_tabs_peak = 0;
        self.hibernation_events = 0;
        self.wake_events = 0;
        self.blocked_requests.clear();
        self.feature_usage.clear();
    }

    pub fn record_startup(&mut self, timing: StartupTiming) {
        if !self.enabled() {
            return;
        }
        if timing.process_to_window_ms.is_some() {
            self.startup.process_to_window_ms = timing.process_to_window_ms;
        }
        if timing.engine_ready_ms.is_some() {
            self.startup.engine_ready_ms = timing.engine_ready_ms;
        }
        if timing.first_paint_ms.is_some() {
            self.startup.first_paint_ms = timing.first_paint_ms;
        }
    }

    pub fn record_memory(&mut self, snapshot: MemorySnapshot) {
        if !self.enabled() {
            return;
        }
        if self.memory_snapshots.len() >= MAX_MEMORY_SNAPSHOTS {
            self.memory_snapshots.remove(0);
        }
        self.hibernated_tabs_current = snapshot.hibernated_tabs;
        self.hibernated_tabs_peak = self.hibernated_tabs_peak.max(snapshot.hibernated_tabs);
        self.memory_snapshots.push(snapshot);
    }

    pub fn record_hibernation(&mut self, hibernated_count: u32) {
        if !self.enabled() {
            return;
        }
        self.hibernated_tabs_current = hibernated_count;
        self.hibernated_tabs_peak = self.hibernated_tabs_peak.max(hibernated_count);
        self.hibernation_events = self.hibernation_events.saturating_add(1);
    }

    pub fn record_wake(&mut self, hibernated_count: u32) {
        if !self.enabled() {
            return;
        }
        self.hibernated_tabs_current = hibernated_count;
        self.wake_events = self.wake_events.saturating_add(1);
    }

    pub fn record_blocked(&mut self, category: BlockCategory, count: u64) {
        if !self.enabled() || count == 0 {
            return;
        }
        let entry = self.blocked_requests.entry(category).or_insert(0);
        *entry = entry.saturating_add(count);
    }

    pub fn record_feature(&mut self, feature: Feature) {
        if !self.enabled() {
            return;
        }
        let entry = self.feature_usage.entry(feature).or_insert(0);
        *entry = entry.saturating_add(1);
    }

    pub fn snapshot(&self) -> Option<TelemetryReport> {
        if !self.enabled() {
            return None;
        }
        Some(TelemetryReport {
            schema_version: SCHEMA_VERSION,
            platform: self.platform.clone(),
            app_version: self.app_version.clone(),
            startup: self.startup,
            memory_snapshots: self.memory_snapshots.clone(),
            hibernated_tabs_current: self.hibernated_tabs_current,
            hibernated_tabs_peak: self.hibernated_tabs_peak,
            hibernation_events: self.hibernation_events,
            wake_events: self.wake_events,
            blocked_requests: self.blocked_requests.clone(),
            feature_usage: self.feature_usage.clone(),
        })
    }

    pub fn export_zip_bytes(&self) -> Result<Vec<u8>, ExportError> {
        let report = self.snapshot().ok_or(ExportError::Disabled)?;
        bundle_bytes(&report)
    }

    pub fn export_zip(&self, path: &Path) -> Result<(), ExportError> {
        let report = self.snapshot().ok_or(ExportError::Disabled)?;
        write_bundle(&report, path)
    }
}
