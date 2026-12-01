# Logbook Registry Editor — release notes

## v{{VERSION}}

Logbook Registry Editor v{{VERSION}} — a safe Windows Registry editor with an automatic `.reg` backup before every change.

- Browse all five hives, keys and typed values (REG_SZ, REG_EXPAND_SZ, REG_MULTI_SZ, REG_DWORD, REG_QWORD, REG_BINARY, other types shown as hex)
- Create, modify and delete values; a `.reg` backup of the previous state is written first
- One-click restore from the Backups page (the current state is backed up again before restoring)
- Audit trail of every change attempt (arguments, result, elevation state)
- Export a key as `.reg`; open `.reg` files (Version 5.00 and REGEDIT4) read-only
- Protected areas (SAM / SECURITY / BCD) are never read or modified; system-critical areas need an extra confirmation

### Platforms

- Windows (NSIS / MSI): full registry editor
- Linux (deb / rpm / AppImage) and macOS (app / dmg): offline `.reg` viewer, backups and activity log only — the Windows Registry does not exist there and is shown as N/A

### Known limitations

- Changes outside HKEY_CURRENT_USER require an elevated session (UAC restart)
- Keys cannot be created, renamed or deleted yet; export covers one key without its subkeys
