# Logbook Registry Editor

**🇬🇧 English** · [🇹🇷 Türkçe](README.tr.md) · [🇩🇪 Deutsch](README.de.md)

**A safe Windows Registry editor**: Tauri 2 + Rust + vanilla JS.

> On a ship, the *logbook* records everything that happens on board, with a timestamp.
> Logbook Registry Editor works the same way: every registry change is backed up first, then applied, then logged.

**Principle:** Logbook never makes up data the operating system does not provide. The Windows Registry only exists on Windows. On Linux and macOS the registry is shown as **N/A**, and the app works only as an offline `.reg` file viewer. In browser preview mode (`npm run dev`) all data is simulated, and a permanent banner at the top of the window says so.

![CI](https://img.shields.io/github/actions/workflow/status/smyrna-pergamum/logbook-registry-editor/build.yml?label=CI)
![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Release](https://img.shields.io/github/v/release/smyrna-pergamum/logbook-registry-editor?label=release)
![Tauri](https://img.shields.io/badge/built%20with-Tauri-24C8DF.svg?logo=tauri)

---

## Contents

- [Quick Start](#quick-start)
- [Screenshots](#screenshots)
- [Features](#features)
- [Platform support](#platform-support)
- [Installation](#installation)
- [Build](#build)
- [Security model](#security-model)
- [Project structure](#project-structure)
- [Known limitations](#known-limitations)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Changelog](#changelog)
- [License](#license)

---

## Quick Start

Install the app from the latest [release](https://github.com/smyrna-pergamum/logbook-registry-editor/releases), then:

1. Open **Logbook Registry Editor**.
2. In the address bar, type a hive path such as `HKCU\Software` and press Enter.
3. Select a value, edit it, and save — a `.reg` backup is created automatically before the change.

Or run from source:

```bash
npm install
npm run tauri dev
```

The UI runs at `http://127.0.0.1:5173` in browser preview mode (simulated data).

---

## Screenshots

| Registry browser | Editing a value (automatic backup notice) |
|---|---|
| ![Registry](docs/screenshots/registry.png) | ![Editing a value](docs/screenshots/edit-value.png) |
| **Backups** | **Activity log** |
| ![Backups](docs/screenshots/backups.png) | ![Activity log](docs/screenshots/activity-log.png) |

*Screenshots are from browser preview mode (`npm run dev`). The data is simulated and the top banner reads "SIMULATED DATA". The desktop app shows the real registry on Windows and the offline `.reg` viewer on Linux/macOS.*

---

## Features

| Screen | What it does |
|---|---|
| **Registry** | Five hives (HKCR, HKCU, HKLM, HKU, HKCC), an address bar (accepts `HKLM\...`, `Computer\...` and `/` as separator), go up one level, subkey list, typed value table (filter, sort, CSV) |
| | **Create / modify / delete** values, with an automatic `.reg` backup before every change |
| | Export a key's values as `.reg` (Version 5.00), HTML report snapshot of a key |
| | Open `.reg` files **read-only** (UTF-16LE or UTF-8, Version 5.00 and REGEDIT4), with a line-numbered error list |
| **Backups** | Backup list, content preview, one-click **restore** (the current state is backed up again before restoring) |
| **Activity Log** | Every change attempt: time, action, result (success/failure), message, elevation state, user |

Supported value types:

| Type | Display | Editing |
|---|---|---|
| `REG_SZ`, `REG_EXPAND_SZ` | text | ✅ |
| `REG_MULTI_SZ` | one string per line | ✅ (empty lines not allowed) |
| `REG_DWORD`, `REG_QWORD` | `0x…` + decimal | ✅ (decimal or `0x` hex, overflow rejected) |
| `REG_BINARY` | hex bytes | ✅ (`de ad be ef`, `de,ad`, `0xde` …) |
| Others (`REG_NONE`, `REG_LINK`, resource lists…) | hex | view / export only |

---

## Platform support

| Capability | Windows | Linux | macOS |
|---|---|---|---|
| Read the registry (keys, subkeys, typed values) | ✅ winreg, native 64-bit view | N/A | N/A |
| Create / modify / delete values | ✅ | N/A | N/A |
| Restore from backup | ✅ | N/A | N/A |
| Export a key as `.reg` | ✅ | N/A | N/A |
| View `.reg` files (offline) | ✅ | ✅ | ✅ |
| Backup list / content preview / Activity Log | ✅ | ✅ (usually empty, no registry) | ✅ (usually empty) |
| Elevation | **restart through UAC** | not needed (no registry) | not needed (no registry) |
| Headless self-test (`--self-test`) | reads `HKCU\Software` | reports `"registry": false` | reports `"registry": false` |

On Linux/macOS the registry commands return an `UNSUPPORTED:` error, which the UI shows as "Windows Registry: N/A". No fake keys or values are generated.

`src-tauri/src/gvariant.rs` contains tested helper functions for GNOME dconf/GSettings text formats. They are **not wired to the UI yet** (there is no dconf editing in this version).

---

## Installation

Pre-built installers are published on the [Releases](https://github.com/smyrna-pergamum/logbook-registry-editor/releases) page:

- **Windows:** NSIS `.exe` installer + `.msi`
- **Linux:** `.deb`, `.rpm`, `.AppImage`
- **macOS:** `.app` + `.dmg`

Download the file for your platform, install it, and launch Logbook Registry Editor. Each platform is built on itself via GitHub Actions; pushing a `v*` tag creates a draft release that is published once every platform package has uploaded.

---

## Build

Requirements: **Node.js 20+**, **Rust 1.88+** (stable) and the Tauri 2 system dependencies.

| OS | Additional requirements |
|---|---|
| Windows 10/11 | Visual Studio Build Tools (MSVC + Windows SDK), WebView2 (preinstalled on Windows 11) |
| Linux | `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev build-essential pkg-config` (or the Fedora / Arch equivalents) |
| macOS 11+ | Xcode Command Line Tools (`xcode-select --install`) |

```bash
npm install
npm run tauri dev        # development (live reload)
npm run tauri build      # distributable package
```

Output goes to `src-tauri/target/release/bundle/`:

- **Windows:** NSIS `.exe` installer + `.msi`
- **Linux:** `.deb`, `.rpm`, `.AppImage`
- **macOS:** `.app` + `.dmg`

Each platform is built on itself. `.github/workflows/build.yml` runs `cargo clippy -- -D warnings`, `cargo test --lib` and the headless self-test on all three platforms, then builds the packages with tauri-action (separately for Apple Silicon and Intel on macOS). Pushing a `v*` tag first creates a draft release, which is published once every platform has uploaded.

**UI only:** `npm run dev` → `http://127.0.0.1:5173`, in-memory simulation (nothing is read or written).

**Headless test:**

```bash
logbook-registry-editor --self-test          # JSON report, exit code 0 = success
cd src-tauri && cargo test --lib             # codec, validation, protection rules, backup/restore flow
```

`cargo test` exercises the whole write → back up → restore flow on every operating system, using an in-memory backend instead of the real registry.

To regenerate the icons: `npm run icons` (from `src-tauri/icons/icon.png`).

---

## Security model

Every change is processed in this order: **validate → protection rules → backup → write → audit log**. If any step fails, the registry is not touched.

- **Validation:** The path is normalised (`HKLM` → `HKEY_LOCAL_MACHINE`, unknown hives are rejected, key names ≤ 255 characters). Value data is parsed according to its type (`model::parse_input`): overflowing numbers, invalid hex, NUL characters, empty `REG_MULTI_SZ` lines and values over 1 MB are rejected before they reach the backend.
- **Protected areas:** `HKLM\SAM`, `HKLM\SECURITY` and `HKLM\BCD00000000` are never read, modified or exported.
- **Critical areas:** Changes under `HKLM\SYSTEM`, Winlogon, Image File Execution Options, `HKLM\SOFTWARE\Policies`, `…\CurrentVersion\Policies` and the Windows Defender keys require an extra confirmation.
- **Elevation:** Administrator status is **not** taken from the web layer; the backend checks the process token itself (`GetTokenInformation(TokenElevation)`). Changes outside `HKEY_CURRENT_USER` need an elevated session; the UI then offers a restart through UAC (`ShellExecuteW("runas")`, no arguments passed). There is no silent elevation. Windows still makes the final access decision (`ACCESS_DENIED` is shown as is).
- **Least privilege:** Reads open with `KEY_READ`, value queries with `KEY_QUERY_VALUE`, writes/deletes only with `KEY_SET_VALUE`. Keys are never created implicitly.
- **Backups:** Before each change, the value's previous state is written as a UTF-16LE `.reg` file to `%APPDATA%\LogbookRegistryEditor\backups\` (if the value did not exist: `"name"=-`). Restoring a backup therefore undoes exactly that change. Restore only accepts file names from this folder (`..`, `/`, `\`, `:` are rejected), refuses files with key-deletion lines or malformed lines, and backs up the current state again before applying.
- **Audit log:** `audit.log` (JSON Lines) records every successful **and** failed attempt; value data is truncated to 120 characters.
- **Web layer:** Only the `core:default` permission; no shell, fs, dialog or opener plugins. CSP: `default-src 'self'; script-src 'self'` (no inline scripts), `object-src 'none'`, `form-action 'none'`. Report and CSV files are written to the `Downloads` folder with a sanitised file name only.
- **No subprocesses:** The app never runs external commands or a shell.

Data folder: Windows `%APPDATA%\LogbookRegistryEditor`, macOS `~/Library/Application Support/LogbookRegistryEditor`, Linux `$XDG_DATA_HOME/LogbookRegistryEditor` (default `~/.local/share/...`).

---

## Project structure

```
├── index.html                 app shell (sidebar, topbar, modal, palette)
├── src/
│   ├── main.js                routing, theme, command palette (Ctrl+K), report
│   ├── api.js                 Tauri IPC bridge, ELEVATION_REQUIRED / CONFIRM_CRITICAL flow
│   ├── demo.js                browser preview only: in-memory simulation
│   ├── ui.js                  table, dialog, drawer, toast components
│   ├── pages/registry.js      Registry, Backups and Activity Log screens
│   └── styles.css
└── src-tauri/
    ├── tauri.conf.json        window, CSP, bundle targets (nsis/msi/deb/rpm/appimage/app/dmg)
    ├── capabilities/          core:default only
    └── src/
        ├── main.rs            Tauri commands, --self-test
        ├── lib.rs             data folder, elevation check, helpers
        ├── editor.rs          Backend trait; write / delete / restore / export + protection rules + tests
        ├── platform/
        │   ├── mod.rs         backend selection via cfg, hostname, UAC
        │   └── windows.rs     winreg backend (Windows only)
        ├── paths.rs           hive aliases, protected and critical areas, elevation rules
        ├── model.rs           RegData types, input validation
        ├── regfile.rs         .reg codec (Version 5.00 + REGEDIT4, UTF-16LE/UTF-8)
        ├── safety.rs          backup files, audit.log, timestamps
        └── gvariant.rs        dconf/GSettings text helpers (not wired to the UI yet)
```

To port it to your own Windows-based operating system (e.g. XP-AI OS), add a new file under `platform/` that implements the `editor::Backend` trait (4 functions: `read_key`, `get_value`, `set_value`, `delete_value`) and select it with `cfg` in `platform/mod.rs`. Return `Err("UNSUPPORTED: …")` for anything unsupported; the UI shows it as N/A.

---

## Known limitations

See the [Roadmap](#roadmap) for planned fixes.

- Creating, renaming and deleting keys is not supported yet (value operations only).
- `.reg` export covers a single key, not its subkeys. `.reg` import is view-only and is not applied to the registry.
- WOW6432Node (32-bit view) is not offered as a separate view; browse `HKLM\SOFTWARE\WOW6432Node` directly.
- No editing on non-Windows platforms (by design).

---

## Roadmap

| Status | Goal |
|---|---|
| ✅ Done | Real registry read/write/delete, `.reg` backup before every change, restore, audit log, critical-area confirmation, UAC, honest N/A + `.reg` viewer on Linux/macOS, CI on 3 platforms |
| 🔜 Next | Create / rename / delete keys (with backup) |
| 🔜 Next | **Apply** `.reg` imports to the registry: preview + diff + automatic backup + confirmation |
| 🔜 Next | Recursive `.reg` export including subkeys |
| 🗓️ Planned | WOW6432Node (32-bit) view toggle, bookmarks / favourites, search inside the registry |
| 🗓️ Planned | Per-key change history timeline and comparing two backups |
| 🗓️ Planned | dconf/GSettings editing on Linux (`gvariant.rs` helpers ready), reading macOS `defaults` |
| 🗓️ Planned | `platform/` backend for the author's own Windows-based operating system (XP-AI OS) |
| 💡 Idea | Signed / hashed backups, audit log export (JSON for SIEM), UI languages EN/TR/DE |

Suggestions are welcome as an [issue](https://github.com/smyrna-pergamum/logbook-registry-editor/issues).

---

## Contributing

Contributions are welcome. Details: [CONTRIBUTING.md](CONTRIBUTING.md).

1. Fork the repo and create a branch from `main` (`feat/...`, `fix/...`, `docs/...`).
2. Make your changes and check them locally:
   ```bash
   npm ci && npm run build
   cd src-tauri
   cargo fmt
   cargo clippy --all-targets -- -D warnings
   cargo test --lib
   ```
3. Every new operation that touches the registry must follow **validate → protect → back up → write → audit log** and be tested with the in-memory backend in `editor.rs`.
4. Return `Err("UNSUPPORTED: …")` for anything unsupported on non-Windows platforms; never produce fake data.
5. Open a pull request describing what changed, why, and how you tested it. Attach screenshots for UI changes.

If you find a security vulnerability, please use GitHub's **Security → Report a vulnerability** instead of a public issue.

---

## Changelog

### Unreleased: audit fixes ([PR #1](https://github.com/smyrna-pergamum/logbook-registry-editor/pull/1), merged into `main`)

**Critical**
- The write, delete and restore commands **wrote nothing to the registry**, but returned "Value saved / deleted / restored" and logged a success in the audit log. The backup file was never created either (only a file name was generated). Real winreg operations now run through `editor.rs` + `platform/windows.rs`; if the backup cannot be written the change is cancelled; failed attempts are logged as `ok: false`.
- Reading HKCR / HKU / HKCC showed **HKEY_CURRENT_USER data**; only `REG_SZ` values were listed and other types skipped silently; subkeys were never read; a key that could not be opened looked like an empty key. All fixed.
- The edit dialog always preselected `REG_SZ`, so saving a `REG_DWORD` would have silently turned it into a string. The current type is now preselected, and changing the type asks for confirmation.
- An invalid path silently redirected writes to `HKCU\Software\Logbook`. An error is returned now.
- Elevation status (`elevated`) came from the UI as a parameter (always sent as `false`). The backend now reads it from the process token.

**Important**
- `cargo clippy -- -D warnings` failed on Linux/macOS (unused variables), so the CI test stage was red on those platforms.
- Extra confirmation for critical areas (`HKLM\SYSTEM`, Winlogon, IFEO, Policies, Defender).
- Restore backs up the current state first and refuses files with key deletions or errors; the UI has a confirmation dialog and a result message.
- Linux/macOS: the registry is shown as N/A and an offline `.reg` viewer is available; the UAC button no longer silently does nothing on these platforms.
- `.reg` export now uses the Rust codec (the previous JS version produced invalid files with unquoted names, wrong types and unescaped backslashes).
- `.reg` import showed "Parsed undefined operation(s)"; the file content is now shown readably and the file picker supports UTF-16LE.
- A non-existent `snapshot` command was called every 2 seconds (constant errors in the desktop app, unrelated fake CPU/RAM/NET values in the browser). Removed.
- The "Create restore point backup" and "Windows tool" entries in the command palette did nothing. Removed and replaced with hive shortcuts.

**Minor**
- Subkey buttons were not clickable → key navigation, address bar, up and hive buttons added; creating new values added; the table refreshes after every action.
- Missing `src/assets/favicon.png` and `logo.svg` (404) → the existing `src-tauri/icons/` files are used. Fixed the non-existent `g2-1` grid class.
- An inline `onclick` was blocked by the CSP → converted to an event listener. CSP tightened.
- `devUrl` `localhost` → `127.0.0.1` (Vite only binds to 127.0.0.1). AppImage bundle target added.
- `npm run icons` pointed to a non-existent `design/icon-1024.png`.
- Removed the unused `plist` dependency, moved `libc` to Unix only, added `rust-version = "1.88"` (`slice::as_chunks`).
- Data folder on Linux is XDG instead of `~/LogbookRegistryEditor`, on macOS `Application Support`.
- `save_report` returned its error message as if it were a saved file path.
- CI: default permission `contents: read`, `write` only for release jobs; headless self-test step added.
- README, package descriptions and release notes claimed features that did not exist (dconf/GSettings and macOS defaults editing); corrected.

---

## License

MIT, see [LICENSE](LICENSE).
