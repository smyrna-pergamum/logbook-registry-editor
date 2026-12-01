//! Backups, the JSONL audit log, timestamps and file-name hygiene.

use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// UTC `YYYYMMDD-HHMMSS` without a date crate (civil-from-days, Howard Hinnant).
pub fn stamp(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}", rem / 3600, (rem % 3600) / 60, rem % 60)
}

/// Keep a file name portable: letters, digits, `.`, `-`, `_`; everything else becomes `_`.
pub fn sanitize(name: &str, max: usize) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();
    let s = s.trim_matches(|c| c == '.' || c == '_').to_string();
    let s: String = s.chars().take(max).collect();
    if s.is_empty() { "unnamed".into() } else { s }
}

pub fn backups_dir(data: &Path) -> PathBuf {
    data.join("backups")
}

/// Name for a new backup: `<stamp>-<what>.<ext>`, unique within the directory.
pub fn backup_path(data: &Path, what: &str, ext: &str) -> Result<PathBuf, String> {
    let dir = backups_dir(data);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Cannot create the backup folder: {e}"))?;
    let base = format!("{}-{}", stamp(now_secs()), sanitize(what, 90));
    let mut p = dir.join(format!("{base}.{ext}"));
    let mut n = 2;
    while p.exists() {
        p = dir.join(format!("{base}-{n}.{ext}"));
        n += 1;
    }
    Ok(p)
}

/// Resolve a backup chosen in the UI. Only a bare file name inside the backup folder is allowed.
pub fn resolve_backup(data: &Path, file: &str) -> Result<PathBuf, String> {
    if file.is_empty() || file.contains(['/', '\\', ':']) || file.contains("..") {
        return Err("Invalid backup file name".into());
    }
    let p = backups_dir(data).join(file);
    if !p.is_file() {
        return Err(format!("Backup {file} not found"));
    }
    Ok(p)
}

pub fn list_backups(data: &Path) -> Vec<Value> {
    let mut v: Vec<Value> = std::fs::read_dir(backups_dir(data))
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().is_file())
                .map(|e| {
                    let name = e.file_name().to_string_lossy().to_string();
                    let ts = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                    json!({ "file": name, "size": e.metadata().map(|m| m.len()).unwrap_or(0), "ts": ts })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| b["file"].as_str().cmp(&a["file"].as_str()));
    v
}

/// Append one line to `audit.log`. Data values are truncated so the log never holds large secrets.
pub fn audit(data: &Path, action: &str, args: &Value, ok: bool, message: &str, elevated: bool) {
    let _ = std::fs::create_dir_all(data);
    let mut safe = args.clone();
    if let Some(obj) = safe.as_object_mut() {
        for k in ["data", "text"] {
            if let Some(Value::String(s)) = obj.get_mut(k) {
                if s.chars().count() > 120 {
                    *s = format!("{}…", s.chars().take(120).collect::<String>());
                }
            }
        }
    }
    let line = json!({
        "ts": now_secs(),
        "action": action,
        "args": safe,
        "ok": ok,
        "message": message,
        "elevated": elevated,
        "user": std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default(),
    });
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(data.join("audit.log")) {
        let _ = writeln!(f, "{line}");
    }
}

pub fn read_audit(data: &Path, limit: usize) -> Vec<Value> {
    let text = std::fs::read_to_string(data.join("audit.log")).unwrap_or_default();
    let mut v: Vec<Value> = text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    v.reverse();
    v.truncate(limit);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("logbook-test-{tag}-{}", now_secs()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn stamps_are_utc_calendar_dates() {
        assert_eq!(stamp(0), "19700101-000000");
        assert_eq!(stamp(951_782_400), "20000229-000000");
        assert_eq!(stamp(1_798_761_599), "20261231-235959");
    }

    #[test]
    fn sanitize_strips_paths() {
        assert_eq!(sanitize("HKEY_CURRENT_USER\\Software\\X", 90), "HKEY_CURRENT_USER_Software_X");
        assert_eq!(sanitize("../../evil", 90), "evil");
        assert_eq!(sanitize("", 10), "unnamed");
    }

    #[test]
    fn backups_resolve_only_inside_folder() {
        let d = tmp("bk");
        let p = backup_path(&d, "HKCU\\X", "reg").unwrap();
        std::fs::write(&p, "x").unwrap();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        assert!(resolve_backup(&d, &name).is_ok());
        assert!(resolve_backup(&d, "..\\audit.log").is_err());
        assert!(resolve_backup(&d, "../audit.log").is_err());
        assert!(resolve_backup(&d, "C:x").is_err());
        assert!(resolve_backup(&d, "missing.reg").is_err());
        let p2 = backup_path(&d, "HKCU\\X", "reg").unwrap();
        assert_ne!(p, p2, "names never collide");
        assert_eq!(list_backups(&d).len(), 1);
    }

    #[test]
    fn audit_truncates_data() {
        let d = tmp("audit");
        audit(&d, "value.set", &json!({ "data": "x".repeat(500) }), true, "ok", false);
        let rows = read_audit(&d, 10);
        assert_eq!(rows.len(), 1);
        assert!(rows[0]["args"]["data"].as_str().unwrap().chars().count() <= 121);
    }
}
