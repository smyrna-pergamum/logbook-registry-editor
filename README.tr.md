<p align="center">
  <img src="src-tauri/icons/icon.png" width="112" alt="Logbook Registry Editor simgesi">
</p>

<h1 align="center">Logbook Registry Editor</h1>

<p align="center">
  <b>Güvenli Windows Kayıt Defteri (Registry) düzenleyicisi</b> — Tauri 2 + Rust + vanilla JS.<br>
  Registry'deki her değişiklik önce yedeklenir, sonra uygulanır ve kayda geçirilir.
</p>

<p align="center">
  <a href="https://github.com/smyrna-pergamum/logbook-registry-editor/releases/latest"><img src="https://img.shields.io/github/v/release/smyrna-pergamum/logbook-registry-editor?color=2D7659&label=sürüm" alt="En son sürüm"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/smyrna-pergamum/logbook-registry-editor?color=2D7659" alt="Lisans: MIT"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-173C33" alt="Platform: Windows 10/11">
  <a href="https://github.com/smyrna-pergamum/logbook-registry-editor/releases"><img src="https://img.shields.io/github/downloads/smyrna-pergamum/logbook-registry-editor/total?color=2D7659" alt="İndirme sayısı"></a>
</p>

<p align="center">
  <a href="https://github.com/smyrna-pergamum/logbook-registry-editor/releases/latest"><b>⬇ Windows için indirin</b></a>
  &nbsp;·&nbsp; <a href="#özellikler">Özellikler</a>
  &nbsp;·&nbsp; <a href="#hızlı-başlangıç">Hızlı başlangıç</a>
  &nbsp;·&nbsp; <a href="#platform-desteği">Platform desteği</a>
  &nbsp;·&nbsp; <a href="#güvenlik-modeli">Güvenlik modeli</a>
  &nbsp;·&nbsp; <a href="#yol-haritası">Yol haritası</a>
</p>

![Logbook Registry Editor: registry gezgini, otomatik yedekli değer düzenleme, yedekler ve etkinlik kaydı](docs/screenshots/registry.png)

Logbook Registry Editor, Tauri 2, Rust ve vanilla JavaScript ile oluşturulmuş güvenli bir Windows Kayıt Defteri düzenleyicisidir.

> Gemilerde *logbook* (seyir defteri), gemide olan her şeyin zaman damgasıyla kaydedildiği defterdir.
> Logbook Registry Editor da registry'de yapılan her değişikliği önce yedekler, sonra uygular ve kayda geçirir.

**İlke:** Logbook işletim sisteminin vermediği hiçbir veriyi uydurmaz. Windows Registry yalnızca Windows'ta vardır; Linux ve macOS'ta registry **N/A** olarak gösterilir ve uygulama yalnızca çevrimdışı `.reg` görüntüleyici olarak çalışır. Tarayıcı önizleme modunda (`npm run dev`) tüm veriler simülasyondur ve bu, ekranın üst kısmında sürekli bir bantla belirtilir.

## Özellikler

- **Registry gezgini:** Beş hive (HKCR, HKCU, HKLM, HKU, HKCC), adres çubuğu (`HKLM\...`, `Computer\...`, `/` ayraçları kabul edilir), üst anahtara çıkma, alt anahtar listesi, tipli değer tablosu (filtre, sıralama, CSV dışa aktarma).
- **Tipli değer düzenleme:** Değer oluşturma, değiştirme ve silme — her değişiklikten önce otomatik `.reg` yedeği.
- **`.reg` dışa aktarma:** Anahtarın değerlerini `.reg` (Version 5.00) olarak dışa aktarma ve anahtarın HTML rapor anlık görüntüsü oluşturma.
- **Çevrimdışı `.reg` görüntüleyici:** `.reg` dosyasını salt okunur açma (UTF-16LE veya UTF-8, Version 5.00 ve REGEDIT4), satır numaralı hata listesi.
- **Yedekler:** Yedek listesi, içerik önizleme, tek tıkla **geri yükleme** (geri yüklemeden önce mevcut durum yeniden yedeklenir).
- **Etkinlik kaydı:** Her değişiklik denemesi: zaman, eylem, sonuç (başarılı/başarısız), mesaj, yetki durumu, kullanıcı.

Desteklenen değer tipleri:

| Tip | Görüntüleme | Düzenleme |
|---|---|---|
| `REG_SZ`, `REG_EXPAND_SZ` | metin | ✅ |
| `REG_MULTI_SZ` | satır başına bir metin | ✅ (boş satıra izin verilmez) |
| `REG_DWORD`, `REG_QWORD` | `0x…` + ondalık | ✅ (ondalık veya `0x` hex, taşma reddedilir) |
| `REG_BINARY` | hex baytlar | ✅ (`de ad be ef`, `de,ad`, `0xde` …) |
| Diğerleri (`REG_NONE`, `REG_LINK`, kaynak listeleri…) | hex | yalnızca görüntüleme / dışa aktarma |

## Hızlı başlangıç

Uygulamayı en son [sürümden](https://github.com/smyrna-pergamum/logbook-registry-editor/releases) yükleyin, sonra:

1. **Logbook Registry Editor'ı** açın.
2. Adres çubuğuna `HKCU\Software` gibi bir hive yolu yazın ve Enter'a basın.
3. Bir değer seçin, düzenleyin ve kaydedin — değişiklikten önce otomatik olarak bir `.reg` yedeği oluşturulur.

Veya kaynaktan çalıştırın:

```bash
npm install
npm run tauri dev
```

Arayüz `http://127.0.0.1:5173` adresinde tarayıcı önizleme modunda çalışır (simülasyon verisi).

## Kurulum

Önceden derlenmiş kurulum dosyaları [Releases](https://github.com/smyrna-pergamum/logbook-registry-editor/releases) sayfasında yayınlanmaktadır:

- **Windows:** NSIS `.exe` kurulum dosyası + `.msi`
- **Linux:** `.deb`, `.rpm`, `.AppImage`
- **macOS:** `.app` + `.dmg`

Platformunuza uygun dosyayı indirin, kurun ve Logbook Registry Editor'ı başlatın. Her platform GitHub Actions üzerinden kendi üzerinde derlenir; `v*` etiketi atıldığında bir taslak yayın oluşturulur ve tüm platform paketleri yüklendikten sonra yayınlanır.

## Platform desteği

| Yetenek | Windows | Linux | macOS |
|---|---|---|---|
| Registry okuma (anahtar, alt anahtar, tipli değerler) | ✅ winreg, yerel 64-bit görünüm | N/A | N/A |
| Değer oluşturma / değiştirme / silme | ✅ | N/A | N/A |
| Yedekten geri yükleme | ✅ | N/A | N/A |
| Anahtarı `.reg` olarak dışa aktarma | ✅ | N/A | N/A |
| `.reg` dosyası görüntüleme (çevrimdışı) | ✅ | ✅ | ✅ |
| Yedek listesi / içerik önizleme / Activity Log | ✅ | ✅ (registry olmadığı için genelde boş) | ✅ (genelde boş) |
| Yetki yükseltme | **UAC ile yeniden başlatma** | gerekmez (registry yok) | gerekmez (registry yok) |
| Headless self-test (`--self-test`) | `HKCU\Software` okunur | `"registry": false` raporlanır | `"registry": false` raporlanır |

Linux/macOS'ta registry komutları `UNSUPPORTED:` hatası döndürür; arayüz bunu "Windows Registry: N/A" olarak gösterir. Sahte anahtar veya değer üretilmez.

`src-tauri/src/gvariant.rs` GNOME dconf/GSettings metin biçimleri için test edilmiş yardımcı fonksiyonlar içerir; **henüz arayüze bağlı değildir** (dconf düzenleme bu sürümde yok).

## Güvenlik modeli

Her değişiklik şu sırayla işlenir: **doğrulama → koruma kuralları → yedek → yazma → denetim kaydı**. Herhangi bir adım başarısız olursa registry'ye dokunulmaz.

- **Doğrulama:** Yol normalize edilir (`HKLM` → `HKEY_LOCAL_MACHINE`, bilinmeyen hive reddedilir, anahtar adı ≤ 255 karakter). Değer verisi tipe göre ayrıştırılır (`model::parse_input`): taşan sayılar, geçersiz hex, NUL karakteri, boş `REG_MULTI_SZ` satırı ve 1 MB üstü değerler backend'e ulaşmadan reddedilir.
- **Korunan alanlar:** `HKLM\SAM`, `HKLM\SECURITY`, `HKLM\BCD00000000` hiçbir zaman okunmaz, değiştirilmez veya dışa aktarılmaz.
- **Kritik alanlar:** `HKLM\SYSTEM`, Winlogon, Image File Execution Options, `HKLM\SOFTWARE\Policies`, `…\CurrentVersion\Policies` ve Windows Defender anahtarlarındaki değişiklikler ek bir onay penceresi ister.
- **Yetki:** Yönetici yetkisi web katmanından **alınmaz**; backend süreç token'ını (`GetTokenInformation(TokenElevation)`) kendisi kontrol eder. `HKEY_CURRENT_USER` dışındaki değişiklikler yükseltilmiş oturum gerektirir; arayüz bu durumda UAC ile yeniden başlatmayı önerir (`ShellExecuteW("runas")`, argüman aktarılmaz). Sessiz yükseltme yoktur. Nihai erişim kontrolünü yine Windows yapar (`ACCESS_DENIED` olduğu gibi gösterilir).
- **En az erişim:** Okuma `KEY_READ`, değer sorgusu `KEY_QUERY_VALUE`, yazma/silme yalnızca `KEY_SET_VALUE` ile açılır. Anahtarlar örtük olarak oluşturulmaz.
- **Yedekler:** Her değişiklikten önce, değerin önceki durumu `%APPDATA%\LogbookRegistryEditor\backups\` altına UTF-16LE `.reg` olarak yazılır (değer yoksa `"ad"=-`). Böylece yedeği geri yüklemek tam olarak o değişikliği geri alır. Geri yükleme yalnızca bu klasördeki dosya adlarını kabul eder (`..`, `/`, `\`, `:` reddedilir), anahtar silme satırı içeren veya hatalı satırlı dosyaları uygulamaz ve uygulamadan önce mevcut durumu yeniden yedekler.
- **Denetim kaydı:** `audit.log` (JSON Lines) başarılı **ve** başarısız her denemeyi tutar; değer verisi 120 karakterle kesilir.
- **Web katmanı:** Yalnızca `core:default` izni; shell, fs, dialog veya opener eklentisi yoktur. CSP: `default-src 'self'; script-src 'self'` (satır içi script yok), `object-src 'none'`, `form-action 'none'`. Rapor ve CSV dosyaları yalnızca temizlenmiş dosya adıyla `Downloads` klasörüne yazılır.
- **Alt süreç yok:** Uygulama hiçbir harici komut veya kabuk çalıştırmaz.

Veri klasörü: Windows `%APPDATA%\LogbookRegistryEditor`, macOS `~/Library/Application Support/LogbookRegistryEditor`, Linux `$XDG_DATA_HOME/LogbookRegistryEditor` (varsayılan `~/.local/share/...`).

## Proje yapısı

```
├── index.html                 uygulama kabuğu (sidebar, topbar, modal, palette)
├── src/
│   ├── main.js                yönlendirme, tema, komut paleti (Ctrl+K), rapor
│   ├── api.js                 Tauri IPC köprüsü, ELEVATION_REQUIRED / CONFIRM_CRITICAL akışı
│   ├── demo.js                yalnızca tarayıcı önizlemesi: bellek içi simülasyon
│   ├── ui.js                  tablo, dialog, drawer, toast bileşenleri
│   └── pages/registry.js      Registry, Backups ve Activity Log ekranları
└── src-tauri/
    ├── tauri.conf.json        pencere, CSP, paket hedefleri (nsis/msi/deb/rpm/appimage/app/dmg)
    ├── capabilities/          yalnızca core:default
    └── src/
        ├── main.rs            Tauri komutları, --self-test
        ├── lib.rs             veri klasörü, yetki kontrolü, yardımcılar
        ├── editor.rs          Backend trait'i; yaz / sil / geri yükle / dışa aktar + koruma kuralları + testler
        ├── platform/
        │   ├── mod.rs         cfg ile backend seçimi, hostname, UAC
        │   └── windows.rs     winreg backend'i (yalnızca Windows)
        ├── paths.rs           hive takma adları, korunan ve kritik alanlar, yetki kuralları
        ├── model.rs           RegData tipleri, giriş doğrulama
        ├── regfile.rs         .reg codec (Version 5.00 + REGEDIT4, UTF-16LE/UTF-8)
        ├── safety.rs          yedek dosyaları, audit.log, zaman damgası
        └── gvariant.rs        dconf/GSettings metin yardımcıları (henüz arayüze bağlı değil)
```

Kendi Windows tabanlı işletim sisteminize (ör. XP-AI OS) taşımak için `platform/` altına yeni bir dosya ekleyip `editor::Backend` trait'ini (4 fonksiyon: `read_key`, `get_value`, `set_value`, `delete_value`) uygulamanız ve `platform/mod.rs` içinde `cfg` ile seçmeniz yeterlidir. Desteklenmeyen her şey için `Err("UNSUPPORTED: …")` döndürün; arayüz bunu N/A olarak gösterir.

## Bilinen sınırlamalar

Planlanan çözümler için bkz. [Yol haritası](#yol-haritası).

- Anahtar oluşturma, yeniden adlandırma ve silme henüz yok (yalnızca değer işlemleri).
- `.reg` dışa aktarma tek anahtarı kapsar, alt anahtarları kapsamaz. `.reg` içe aktarma yalnızca görüntülemedir; registry'ye uygulanmaz.
- WOW6432Node (32-bit görünüm) ayrı bir görünüm olarak sunulmaz; doğrudan `HKLM\SOFTWARE\WOW6432Node` yolu ile gezilebilir.
- Windows dışı platformlarda düzenleme yoktur (tasarım gereği).

## Yol haritası

Planlanan özellikler. Planlar değişebilir; fikir ve oylarınız için [Issues](https://github.com/smyrna-pergamum/logbook-registry-editor/issues) sayfasına göz atabilirsiniz.

| Durum | Hedef |
|---|---|
| [x] Tamamlandı | Gerçek registry okuma/yazma/silme, değişiklik öncesi `.reg` yedeği, geri yükleme, denetim kaydı, kritik alan onayı, UAC, Linux/macOS'ta dürüst N/A + `.reg` görüntüleyici, 3 platformda CI |
| [ ] Sıradaki | Anahtar oluşturma / yeniden adlandırma / silme (yedekli) |
| [ ] Sıradaki | `.reg` içe aktarmayı registry'ye **uygulama** — önizleme + fark (diff) + otomatik yedek + onay |
| [ ] Sıradaki | Alt anahtarları kapsayan özyinelemeli `.reg` dışa aktarma |
| [ ] Planlı | WOW6432Node (32-bit) görünüm anahtarı, yer imleri / sık kullanılanlar, registry içinde arama |
| [ ] Planlı | Değişiklik geçmişi zaman çizelgesi (anahtar başına) ve iki yedek arasında karşılaştırma |
| [ ] Planlı | Linux'ta dconf/GSettings düzenleme (`gvariant.rs` yardımcıları hazır), macOS `defaults` okuma |
| [ ] Planlı | Kendi Windows tabanlı işletim sistemi (XP-AI OS) için `platform/` backend'i |
| [ ] Fikir | İmzalı / hash'li yedekler, denetim kaydının dışa aktarılması (SIEM için JSON), arayüz dilleri TR/DE/EN |

## Katkı

Katkılar memnuniyetle karşılanır. Ayrıntılar: [CONTRIBUTING.md](CONTRIBUTING.md).

1. Repo'yu fork'layın, `main`'den bir dal açın (`feat/...`, `fix/...`, `docs/...`).
2. Değişikliklerinizi yapın ve yerelde kontrol edin:
   ```bash
   npm ci && npm run build
   cd src-tauri
   cargo fmt
   cargo clippy --all-targets -- -D warnings
   cargo test --lib
   ```
3. Registry'ye dokunan her yeni işlem **doğrulama → koruma → yedek → yazma → denetim kaydı** sırasını izlemeli ve `editor.rs` içindeki bellek içi backend ile test edilmelidir.
4. Windows dışı platformlarda desteklenmeyen her şey için `Err("UNSUPPORTED: …")` döndürün; sahte veri üretmeyin.
5. Pull request açın: ne değiştiğini, neden değiştiğini ve nasıl test ettiğinizi yazın. Arayüz değişikliklerine ekran görüntüsü ekleyin.

Güvenlik açığı bulduysanız lütfen herkese açık issue yerine GitHub'ın **Security → Report a vulnerability** özelliğini kullanın.

## Değişiklik günlüğü

### Yayınlanmamış — denetim düzeltmeleri ([PR #1](https://github.com/smyrna-pergamum/logbook-registry-editor/pull/1), `main`'e birleştirildi)

**Kritik**
- Yazma, silme ve geri yükleme komutları registry'ye **hiçbir şey yazmıyordu**, ancak "Value saved / deleted / restored" mesajı döndürüyor ve denetim kaydına başarılı olarak geçiyordu. Yedek dosyası da hiç oluşturulmuyordu (yalnızca dosya adı üretiliyordu). Artık `editor.rs` + `platform/windows.rs` ile gerçek winreg işlemleri yapılıyor; yedek yazılamazsa değişiklik iptal ediliyor; başarısız denemeler `ok: false` olarak kaydediliyor.
- Okuma, HKCR / HKU / HKCC yollarında **HKEY_CURRENT_USER verisini** gösteriyordu; yalnızca `REG_SZ` değerleri listeleniyor, diğer tipler sessizce atlanıyordu; alt anahtarlar hiç okunmuyordu; açılamayan anahtar boş anahtar gibi görünüyordu. Hepsi düzeltildi.
- Düzenleme penceresi tipi her zaman `REG_SZ` olarak seçiyordu; bir `REG_DWORD` kaydedildiğinde tipi sessizce metne dönüşecekti. Artık mevcut tip seçili geliyor, tip değişikliği ayrıca onay istiyor.
- Geçersiz yol girildiğinde yazma işlemi sessizce `HKCU\Software\Logbook` anahtarına yönleniyordu. Artık hata döndürülüyor.
- Yönetici durumu (`elevated`) arayüzden parametre olarak alınıyordu (ve her zaman `false` gönderiliyordu). Artık backend süreç token'ından belirleniyor.

**Önemli**
- `cargo clippy -- -D warnings` Linux/macOS'ta derlenmiyordu (kullanılmayan değişkenler) → CI'ın test aşaması bu platformlarda başarısızdı.
- Kritik alanlar (`HKLM\SYSTEM`, Winlogon, IFEO, Policies, Defender) için ek onay eklendi.
- Geri yükleme önce mevcut durumu yedekliyor, anahtar silme içeren / hatalı dosyaları reddediyor; arayüzde onay penceresi ve sonuç bildirimi var.
- Linux/macOS: registry N/A olarak gösteriliyor, çevrimdışı `.reg` görüntüleyici sunuluyor; UAC düğmesi bu platformlarda artık sessizce hiçbir şey yapmıyor gibi görünmüyor.
- `.reg` dışa aktarma artık Rust codec'i ile yapılıyor (önceden JS tarafında tırnaksız ad, yanlış tip ve kaçışsız ters eğik çizgi içeren geçersiz dosya üretiliyordu).
- `.reg` içe aktarma "Parsed undefined operation(s)" gösteriyordu; artık dosyanın içeriği okunabilir şekilde gösteriliyor, dosya seçici UTF-16LE'yi destekliyor.
- Var olmayan `snapshot` komutu her 2 saniyede bir çağrılıyordu (masaüstünde sürekli hata, tarayıcıda registry ile ilgisiz sahte CPU/RAM/NET değerleri). Kaldırıldı.
- Komut paletindeki "Create restore point backup" ve "Windows tool" girdileri hiçbir şey yapmıyordu. Kaldırıldı; yerine hive kısayolları eklendi.

**Küçük**
- Alt anahtar düğmeleri tıklanamıyordu → anahtar gezintisi, adres çubuğu, üst anahtar ve hive düğmeleri eklendi; yeni değer oluşturma eklendi; işlemden sonra tablo yenileniyor.
- Eksik `src/assets/favicon.png` ve `logo.svg` (404) → mevcut `src-tauri/icons/` dosyaları kullanılıyor. Var olmayan `g2-1` grid sınıfı düzeltildi.
- Satır içi `onclick` CSP tarafından engelleniyordu → olay dinleyicisine çevrildi. CSP sıkılaştırıldı.
- `devUrl` `localhost` → `127.0.0.1` (Vite yalnızca 127.0.0.1'e bağlanıyor). AppImage paket hedefi eklendi.
- `npm run icons` var olmayan `design/icon-1024.png` dosyasını kullanıyordu.
- Kullanılmayan `plist` bağımlılığı kaldırıldı, `libc` yalnızca Unix'e taşındı, `rust-version = "1.88"` eklendi (`slice::as_chunks`).
- Veri klasörü Linux'ta `~/LogbookRegistryEditor` yerine XDG, macOS'ta `Application Support`.
- `save_report` hata mesajını başarılı dosya yolu gibi döndürüyordu.
- CI: varsayılan izin `contents: read`, yalnızca release işleri `write`; headless self-test adımı eklendi.
- README, paket açıklamaları ve release notları gerçekte olmayan özellikleri (dconf/GSettings ve macOS defaults düzenleme) iddia ediyordu; düzeltildi.

---

## Lisans

MIT — bkz. [LICENSE](LICENSE).
