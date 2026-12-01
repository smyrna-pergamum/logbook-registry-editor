# Logbook Registry Editor — release notes

## v{{VERSION}}

Logbook Registry Editor v{{VERSION}} — Windows Registry, GNOME dconf/GSettings and macOS defaults in one safe editor.

- Typed registry value browsing with human-readable display values
- Automatic `.reg` backups before every write, with one-click restore
- Audit trail of every change (arguments, result, elevation state)
- `.reg` import / export (version 5.00 and legacy REGEDIT4)
- Protected read-only areas (SAM / SECURITY / BCD)

### Highlights

- Tauri 2 desktop shell on Windows (NSIS / MSI), Linux (deb / rpm) and macOS (app / dmg)
- Rust backend (`src-tauri`) with the `.reg` codec, safety checks and backup storage
- Frontend (`src/`) shares one design system with the rest of the PELORUS tool family

### Known limitations

- Changes outside HKEY_CURRENT_USER require an elevated session (UAC relaunch on Windows)
- macOS defaults editing is read-only in the current build
