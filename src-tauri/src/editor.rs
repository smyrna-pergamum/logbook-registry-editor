//! Backend-independent registry editing logic: validation, safety guards,
//! `.reg` backups before every change, restore and the audit trail.
//!
//! The actual registry access goes through the [`Backend`] trait. On Windows it
//! is implemented with `winreg` (see `platform/windows.rs`); on Linux and macOS
//! every call returns an `UNSUPPORTED:` error. Unit tests use an in-memory
//! backend so the complete write/backup/restore flow is tested on every OS.

use crate::model::{self, RegData};
use crate::paths;
use crate::regfile::{self, KeyOp};
use crate::safety;
use serde_json::{json, Value};
use std::path::Path;

/// One registry key as returned by a backend.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct KeyListing {
    pub subkeys: Vec<String>,
    pub values: Vec<(String, RegData)>,
    /// Entries the backend could not decode (shown in the UI, never silently dropped).
    pub errors: Vec<String>,
}

/// Minimal registry access needed by the editor. Paths are canonical (`HKEY_…\sub`).
pub trait Backend {
    fn read_key(&self, canon: &str) -> Result<KeyListing, String>;
    /// `Ok(None)` when the key exists but the value does not.
    fn get_value(&self, canon: &str, name: &str) -> Result<Option<RegData>, String>;
    /// Writes into an existing key (keys are never created implicitly).
    fn set_value(&self, canon: &str, name: &str, data: &RegData) -> Result<(), String>;
    fn delete_value(&self, canon: &str, name: &str) -> Result<(), String>;
}

/// Facts about the caller that the guards need. `elevated` is always computed by
/// the backend process itself, never taken from the web layer.
#[derive(Debug, Clone, Copy, Default)]
pub struct Guard {
    pub elevated: bool,
    /// The user explicitly confirmed a change in a critical area (see [`paths::is_critical`]).
    pub confirm_critical: bool,
}

fn check_guard(canon: &str, g: Guard) -> Result<(), String> {
    paths::check_writable(canon, g.elevated)?;
    if paths::is_critical(canon) && !g.confirm_critical {
        return Err(format!(
            "CONFIRM_CRITICAL: {canon} is a system-critical area. A wrong value here can stop Windows from booting or signing in."
        ));
    }
    Ok(())
}

/// Read one key for the UI.
pub fn read(b: &dyn Backend, path: &str) -> Result<Value, String> {
    let canon = paths::canonical(path)?;
    if paths::is_blocked(&canon) {
        return Ok(json!({
            "path": canon,
            "values": [],
            "subkeys": [],
            "errors": [],
            "blocked": true,
            "critical": false,
            "message": "Protected area (SAM / SECURITY / BCD): Logbook neither reads nor modifies it.",
        }));
    }
    let mut k = b.read_key(&canon)?;
    k.subkeys.sort_by_key(|s| s.to_lowercase());
    // Default value first, then by name (regedit order).
    k.values.sort_by_key(|(n, _)| (!n.is_empty(), n.to_lowercase()));
    Ok(json!({
        "path": canon,
        "values": k.values.iter().map(|(n, d)| d.to_json(n)).collect::<Vec<_>>(),
        "subkeys": k.subkeys,
        "errors": k.errors,
        "blocked": false,
        "critical": paths::is_critical(&canon),
        "needsAdmin": paths::needs_admin(&canon),
    }))
}

/// Write the backup file (UTF-16LE, like regedit) and return its file name.
fn write_backup(data: &Path, canon: &str, ops: &[KeyOp]) -> Result<String, String> {
    let p = safety::backup_path(data, canon, "reg")?;
    std::fs::write(&p, regfile::encode_utf16(&regfile::export(ops))).map_err(|e| format!("Backup could not be written, nothing was changed: {e}"))?;
    Ok(p.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string())
}

/// Backup of a single value's current state: its old data, or `"name"=-` if it did not exist,
/// so restoring the backup undoes exactly this change.
fn backup_value(b: &dyn Backend, data: &Path, canon: &str, name: &str) -> Result<(String, Option<RegData>), String> {
    let prior = b.get_value(canon, name)?;
    let file = write_backup(data, canon, &[KeyOp::Key { path: canon.to_string(), values: vec![(name.to_string(), prior.clone())] }])?;
    Ok((file, prior))
}

fn display_name(name: &str) -> &str {
    if name.is_empty() { "(Default)" } else { name }
}

/// Create or change a value. Order: validate → guards → backup → write → audit.
pub fn write(b: &dyn Backend, data: &Path, g: Guard, path: &str, name: &str, kind: &str, text: &str) -> Result<Value, String> {
    let canon = paths::canonical(path)?;
    model::check_value_name(name)?;
    let value = model::parse_input(kind, text)?;
    check_guard(&canon, g)?;
    let args = json!({ "path": canon, "name": name, "kind": value.kind(), "data": text });
    let (backup, _prior) = match backup_value(b, data, &canon, name) {
        Ok(x) => x,
        Err(e) => {
            safety::audit(data, "registry.write", &args, false, &e, g.elevated);
            return Err(e);
        }
    };
    if let Err(e) = b.set_value(&canon, name, &value) {
        safety::audit(data, "registry.write", &args, false, &e, g.elevated);
        return Err(e);
    }
    let msg = format!("{} saved under {canon}", display_name(name));
    safety::audit(data, "registry.write", &json!({ "path": canon, "name": name, "kind": value.kind(), "data": text, "backup": backup }), true, &msg, g.elevated);
    Ok(json!({ "ok": true, "message": msg, "backup": backup }))
}

/// Delete a value after backing it up.
pub fn delete(b: &dyn Backend, data: &Path, g: Guard, path: &str, name: &str) -> Result<Value, String> {
    let canon = paths::canonical(path)?;
    model::check_value_name(name)?;
    check_guard(&canon, g)?;
    let args = json!({ "path": canon, "name": name });
    if b.get_value(&canon, name)?.is_none() {
        return Err(format!("Value {} does not exist under {canon}", display_name(name)));
    }
    let backup = match backup_value(b, data, &canon, name) {
        Ok((f, _)) => f,
        Err(e) => {
            safety::audit(data, "registry.delete", &args, false, &e, g.elevated);
            return Err(e);
        }
    };
    if let Err(e) = b.delete_value(&canon, name) {
        safety::audit(data, "registry.delete", &args, false, &e, g.elevated);
        return Err(e);
    }
    let msg = format!("{} deleted under {canon}", display_name(name));
    safety::audit(data, "registry.delete", &json!({ "path": canon, "name": name, "backup": backup }), true, &msg, g.elevated);
    Ok(json!({ "ok": true, "message": msg, "backup": backup }))
}

/// Apply a backup from the backup folder. Only value operations are accepted
/// (Logbook backups never contain key deletions); the current state of every
/// touched value is itself backed up first, so a restore can be undone too.
pub fn restore(b: &dyn Backend, data: &Path, g: Guard, file: &str) -> Result<Value, String> {
    let p = safety::resolve_backup(data, file)?;
    let bytes = std::fs::read(&p).map_err(|e| format!("Cannot read {file}: {e}"))?;
    let f = regfile::parse(&regfile::decode(&bytes))?;
    if !f.errors.is_empty() {
        return Err(format!("{file} has {} invalid line(s); nothing was restored", f.errors.len()));
    }
    let mut plan: Vec<(String, String, Option<RegData>)> = Vec::new();
    for op in &f.ops {
        match op {
            KeyOp::DeleteKey(p) => return Err(format!("{file} deletes the key {p}; key deletions are not restored automatically")),
            KeyOp::Key { path, values } => {
                check_guard(path, g)?;
                for (n, d) in values {
                    plan.push((path.clone(), n.clone(), d.clone()));
                }
            }
        }
    }
    if plan.is_empty() {
        return Err(format!("{file} contains no values"));
    }
    // Pre-restore backup of the current state.
    let mut cur: Vec<KeyOp> = Vec::new();
    for (path, name, _) in &plan {
        let v = b.get_value(path, name)?;
        match cur.iter_mut().find(|o| matches!(o, KeyOp::Key { path: p, .. } if p == path)) {
            Some(KeyOp::Key { values, .. }) => values.push((name.clone(), v)),
            _ => cur.push(KeyOp::Key { path: path.clone(), values: vec![(name.clone(), v)] }),
        }
    }
    let pre = write_backup(data, &format!("pre-restore-{file}"), &cur)?;
    let mut applied = 0usize;
    for (path, name, d) in &plan {
        let r = match d {
            Some(d) => b.set_value(path, name, d),
            None => match b.get_value(path, name)? {
                Some(_) => b.delete_value(path, name),
                None => Ok(()),
            },
        };
        if let Err(e) = r {
            let msg = format!("Restore stopped after {applied} of {} value(s): {e}. Undo backup: {pre}", plan.len());
            safety::audit(data, "registry.restore", &json!({ "file": file, "preRestore": pre }), false, &msg, g.elevated);
            return Err(msg);
        }
        applied += 1;
    }
    let msg = format!("Restored {applied} value(s) from {file}");
    safety::audit(data, "registry.restore", &json!({ "file": file, "preRestore": pre }), true, &msg, g.elevated);
    Ok(json!({ "ok": true, "message": msg, "backup": pre }))
}

/// Export the values of one key (not its subkeys) as a Version 5.00 `.reg` text.
pub fn export(b: &dyn Backend, path: &str) -> Result<String, String> {
    let canon = paths::canonical(path)?;
    if paths::is_blocked(&canon) {
        return Err(format!("{canon} is a protected area and is not exported"));
    }
    let k = b.read_key(&canon)?;
    let values = k.values.into_iter().map(|(n, d)| (n, Some(d))).collect();
    Ok(regfile::export(&[KeyOp::Key { path: canon, values }]))
}

/// Backend used where no Windows registry exists (Linux, macOS, browser preview builds).
pub struct Unsupported;

pub const UNSUPPORTED: &str = "UNSUPPORTED: the Windows Registry is only available on Windows. Use “Open .reg file” to inspect exported registry files offline.";

impl Backend for Unsupported {
    fn read_key(&self, _: &str) -> Result<KeyListing, String> {
        Err(UNSUPPORTED.into())
    }
    fn get_value(&self, _: &str, _: &str) -> Result<Option<RegData>, String> {
        Err(UNSUPPORTED.into())
    }
    fn set_value(&self, _: &str, _: &str, _: &RegData) -> Result<(), String> {
        Err(UNSUPPORTED.into())
    }
    fn delete_value(&self, _: &str, _: &str) -> Result<(), String> {
        Err(UNSUPPORTED.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    /// In-memory registry: key path (upper-case) → values.
    #[derive(Default)]
    struct Mem {
        keys: RefCell<BTreeMap<String, BTreeMap<String, RegData>>>,
        fail_writes: bool,
    }
    impl Mem {
        fn with_key(p: &str) -> Self {
            let m = Mem::default();
            m.keys.borrow_mut().insert(p.to_ascii_uppercase(), BTreeMap::new());
            m
        }
        fn get(&self, p: &str, n: &str) -> Option<RegData> {
            self.keys.borrow().get(&p.to_ascii_uppercase()).and_then(|k| k.get(n).cloned())
        }
    }
    impl Backend for Mem {
        fn read_key(&self, c: &str) -> Result<KeyListing, String> {
            let keys = self.keys.borrow();
            let k = keys.get(&c.to_ascii_uppercase()).ok_or("Key not found")?;
            Ok(KeyListing { values: k.iter().map(|(n, d)| (n.clone(), d.clone())).collect(), ..Default::default() })
        }
        fn get_value(&self, c: &str, n: &str) -> Result<Option<RegData>, String> {
            let keys = self.keys.borrow();
            Ok(keys.get(&c.to_ascii_uppercase()).ok_or("Key not found")?.get(n).cloned())
        }
        fn set_value(&self, c: &str, n: &str, d: &RegData) -> Result<(), String> {
            if self.fail_writes {
                return Err("ACCESS_DENIED".into());
            }
            self.keys.borrow_mut().get_mut(&c.to_ascii_uppercase()).ok_or("Key not found")?.insert(n.into(), d.clone());
            Ok(())
        }
        fn delete_value(&self, c: &str, n: &str) -> Result<(), String> {
            self.keys.borrow_mut().get_mut(&c.to_ascii_uppercase()).ok_or("Key not found")?.remove(n);
            Ok(())
        }
    }

    fn tmp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("logbook-editor-{tag}-{}-{}", std::process::id(), safety::now_secs()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const K: &str = "HKEY_CURRENT_USER\\Software\\Logbook";
    const USER: Guard = Guard { elevated: false, confirm_critical: false };

    #[test]
    fn write_creates_backup_then_restore_undoes_it() {
        let d = tmp("w");
        let m = Mem::with_key(K);
        m.set_value(K, "Count", &RegData::Dword(1)).unwrap();
        let r = write(&m, &d, USER, "hkcu\\Software\\Logbook", "Count", "REG_DWORD", "0x2a").unwrap();
        assert_eq!(m.get(K, "Count"), Some(RegData::Dword(42)));
        let bk = r["backup"].as_str().unwrap().to_string();
        let text = regfile::decode(&std::fs::read(d.join("backups").join(&bk)).unwrap());
        assert!(text.contains("\"Count\"=dword:00000001"), "{text}");
        restore(&m, &d, USER, &bk).unwrap();
        assert_eq!(m.get(K, "Count"), Some(RegData::Dword(1)));
        let log = safety::read_audit(&d, 10);
        assert_eq!(log.len(), 2);
        assert!(log.iter().all(|l| l["ok"] == true));
    }

    #[test]
    fn restore_of_new_value_removes_it() {
        let d = tmp("n");
        let m = Mem::with_key(K);
        let r = write(&m, &d, USER, K, "New", "REG_SZ", "x").unwrap();
        assert!(m.get(K, "New").is_some());
        restore(&m, &d, USER, r["backup"].as_str().unwrap()).unwrap();
        assert!(m.get(K, "New").is_none());
    }

    #[test]
    fn delete_backs_up_and_restore_brings_it_back() {
        let d = tmp("d");
        let m = Mem::with_key(K);
        m.set_value(K, "", &RegData::MultiSz(vec!["a".into(), "b".into()])).unwrap();
        let r = delete(&m, &d, USER, K, "").unwrap();
        assert!(m.get(K, "").is_none());
        assert!(delete(&m, &d, USER, K, "").is_err(), "missing value");
        restore(&m, &d, USER, r["backup"].as_str().unwrap()).unwrap();
        assert_eq!(m.get(K, ""), Some(RegData::MultiSz(vec!["a".into(), "b".into()])));
    }

    #[test]
    fn guards_block_before_anything_changes() {
        let d = tmp("g");
        let m = Mem::with_key("HKEY_LOCAL_MACHINE\\SOFTWARE\\X");
        let e = write(&m, &d, USER, "HKLM\\SOFTWARE\\X", "a", "REG_SZ", "1").unwrap_err();
        assert!(e.starts_with("ELEVATION_REQUIRED"));
        let admin = Guard { elevated: true, confirm_critical: false };
        assert!(write(&m, &d, admin, "HKLM\\SOFTWARE\\X", "a", "REG_SZ", "1").is_ok());
        assert!(write(&m, &d, admin, "HKLM\\SAM\\x", "a", "REG_SZ", "1").unwrap_err().contains("protected"));
        let e = write(&m, &d, admin, "HKLM\\SYSTEM\\CurrentControlSet\\Services\\x", "a", "REG_SZ", "1").unwrap_err();
        assert!(e.starts_with("CONFIRM_CRITICAL"));
        // Validation errors never reach the backend.
        assert!(write(&m, &d, admin, "HKLM\\SOFTWARE\\X", "b", "REG_DWORD", "-1").is_err());
        assert!(write(&m, &d, admin, "HKXX\\a", "b", "REG_SZ", "1").is_err());
        assert!(m.get("HKEY_LOCAL_MACHINE\\SOFTWARE\\X", "b").is_none());
    }

    #[test]
    fn failed_write_is_audited_as_failure() {
        let d = tmp("f");
        let mut m = Mem::with_key(K);
        m.fail_writes = true;
        assert!(write(&m, &d, USER, K, "a", "REG_SZ", "1").is_err());
        let log = safety::read_audit(&d, 10);
        assert_eq!(log[0]["ok"], false);
    }

    #[test]
    fn restore_rejects_key_deletions_and_bad_files() {
        let d = tmp("r");
        let m = Mem::with_key(K);
        let bdir = safety::backups_dir(&d);
        std::fs::create_dir_all(&bdir).unwrap();
        std::fs::write(bdir.join("del.reg"), "Windows Registry Editor Version 5.00\r\n\r\n[-HKEY_CURRENT_USER\\Software\\Logbook]\r\n").unwrap();
        assert!(restore(&m, &d, USER, "del.reg").unwrap_err().contains("key deletions"));
        std::fs::write(bdir.join("bad.reg"), "Windows Registry Editor Version 5.00\r\n[HKEY_CURRENT_USER\\Software\\Logbook]\r\n\"a\"=dword:zz\r\n").unwrap();
        assert!(restore(&m, &d, USER, "bad.reg").is_err());
        assert!(restore(&m, &d, USER, "../audit.log").is_err());
    }

    #[test]
    fn read_sorts_and_marks_protected() {
        let m = Mem::with_key(K);
        m.set_value(K, "b", &RegData::Sz("2".into())).unwrap();
        m.set_value(K, "", &RegData::Sz("d".into())).unwrap();
        m.set_value(K, "A", &RegData::Dword(1)).unwrap();
        let j = read(&m, K).unwrap();
        let names: Vec<&str> = j["values"].as_array().unwrap().iter().map(|v| v["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["", "A", "b"]);
        assert_eq!(read(&m, "HKLM\\SECURITY").unwrap()["blocked"], true);
        assert!(read(&m, "HKCU\\Missing").is_err());
    }

    #[test]
    fn export_round_trips_through_the_codec() {
        let m = Mem::with_key(K);
        m.set_value(K, "q", &RegData::Qword(7)).unwrap();
        let t = export(&m, K).unwrap();
        let f = regfile::parse(&t).unwrap();
        assert_eq!(f.ops, vec![KeyOp::Key { path: K.into(), values: vec![("q".into(), Some(RegData::Qword(7)))] }]);
    }

    #[test]
    fn unsupported_backend_never_fakes_data() {
        let d = tmp("u");
        assert!(read(&Unsupported, K).unwrap_err().starts_with("UNSUPPORTED"));
        assert!(write(&Unsupported, &d, USER, K, "a", "REG_SZ", "1").unwrap_err().starts_with("UNSUPPORTED"));
        // Nothing was backed up for a change that could not happen.
        assert!(safety::list_backups(&d).is_empty());
    }
}
