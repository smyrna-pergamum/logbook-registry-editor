# Katkı rehberi · Leitfaden für Beiträge

[🇹🇷 Türkçe](#türkçe) · [🇩🇪 Deutsch](#deutsch)

---

## Türkçe

Logbook Registry Editor'a katkıda bulunmak istediğiniz için teşekkürler.

### Başlamadan önce
- Büyük değişiklikler için önce bir [issue](https://github.com/smyrna-pergamum/logbook-registry-editor/issues) açıp yaklaşımı tartışın.
- Güvenlik açıklarını herkese açık issue olarak değil, **Security → Report a vulnerability** üzerinden bildirin.

### Geliştirme ortamı
Gereksinimler ve platforma özel bağımlılıklar için [README](README.md#derleme) dosyasındaki "Derleme" bölümüne bakın.

```bash
npm ci
npm run dev              # yalnızca arayüz, simülasyon verisi
npm run tauri dev        # masaüstü uygulaması
```

### Pull request'ten önce kontrol listesi
```bash
npm run build
cd src-tauri
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test --lib
```

- [ ] Registry'ye dokunan her işlem **doğrulama → koruma kuralları → yedek → yazma → denetim kaydı** sırasını izliyor.
- [ ] Yeni mantık, `editor.rs` içindeki bellek içi backend ile test edildi (gerçek registry gerekmez).
- [ ] Windows dışı platformlarda desteklenmeyen işlemler `Err("UNSUPPORTED: …")` döndürüyor; sahte veri yok.
- [ ] Web katmanına yeni izin veya eklenti eklenmedi (yalnızca `core:default`). Eklendiyse PR'da gerekçesi açıklandı.
- [ ] Arayüz değişiklikleri için ekran görüntüsü eklendi; gerekiyorsa `docs/screenshots/` güncellendi.
- [ ] README.md (TR) ve README.de.md (DE) gerekiyorsa güncellendi.

### Dal ve commit adları
- Dallar: `feat/...`, `fix/...`, `docs/...`, `refactor/...`
- Commit mesajları kısa ve emir kipinde olmalı, ör. `fix: reject restore files with key deletions`.

---

## Deutsch

Danke, dass du zum Logbook Registry Editor beitragen möchtest.

### Bevor du anfängst
- Größere Änderungen bitte zuerst in einem [Issue](https://github.com/smyrna-pergamum/logbook-registry-editor/issues) besprechen.
- Sicherheitslücken nicht öffentlich melden, sondern über **Security → Report a vulnerability**.

### Entwicklungsumgebung
Voraussetzungen und plattformspezifische Abhängigkeiten stehen im Abschnitt „Build“ der [README](README.de.md#build).

```bash
npm ci
npm run dev              # nur Oberfläche, simulierte Daten
npm run tauri dev        # Desktop-Anwendung
```

### Checkliste vor dem Pull Request
```bash
npm run build
cd src-tauri
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test --lib
```

- [ ] Jede Operation, die die Registry berührt, folgt der Reihenfolge **Validierung → Schutzregeln → Sicherung → Schreiben → Protokoll**.
- [ ] Neue Logik ist mit dem In-Memory-Backend in `editor.rs` getestet (keine echte Registry nötig).
- [ ] Auf Nicht-Windows-Plattformen geben nicht unterstützte Operationen `Err("UNSUPPORTED: …")` zurück; keine Fantasiedaten.
- [ ] Keine neuen Berechtigungen oder Plugins für die Weboberfläche (nur `core:default`). Falls doch, ist das im PR begründet.
- [ ] Screenshots für Oberflächenänderungen angehängt; `docs/screenshots/` bei Bedarf aktualisiert.
- [ ] README.md (TR) und README.de.md (DE) bei Bedarf aktualisiert.

### Branch- und Commit-Namen
- Branches: `feat/...`, `fix/...`, `docs/...`, `refactor/...`
- Commit-Nachrichten kurz und im Imperativ, z. B. `fix: reject restore files with key deletions`.
