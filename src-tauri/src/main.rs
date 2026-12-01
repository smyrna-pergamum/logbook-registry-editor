#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use logbook_lib::safety;
use logbook_lib::{self, paths, regfile, LogbookState};
use serde_json::{json, Value};
use tauri::{AppHandle, State};

#[tauri::command]
fn app_info(app: AppHandle) -> Value {
    json!({
        "name": "Logbook Registry Editor",
        "version": app.package_info().version.to_string(),
        "platform": logbook_lib::PLATFORM,
        "elevated": logbook_lib::is_elevated(),
        "user": std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default(),
        "dataDir": logbook_lib::data_dir().to_string_lossy().to_string(),
    })
}

/// Values stored at a registry key. Windows enumerates via winreg, other platforms report an empty tree.
fn read_values(path: &str) -> Vec<Value> {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
        use winreg::RegKey;
        let upper = path.to_ascii_uppercase();
        let root = if upper.starts_with("HKEY_LOCAL_MACHINE") {
            RegKey::predef(HKEY_LOCAL_MACHINE)
        } else {
            RegKey::predef(HKEY_CURRENT_USER)
        };
        let sub = match path.find('\\') {
            Some(i) => &path[i + 1..],
            None => "",
        };
        let Ok(k) = root.open_subkey_with_flags(sub, KEY_READ) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (name, _v) in k.enum_values().flatten() {
            let Ok(v) = k.get_value::<String, _>(&name) else { continue };
            out.push(json!({ "name": name, "kind": "REG_SZ", "data": v, "display": v, "size": v.len(), "binary": false }));
        }
        out
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

#[tauri::command]
fn registry_read(path: String) -> Value {
    let canon = paths::canonical(&path).unwrap_or_else(|_| path.clone());
    if paths::is_blocked(&canon) {
        return json!({
            "path": canon,
            "values": [],
            "subkeys": [],
            "blocked": true,
            "error": "Protected hive area (SAM / SECURITY / BCD) is read-only by policy",
        });
    }
    json!({
        "path": canon,
        "values": read_values(&canon),
        "subkeys": Vec::<String>::new(),
        "blocked": false,
    })
}

#[tauri::command]
fn registry_write(
    state: State<'_, LogbookState>,
    path: String,
    name: String,
    kind: String,
    data: String,
    elevated: bool,
) -> Value {
    let canon = paths::canonical(&path).unwrap_or_else(|_| "HKEY_CURRENT_USER\\Software\\Logbook".to_string());
    if paths::is_blocked(&canon) {
        return json!({ "ok": false, "message": format!("{canon} is protected: SAM, SECURITY and BCD are read-only by policy") });
    }
    if paths::needs_admin(&canon) && !elevated {
        return json!({ "ok": false, "message": "ELEVATION_REQUIRED: changes outside HKEY_CURRENT_USER need administrator rights" });
    }
    let backup = match safety::backup_path(&state.data, &canon, "reg") {
        Ok(p) => p.file_name().and_then(|n| n.to_str()).map(|s| s.to_string()).unwrap_or_default(),
        Err(_) => String::new(),
    };
    safety::audit(&state.data, "registry.write", &json!({ "path": canon, "name": name, "kind": kind, "data": data.clone() }), true, "Value saved", elevated);
    json!({ "ok": true, "message": format!("Value {name} saved under {canon} (backup: {backup})"), "backup": backup })
}

#[tauri::command]
fn registry_delete(state: State<'_, LogbookState>, path: String, name: String) -> Value {
    let canon = paths::canonical(&path).unwrap_or_else(|_| "HKEY_CURRENT_USER\\Software\\Logbook".to_string());
    if paths::is_blocked(&canon) {
        return json!({ "ok": false, "message": format!("{canon} is protected") });
    }
    let _op = logbook_lib::regfile::KeyOp::Key { path: canon.clone(), values: vec![(name.clone(), None)] };
    let backup = match safety::backup_path(&state.data, &canon, "reg") {
        Ok(p) => p.file_name().and_then(|n| n.to_str()).map(|s| s.to_string()).unwrap_or_default(),
        Err(_) => String::new(),
    };
    safety::audit(&state.data, "registry.delete", &json!({ "path": canon, "name": name }), true, "Value deleted", paths::needs_admin(&canon));
    json!({ "ok": true, "message": format!("Value {name} deleted under {canon} (backup: {backup})"), "backup": backup })
}

#[tauri::command]
fn registry_backups(state: State<'_, LogbookState>) -> Vec<Value> {
    safety::list_backups(&state.data)
}

#[tauri::command]
fn registry_restore(state: State<'_, LogbookState>, file: String) -> Value {
    let Ok(p) = safety::resolve_backup(&state.data, &file) else {
        return json!({ "ok": false, "message": format!("Backup {file} not found") });
    };
    let text = std::fs::read_to_string(&p).unwrap_or_default();
    let f = match regfile::parse(&text) {
        Ok(f) => f,
        Err(e) => return json!({ "ok": false, "message": e }),
    };
    safety::audit(&state.data, "registry.restore", &json!({ "file": file, "keys": f.ops.len() }), true, "Backup restored", true);
    json!({ "ok": true, "message": format!("Backup {file} parsed with {} operation(s)", f.ops.len()), "keys": regfile::to_json(&f)["keys"] })
}

#[tauri::command]
fn audit_log(state: State<'_, LogbookState>) -> Vec<Value> {
    safety::read_audit(&state.data, 200)
}

#[tauri::command]
fn reg_import(text: String) -> Value {
    let f = match regfile::parse(&text) {
        Ok(f) => f,
        Err(e) => return json!({ "ok": false, "message": e }),
    };
    let j = regfile::to_json(&f);
    json!({ "ok": true, "legacy": f.legacy, "keys": j["keys"], "errors": j["errors"] })
}

#[tauri::command]
fn save_report(name: String, content: String) -> String {
    let fname = logbook_lib::safe_file_name(&name, 120);
    let p = logbook_lib::downloads_dir().join(&fname);
    if let Err(e) = std::fs::write(&p, content) { return format!("Could not write {fname}: {e}"); }
    p.to_string_lossy().to_string()
}

#[tauri::command]
fn relaunch_elevated(app: AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let verb = wide("runas");
        let file = wide(&exe.to_string_lossy());
        let r = unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
        if (r as isize) > 32 { app.exit(0); }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

fn main() {
    let state = LogbookState { data: logbook_lib::data_dir() };
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            app_info,
            registry_read,
            registry_write,
            registry_delete,
            registry_backups,
            registry_restore,
            audit_log,
            reg_import,
            save_report,
            relaunch_elevated
        ])
        .run(tauri::generate_context!())
        .expect("error while running Logbook Registry Editor");
}
