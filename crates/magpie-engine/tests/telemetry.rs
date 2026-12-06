use std::{collections::BTreeMap, fs, io::Read};

use flate2::read::DeflateDecoder;
use magpie_engine::telemetry::{
    BlockCategory, ExportError, Feature, JSON_ENTRY, MAX_MEMORY_SNAPSHOTS, MemorySnapshot,
    ProcessKind, ProcessMemory, SUMMARY_ENTRY, StartupTiming, TelemetryCollector, TelemetryConsent,
    TelemetryReport,
};
use tempfile::tempdir;

const LOCAL_SIGNATURE: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
const CENTRAL_SIGNATURE: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];
const EOCD_SIGNATURE: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];

fn read_u16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn unpack_zip(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let eocd = bytes
        .windows(4)
        .rposition(|window| window == EOCD_SIGNATURE)
        .expect("end of central directory signature");
    let entry_count = usize::from(read_u16(bytes, eocd + 10));
    let mut cursor = read_u32(bytes, eocd + 16) as usize;
    let mut entries = BTreeMap::new();

    for _ in 0..entry_count {
        assert_eq!(&bytes[cursor..cursor + 4], &CENTRAL_SIGNATURE);
        let expected_crc = read_u32(bytes, cursor + 16);
        let compressed_len = read_u32(bytes, cursor + 20) as usize;
        let uncompressed_len = read_u32(bytes, cursor + 24) as usize;
        let name_len = usize::from(read_u16(bytes, cursor + 28));
        let extra_len = usize::from(read_u16(bytes, cursor + 30));
        let comment_len = usize::from(read_u16(bytes, cursor + 32));
        let local_offset = read_u32(bytes, cursor + 42) as usize;
        let name = String::from_utf8(bytes[cursor + 46..cursor + 46 + name_len].to_vec())
            .expect("utf8 entry name");
        cursor += 46 + name_len + extra_len + comment_len;

        assert_eq!(&bytes[local_offset..local_offset + 4], &LOCAL_SIGNATURE);
        let local_name_len = usize::from(read_u16(bytes, local_offset + 26));
        let local_extra_len = usize::from(read_u16(bytes, local_offset + 28));
        let data_start = local_offset + 30 + local_name_len + local_extra_len;
        let compressed = &bytes[data_start..data_start + compressed_len];

        let mut decoder = DeflateDecoder::new(compressed);
        let mut unpacked = Vec::new();
        decoder.read_to_end(&mut unpacked).expect("inflate entry");
        assert_eq!(unpacked.len(), uncompressed_len);
        assert_eq!(crc32fast::hash(&unpacked), expected_crc);
        entries.insert(name, unpacked);
    }

    entries
}

#[test]
fn disabled_by_default_records_nothing_and_refuses_export() {
    let mut collector = TelemetryCollector::with_platform("0.1.2", "windows");
    assert_eq!(collector.consent(), TelemetryConsent::Disabled);
    assert!(!collector.enabled());

    collector.record_startup(StartupTiming {
        process_to_window_ms: Some(120),
        engine_ready_ms: Some(250),
        first_paint_ms: Some(340),
    });
    collector.record_memory(MemorySnapshot {
        elapsed_ms: 1000,
        total_bytes: 512 * 1024 * 1024,
        tab_bytes: vec![128 * 1024 * 1024],
        active_tabs: 1,
        hibernated_tabs: 0,
        processes: Vec::new(),
    });
    collector.record_hibernation(2);
    collector.record_blocked(BlockCategory::Ad, 14);
    collector.record_feature(Feature::FocusMode);

    assert!(collector.snapshot().is_none());
    assert!(matches!(
        collector.export_zip_bytes(),
        Err(ExportError::Disabled)
    ));
}

#[test]
fn disabling_clears_previously_collected_metrics() {
    let mut collector = TelemetryCollector::with_platform("0.1.2", "windows");
    collector.enable();
    collector.record_blocked(BlockCategory::Tracker, 9);
    collector.record_feature(Feature::ReaderMode);
    collector.record_hibernation(3);

    collector.disable();
    collector.enable();

    let report = collector.snapshot().expect("enabled report");
    assert_eq!(report.total_blocked(), 0);
    assert!(report.feature_usage.is_empty());
    assert_eq!(report.hibernated_tabs_current, 0);
    assert_eq!(report.hibernated_tabs_peak, 0);
    assert_eq!(report.hibernation_events, 0);
}

#[test]
fn memory_snapshots_cap_at_limit_keeping_newest() {
    let mut collector = TelemetryCollector::with_platform("0.1.2", "android");
    collector.enable();

    for index in 0..(MAX_MEMORY_SNAPSHOTS + 25) {
        collector.record_memory(MemorySnapshot {
            elapsed_ms: index as u64,
            total_bytes: (index as u64 + 1) * 1024,
            tab_bytes: vec![1024],
            active_tabs: 1,
            hibernated_tabs: 0,
            processes: Vec::new(),
        });
    }

    let report = collector.snapshot().expect("report");
    assert_eq!(report.memory_snapshots.len(), MAX_MEMORY_SNAPSHOTS);
    assert_eq!(report.memory_snapshots.first().unwrap().elapsed_ms, 25);
    assert_eq!(
        report.memory_snapshots.last().unwrap().elapsed_ms,
        (MAX_MEMORY_SNAPSHOTS + 24) as u64
    );
}

#[test]
fn exports_valid_zip_with_json_and_summary() {
    let mut collector = TelemetryCollector::with_platform("0.1.2", "windows");
    collector.enable();
    collector.record_startup(StartupTiming {
        process_to_window_ms: Some(95),
        engine_ready_ms: Some(180),
        first_paint_ms: Some(260),
    });
    collector.record_memory(MemorySnapshot {
        elapsed_ms: 5_000,
        total_bytes: 200 * 1024 * 1024,
        tab_bytes: vec![40 * 1024 * 1024, 60 * 1024 * 1024],
        active_tabs: 2,
        hibernated_tabs: 1,
        processes: vec![
            ProcessMemory {
                pid: 100,
                kind: ProcessKind::Browser,
                private_bytes: 80 * 1024 * 1024,
            },
            ProcessMemory {
                pid: 200,
                kind: ProcessKind::Renderer,
                private_bytes: 120 * 1024 * 1024,
            },
            ProcessMemory {
                pid: 200,
                kind: ProcessKind::Renderer,
                private_bytes: 120 * 1024 * 1024,
            },
        ],
    });
    collector.record_memory(MemorySnapshot {
        elapsed_ms: 10_000,
        total_bytes: 300 * 1024 * 1024,
        tab_bytes: vec![80 * 1024 * 1024],
        active_tabs: 1,
        hibernated_tabs: 2,
        processes: Vec::new(),
    });
    collector.record_hibernation(3);
    collector.record_wake(2);
    collector.record_blocked(BlockCategory::Ad, 12);
    collector.record_blocked(BlockCategory::WebFont, 5);
    collector.record_feature(Feature::TabHibernation);
    collector.record_feature(Feature::TabHibernation);
    collector.record_feature(Feature::SplitView);

    let dir = tempdir().expect("tempdir");
    let zip_path = dir.path().join("magpie-telemetry.zip");
    collector.export_zip(&zip_path).expect("export zip");

    let zip_bytes = fs::read(&zip_path).expect("read exported zip");
    let entries = unpack_zip(&zip_bytes);
    assert_eq!(entries.len(), 2);

    let json_bytes = entries.get(JSON_ENTRY).expect("telemetry.json entry");
    let decoded: TelemetryReport = serde_json::from_slice(json_bytes).expect("parse json");
    let expected = collector.snapshot().expect("snapshot");
    assert_eq!(decoded, expected);
    assert_eq!(decoded.total_blocked(), 17);
    assert_eq!(decoded.peak_total_memory_bytes(), 300 * 1024 * 1024);
    assert_eq!(decoded.average_tab_memory_bytes(), Some(60 * 1024 * 1024));
    assert_eq!(decoded.hibernated_tabs_peak, 3);
    assert_eq!(decoded.hibernated_tabs_current, 2);
    assert_eq!(decoded.hibernation_events, 1);
    assert_eq!(decoded.wake_events, 1);
    assert_eq!(
        decoded.memory_snapshots[0].unique_process_bytes(),
        200 * 1024 * 1024
    );

    let summary = String::from_utf8(entries.get(SUMMARY_ENTRY).expect("summary.txt").clone())
        .expect("utf8 summary");
    assert!(summary.contains("Process to window: 95 ms"));
    assert!(summary.contains("Peak total RAM: 300.00 MiB"));
    assert!(summary.contains("Total blocked: 17"));
    assert!(summary.contains("tab_hibernation: 2"));
}
