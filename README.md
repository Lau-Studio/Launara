# Launara

> *“Jelajahi dunia, ingat jalan pulangnya.”*

Browser desktop native Windows dari **Lau Studio** yang dibangun 100% *clean-room* dengan Rust, Win32, Direct2D/DirectWrite, dan Microsoft Edge WebView2 — ringan, hemat RAM, tanpa Electron, dan menjaga jejak riset serta privasi pengguna secara lokal.

---

## Status Terkini (v1.0 — Rilis Penuh Fase A–D)

- **Build & Tes:** `55/55 cargo test` lulus, rilis binary di `target\release\launara.exe` (target `stable-x86_64-pc-windows-gnu`).
- **Identitas & Logo:** Ejaan resmi **Launara**, simbol **AL3 · Roda Orbit** monokrom murni **hitam (`#000000`) & putih (`#FFFFFF`)** tanpa gradien/glow/efek (panduan lengkap di [`assets/brand/launara-logo/LAUNARA-AI-BRAND-BRIEF.md`](assets/brand/launara-logo/LAUNARA-AI-BRAND-BRIEF.md)).
- **Bawaan Instalasi Segar:** Kosong — tidak ada ruang contoh, bookmark bawaan, kapsul contoh, atau prompt contoh. Ruang awal hanya satu: **Pribadi**.

---

## Fitur Utama

### 1. Tata Letak Opsi B (Linear / Arc Style, Frameless)
- **Zero top bar:** Jendela Win32 *frameless* yang selalu dibuka *maximized*, mendukung *resize* 8 arah, Aero Snap, sudut membulat DWM, dan kesadaran DPI per-monitor.
- **Icon rail 46 px** di sisi kiri + **sidebar kiri *collapsible* 248 px** untuk navigasi tab, ruang, bookmark, dan kontrol cepat.
- Chrome digambar dengan **Direct2D + DirectWrite** (fallback *software* otomatis + *recreate target* saat *device loss*), dipadukan dengan kontrol `EDIT` native untuk address bar agar caret, seleksi, dan IME Windows tetap akurat.
- **8 tema resmi Launara:** Monokrom, Gameboy, Piksel Biru, Sakura, Kaset, Batu Bata, Giok, dan Sepia.
- **Favicon situs asli:** Mengambil favicon PNG langsung dari WebView2 (`ICoreWebView2_15::GetFavicon`) dan merendernya via WIC + Direct2D di daftar tab & bookmark (jatuh ke inisial huruf bila belum tersedia).
- **Pintasan keyboard dari dalam halaman:** Event `AcceleratorKeyPressed` WebView2 meneruskan `Ctrl+T/W/L/R/D/F/J/,`, `Ctrl+Shift+T/K/A`, `Ctrl++/-/0`, `Alt+←/→`, `F6`, dan `F11` meski fokus berada di dalam halaman web.
- **Fullscreen video & browser:** `ContainsFullScreenElementChanged` (mis. YouTube fullscreen) dan `F11` menyembunyikan seluruh chrome & memperluas jendela ke layar penuh monitor, lalu memulihkan posisi sebelumnya saat keluar.
- **Zoom halaman (`Ctrl++` / `Ctrl+-` / `Ctrl+0`):** Langkah zoom 50%–300% per tab via `SetZoomFactor` + notifikasi persentase zoom.
- **Reopen Closed Tab (`Ctrl+Shift+T`) & Middle-click tutup tab:** Buka kembali tab terakhir dari arsip dan tutup tab cepat dengan klik tengah.
- **Audio & Mute per tab:** Deteksi tab bersuara via `ICoreWebView2_8` + ikon speaker/mute 1-klik di baris tab sidebar.
- **Manajemen Tab & Sidebar (Fase B):** Gulir vertikal di sidebar untuk 20+ tab/bookmark (dengan clipping D2D + indikator scrollbar), **Pin Tab** (selalu di atas, tersimpan di `data.txt`, terlindungi dari Tutup Tab Lain), **menu konteks klik kanan tab** (Pin, Duplikat, Bisukan, Tidurkan, Pindah Ruang, Tutup Lainnya, Tutup), dan **drag-and-drop urutan tab** di sidebar.
- **Utilitas Browser Inti (Fase C):**
  - **Download Manager:** Hook `ICoreWebView2_4::DownloadStarting` + panel **Unduhan** sinkron tema (progres real-time, batal, buka berkas, tampilkan di Explorer, dan indikator aktif di rail kiri).
  - **Find-in-Page (`Ctrl+F`):** Bilah pencarian sinkron tema bebas airspace di atas halaman dengan jumlah hasil, navigasi maju/mundur (`Enter` / `Shift+Enter`), dan `Esc` untuk menutup.
  - **Autocomplete Address Bar & Riwayat Global:** Dropdown saran langsung di bawah address bar dari bookmark & riwayat global lintas ruang (`↑`/`↓`/`Enter`/klik), plus pencarian Riwayat Global di panel Jejak (`ghist` persisten di `data.txt`).
  - **OAuth Popup (`window.opener`):** Permintaan popup login OAuth / `window.open` berukuran khusus dibuka di jendela popup Win32 ringan dengan `SetNewWindow` + *deferral* agar `window.opener` tetap hidup (sementara tautan `target="_blank"` biasa tetap membuka tab anak untuk Jejak Tab F2).
- **Isolasi, Ekosistem & Rilis (Fase D — v1.0):**
  - **Profil/Cookie Terpisah per Ruang + Jendela Privat (`Ctrl+Shift+N`):** Setiap Ruang memakai profil WebView2 terisolasi (`ruang-<id>` via `ICoreWebView2Environment10`) sehingga sesi login antar Ruang tidak bercampur; `launara.exe --private` membuka jendela InPrivate yang tidak menulis sesi/riwayat ke disk.
  - **Ekspor Markdown & Import Bookmark:** Ekspor Kapsul Bukti + Buku Klaim ruang aktif ke Markdown (`.md`), serta impor bookmark otomatis dari Chrome/Edge (`Bookmarks` JSON) maupun berkas HTML (`bookmarks.html`).
  - **BYOK AI Langsung (Windows Credential Manager):** Panel **BYOK AI** mendukung OpenAI, DeepSeek, OpenRouter, dan Gemini via WinHTTP native dengan kunci API tersimpan aman di **Windows Credential Manager** (tidak pernah disimpan di file teks).
  - **Installer Windows (`launara-setup.exe`):** Installer & uninstaller single-file native Rust (`src/bin/launara_setup.rs`) yang menanam `launara.exe` langsung di dalamnya — tanpa admin, tanpa Inno Setup/PowerShell, lengkap dengan pintasan Start Menu & Desktop, registrasi Default Browser Windows, serta entri Uninstall di **Settings > Installed Apps**.

### 2. Ruang Launara (F7)
- Setiap ruang memiliki daftar tab, jejak, catatan, pantauan, dan kotak prompt terpisah.
- **Manajemen ruang *inline*:** tambah, ubah nama (*rename*), dan hapus ruang langsung dari sidebar tanpa dialog terpisah.
- Pindah ruang otomatis menidurkan tab ruang sebelumnya untuk menghemat memori.

### 3. Panel Samping Modern WebView2 (Sinkron Tema)
Panel samping dirender via HTML/CSS di WebView2 (`src/panel_ui.rs`) yang otomatis menyelaraskan warna dengan tema aktif:
- **Catatan (Kapsul Bukti + Buku Klaim — F3 & F4):** Simpan kutipan teks terpilih beserta URL, judul, waktu, dan tab asal sebagai Kapsul; tautkan kapsul ke Klaim untuk melihat kekuatan bukti berbasis keragaman domain sumber.
- **Jejak Tab (F2):** Catat asal-usul setiap tab (manual, bookmark, address bar, tautan induk via `NewWindowRequested`), tujuan tab, silsilah leluhur → anak, dan riwayat navigasi per tab.
- **Pantau Ubah (F5):** Pantau perubahan konten halaman secara berkala di *controller* tersembunyi tanpa mengganggu tab aktif.
- **Kotak Prompt Berversi (F10):** Simpan prompt per ruang dengan riwayat versi (sunting selalu membuat versi baru, bisa dipulihkan) dan salin bersama konteks halaman aktif.
- **Panel AI (F10):** Buka layanan AI pilihan pengguna (ChatGPT, Claude, Gemini, DeepSeek, atau URL kustom) memakai akun sendiri. Tidak ada pengiriman isi halaman otomatis — konteks disalin ke clipboard untuk ditempel manual.
- **Izin Terlihat (F6, *auto-popup*):** Tangkap `PermissionRequested` WebView2 (kamera, mikrofon, lokasi, notifikasi, clipboard), tahan dengan *deferral*, dan simpan keputusan per domain+jenis.
- **Mode Hemat (klik dari meter RAM):** Lihat status RAM, tidurkan tab lain 1-klik, kelola whitelist anti-tidur, dan pengecualian pemblokir pelacak per situs.

### 4. Mode Hemat & Pengukuran RAM Real (F8 / F9)
- **Pengukuran RAM real:** Mengukur `PrivateUsage` nyata proses Launara beserta seluruh proses anak WebView2 (bukan estimasi fiktif).
- **Tab tidur (F8) & Mode Hemat (F9):** Membekukan tab nonaktif via `ICoreWebView2_3::TrySuspend` (atau menurunkan ke level memori `LOW` jika tab sedang memutar audio).
- **Tidur otomatis fleksibel:** Pilihan **30 detik / 1 / 5 / 15 / 30 menit** atau Mati, ditambah opsi *discard* opsional dan *whitelist* domain anti-tidur.

### 5. Privasi & Pemblokir Pelacak Ringan
- **Pemblokir pelacak ringan** berbasis `WebResourceRequested` WebView2.
- **Pengecualian 1-klik per situs** tersedia langsung dari panel **Mode Hemat** dan **Pengaturan > Privasi**.
- **Privasi URL:** Paksa HTTPS (kecuali localhost/IP lokal) dan pembersihan parameter pelacak (`utm_*`, `fbclid`, `gclid`, dsb.).
- **Hapus data browsing:** Membersihkan data lokal tersimpan dan cookie profil WebView2 (`DeleteAllCookies`).

### 6. Full-Page Settings
- Halaman Pengaturan layar penuh yang bersih mencakup: **Tampilan**, **Awal & Pencarian**, **Mode Hemat & RAM**, **Privasi & Izin**, **AI**, dan **Data & Tentang**.
- Seluruh konfigurasi disimpan lokal di `%APPDATA%\Launara\config.txt`, data sesi di `%APPDATA%\Launara\data.txt` (tulis atomik), dan profil/cache WebView2 di `%APPDATA%\Launara\WebView2\`.

---

## Cara Build & Menjalankan di Windows

### Prasyarat
1. Windows 10 atau Windows 11 (x64).
2. [Rustup](https://rustup.rs) dengan toolchain GNU:
   ```powershell
   rustup default stable-x86_64-pc-windows-gnu
   ```
3. Microsoft Edge WebView2 Runtime (sudah terpasang bawaan di Windows 11 dan sebagian besar Windows 10).

### Perintah Build & Tes
```powershell
# Jalankan seluruh unit test (55/55)
cargo test

# Build rilis browser + installer tunggal
cargo build --release --bin launara
cargo build --release --bin launara-setup

# Jalankan aplikasi langsung atau pasang lewat installer
.\target\release\launara.exe
.\target\release\launara-setup.exe
```

---

## Arsitektur Kode

Dependensi sengaja dijaga minimal — hanya `windows = "0.62"` dan `webview2-com = "=0.39.1"`.

| Berkas | Tanggung Jawab |
|---|---|
| `src/main.rs` | Entry point: inisialisasi COM + kesadaran DPI, memanggil `app::run` |
| `src/app.rs` | State aplikasi, `wndproc`, manajemen tab & ruang, panel samping, Panel AI, pintasan, timer Mode Hemat |
| `src/ui.rs` | Tata letak Opsi B (icon rail, collapsible sidebar, full-page settings, first-run) & hit testing |
| `src/render.rs` | Renderer Direct2D/DirectWrite: brush, teks, ikon path, logo AL3 Roda Orbit, fallback software |
| `src/panel_ui.rs` | Renderer HTML/CSS panel samping WebView2 sinkron tema (Catatan, Jejak, Pantau, Prompt, Izin, Mode Hemat) |
| `src/webview.rs` | Environment/controller WebView2, navigasi, suspend/resume, `NewWindowRequested`, `PermissionRequested`, `WebResourceRequested` |
| `src/hemat.rs` | Logika Mode Hemat, jadwal tidur otomatis, dan pengukuran RAM `PrivateUsage` proses + anak |
| `src/settings.rs` | Konfigurasi aplikasi, mesin pencari, layanan AI, HTTPS/tracker, whitelist anti-tidur, pengecualian pelacak |
| `src/store.rs` | Penyimpanan lokal atomik (`data.txt`): ruang, tab, jejak, bookmark, kapsul, klaim, pantauan, izin, prompt |
| `src/bukti.rs` | Logika Kapsul Bukti, status Buku Klaim, hash Pantau Ubah, dan keputusan Izin Terlihat |
| `src/prompt.rs` | Logika Kotak Prompt berversi dan penyusunan konteks halaman untuk clipboard |
| `src/theme.rs` | 8 tema resmi Launara berbasis palet netral |
| `src/ai_byok.rs` | BYOK AI langsung via WinHTTP + penyimpanan kunci aman di Windows Credential Manager |
| `src/bin/launara_setup.rs` | Installer & uninstaller single-file native Windows (`launara-setup.exe`) |
| `build.rs` & `assets/launara.rc` | Penyematan ikon `.exe` (`favicon.ico`) & penanaman `launara.exe` ke `launara-setup.exe` |

---

## Prinsip Pengembangan

- **100% Clean-Room:** Seluruh kode ditulis mandiri tanpa mengambil kode dari proyek lain.
- **Lokal & Transparan:** Tidak ada telemetri, tidak ada langganan AI bawaan, tidak ada pengiriman data halaman ke AI tanpa tindakan eksplisit pengguna.
- **Lisensi:** MIT.
