//! Sistem tema Launara.
//!
//! Delapan palet warna aksen di atas basis gelap arang netral milik Launara.
//! Modul ini murni tanpa dependensi Win32 sehingga dapat diuji di platform
//! mana pun dengan `rustc --test src/theme.rs` atau `cargo test`.

/// Satu tema: nama, kedua ujung gradien aksen, dan warna tint yang
/// mewarnai bar, kartu, dan latar. Semua warna format `0xRRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub name: &'static str,
    pub grad_a: u32,
    pub grad_b: u32,
    pub tint: u32,
}

/// Daftar 8 tema bawaan Launara.
pub const THEMES: [Theme; 8] = [
    Theme {
        name: "Monokrom",
        grad_a: 0x27272a,
        grad_b: 0x71717a,
        tint: 0x27272a,
    },
    Theme {
        name: "Gameboy",
        grad_a: 0x306230,
        grad_b: 0x8bac0f,
        tint: 0x306230,
    },
    Theme {
        name: "Piksel Biru",
        grad_a: 0x2563eb,
        grad_b: 0x38bdf8,
        tint: 0x1d4ed8,
    },
    Theme {
        name: "Sakura",
        grad_a: 0xdb2777,
        grad_b: 0xf472b6,
        tint: 0xbe185d,
    },
    Theme {
        name: "Kaset",
        grad_a: 0x7c3aed,
        grad_b: 0xc084fc,
        tint: 0x6d28d9,
    },
    Theme {
        name: "Batu Bata",
        grad_a: 0xc2410c,
        grad_b: 0xfb923c,
        tint: 0x9a3412,
    },
    Theme {
        name: "Giok",
        grad_a: 0x0f766e,
        grad_b: 0x2dd4bf,
        tint: 0x115e59,
    },
    Theme {
        name: "Sepia",
        grad_a: 0x785a3a,
        grad_b: 0xd6b88d,
        tint: 0x6b4f35,
    },
];

/// Warna permukaan hasil perhitungan satu tema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    /// Latar chrome (tab bar, toolbar, panel).
    pub bar: u32,
    /// Permukaan isian: address bar, input, tab aktif.
    pub field: u32,
    /// Teks utama.
    pub text: u32,
    /// Teks sekunder / tab tidak aktif.
    pub dim: u32,
    /// Permukaan saat hover.
    pub hover: u32,
    /// Latar halaman/panel terdalam.
    pub page: u32,
    /// Aksen polos untuk teks dan ikon.
    pub accent: u32,
    /// Ujung gradien yang digelapkan agar teks putih tetap terbaca.
    pub deep: u32,
    /// Kedua ujung gradien aksen.
    pub grad_a: u32,
    pub grad_b: u32,
}

/// Basis gelap arang netral khusus Launara.
const BASE_PAGE: u32 = 0x0d0d10;
const BASE_BAR: u32 = 0x131317;
const BASE_FIELD: u32 = 0x1f1f25;
const BASE_HOVER: u32 = 0x2c2c34;
const BASE_TEXT: u32 = 0xf4f4f6;
const BASE_DIM: u32 = 0x9ca3af;

/// Campur dua kanal 8-bit dengan pembulatan ke bilangan bulat terdekat.
fn blend_channel(c0: u32, c1: u32, ratio: f32) -> u32 {
    let v = (c0 as f32) * (1.0 - ratio) + (c1 as f32) * ratio;
    v.round().clamp(0.0, 255.0) as u32
}

/// Campur dua warna `0xRRGGBB` per kanal RGB. `ratio` 0.0 = `from`, 1.0 = `to`.
pub fn mix_rgb(from: u32, to: u32, ratio: f32) -> u32 {
    let t = ratio.clamp(0.0, 1.0);
    let r0 = (from >> 16) & 0xff;
    let g0 = (from >> 8) & 0xff;
    let b0 = from & 0xff;
    let r1 = (to >> 16) & 0xff;
    let g1 = (to >> 8) & 0xff;
    let b1 = to & 0xff;

    let r = blend_channel(r0, r1, t);
    let g = blend_channel(g0, g1, t);
    let b = blend_channel(b0, b1, t);
    (r << 16) | (g << 8) | b
}

/// Alias kompatibilitas untuk pencampuran warna gradien di `ui.rs`.
pub fn lerp(a: u32, b: u32, t: f32) -> u32 {
    mix_rgb(a, b, t)
}

/// Hitung warna permukaan untuk tema ke-`theme` pada basis gelap Launara.
pub fn colors(theme: usize) -> Colors {
    let t = THEMES[theme.min(THEMES.len() - 1)];
    let accent = mix_rgb(t.grad_a, t.grad_b, 0.70);
    let deep = mix_rgb(t.grad_a, 0x000000, 0.18);

    if theme == 0 {
        return Colors {
            bar: 0x111111,
            field: 0x27272a,
            text: 0xffffff,
            dim: 0xa1a1aa,
            hover: 0x3f3f46,
            page: 0x111111,
            accent,
            deep,
            grad_a: t.grad_a,
            grad_b: t.grad_b,
        };
    }

    Colors {
        bar: mix_rgb(BASE_BAR, t.tint, 0.09),
        field: mix_rgb(BASE_FIELD, t.tint, 0.14),
        text: BASE_TEXT,
        dim: mix_rgb(BASE_DIM, t.tint, 0.10),
        hover: mix_rgb(BASE_HOVER, t.tint, 0.20),
        page: mix_rgb(BASE_PAGE, t.tint, 0.05),
        accent,
        deep,
        grad_a: t.grad_a,
        grad_b: t.grad_b,
    }
}

/// Siluet kota piksel untuk banner picker tema: tinggi kolom dalam sel
/// piksel dari bawah. Deterministik.
pub const SKYLINE: [i32; 28] = [
    1, 2, 2, 3, 2, 4, 4, 3, 5, 6, 6, 4, 3, 5, 7, 8, 8, 6, 5, 7, 6, 4, 5, 4, 3, 2, 2, 1,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_ujung_dan_tengah() {
        assert_eq!(mix_rgb(0x000000, 0xffffff, 0.0), 0x000000);
        assert_eq!(mix_rgb(0x000000, 0xffffff, 1.0), 0xffffff);
        // 255 * 0.5 = 127.5 dibulatkan ke 128 (0x80) per kanal.
        assert_eq!(mix_rgb(0x000000, 0xffffff, 0.5), 0x808080);
        // Nilai di luar 0..1 di-clamp.
        assert_eq!(mix_rgb(0x102030, 0x405060, 2.0), 0x405060);
        assert_eq!(mix_rgb(0x102030, 0x405060, -1.0), 0x102030);
    }

    #[test]
    fn monokrom_palet_tetap() {
        let c = colors(0);
        assert_eq!(c.bar, 0x111111);
        assert_eq!(c.field, 0x27272a);
        assert_eq!(c.text, 0xffffff);
        assert_eq!(c.dim, 0xa1a1aa);
        assert_eq!(c.hover, 0x3f3f46);
    }

    #[test]
    fn tema_berwarna_tercampur_tint() {
        // Sakura (indeks 3): bar bergeser dari BASE_BAR (0x131317) ke tint merah muda.
        let c = colors(3);
        assert!(c.bar >> 16 > 0x13, "bar Sakura: {:#08x}", c.bar);
        assert_eq!(c.text, BASE_TEXT);
        // Aksen lebih terang dari ujung awal gradien.
        assert!(c.accent >> 16 > 0xdb - 40);
    }

    #[test]
    fn indeks_di_luar_jangkauan_aman() {
        // Tidak panik; jatuh ke tema terakhir.
        let c = colors(999);
        assert_eq!(c.grad_a, THEMES[7].grad_a);
    }

    #[test]
    fn delapan_tema_nama_unik() {
        assert_eq!(THEMES.len(), 8);
        for (i, a) in THEMES.iter().enumerate() {
            for b in &THEMES[i + 1..] {
                assert_ne!(a.name, b.name);
            }
        }
    }
}
