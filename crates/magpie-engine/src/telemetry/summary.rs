use std::fmt::Write;

use super::TelemetryReport;

const BYTES_PER_MIB: f64 = 1024.0 * 1024.0;

fn format_mib(bytes: u64) -> String {
    format!("{:.2} MiB", bytes as f64 / BYTES_PER_MIB)
}

fn format_optional_ms(value: Option<u64>) -> String {
    match value {
        Some(ms) => format!("{ms} ms"),
        None => "n/a".to_owned(),
    }
}

fn write_header(output: &mut String, report: &TelemetryReport) {
    let _ = writeln!(output, "Magpie Local Telemetry Summary");
    let _ = writeln!(output, "==============================");
    let _ = writeln!(output, "Schema version: {}", report.schema_version);
    let _ = writeln!(output, "App version: {}", report.app_version);
    let _ = writeln!(output, "Platform: {}", report.platform);
    let _ = writeln!(
        output,
        "Privacy: Local-only anonymous metrics. Contains no browsing history, URLs, or personal data."
    );
    let _ = writeln!(output);
}

fn write_startup(output: &mut String, report: &TelemetryReport) {
    let _ = writeln!(output, "Startup Timing");
    let _ = writeln!(output, "--------------");
    let _ = writeln!(
        output,
        "Process to window: {}",
        format_optional_ms(report.startup.process_to_window_ms)
    );
    let _ = writeln!(
        output,
        "Engine ready: {}",
        format_optional_ms(report.startup.engine_ready_ms)
    );
    let _ = writeln!(
        output,
        "First paint: {}",
        format_optional_ms(report.startup.first_paint_ms)
    );
    let _ = writeln!(output);
}

fn write_memory(output: &mut String, report: &TelemetryReport) {
    let _ = writeln!(output, "Memory");
    let _ = writeln!(output, "------");
    let _ = writeln!(output, "Snapshots: {}", report.memory_snapshots.len());
    let _ = writeln!(
        output,
        "Peak total RAM: {}",
        format_mib(report.peak_total_memory_bytes())
    );
    match report.average_tab_memory_bytes() {
        Some(average) => {
            let _ = writeln!(output, "Average tab RAM: {}", format_mib(average));
        }
        None => {
            let _ = writeln!(output, "Average tab RAM: n/a");
        }
    }
    if let Some(latest) = report.memory_snapshots.last() {
        let _ = writeln!(
            output,
            "Latest snapshot: {} ({} active tabs, {} hibernated tabs)",
            format_mib(latest.total_bytes),
            latest.active_tabs,
            latest.hibernated_tabs
        );
    }
    let _ = writeln!(output);
}

fn write_hibernation(output: &mut String, report: &TelemetryReport) {
    let _ = writeln!(output, "Tab Hibernation");
    let _ = writeln!(output, "---------------");
    let _ = writeln!(
        output,
        "Current hibernated: {}",
        report.hibernated_tabs_current
    );
    let _ = writeln!(output, "Peak hibernated: {}", report.hibernated_tabs_peak);
    let _ = writeln!(output, "Hibernation events: {}", report.hibernation_events);
    let _ = writeln!(output, "Wake events: {}", report.wake_events);
    let _ = writeln!(output);
}

fn write_blocked(output: &mut String, report: &TelemetryReport) {
    let _ = writeln!(output, "Blocked Requests");
    let _ = writeln!(output, "----------------");
    let _ = writeln!(output, "Total blocked: {}", report.total_blocked());
    for (category, count) in &report.blocked_requests {
        let _ = writeln!(output, "{}: {}", category.label(), count);
    }
    let _ = writeln!(output);
}

fn write_features(output: &mut String, report: &TelemetryReport) {
    let _ = writeln!(output, "Feature Usage");
    let _ = writeln!(output, "-------------");
    if report.feature_usage.is_empty() {
        let _ = writeln!(output, "None recorded");
        return;
    }
    for (feature, count) in &report.feature_usage {
        let _ = writeln!(output, "{}: {}", feature.label(), count);
    }
}

pub fn format_summary(report: &TelemetryReport) -> String {
    let mut output = String::new();
    write_header(&mut output, report);
    write_startup(&mut output, report);
    write_memory(&mut output, report);
    write_hibernation(&mut output, report);
    write_blocked(&mut output, report);
    write_features(&mut output, report);
    output
}
