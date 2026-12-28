# Launara

> *“Explore the world, remember the way back.”* / *“Jelajahi dunia, ingat jalan pulangnya.”*

Browser desktop native Windows dari **Lau Studio** yang dibangun 100% *clean-room* dengan Rust, Win32, Direct2D/DirectWrite, DirectComposition, dan Microsoft Edge WebView2 — ringan, hemat RAM, tanpa Electron, dan menjaga jejak riset serta privasi pengguna secara lokal.

---

## Status Terkini (`v1.5.0` RC — Fase 1–5 Selesai)

- **Bahasa Bawaan:** **English** (toggle instan English / Bahasa Indonesia di **Settings → Appearance**).
- **Build & Tes:** `68/68 cargo test` lulus dengan **0 warnings**, binary rilis di `target\release\launara.exe` dan installer tunggal di `target\release\launara-setup.exe` (tertanam `launara.exe` + `WebView2Loader.dll`).
- **Identitas & Logo:** Ejaan resmi **Launara**, simbol **AL3 · Roda Orbit** monokrom murni **hitam (`#000000`) & putih (`#FFFFFF`)** tanpa gradien/glow/efek (panduan lengkap di [`assets/brand/launara-logo/LAUNARA-AI-BRAND-BRIEF.md`](assets/brand/launara-logo/LAUNARA-AI-BRAND-BRIEF.md)).
- **Bawaan Instalasi Segar:** Kosong — tidak ada ruang contoh, bookmark bawaan, kapsul contoh, atau prompt contoh.

---

## Fitur Utama (`v1.5.0` RC)

### 1. Chrome Modern Frameless, FullScreen Peek & 8 Tema
- **Tata Letak Opsi B (Linear / Arc Style):** Icon rail 46 px + collapsible left sidebar 248 px, sudut kiri-atas WebView2 membulat 10 px anti-aliased (`LaunaraCornerMask`), kesadaran DPI per-monitor, dan pemulihan posisi/ukuran jendela aman multi-monitor (`MonitorFromRect`).
- **Mode FullScreen (`Ctrl+Shift+B`) & Kaca Blur Peek:** Sembunyikan penuh rail + sidebar; arahkan kursor ke tepi kiri untuk memunculkan sidebar peek dengan permukaan **DirectComposition + DXGI premultiplied alpha + DWM Acrylic blur 40%**.
- **8 Tema Resmi + Force Dark:** Monokrom, Gameboy, Piksel Biru, Sakura, Kaset, Batu Bata, Giok, dan Sepia — sinkron ke `SetDefaultBackgroundColor` (nol *white flash*), `prefers-color-scheme`, tema DevTools, halaman error kustom, dan toggle opsional **Force Dark Mode**.
- **Zoom Bawaan 60%–200%:** Pilihan `60% 70% 80% 90% 100% 110% 125% 150% 175% 200%` di Settings; zoom temporer (`Ctrl+Scroll`/`Ctrl++/-`) otomatis kembali ke Zoom Bawaan saat pindah/buka tab.
- **Beranda Speed Dial (`launara://home`):** Sinkron 8 tema & EN/ID, kotak cari, grid Speed Dial, statistik Ruang & pelacak diblokir, serta dukungan wallpaper/ilustrasi kustom dari `<data_dir>/wallpaper.{png,jpg,jpeg,webp}`.

### 2. Engine WebView2 Hemat RAM & Auto-Tidy
- **Chromium Startup Flags:** `--process-per-site`, `--disable-background-networking`, `--disable-component-update`, `--disable-sync`, `--mse-video-buffer-size-limit-mb=60`, `--mse-audio-buffer-size-limit-mb=6`, `BackForwardCache` (1/60 dtk), `FluentOverlayScrollbar`, plus toggle opt-in **RAM-only cache** (`--disk-cache-size=1`) & **Disable GPU** (`--disable-gpu`).
- **Lazy WebView2 Startup:** Jendela native tampil instan sebelum environment WebView2 dibuat.
- **RAM Meter Per Proses & Auto-Sleep:** Pengukuran via `ICoreWebView2Environment8::GetProcessInfos()` + `PROCESS_QUERY_LIMITED_INFORMATION` dengan rincian **Main / Pages / GPU / Utility**, GC otomatis (`HeapProfiler.collectGarbage`), tidur otomatis (`30 dtk / 1 / 5 / 15 / 30 mnt`), dan **Automatic RAM Limit** (`512 MB – 2.0 GB`).

### 3. Privasi & Adblock Cepat
- **Per-Domain WebResourceRequested Filter:** 103 domain iklan/pelacak (0 overhead IPC pada request normal) + **1-klik whitelist per situs** & proteksi first-party.
- **Cosmetic Ad Hiding Ringan & Anti-Autoplay:** Tanpa `setInterval` boros CPU, otomatis nonaktif di situs whitelist.
- **Anti-Popup (`IsUserInitiated`), DNS over HTTPS (DoH), `TrackingPreventionLevel::BALANCED`, URL Privacy di `NavigationStarting` (pengecualian LAN RFC1918), Password Autosave/Autofill, `ClearBrowsingDataAll` lintas semua Ruang, & `clear_on_exit`.**
- **User-Agent Bersih:** Menghapus token `Edg/` dari UA WebView2.

### 4. Riset, Produktivitas & Menu Cepat
- **Ruang Launara (F7):** Isolasi cookie/profil WebView2 per Ruang (`ruang-<id>`) + Jendela Privat (`--private`).
- **Panel Samping Modern WebView2:** **Catatan** (Kapsul Bukti F3 + Buku Klaim F4 + Ekspor Markdown), **Jejak Tab** (F2 + Riwayat Global), **Pantau Ubah** (F5), **Kotak Prompt Berversi** (F10), **Dual AI** (Web AI + **BYOK AI** WinHTTP dengan API key di Windows Credential Manager), **Izin Terlihat** (F6), **Mode Hemat**, dan **Unduhan**.
- **Klik Kanan Teks → Save to Evidence Capsule:** Item menu konteks WebView2 langsung menyimpan teks terpilih ke Kapsul Bukti.
- **Download Manager Lanjutan:** Kecepatan real-time, ETA, Pause/Resume/Cancel, "Ask where to save", folder kustom, riwayat unduhan persisten, `:Zone.Identifier` (Mark-of-the-Web), dan konfirmasi tutup jendela bila ada unduhan aktif.
- **Tab Groups Berwarna, Burn Tabs, Reader Mode & PiP:** Akses 1-klik lewat tombol **Menu Cepat (`...`)** di header sidebar dan **klik kanan tab** (serta pintasan `Alt+R` Reader, `Alt+P` PiP, `Ctrl+Shift+G` Grup, `Ctrl+Shift+U` Burn Tab).

### 5. Migrasi, Portabilitas, Installer & Auto-Updater
- **Migrasi 13 Browser:** Impor otomatis bookmark & riwayat (JSON + `winsqlite3.dll`) dari Chrome, Edge, Brave, Vivaldi, Opera/GX, Arc, Chromium, Firefox, LibreWolf, Waterfox, Zen, dan Floorp; **Export Bookmarks HTML**; **Import Passwords CSV** ke Windows Credential Manager.
- **Mode Portable:** Letakkan folder `data/` atau file kosong `portable.txt` di sebelah `launara.exe` agar seluruh konfigurasi, data, dan profil WebView2 tersimpan lokal tanpa menyentuh `%APPDATA%`.
- **Single-Instance & Default Browser (`%1`):** `CreateMutexW` + `WM_COPYDATA` meneruskan klik tautan dari aplikasi luar ke jendela Launara yang sama.
- **Installer Single-File (`launara-setup.exe`) & Auto-Updater SHA-256:** Swap atomik `.new`, self-delete uninstaller, mode `--update`, dan pemeriksa pembaruan GitHub Releases ber-verifikasi **Windows BCrypt SHA-256** di **Settings → Data & About**.

---

## Cara Build & Menjalankan di Windows

```powershell
# Jalankan seluruh unit test
cargo test --bin launara

# Build rilis browser + installer tunggal (urutan wajib: launara dulu, lalu launara-setup)
cargo build --release --bin launara
cargo build --release --bin launara-setup

# Jalankan aplikasi atau pasang lewat installer
.\target\release\launara.exe
.\target\release\launara-setup.exe
```

---

## Arsitektur Kode

Dependensi ultra-ramping: hanya `windows = "0.62"` dan `webview2-com = "=0.39.1"` (tanpa `serde` atau crate berat lain).

| Berkas | Tanggung Jawab |
|---|---|
| `src/main.rs` | Entry point: COM + per-monitor DPI |
| `src/app.rs` | State aplikasi, `wndproc`, manajemen tab/ruang/panel/menu cepat |
| `src/ui.rs` | Tata letak Opsi B, sidebar, Full-Page Settings, hit testing |
| `src/render.rs` | Direct2D/DirectWrite + DirectComposition alpha swap-chain untuk peek blur |
| `src/panel_ui.rs` | Renderer HTML/CSS panel samping WebView2 sinkron 8 tema |
| `src/webview.rs` | Environment/controller WebView2, flags Chromium, per-domain adblock, download, context menu, error page |
| `src/hemat.rs` | Mode Hemat, jadwal tidur, batas RAM, pengukuran per proses (`GetProcessInfos`) |
| `src/settings.rs` | Konfigurasi `config.txt`, mesin cari, DoH `Local State`, URL privacy, whitelist |
| `src/store.rs` | Penyimpanan lokal atomik `data.txt` (ruang, tab, grup, riwayat, unduhan, kapsul, klaim, prompt) |
| `src/bukti.rs` | Kapsul Bukti (F3), Buku Klaim (F4), Pantau Ubah (F5), Izin Terlihat (F6) |
| `src/prompt.rs` | Kotak Prompt berversi (F10) |
| `src/theme.rs` | 8 tema resmi Launara |
| `src/ai_byok.rs` | BYOK AI WinHTTP + Windows Credential Manager |
| `src/home_page.rs` | Halaman Beranda Speed Dial (`launara://home`) + wallpaper kustom |
| `src/migrate.rs` | Migrasi 13 browser (JSON + `winsqlite3.dll`), Export HTML, Import Password CSV, Mode Portable |
| `src/ipc.rs` | Single-instance `WM_COPYDATA` & parsing argumen URL `%1` |
| `src/updater.rs` | Auto-Updater GitHub Releases via WinHTTP + verifikasi Windows BCrypt SHA-256 |
| `src/bin/launara_setup.rs` | Installer/uninstaller/updater single-file native Direct2D (`launara-setup.exe`) |

---

## Prinsip Pengembangan

- **100% Clean-Room:** Seluruh kode ditulis mandiri tanpa menyalin kode dari proyek lain.
- **Lokal & Transparan:** Nol telemetri, nol langganan AI bawaan.
- **Lisensi:** MIT.
