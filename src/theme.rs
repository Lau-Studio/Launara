//! Sistem tema Launara.
//!
//! v2.2.0: Monokrom ter-kalibrasi WCAG AA/AAA sebagai basis bersih.
//! Token `ThemeStyle` disiapkan untuk tema berbasis bentuk (Pixel Art,
//! Anime, dll.) pada pembaruan berikutnya. Modul ini murni tanpa
//! dependensi Win32 sehingga dapat diuji dengan `cargo test`.

/// Gaya bentuk/nuansa tema untuk pembaruan tema berbasis bentuk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ThemeShape {
    Studio,
}

/// Token bentuk tema (radius, ketebalan border).
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub struct ThemeStyle {
    pub shape: ThemeShape,
    pub radius: f32,
    pub border_w: f32,
}

/// Satu tema: nama, kedua ujung gradien aksen, dan warna tint yang
/// mewarnai bar, kartu, dan latar. Semua warna format `0xRRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub name: &'static str,
    pub grad_a: u32,
    pub grad_b: u32,
    pub tint: u32,
}

/// Daftar tema bawaan Launara (Opsi A v2.2.0: Monokrom saja; tema berbasis bentuk di v2.3).
pub const THEMES: [Theme; 1] = [Theme {
    name: "Monokrom",
    grad_a: 0x27272a,
    grad_b: 0x52525b,
    tint: 0x27272a,
}];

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

/// Kembalikan gaya bentuk tema untuk indeks `theme`.
#[allow(dead_code)]
pub fn style(_theme: usize) -> ThemeStyle {
    ThemeStyle {
        shape: ThemeShape::Studio,
        radius: 8.0,
        border_w: 1.0,
    }
}

/// Hitung warna permukaan untuk tema ke-`theme` pada basis gelap Launara.
pub fn colors(theme: usize) -> Colors {
    let t = THEMES[theme.min(THEMES.len() - 1)];
    if theme == 0 || THEMES.len() == 1 {
        return Colors {
            bar: 0x111111,
            field: 0x27272a,
            text: 0xffffff,
            dim: 0xa1a1aa,
            hover: 0x3f3f46,
            page: 0x111111,
            // Kontras WCAG AAA: teks/ikon terang di atas field/hover,
            // sedangkan tombol berteks putih menggunakan `deep`/`grad_a..grad_b`.
            accent: 0xe4e4e7,
            deep: 0x3f3f46,
            grad_a: t.grad_a,
            grad_b: t.grad_b,
        };
    }

    let accent = mix_rgb(t.grad_a, t.grad_b, 0.70);
    let deep = mix_rgb(t.grad_a, 0x000000, 0.18);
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
        assert_eq!(c.accent, 0xe4e4e7);
        assert_eq!(c.deep, 0x3f3f46);
        assert_eq!(style(0).shape, ThemeShape::Studio);
    }

    #[test]
    fn indeks_di_luar_jangkauan_aman() {
        // Tidak panik; jatuh ke tema Monokrom terakhir yang tersedia.
        let c = colors(999);
        assert_eq!(c.grad_a, THEMES[THEMES.len() - 1].grad_a);
    }

    #[test]
    fn tema_unik_dan_opsi_a_monokrom() {
        assert_eq!(THEMES.len(), 1);
        assert_eq!(THEMES[0].name, "Monokrom");
    }
}
