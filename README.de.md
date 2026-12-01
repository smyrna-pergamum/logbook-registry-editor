# Logbook Registry Editor

[🇬🇧 English](README.md) · [🇹🇷 Türkçe](README.tr.md) · **🇩🇪 Deutsch**

**Sicherer Editor für die Windows-Registrierung (Registry)**: Tauri 2 + Rust + Vanilla JS.

> Das *Logbook* (Logbuch) eines Schiffes hält alles, was an Bord geschieht, mit Zeitstempel fest.
> Der Logbook Registry Editor sichert jede Änderung an der Registry zuerst, führt sie dann aus und protokolliert sie.

**Grundsatz:** Logbook erfindet keine Daten, die das Betriebssystem nicht liefert. Die Windows-Registry gibt es nur unter Windows. Unter Linux und macOS wird die Registry als **N/A** angezeigt, und die Anwendung arbeitet nur als Offline-Betrachter für `.reg`-Dateien. Im Browser-Vorschaumodus (`npm run dev`) sind alle Daten simuliert; ein dauerhaftes Banner oben im Fenster weist darauf hin.

![CI](https://img.shields.io/github/actions/workflow/status/smyrna-pergamum/logbook-registry-editor/build.yml?label=CI)
![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Release](https://img.shields.io/github/v/release/smyrna-pergamum/logbook-registry-editor?label=release)
![Tauri](https://img.shields.io/badge/built%20with-Tauri-24C8DF.svg?logo=tauri)

---

## Inhalt

- [Schnellstart](#schnellstart)
- [Screenshots](#screenshots)
- [Funktionen](#funktionen)
- [Plattformunterstützung](#plattformunterstützung)
- [Installation](#installation)
- [Build](#build)
- [Sicherheitsmodell](#sicherheitsmodell)
- [Projektstruktur](#projektstruktur)
- [Bekannte Einschränkungen](#bekannte-einschränkungen)
- [Roadmap](#roadmap)
- [Mitwirken](#mitwirken)
- [Änderungsprotokoll](#änderungsprotokoll)
- [Lizenz](#lizenz)

---

## Schnellstart

Installieren Sie die App aus dem neuesten [Release](https://github.com/smyrna-pergamum/logbook-registry-editor/releases), dann:

1. Öffnen Sie den **Logbook Registry Editor**.
2. Geben Sie in der Adressleiste einen Hive-Pfad wie `HKCU\Software` ein und drücken Sie Enter.
3. Wählen Sie einen Wert, bearbeiten Sie ihn und speichern Sie — ein `.reg`-Backup wird automatisch vor der Änderung erstellt.

Oder aus dem Quellcode ausführen:

```bash
npm install
npm run tauri dev
```

Die Benutzeroberfläche läuft im Browser-Vorschaumodus unter `http://127.0.0.1:5173` (simulierte Daten).

---

## Screenshots

| Registry-Browser | Wert bearbeiten (Hinweis auf automatische Sicherung) |
|---|---|
| ![Registry](docs/screenshots/registry.png) | ![Wert bearbeiten](docs/screenshots/edit-value.png) |
| **Sicherungen** | **Aktivitätsprotokoll** |
| ![Sicherungen](docs/screenshots/backups.png) | ![Aktivitätsprotokoll](docs/screenshots/activity-log.png) |

*Die Bilder stammen aus dem Browser-Vorschaumodus (`npm run dev`). Die Daten sind simuliert, das obere Banner zeigt „SIMULATED DATA“. In der Desktop-Anwendung wird unter Windows die echte Registry angezeigt, unter Linux/macOS der Offline-`.reg`-Betrachter.*

---

## Funktionen

| Bereich | Inhalt |
|---|---|
| **Registry** | Fünf Hives (HKCR, HKCU, HKLM, HKU, HKCC), Adressleiste (akzeptiert `HKLM\...`, `Computer\...` und `/` als Trennzeichen), eine Ebene nach oben, Liste der Unterschlüssel, typisierte Wertetabelle (Filter, Sortierung, CSV) |
| | Werte **anlegen / ändern / löschen**, vor jeder Änderung automatisch mit `.reg`-Sicherung |
| | Werte eines Schlüssels als `.reg` exportieren (Version 5.00), HTML-Bericht als Momentaufnahme des Schlüssels |
| | `.reg`-Dateien **schreibgeschützt** öffnen (UTF-16LE oder UTF-8, Version 5.00 und REGEDIT4), Fehlerliste mit Zeilennummern |
| **Backups** | Liste der Sicherungen, Inhaltsvorschau, **Wiederherstellung** mit einem Klick (vorher wird der aktuelle Zustand erneut gesichert) |
| **Activity Log** | Jeder Änderungsversuch: Zeit, Aktion, Ergebnis (erfolgreich/fehlgeschlagen), Meldung, Rechtestatus, Benutzer |

Unterstützte Werttypen:

| Typ | Anzeige | Bearbeitung |
|---|---|---|
| `REG_SZ`, `REG_EXPAND_SZ` | Text | ✅ |
| `REG_MULTI_SZ` | ein Text pro Zeile | ✅ (leere Zeilen nicht erlaubt) |
| `REG_DWORD`, `REG_QWORD` | `0x…` + dezimal | ✅ (dezimal oder `0x`-Hex, Überlauf wird abgelehnt) |
| `REG_BINARY` | Hex-Bytes | ✅ (`de ad be ef`, `de,ad`, `0xde` …) |
| Andere (`REG_NONE`, `REG_LINK`, Ressourcenlisten …) | Hex | nur Anzeige / Export |

---

## Plattformunterstützung

| Fähigkeit | Windows | Linux | macOS |
|---|---|---|---|
| Registry lesen (Schlüssel, Unterschlüssel, typisierte Werte) | ✅ winreg, native 64-Bit-Ansicht | N/A | N/A |
| Werte anlegen / ändern / löschen | ✅ | N/A | N/A |
| Wiederherstellung aus Sicherung | ✅ | N/A | N/A |
| Schlüssel als `.reg` exportieren | ✅ | N/A | N/A |
| `.reg`-Dateien anzeigen (offline) | ✅ | ✅ | ✅ |
| Sicherungsliste / Inhaltsvorschau / Activity Log | ✅ | ✅ (meist leer, da keine Registry) | ✅ (meist leer) |
| Rechteerhöhung | **Neustart über UAC** | nicht nötig (keine Registry) | nicht nötig (keine Registry) |
| Headless-Selbsttest (`--self-test`) | liest `HKCU\Software` | meldet `"registry": false` | meldet `"registry": false` |

Unter Linux/macOS geben die Registry-Befehle den Fehler `UNSUPPORTED:` zurück; die Oberfläche zeigt „Windows Registry: N/A“. Es werden keine falschen Schlüssel oder Werte erzeugt.

`src-tauri/src/gvariant.rs` enthält getestete Hilfsfunktionen für die Textformate von GNOME dconf/GSettings. Sie sind **noch nicht an die Oberfläche angebunden** (dconf-Bearbeitung gibt es in dieser Version nicht).

---

## Installation

Vorgefertigte Installationsdateien werden auf der [Releases](https://github.com/smyrna-pergamum/logbook-registry-editor/releases)-Seite veröffentlicht:

- **Windows:** NSIS-`.exe`-Installer + `.msi`
- **Linux:** `.deb`, `.rpm`, `.AppImage`
- **macOS:** `.app` + `.dmg`

Laden Sie die Datei für Ihre Plattform herunter, installieren Sie sie und starten Sie den Logbook Registry Editor. Jede Plattform wird über GitHub Actions auf sich selbst gebaut; ein `v*`-Tag erstellt einen Release-Entwurf, der veröffentlicht wird, sobald alle Plattformpakete hochgeladen sind.

---

## Build

Voraussetzungen: **Node.js 20+**, **Rust 1.88+** (stable) und die Systemabhängigkeiten von Tauri 2.

| OS | Zusätzlich erforderlich |
|---|---|
| Windows 10/11 | Visual Studio Build Tools (MSVC + Windows SDK), WebView2 (unter Windows 11 vorinstalliert) |
| Linux | `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev build-essential pkg-config` (bzw. Entsprechungen für Fedora / Arch) |
| macOS 11+ | Xcode Command Line Tools (`xcode-select --install`) |

```bash
npm install
npm run tauri dev        # Entwicklung (Live-Reload)
npm run tauri build      # Installationspaket
```

Die Ergebnisse liegen unter `src-tauri/target/release/bundle/`:

- **Windows:** NSIS-`.exe`-Installer + `.msi`
- **Linux:** `.deb`, `.rpm`, `.AppImage`
- **macOS:** `.app` + `.dmg`

Jede Plattform wird auf sich selbst gebaut. `.github/workflows/build.yml` führt auf allen drei Plattformen `cargo clippy -- -D warnings`, `cargo test --lib` und den Headless-Selbsttest aus und erzeugt danach mit tauri-action die Pakete (für macOS getrennt für Apple Silicon und Intel). Bei einem `v*`-Tag wird zuerst ein Release-Entwurf angelegt und erst veröffentlicht, wenn alle Plattformen hochgeladen sind.

**Nur die Oberfläche:** `npm run dev` → `http://127.0.0.1:5173`, In-Memory-Simulation (es wird nichts gelesen oder geschrieben).

**Headless-Test:**

```bash
logbook-registry-editor --self-test          # JSON-Bericht, Exit-Code 0 = erfolgreich
cd src-tauri && cargo test --lib             # Codec, Validierung, Schutzregeln, Sicherungs-/Wiederherstellungsablauf
```

`cargo test` prüft den kompletten Ablauf Schreiben → Sichern → Wiederherstellen auf jedem Betriebssystem, mit einem In-Memory-Backend statt der echten Registry.

Icons neu erzeugen: `npm run icons` (aus `src-tauri/icons/icon.png`).

---

## Sicherheitsmodell

Jede Änderung wird in dieser Reihenfolge verarbeitet: **Validierung → Schutzregeln → Sicherung → Schreiben → Protokoll**. Schlägt ein Schritt fehl, wird die Registry nicht angefasst.

- **Validierung:** Der Pfad wird normalisiert (`HKLM` → `HKEY_LOCAL_MACHINE`, unbekannte Hives werden abgelehnt, Schlüsselname ≤ 255 Zeichen). Die Wertdaten werden je nach Typ geparst (`model::parse_input`): Zahlenüberläufe, ungültiges Hex, NUL-Zeichen, leere `REG_MULTI_SZ`-Zeilen und Werte über 1 MB werden abgelehnt, bevor sie das Backend erreichen.
- **Geschützte Bereiche:** `HKLM\SAM`, `HKLM\SECURITY` und `HKLM\BCD00000000` werden nie gelesen, geändert oder exportiert.
- **Kritische Bereiche:** Änderungen unter `HKLM\SYSTEM`, Winlogon, Image File Execution Options, `HKLM\SOFTWARE\Policies`, `…\CurrentVersion\Policies` und den Windows-Defender-Schlüsseln erfordern eine zusätzliche Bestätigung.
- **Rechte:** Die Administratorrechte werden **nicht** von der Weboberfläche übernommen. Das Backend prüft das Prozess-Token selbst (`GetTokenInformation(TokenElevation)`). Änderungen außerhalb von `HKEY_CURRENT_USER` erfordern eine erhöhte Sitzung; die Oberfläche bietet dann einen Neustart über UAC an (`ShellExecuteW("runas")`, ohne Argumente). Es gibt keine stille Rechteerhöhung. Die endgültige Zugriffskontrolle liegt weiterhin bei Windows (`ACCESS_DENIED` wird unverändert angezeigt).
- **Minimale Zugriffsrechte:** Lesen öffnet mit `KEY_READ`, Wertabfragen mit `KEY_QUERY_VALUE`, Schreiben/Löschen nur mit `KEY_SET_VALUE`. Schlüssel werden nicht implizit angelegt.
- **Sicherungen:** Vor jeder Änderung wird der vorherige Zustand des Werts als UTF-16LE-`.reg` unter `%APPDATA%\LogbookRegistryEditor\backups\` gespeichert (existiert der Wert nicht, `"name"=-`). Das Wiederherstellen einer Sicherung macht also genau diese Änderung rückgängig. Die Wiederherstellung akzeptiert nur Dateinamen aus diesem Ordner (`..`, `/`, `\`, `:` werden abgelehnt), wendet keine Dateien mit Schlüssel-Löschzeilen oder fehlerhaften Zeilen an und sichert vor dem Anwenden den aktuellen Zustand erneut.
- **Protokoll:** `audit.log` (JSON Lines) enthält jeden erfolgreichen **und** fehlgeschlagenen Versuch; Wertdaten werden auf 120 Zeichen gekürzt.
- **Weboberfläche:** Nur die Berechtigung `core:default`; keine Shell-, fs-, dialog- oder opener-Plugins. CSP: `default-src 'self'; script-src 'self'` (keine Inline-Skripte), `object-src 'none'`, `form-action 'none'`. Berichte und CSV-Dateien werden nur mit bereinigtem Dateinamen in den Ordner `Downloads` geschrieben.
- **Keine Unterprozesse:** Die Anwendung führt keine externen Befehle und keine Shell aus.

Datenordner: Windows `%APPDATA%\LogbookRegistryEditor`, macOS `~/Library/Application Support/LogbookRegistryEditor`, Linux `$XDG_DATA_HOME/LogbookRegistryEditor` (Standard `~/.local/share/...`).

---

## Projektstruktur

```
├── index.html                 App-Gerüst (Sidebar, Topbar, Modal, Befehlspalette)
├── src/
│   ├── main.js                Routing, Theme, Befehlspalette (Strg+K), Bericht
│   ├── api.js                 Tauri-IPC-Brücke, ELEVATION_REQUIRED / CONFIRM_CRITICAL-Ablauf
│   ├── demo.js                nur Browser-Vorschau: In-Memory-Simulation
│   ├── ui.js                  Tabellen, Dialoge, Drawer, Toasts
│   ├── pages/registry.js      Registry-, Backups- und Activity-Log-Ansicht
│   └── styles.css
└── src-tauri/
    ├── tauri.conf.json        Fenster, CSP, Paketziele (nsis/msi/deb/rpm/appimage/app/dmg)
    ├── capabilities/          nur core:default
    └── src/
        ├── main.rs            Tauri-Befehle, --self-test
        ├── lib.rs             Datenordner, Rechteprüfung, Hilfsfunktionen
        ├── editor.rs          Backend-Trait; Schreiben / Löschen / Wiederherstellen / Export + Schutzregeln + Tests
        ├── platform/
        │   ├── mod.rs         Backend-Auswahl per cfg, Hostname, UAC
        │   └── windows.rs     winreg-Backend (nur Windows)
        ├── paths.rs           Hive-Aliase, geschützte und kritische Bereiche, Rechteregeln
        ├── model.rs           RegData-Typen, Eingabevalidierung
        ├── regfile.rs         .reg-Codec (Version 5.00 + REGEDIT4, UTF-16LE/UTF-8)
        ├── safety.rs          Sicherungsdateien, audit.log, Zeitstempel
        └── gvariant.rs        dconf/GSettings-Texthelfer (noch nicht an die Oberfläche angebunden)
```

Für eine Portierung auf ein eigenes Windows-basiertes Betriebssystem (z. B. XP-AI OS) genügt eine neue Datei unter `platform/`, die den Trait `editor::Backend` implementiert (4 Funktionen: `read_key`, `get_value`, `set_value`, `delete_value`), ausgewählt per `cfg` in `platform/mod.rs`. Für alles Nicht-Unterstützte `Err("UNSUPPORTED: …")` zurückgeben; die Oberfläche zeigt dann N/A.

---

## Bekannte Einschränkungen

Geplante Lösungen siehe [Roadmap](#roadmap).

- Schlüssel anlegen, umbenennen und löschen ist noch nicht möglich (nur Wertoperationen).
- Der `.reg`-Export umfasst einen einzelnen Schlüssel, keine Unterschlüssel. Der `.reg`-Import ist nur eine Anzeige und wird nicht auf die Registry angewendet.
- WOW6432Node (32-Bit-Ansicht) wird nicht als eigene Ansicht angeboten; der Pfad `HKLM\SOFTWARE\WOW6432Node` ist direkt erreichbar.
- Auf Nicht-Windows-Plattformen gibt es keine Bearbeitung (beabsichtigt).

---

## Roadmap

| Status | Ziel |
|---|---|
| ✅ Erledigt | Echtes Lesen/Schreiben/Löschen in der Registry, `.reg`-Sicherung vor jeder Änderung, Wiederherstellung, Protokoll, Bestätigung für kritische Bereiche, UAC, ehrliches N/A + `.reg`-Betrachter unter Linux/macOS, CI auf 3 Plattformen |
| 🔜 Als Nächstes | Schlüssel anlegen / umbenennen / löschen (mit Sicherung) |
| 🔜 Als Nächstes | `.reg`-Import auf die Registry **anwenden**: Vorschau + Diff + automatische Sicherung + Bestätigung |
| 🔜 Als Nächstes | Rekursiver `.reg`-Export inklusive Unterschlüsseln |
| 🗓️ Geplant | Umschalter für WOW6432Node (32 Bit), Lesezeichen / Favoriten, Suche in der Registry |
| 🗓️ Geplant | Änderungsverlauf als Zeitleiste (pro Schlüssel) und Vergleich zweier Sicherungen |
| 🗓️ Geplant | dconf/GSettings-Bearbeitung unter Linux (`gvariant.rs`-Helfer vorhanden), `defaults` lesen unter macOS |
| 🗓️ Geplant | `platform/`-Backend für das eigene Windows-basierte Betriebssystem (XP-AI OS) |
| 💡 Idee | Signierte / gehashte Sicherungen, Export des Protokolls (JSON für SIEM), Oberflächensprachen TR/DE/EN |

Vorschläge gerne als [Issue](https://github.com/smyrna-pergamum/logbook-registry-editor/issues).

---

## Mitwirken

Beiträge sind willkommen. Details: [CONTRIBUTING.md](CONTRIBUTING.md).

1. Repository forken und einen Branch von `main` anlegen (`feat/...`, `fix/...`, `docs/...`).
2. Änderungen vornehmen und lokal prüfen:
   ```bash
   npm ci && npm run build
   cd src-tauri
   cargo fmt
   cargo clippy --all-targets -- -D warnings
   cargo test --lib
   ```
3. Jede neue Operation, die die Registry berührt, muss der Reihenfolge **Validierung → Schutz → Sicherung → Schreiben → Protokoll** folgen und mit dem In-Memory-Backend in `editor.rs` getestet werden.
4. Für alles, was auf Nicht-Windows-Plattformen nicht unterstützt wird, `Err("UNSUPPORTED: …")` zurückgeben; keine Fantasiedaten erzeugen.
5. Pull Request öffnen: was geändert wurde, warum, und wie es getestet wurde. Bei Oberflächenänderungen bitte Screenshots anhängen.

Sicherheitslücken bitte nicht als öffentliches Issue melden, sondern über GitHubs **Security → Report a vulnerability**.

---

## Änderungsprotokoll

### Unveröffentlicht: Audit-Korrekturen ([PR #1](https://github.com/smyrna-pergamum/logbook-registry-editor/pull/1), in `main` zusammengeführt)

**Kritisch**
- Die Befehle zum Schreiben, Löschen und Wiederherstellen haben **nichts in die Registry geschrieben**, aber „Value saved / deleted / restored“ gemeldet und im Protokoll als erfolgreich verbucht. Auch die Sicherungsdatei wurde nie angelegt (nur ein Dateiname erzeugt). Jetzt laufen echte winreg-Operationen über `editor.rs` + `platform/windows.rs`; kann die Sicherung nicht geschrieben werden, wird die Änderung abgebrochen; fehlgeschlagene Versuche werden als `ok: false` protokolliert.
- Beim Lesen zeigten die Pfade HKCR / HKU / HKCC **Daten aus HKEY_CURRENT_USER**; nur `REG_SZ`-Werte wurden aufgelistet, andere Typen stillschweigend übersprungen; Unterschlüssel wurden nie gelesen; ein nicht öffnbarer Schlüssel sah aus wie ein leerer. Alles behoben.
- Der Bearbeitungsdialog wählte immer `REG_SZ` vor; beim Speichern eines `REG_DWORD` wäre der Typ stillschweigend zu Text geworden. Jetzt ist der aktuelle Typ vorausgewählt, und ein Typwechsel verlangt eine eigene Bestätigung.
- Bei ungültigem Pfad wurde der Schreibvorgang stillschweigend nach `HKCU\Software\Logbook` umgeleitet. Jetzt wird ein Fehler zurückgegeben.
- Der Administratorstatus (`elevated`) kam als Parameter von der Oberfläche (die immer `false` sendete). Jetzt bestimmt das Backend ihn aus dem Prozess-Token.

**Wichtig**
- `cargo clippy -- -D warnings` schlug unter Linux/macOS fehl (unbenutzte Variablen), dadurch war die Testphase der CI auf diesen Plattformen rot.
- Zusätzliche Bestätigung für kritische Bereiche (`HKLM\SYSTEM`, Winlogon, IFEO, Policies, Defender).
- Die Wiederherstellung sichert zuerst den aktuellen Zustand, lehnt Dateien mit Schlüssellöschungen oder Fehlern ab; die Oberfläche hat einen Bestätigungsdialog und eine Ergebnismeldung.
- Linux/macOS: Registry wird als N/A angezeigt, ein Offline-`.reg`-Betrachter steht bereit; der UAC-Knopf wirkt auf diesen Plattformen nicht mehr, als täte er still nichts.
- Der `.reg`-Export läuft jetzt über den Rust-Codec (vorher erzeugte JS ungültige Dateien mit unquotierten Namen, falschen Typen und nicht maskierten Backslashes).
- Der `.reg`-Import zeigte „Parsed undefined operation(s)“; jetzt wird der Dateiinhalt lesbar angezeigt, die Dateiauswahl unterstützt UTF-16LE.
- Der nicht existierende Befehl `snapshot` wurde alle 2 Sekunden aufgerufen (Dauerfehler im Desktop, im Browser falsche CPU/RAM/NET-Werte ohne Bezug zur Registry). Entfernt.
- Die Einträge „Create restore point backup“ und „Windows tool“ in der Befehlspalette taten nichts. Entfernt; stattdessen Hive-Kurzbefehle.

**Klein**
- Unterschlüssel waren nicht anklickbar → Schlüsselnavigation, Adressleiste, „nach oben“ und Hive-Knöpfe; Anlegen neuer Werte; die Tabelle wird nach jeder Aktion aktualisiert.
- Fehlende `src/assets/favicon.png` und `logo.svg` (404) → vorhandene Dateien aus `src-tauri/icons/`. Nicht existierende Grid-Klasse `g2-1` korrigiert.
- Inline-`onclick` wurde von der CSP blockiert → in einen Event-Listener umgewandelt. CSP verschärft.
- `devUrl` `localhost` → `127.0.0.1` (Vite bindet nur an 127.0.0.1). AppImage-Paketziel hinzugefügt.
- `npm run icons` verwies auf die nicht existierende Datei `design/icon-1024.png`.
- Unbenutzte Abhängigkeit `plist` entfernt, `libc` nur noch für Unix, `rust-version = "1.88"` ergänzt (`slice::as_chunks`).
- Datenordner unter Linux XDG statt `~/LogbookRegistryEditor`, unter macOS `Application Support`.
- `save_report` gab eine Fehlermeldung wie einen erfolgreichen Dateipfad zurück.
- CI: Standardberechtigung `contents: read`, nur Release-Jobs mit `write`; Schritt für den Headless-Selbsttest ergänzt.
- README, Paketbeschreibungen und Release-Notes beanspruchten nicht vorhandene Funktionen (Bearbeitung von dconf/GSettings und macOS defaults); korrigiert.

---

## Lizenz

MIT, siehe [LICENSE](LICENSE).
