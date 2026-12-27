# Launara — Logo Guidelines (Resmi)

> Panduan identitas visual monokrom hitam-putih murni untuk **Launara** (AL3 · Roda Orbit) dari **Lau Studio**. Ditulis ringkas untuk desainer, developer, dan tim produk.

## 1. Identitas & Makna Logo
- **Nama resmi:** **Launara** — wajib huruf `L` besar dan sisanya kecil (`aunara`). Pelafalan: *lau-NA-ra*.
- **Tagline:** *“Jelajahi dunia, ingat jalan pulangnya.”*
- **Konsep:** **AL3 · Roda Orbit** — roda minimal di dalam spiral tipis yang melambangkan tab yang terus bergerak menjelajah, orbit yang mengingat jalan kembali ke sumber, dan satu **node satelit** di kanan atas sebagai tab/bukti yang lahir dari pusat niat.

## 2. Varian & Struktur File
```text
launara-logo/
├── LAUNARA-BRAND-GUIDELINES.md   # Panduan resmi ini (untuk manusia/desainer)
├── LAUNARA-AI-BRAND-BRIEF.md     # Panduan mandiri khusus agen AI (+ kode SVG inline)
├── README.md                     # Ringkasan cepat
├── masters/                      # 11 file SVG sumber (monokrom murni #000000 & #FFFFFF)
│   ├── launara-symbol.svg                  # Hitam murni (#000000)
│   ├── launara-symbol-white.svg            # Putih murni (#FFFFFF)
│   ├── launara-symbol-small.svg            # Potongan kecil hitam 16–24 px (lubang transparan)
│   ├── launara-symbol-small-white.svg      # Potongan kecil putih 16–24 px (dark mode)
│   ├── launara-app-icon.svg                # Container rounded-square #000000 + simbol putih
│   ├── launara-lockup-horizontal.svg       # Lockup horizontal hitam
│   ├── launara-lockup-horizontal-white.svg # Lockup horizontal putih
│   ├── launara-lockup-stacked.svg          # Lockup vertikal hitam (viewBox 488×384)
│   ├── launara-lockup-stacked-white.svg    # Lockup vertikal putih
│   ├── launara-wordmark.svg                # Wordmark hitam (outlined paths)
│   └── launara-wordmark-white.svg          # Wordmark putih
├── exports/
│   ├── icons/                    # favicon.ico (multi-size 16/32/48/256), favicon.svg,
│   │                             # icon-16/32/48/64/180/192/256/512/1024.png,
│   │                             # maskable-512.png, site.webmanifest, head-snippet.html
│   ├── symbol/                   # PNG 512×512 untuk seluruh varian simbol & app icon
│   ├── horizontal/               # PNG 1200×342 lockup horizontal (black & white)
│   ├── stacked/                  # PNG 1200×944 lockup stacked (black & white)
│   └── wordmark/                 # PNG 1200×281 wordmark (black & white)
└── presentation/
    ├── launara-presentation.html
    ├── launara-presentation-spec.json
    └── slides/slide-01..05.png
```

## 3. Zona Aman (Clear Space)
Jaga ruang kosong minimal **1 × diameter node satelit** (`16` unit pada kanvas `256×256`, atau ~10% dari diameter simbol) di seluruh 4 sisi logo. Zona aman selalu berskala mengikuti ukuran logo.

## 4. Ukuran Minimum
| Varian | Layar | Cetak | File Disarankan |
|---|---|---|---|
| Symbol | `16 px` | `6 mm` | `launara-symbol-small.svg` / `favicon.ico` |
| Horizontal lockup | `96 px` lebar | `25 mm` lebar | `launara-lockup-horizontal*.svg` |
| Stacked lockup | `64 px` lebar | `18 mm` lebar | `launara-lockup-stacked*.svg` |
| Wordmark saja | `72 px` lebar | `20 mm` lebar | `launara-wordmark*.svg` |

> Di bawah `25 px` pada layar (taskbar/favicon), **wajib** memakai `launara-symbol-small.svg` (light) atau `launara-symbol-small-white.svg` (dark) agar garis tetap tebal dan terbaca.

## 5. Palet Warna Resmi (Monokrom Murni)
| Nama | HEX | RGB | CMYK (Acuan) | Pantone (Acuan) | Peran |
|---|---|---|---|---|---|
| **Hitam Murni** | `#000000` | `0, 0, 0` | `0, 0, 0, 100` | Black C | Utama (light mode / cetak) |
| **Putih Murni** | `#FFFFFF` | `255, 255, 255` | `0, 0, 0, 0` | — | Reversed / dark mode |

**Pasangan disetujui:**
- Hitam `#000000` di atas latar Putih `#FFFFFF` (atau abu sangat terang)
- Putih `#FFFFFF` di atas latar Hitam `#000000` (atau latar gelap kontras tinggi)

## 6. Tipografi & Penulisan Nama
- **Penulisan wajib:** `Launara` (bukan `LAUNARA` atau `launara`). Bunyi: *lau-NA-ra*.
- **UI & Headline (rekomendasi):** `Segoe UI Variable`, `Inter`, `Plus Jakarta Sans`, sans-serif.
- **Code / Terminal:** `Cascadia Code`, `JetBrains Mono`, monospace.
- **Wordmark:** sudah berbentuk *outlined paths* (bukan teks hidup). Jangan mengetik ulang `"Launara"` dengan font lain sebagai logo.

## 7. Yang Harus Dihindari (Don'ts)
- Jangan memutar atau membalik logo — **node satelit wajib di kanan atas**.
- Jangan meregangkan atau memipihkan proporsi (*stretch/squash*).
- Jangan menambahkan *drop shadow*, *gradient*, *glow*, atau efek 3D.
- Jangan memberi warna selain hitam (`#000000`) dan putih (`#FFFFFF`).
- Jangan memakai `launara-symbol.svg` di bawah `24 px` (pakai `-small`).
- Jangan menempatkan logo langsung di atas foto/latar ramai tanpa container (`launara-app-icon.svg`).

## 8. Catatan Teknis Produksi & Merek Dagang
- **Simbol berbasis SVG stroke:** `stroke-width="7"` pada master utama dan `stroke-width="13"` pada `-small`. Untuk cetak skala besar, *vinyl cutting*, atau bordir, jalankan *Expand Stroke / Outline Stroke* di Illustrator/Inkscape.
- **Merek dagang:** Nama **Launara** dan logo ini belum melalui pemeriksaan merek dagang resmi. Lakukan cek merek/domain (PDKI DJKI / USPTO) dan *reverse image search* sebelum rilis publik.
