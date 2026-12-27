# Launara — Panduan Identitas & Logo Resmi (AI-Ready Brand Brief)

> **File ini dibuat khusus agar bisa langsung dikirim/di-attach ke agen AI** (coding agent, UI designer, copywriter, marketing agent). Semua aturan wajib, token warna, tipografi, peta file, dan kode SVG master sudah tertanam di sini.

---

## 1. Identitas Singkat
- **Nama Brand (ejaan wajib):** **`Launara`** — selalu huruf `L` besar, sisanya kecil (`aunara`). Jangan tulis `LAUNARA` atau `launara`.
- **Pelafalan:** *lau-NA-ra*
- **Studio:** Lau Studio
- **Produk:** Browser desktop
- **Tagline:** *“Jelajahi dunia, ingat jalan pulangnya.”*
- **Konsep Logo:** **AL3 · Roda Orbit** — roda minimal di dalam spiral orbit terbuka + satu **node satelit** di kanan atas sebagai tab/bukti yang lahir dari pusat niat.

---

## 2. Aturan Wajib untuk Agen AI (Hard Rules)
1. **Jangan mengubah geometri SVG.** Gunakan kode asli di **§6** atau file di `masters/`. Jangan memotong, membulatkan ulang, atau mengubah ketebalan stroke.
2. **Jangan memutar atau membalik simbol.** Node satelit **wajib berada di kanan atas**.
3. **Jangan mengetik ulang wordmark `Launara` pakai font teks.** Wordmark sudah berbentuk *outlined paths* di `masters/launara-wordmark.svg` dan `masters/launara-lockup-*.svg`.
4. **Jangan menambah efek visual.** Dilarang memakai gradasi, *drop shadow*, *glow*, *blur*, atau efek 3D.
5. **Hanya gunakan 4 warna palet resmi (§3).**
6. **Zona aman (Clear Space):** minimal **1 × diameter node satelit** (`16` unit pada kanvas `256×256`, atau ~10% diameter simbol) di seluruh 4 sisi logo.
7. **Ukuran minimum & aturan versi kecil:**
   - **Symbol `16–24 px` (taskbar, favicon, tab):** wajib pakai `launara-symbol-small.svg` (light bg) atau `launara-symbol-small-white.svg` (dark bg) atau `favicon.ico`.
   - **Symbol `>= 25 px`:** pakai `launara-symbol.svg` / `-white.svg` / `-burgundy.svg`.
   - **Horizontal lockup:** minimum lebar `96 px` (layar) / `25 mm` (cetak).
   - **Stacked lockup:** minimum lebar `64 px` (layar) / `18 mm` (cetak).
   - **Wordmark saja:** minimum lebar `72 px` (layar) / `20 mm` (cetak).
8. **Aturan Kontras Latar:**
   - Latar terang (`#F7F1E8` atau `#FFFFFF`): gunakan `#181220` (utama) atau `#7A1E3C` (burgundy aksen).
   - Latar gelap (`#181220`, `#7A1E3C`, Windows Dark Taskbar): gunakan `#FFFFFF`.
   - Di atas foto atau latar ramai: gunakan `launara-app-icon.svg` atau `launara-app-icon-burgundy.svg`.

---

## 3. Token Warna Resmi
```css
:root {
  --launara-ink: #181220;      /* Utama (Tinta Launara) */
  --launara-white: #FFFFFF;    /* Reversed / dark mode */
  --launara-burgundy: #7A1E3C; /* Aksen (Burgundy Necca) */
  --launara-paper: #F7F1E8;    /* Latar terang disarankan (Kertas Hangat) */
}
```
| Token | Nama | HEX | RGB | CMYK (Acuan) | Pantone (Acuan) |
|---|---|---|---|---|---|
| `--launara-ink` | Tinta Launara | `#181220` | `24, 18, 32` | `78, 82, 54, 72` | Black 7 C / 5255 C |
| `--launara-white` | Putih | `#FFFFFF` | `255, 255, 255` | `0, 0, 0, 0` | — |
| `--launara-burgundy` | Burgundy Necca | `#7A1E3C` | `122, 30, 60` | `35, 96, 56, 36` | 208 C |
| `--launara-paper` | Kertas Hangat | `#F7F1E8` | `247, 241, 232` | `3, 4, 8, 0` | Warm Gray 1 C |

---

## 4. Tipografi Resmi (UI, Web & Materi)
- **Headline & UI:** `Segoe UI Variable`, `Inter`, `Plus Jakarta Sans`, system-ui, sans-serif
- **Code / Terminal:** `Cascadia Code`, `JetBrains Mono`, monospace
- **Catatan:** Jangan mengganti wordmark `Launara` di lockup dengan font di atas.

---

## 5. Peta File & Kapan Pakai Masing-Masing
| Kebutuhan | File yang Dipakai |
|---|---|
| Icon `.exe` / shortcut / taskbar Windows | `exports/icons/favicon.ico` (multi-size `16/32/48/256`) |
| Start Menu / Installer / Store / Avatar | `exports/icons/icon-256.png`, `icon-512.png`, `icon-1024.png` |
| Favicon browser & PWA | `exports/icons/favicon.svg`, `favicon.ico`, `icon-180.png`, `icon-192.png`, `icon-512.png`, `maskable-512.png`, `site.webmanifest`, `head-snippet.html` |
| Navbar / Header (light mode) | `masters/launara-lockup-horizontal.svg` atau `exports/horizontal/launara-lockup-horizontal-1200.png` |
| Navbar / Header (dark mode) | `masters/launara-lockup-horizontal-white.svg` atau `exports/horizontal/launara-lockup-horizontal-white-1200.png` |
| Splash / About / Empty State | `masters/launara-lockup-stacked.svg` / `-white.svg` (PNG 1200 px di `exports/stacked/`) |
| Wordmark saja | `masters/launara-wordmark.svg` / `-white.svg` (PNG 1200 px di `exports/wordmark/`) |
| Inline SVG di React/HTML/CSS | Copy kode dari **§6** di bawah |

---

## 6. Kode SVG Master Inline (Siap Copy-Paste)

### 6.1 `launara-symbol.svg` (Utama — `#181220`)
```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" role="img" aria-label="Launara symbol"><title>Launara symbol</title><g transform="translate(-54 -54) scale(1.4222)"><g fill="none" stroke="#181220" stroke-width="7" stroke-linecap="round"><path d="M 190.26 84.41 A 76 76 0 1 1 153.99 56.58"/><path d="M 101.00 174.77 A 54 54 0 1 1 128.00 182.00"/><path d="M128 78 V110 M128 146 V178 M78 128 H110 M146 128 H178"/><circle cx="128" cy="128" r="12"/></g><circle cx="194" cy="70" r="8" fill="#181220"/></g></svg>
```

### 6.2 `launara-symbol-white.svg` (Putih — Dark Mode)
```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" role="img" aria-label="Launara symbol white"><title>Launara symbol white</title><g transform="translate(-54 -54) scale(1.4222)"><g fill="none" stroke="#FFFFFF" stroke-width="7" stroke-linecap="round"><path d="M 190.26 84.41 A 76 76 0 1 1 153.99 56.58"/><path d="M 101.00 174.77 A 54 54 0 1 1 128.00 182.00"/><path d="M128 78 V110 M128 146 V178 M78 128 H110 M146 128 H178"/><circle cx="128" cy="128" r="12"/></g><circle cx="194" cy="70" r="8" fill="#FFFFFF"/></g></svg>
```

### 6.3 `launara-symbol-burgundy.svg` (Burgundy Necca — `#7A1E3C`)
```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" role="img" aria-label="Launara symbol burgundy"><title>Launara symbol burgundy</title><g transform="translate(-54 -54) scale(1.4222)"><g fill="none" stroke="#7A1E3C" stroke-width="7" stroke-linecap="round"><path d="M 190.26 84.41 A 76 76 0 1 1 153.99 56.58"/><path d="M 101.00 174.77 A 54 54 0 1 1 128.00 182.00"/><path d="M128 78 V110 M128 146 V178 M78 128 H110 M146 128 H178"/><circle cx="128" cy="128" r="12"/></g><circle cx="194" cy="70" r="8" fill="#7A1E3C"/></g></svg>
```

### 6.4 `launara-symbol-small.svg` (Optis Kecil 16–24 px — Lubang Tengah Transparan)
```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256" role="img" aria-label="Launara symbol small size"><title>Launara symbol small size</title><g transform="translate(-54 -54) scale(1.4222)"><g fill="none" stroke="#181220" stroke-width="13" stroke-linecap="round"><path d="M 195.17 80.97 A 82 82 0 1 1 156.05 50.95"/><circle cx="128" cy="128" r="54"/><path d="M128 74 V111 M128 145 V182 M74 128 H111 M145 128 H182"/></g><path fill-rule="evenodd" fill="#181220" d="M128 111 A17 17 0 1 1 127.9 111 Z M128 121 A7 7 0 1 0 128.1 121 Z"/><circle cx="202" cy="62" r="13" fill="#181220"/></g></svg>
```

### 6.5 `launara-symbol-small-white.svg` (Optis Kecil Putih — Dark Mode 16–24 px)
```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256" role="img" aria-label="Launara symbol small size white"><title>Launara symbol small size white</title><g transform="translate(-54 -54) scale(1.4222)"><g fill="none" stroke="#FFFFFF" stroke-width="13" stroke-linecap="round"><path d="M 195.17 80.97 A 82 82 0 1 1 156.05 50.95"/><circle cx="128" cy="128" r="54"/><path d="M128 74 V111 M128 145 V182 M74 128 H111 M145 128 H182"/></g><path fill-rule="evenodd" fill="#FFFFFF" d="M128 111 A17 17 0 1 1 127.9 111 Z M128 121 A7 7 0 1 0 128.1 121 Z"/><circle cx="202" cy="62" r="13" fill="#FFFFFF"/></g></svg>
```

### 6.6 `launara-app-icon.svg` (Tile `#181220`)
```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" role="img" aria-label="Launara app icon"><title>Launara app icon</title><rect width="256" height="256" rx="56" fill="#181220"/><g transform="translate(20 20) scale(0.84375)"><g transform="translate(-54 -54) scale(1.4222)"><g fill="none" stroke="#FFFFFF" stroke-width="7" stroke-linecap="round"><path d="M 190.26 84.41 A 76 76 0 1 1 153.99 56.58"/><path d="M 101.00 174.77 A 54 54 0 1 1 128.00 182.00"/><path d="M128 78 V110 M128 146 V178 M78 128 H110 M146 128 H178"/><circle cx="128" cy="128" r="12"/></g><circle cx="194" cy="70" r="8" fill="#FFFFFF"/></g></g></svg>
```

### 6.7 `launara-app-icon-burgundy.svg` (Tile `#7A1E3C`)
```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" role="img" aria-label="Launara app icon burgundy"><title>Launara app icon burgundy</title><rect width="256" height="256" rx="56" fill="#7A1E3C"/><g transform="translate(20 20) scale(0.84375)"><g transform="translate(-54 -54) scale(1.4222)"><g fill="none" stroke="#FFFFFF" stroke-width="7" stroke-linecap="round"><path d="M 190.26 84.41 A 76 76 0 1 1 153.99 56.58"/><path d="M 101.00 174.77 A 54 54 0 1 1 128.00 182.00"/><path d="M128 78 V110 M128 146 V178 M78 128 H110 M146 128 H178"/><circle cx="128" cy="128" r="12"/></g><circle cx="194" cy="70" r="8" fill="#FFFFFF"/></g></g></svg>
```

> Untuk **lockup horizontal, stacked, dan wordmark** (berisi outline huruf lengkap), ambil langsung dari file:
> `masters/launara-lockup-horizontal.svg`, `masters/launara-lockup-horizontal-white.svg`, `masters/launara-lockup-stacked.svg`, `masters/launara-lockup-stacked-white.svg`, `masters/launara-wordmark.svg`, dan `masters/launara-wordmark-white.svg`.

---

## 7. Checklist Integrasi Cepat
- **Windows / Desktop Browser:** pakai `exports/icons/favicon.ico` untuk icon `.exe`/window/taskbar; `exports/icons/icon-256.png`/`512.png`/`1024.png` untuk installer/Store; `launara-symbol-small*.svg` untuk toolbar/tray `<= 24 px`.
- **Website / Landing Page / Docs:** salin `exports/icons/head-snippet.html` ke `<head>`, lalu letakkan isi `exports/icons/` ke folder `public/`.
- **Cetak / Cutting / Bordir:** *Expand Stroke* terlebih dahulu di Illustrator/Inkscape karena simbol berbasis SVG stroke.
- **Legal:** lakukan cek merek dagang (PDKI DJKI / USPTO) & *reverse image search* sebelum rilis publik.
