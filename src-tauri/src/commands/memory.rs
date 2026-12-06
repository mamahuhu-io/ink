use serde::Serialize;
use std::process::Command;

const WEBKIT_AUX_PID_WINDOW: u32 = 512;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessMemoryEntry {
    pub pid: u32,
    pub parent_pid: u32,
    pub rss_bytes: u64,
    pub role: String,
    pub command: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessMemorySnapshot {
    pub current_pid: u32,
    pub total_rss_bytes: u64,
    pub entries: Vec<ProcessMemoryEntry>,
}

struct ProcessRow {
    pid: u32,
    parent_pid: u32,
    rss_kib: u64,
    command: String,
}

#[tauri::command]
pub fn get_process_memory_snapshot() -> Result<ProcessMemorySnapshot, String> {
    let current_pid = std::process::id();
    let entries = collect_related_process_memory(current_pid)?;
    let total_rss_bytes = entries.iter().map(|entry| entry.rss_bytes).sum();

    Ok(ProcessMemorySnapshot {
        current_pid,
        total_rss_bytes,
        entries,
    })
}

fn collect_related_process_memory(current_pid: u32) -> Result<Vec<ProcessMemoryEntry>, String> {
    let rows = read_process_rows()?;
    Ok(rows
        .into_iter()
        .filter_map(|row| related_process_entry(row, current_pid))
        .collect())
}

fn related_process_entry(row: ProcessRow, current_pid: u32) -> Option<ProcessMemoryEntry> {
    let role = classify_related_process(&row, current_pid)?;
    Some(ProcessMemoryEntry {
        pid: row.pid,
        parent_pid: row.parent_pid,
        rss_bytes: row.rss_kib.saturating_mul(1024),
        role,
        command: row.command,
    })
}

fn classify_related_process(row: &ProcessRow, current_pid: u32) -> Option<String> {
    if row.pid == current_pid {
        return Some("app".to_string());
    }
    if !is_nearby_webkit_auxiliary(row, current_pid) {
        return None;
    }

    if row.command.contains("WebKit.WebContent") {
        return Some("webkit-webcontent".to_string());
    }
    if row.command.contains("WebKit.GPU") {
        return Some("webkit-gpu".to_string());
    }
    if row.command.contains("WebKit.Networking") {
        return Some("webkit-networking".to_string());
    }
    Some("webkit".to_string())
}

fn is_nearby_webkit_auxiliary(row: &ProcessRow, current_pid: u32) -> bool {
    row.pid > current_pid
        && row.pid.saturating_sub(current_pid) <= WEBKIT_AUX_PID_WINDOW
        && row.command.contains("com.apple.WebKit.")
}

fn parse_process_row(line: &str) -> Option<ProcessRow> {
    let mut fields = line.split_whitespace();
    let pid = fields.next()?.parse().ok()?;
    let parent_pid = fields.next()?.parse().ok()?;
    let rss_kib = fields.next()?.parse().ok()?;
    let command = fields.collect::<Vec<_>>().join(" ");
    if command.is_empty() {
        return None;
    }

    Some(ProcessRow {
        pid,
        parent_pid,
        rss_kib,
        command,
    })
}

#[cfg(unix)]
fn read_process_rows() -> Result<Vec<ProcessRow>, String> {
    let output = Command::new("ps")
        .args(["-axo", "pid=,ppid=,rss=,command="])
        .output()
        .map_err(|error| format!("Failed to sample process memory: {error}"))?;

    if !output.status.success() {
        return Err("Failed to sample process memory with ps".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.lines().filter_map(parse_process_row).collect())
}

#[cfg(not(unix))]
fn read_process_rows() -> Result<Vec<ProcessRow>, String> {
    Err("Process memory snapshots are only implemented on Unix platforms".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ps_rows_with_spaced_commands() {
        let row = parse_process_row("  42   1 1024 /System/WebKit WebContent").unwrap();

        assert_eq!(row.pid, 42);
        assert_eq!(row.parent_pid, 1);
        assert_eq!(row.rss_kib, 1024);
        assert_eq!(row.command, "/System/WebKit WebContent");
    }

    #[test]
    fn classifies_nearby_webkit_auxiliaries() {
        let row = ProcessRow {
            pid: 120,
            parent_pid: 1,
            rss_kib: 10,
            command: "/System/com.apple.WebKit.WebContent.xpc".to_string(),
        };

        assert_eq!(
            classify_related_process(&row, 100),
            Some("webkit-webcontent".to_string()),
        );
    }

    #[test]
    fn ignores_unrelated_webkit_auxiliaries() {
        let row = ProcessRow {
            pid: 900,
            parent_pid: 1,
            rss_kib: 10,
            command: "/System/com.apple.WebKit.WebContent.xpc".to_string(),
        };

        assert_eq!(classify_related_process(&row, 100), None);
    }

    #[test]
    fn rejects_incomplete_or_invalid_process_samples() {
        for line in [
            "",
            "42",
            "42 1",
            "42 1 10",
            "pid 1 10 app",
            "42 parent 10 app",
            "42 1 -1 app",
        ] {
            assert!(
                parse_process_row(line).is_none(),
                "accepted invalid process row"
            );
        }
    }

    #[test]
    fn converts_memory_without_overflow_and_retains_process_identity() {
        let entry = related_process_entry(
            ProcessRow {
                pid: 42,
                parent_pid: 7,
                rss_kib: u64::MAX,
                command: "ink".into(),
            },
            42,
        )
        .unwrap();
        assert_eq!(entry.pid, 42);
        assert_eq!(entry.parent_pid, 7);
        assert_eq!(entry.role, "app");
        assert_eq!(entry.command, "ink");
        assert_eq!(entry.rss_bytes, u64::MAX);
    }

    #[test]
    fn distinguishes_auxiliary_roles_at_the_pid_window_boundary() {
        for (component, role) in [
            ("WebContent", "webkit-webcontent"),
            ("GPU", "webkit-gpu"),
            ("Networking", "webkit-networking"),
            ("Other", "webkit"),
        ] {
            let row = ProcessRow {
                pid: 100 + WEBKIT_AUX_PID_WINDOW,
                parent_pid: 1,
                rss_kib: 3,
                command: format!("com.apple.WebKit.{component}"),
            };
            let entry = related_process_entry(row, 100).unwrap();
            assert_eq!(entry.role, role);
            assert_eq!(entry.rss_bytes, 3072);
        }
        for pid in [99, 100 + WEBKIT_AUX_PID_WINDOW + 1] {
            assert!(related_process_entry(
                ProcessRow {
                    pid,
                    parent_pid: 1,
                    rss_kib: 3,
                    command: "com.apple.WebKit.GPU".into(),
                },
                100
            )
            .is_none());
        }
        assert!(related_process_entry(
            ProcessRow {
                pid: 101,
                parent_pid: 100,
                rss_kib: 3,
                command: "unrelated-process".into(),
            },
            100
        )
        .is_none());
    }

    #[cfg(unix)]
    #[test]
    fn samples_the_running_application_and_reports_a_consistent_total() {
        let snapshot = get_process_memory_snapshot().unwrap();
        assert_eq!(snapshot.current_pid, std::process::id());
        assert!(snapshot
            .entries
            .iter()
            .any(|entry| entry.pid == snapshot.current_pid && entry.role == "app"));
        assert_eq!(
            snapshot.total_rss_bytes,
            snapshot
                .entries
                .iter()
                .map(|entry| entry.rss_bytes)
                .sum::<u64>()
        );
        assert!(snapshot
            .entries
            .iter()
            .all(|entry| entry.rss_bytes % 1024 == 0));
    }
}
