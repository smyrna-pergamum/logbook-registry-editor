# Logbook Registry Editor

**Logbook Registry Editor** is the safe registry editor for Windows, GNOME and macOS — inspect typed registry values, edit them with automatic `.reg` backups, restore from history and audit everything that changed.

It is part of the **PELORUS** family of Windows system tools (see the
[Bridge Computer Management](../computer-management-center-src/bridge/pelorus-bridge) repository for the
umbrella console that aggregates Device Manager, Services, Disks, Events, Tasks, Network, Security, Registry
and Storage).

## Features

- **Typed value browsing** — hives (`HKEY_CLASSES_ROOT`, `CURRENT_USER`, `LOCAL_MACHINE`, `USERS`, `CURRENT_CONFIG`), human-readable value display for `REG_SZ`, `REG_EXPAND_SZ`, `REG_MULTI_SZ`, `REG_DWORD`, `REG_QWORD`, `REG_BINARY`.
- **Safe editing** — every write creates a timestamped `.reg` backup first; one-click restore from the Backups page; full activity log.
- **Protected areas** — `SAM`, `SECURITY` and `BCD` are read-only by policy.
- **`.reg` codec** — import / export of version 5.00 and legacy REGEDIT4 files.
- **Elevation aware** — operations outside `HKEY_CURRENT_USER` ask for an administrator relaunch (UAC).

## Requirements

- Windows 10/11, Linux or macOS
- Tauri 2 prerequisites (WebView2 on Windows, WebKitGTK on Linux, WebKit on macOS)

## Development

```bash
npm install
npm run dev        # browser preview on http://127.0.0.1:5173 (demo dataset)
npm run build      # production frontend build
npm run tauri dev  # desktop app (Tauri)
npm run tauri build
npm run icons      # regenerate icons from design/icon-1024.png
```

## Build

Releases are built on GitHub Actions for **Windows**, **Linux** and **macOS** (Windows NSIS/MSI, Linux deb/rpm, macOS app/dmg) and published as `v*.*.*` tags.

## Safety

- Destructive changes (value delete) ask for confirmation and are recorded in the activity log.
- Elevated operations go through the explicit administrator relaunch flow — no silent elevation.
