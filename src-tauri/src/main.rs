#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use logbook_lib::editor::{self, Guard};
use logbook_lib::platform::{self, Registry};
use logbook_lib::{self, regfile, safety, LogbookState};
use serde_json::{json, Value};
use tauri::{AppHandle, State};

fn user() -> String {
    std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default()
}

/// Elevation is always determined here, in the backend process. The web layer cannot claim it.
fn guard(confirm_critical: bool) -> Guard {
    Guard { elevated: logbook_lib::is_elevated(), confirm_critical }
}

#[tauri::command]
fn app_info(app: AppHandle) -> Value {
    json!({
        "name": "Logbook Registry Editor",
        "version": app.package_info().version.to_string(),
        "platform": logbook_lib::PLATFORM,
        "registry": platform::REGISTRY_AVAILABLE,
        "elevated": logbook_lib::is_elevated(),
        "hostname": platform::hostname(),
        "os": platform::os_label(),
        "user": user(),
        "dataDir": logbook_lib::data_dir().to_string_lossy().to_string(),
    })
}

#[tauri::command]
fn registry_read(path: String) -> Result<Value, String> {
    editor::read(&Registry, &path)
}

#[tauri::command]
fn registry_write(state: State<'_, LogbookState>, path: String, name: String, kind: String, data: String, confirm_critical: Option<bool>) -> Result<Value, String> {
    editor::write(&Registry, &state.data, guard(confirm_critical.unwrap_or(false)), &path, &name, &kind, &data)
}

#[tauri::command]
fn registry_delete(state: State<'_, LogbookState>, path: String, name: String, confirm_critical: Option<bool>) -> Result<Value, String> {
    editor::delete(&Registry, &state.data, guard(confirm_critical.unwrap_or(false)), &path, &name)
}

#[tauri::command]
fn registry_export(path: String) -> Result<String, String> {
    editor::export(&Registry, &path)
}

#[tauri::command]
fn registry_backups(state: State<'_, LogbookState>) -> Vec<Value> {
    safety::list_backups(&state.data)
}

#[tauri::command]
fn registry_restore(state: State<'_, LogbookState>, file: String, confirm_critical: Option<bool>) -> Result<Value, String> {
    editor::restore(&Registry, &state.data, guard(confirm_critical.unwrap_or(false)), &file)
}

/// Text of a backup file, for the preview in the Backups page.
#[tauri::command]
fn backup_text(state: State<'_, LogbookState>, file: String) -> Result<String, String> {
    let p = safety::resolve_backup(&state.data, &file)?;
    let bytes = std::fs::read(&p).map_err(|e| e.to_string())?;
    Ok(regfile::decode(&bytes))
}

#[tauri::command]
fn audit_log(state: State<'_, LogbookState>) -> Vec<Value> {
    safety::read_audit(&state.data, 200)
}

/// Parse a `.reg` file for the offline viewer. Nothing is written to the registry.
#[tauri::command]
fn reg_import(text: String) -> Result<Value, String> {
    let f = regfile::parse(&text)?;
    let j = regfile::to_json(&f);
    Ok(json!({ "ok": true, "legacy": f.legacy, "ops": f.ops.len(), "keys": j["keys"], "errors": j["errors"] }))
}

#[tauri::command]
fn save_report(name: String, content: String) -> Result<String, String> {
    let fname = logbook_lib::safe_file_name(&name, 120);
    let p = logbook_lib::downloads_dir().join(&fname);
    std::fs::write(&p, content).map_err(|e| format!("Could not write {fname}: {e}"))?;
    Ok(p.to_string_lossy().to_string())
}

#[tauri::command]
fn relaunch_elevated(app: AppHandle) -> Result<(), String> {
    platform::relaunch_elevated()?;
    app.exit(0);
    Ok(())
}

/// `--self-test`: read HKCU\Software without a window and print a JSON report (exit code 0 = ok).
fn self_test() -> i32 {
    let read = editor::read(&Registry, "HKEY_CURRENT_USER\\Software");
    let ok = read.is_ok() || !platform::REGISTRY_AVAILABLE;
    let report = json!({
        "app": "Logbook Registry Editor",
        "version": env!("CARGO_PKG_VERSION"),
        "platform": logbook_lib::PLATFORM,
        "registry": platform::REGISTRY_AVAILABLE,
        "elevated": logbook_lib::is_elevated(),
        "dataDir": logbook_lib::data_dir().to_string_lossy(),
        "hkcuSoftware": match &read {
            Ok(v) => json!({ "subkeys": v["subkeys"].as_array().map(|a| a.len()), "values": v["values"].as_array().map(|a| a.len()) }),
            Err(e) => json!({ "error": e }),
        },
        "ok": ok,
    });
    println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
    if ok { 0 } else { 1 }
}

fn main() {
    if std::env::args().any(|a| a == "--self-test" || a == "--selftest") {
        std::process::exit(self_test());
    }
    let state = LogbookState { data: logbook_lib::data_dir() };
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            app_info,
            registry_read,
            registry_write,
            registry_delete,
            registry_export,
            registry_backups,
            registry_restore,
            backup_text,
            audit_log,
            reg_import,
            save_report,
            relaunch_elevated
        ])
        .run(tauri::generate_context!())
        .expect("error while running Logbook Registry Editor");
}
