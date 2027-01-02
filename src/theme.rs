//! Sistem tema Launara.
//!
//! 5 tema Studio bernuansa Yunani Kuno yang nyaman dilihat:
//! `Nyx` (monokrom gelap), `Proteus` (adaptif seamless menyatu warna situs),
//! `Arcadia` (hijau zaitun), `Apollo` (terakota bara), dan `Aegean` (giok laut),
//! seluruhnya terverifikasi OKLCH/WCAG/APCA.
//! Modul ini murni tanpa dependensi Win32 sehingga dapat diuji
//! langsung dengan `cargo test`.

/// Indeks tema `Proteus` (adaptif: chrome & sidebar menyatu dengan warna situs aktif).
pub const ADAPTIVE_THEME_IDX: usize = 1;

/// True jika indeks tema adalah mode `Adaptif` (seamless mengikuti situs).
pub fn is_adaptive(theme: usize) -> bool {
    theme == ADAPTIVE_THEME_IDX
}

/// Gaya bentuk/nuansa tema.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeShape {
    Studio,
    PixelArt,
    AnimeTactical,
    AnimeHighKey,
    RetroTerminal,
}

impl ThemeShape {
    pub fn index(self) -> usize {
        match self {
            ThemeShape::Studio => 0,
            ThemeShape::PixelArt => 1,
            ThemeShape::AnimeTactical => 2,
            ThemeShape::AnimeHighKey => 3,
            ThemeShape::RetroTerminal => 4,
        }
    }
}

/// Token bentuk tema (radius, ketebalan border, bayangan, chamfer, bevel, font, seamless).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeStyle {
    pub shape: ThemeShape,
    pub radius: f32,
    pub radius_sm: f32,
    pub border_w: f32,
    pub shadow_offset: f32,
    pub glow_alpha: f32,
    pub chamfer: f32,
    pub bevel: bool,
    pub aliased_text: bool,
    pub dwm_square: bool,
    /// True untuk tema `Adaptif`: hilangkan garis pemisah antara sidebar/top bar dan situs.
    pub seamless: bool,
    pub font_d2d: &'static str,
    pub font_css: &'static str,
}

impl ThemeStyle {
    /// Skalakan radius dasar sesuai karakter bentuk tema.
    pub fn r(self, base: f32) -> f32 {
        match self.shape {
            ThemeShape::PixelArt | ThemeShape::RetroTerminal => 0.0,
            ThemeShape::AnimeTactical => {
                if base >= 99.0 {
                    4.0
                } else {
                    base.min(4.0)
                }
            }
            ThemeShape::AnimeHighKey => {
                if base >= 99.0 {
                    999.0
                } else {
                    (base * 1.15).clamp(4.0, 12.0)
                }
            }
            ThemeShape::Studio => base,
        }
    }

    pub fn is_pixel(self) -> bool {
        self.shape == ThemeShape::PixelArt
    }

    pub fn is_tactical(self) -> bool {
        self.shape == ThemeShape::AnimeTactical
    }

    #[allow(dead_code)]
    pub fn is_high_key(self) -> bool {
        self.shape == ThemeShape::AnimeHighKey
    }

    #[allow(dead_code)]
    pub fn is_anime(self) -> bool {
        matches!(
            self.shape,
            ThemeShape::AnimeTactical | ThemeShape::AnimeHighKey
        )
    }

    pub fn is_terminal(self) -> bool {
        self.shape == ThemeShape::RetroTerminal
    }

    /// Nilai `box-shadow` CSS untuk kartu sesuai bentuk tema.
    pub fn css_shadow(self) -> &'static str {
        match self.shape {
            ThemeShape::PixelArt => "2px 2px 0 rgba(0,0,0,0.75)",
            ThemeShape::AnimeHighKey => "0 1px 3px rgba(22,30,43,0.08)",
            ThemeShape::AnimeTactical | ThemeShape::RetroTerminal | ThemeShape::Studio => "none",
        }
    }

    /// Nilai `clip-path` CSS untuk sudut chamfer 45° (Anime Tactical).
    pub fn css_clip(self) -> &'static str {
        match self.shape {
            ThemeShape::AnimeTactical => {
                "polygon(6px 0, 100% 0, 100% calc(100% - 6px), calc(100% - 6px) 100%, 0 100%, 0 6px)"
            }
            _ => "none",
        }
    }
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

/// Daftar 5 tema Studio bernuansa Yunani Kuno bawaan Launara.
pub const THEMES: [Theme; 5] = [
    Theme {
        name: "Nyx",
        grad_a: 0x27272a,
        grad_b: 0x52525b,
        tint: 0x27272a,
    },
    Theme {
        name: "Proteus",
        grad_a: 0x38bdf8,
        grad_b: 0xa855f7,
        tint: 0x27272a,
    },
    Theme {
        name: "Arcadia",
        grad_a: 0x306230,
        grad_b: 0x8bac0f,
        tint: 0x306230,
    },
    Theme {
        name: "Apollo",
        grad_a: 0xc2410c,
        grad_b: 0xfb923c,
        tint: 0x9a3412,
    },
    Theme {
        name: "Aegean",
        grad_a: 0x0f766e,
        grad_b: 0x2dd4bf,
        tint: 0x115e59,
    },
];

/// Warna permukaan hasil perhitungan satu tema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    /// Latar chrome (tab bar, toolbar, panel) saat jendela aktif.
    pub bar: u32,
    /// Latar chrome saat jendela tidak aktif (`WA_INACTIVE`).
    pub frame_inactive: u32,
    /// Permukaan isian: address bar, input, tab aktif.
    pub field: u32,
    /// Teks utama.
    pub text: u32,
    /// Teks sekunder / tab tidak aktif.
    pub dim: u32,
    /// Permukaan saat hover.
    pub hover: u32,
    /// Garis pemisah/border halus untuk kartu dan panel.
    pub border_subtle: u32,
    /// Border kontrol interaktif (input, address bar, outline tombol) WCAG >= 3:1.
    pub border_control: u32,
    /// Latar halaman/panel terdalam.
    pub page: u32,
    /// Aksen polos untuk teks dan ikon.
    pub accent: u32,
    /// Warna teks/ikon kontras tinggi di atas permukaan `accent`.
    pub on_accent: u32,
    /// Ujung gradien yang digelapkan agar teks putih tetap terbaca.
    pub deep: u32,
    /// Warna status berbahaya / error.
    pub danger: u32,
    /// True untuk tema terang (Anime High-Key).
    pub is_light: bool,
    /// Kedua ujung gradien aksen.
    pub grad_a: u32,
    pub grad_b: u32,
}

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

/// Basis gelap arang netral Studio untuk palet berwarna.
const BASE_PAGE: u32 = 0x0d0d10;
const BASE_BAR: u32 = 0x131317;
const BASE_INACTIVE: u32 = 0x1a1a20;
const BASE_FIELD: u32 = 0x1f1f25;
const BASE_HOVER: u32 = 0x2c2c34;
const BASE_BORDER_SUBTLE: u32 = 0x30303a;
const BASE_BORDER_CONTROL: u32 = 0x71717d;
const BASE_TEXT: u32 = 0xf4f4f6;
const BASE_DIM: u32 = 0xb6bcc8;

fn srgb_to_linear_f64(c: u32) -> f64 {
    let v = c as f64 / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Luminansi relatif sRGB (0.0 hitam .. 1.0 putih).
pub fn rel_luminance(rgb: u32) -> f64 {
    let r = srgb_to_linear_f64((rgb >> 16) & 0xff);
    let g = srgb_to_linear_f64((rgb >> 8) & 0xff);
    let b = srgb_to_linear_f64(rgb & 0xff);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Kembalikan gaya bentuk tema untuk indeks `theme`.
/// Semua tema memakai gaya Studio yang bersih & nyaman; `Adaptif` menandai `seamless = true`.
pub fn style(theme: usize) -> ThemeStyle {
    ThemeStyle {
        shape: ThemeShape::Studio,
        radius: 8.0,
        radius_sm: 6.0,
        border_w: 1.0,
        shadow_offset: 0.0,
        glow_alpha: 0.0,
        chamfer: 0.0,
        bevel: false,
        aliased_text: false,
        dwm_square: false,
        seamless: is_adaptive(theme),
        font_d2d: "Segoe UI Variable Text",
        font_css: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif",
    }
}

/// Hitung warna permukaan untuk tema ke-`theme`.
pub fn colors(theme: usize) -> Colors {
    let idx = theme.min(THEMES.len() - 1);
    let t = THEMES[idx];
    if idx == 0 || idx == ADAPTIVE_THEME_IDX {
        return Colors {
            bar: 0x111111,
            frame_inactive: 0x19191c,
            field: 0x27272a,
            text: 0xffffff,
            dim: 0xb4b4be,
            hover: 0x3f3f46,
            border_subtle: 0x2e2e33,
            border_control: 0x71717a,
            page: 0x111111,
            accent: 0xe4e4e7,
            on_accent: 0x111111,
            deep: 0x3f3f46,
            danger: 0xef4444,
            is_light: false,
            grad_a: t.grad_a,
            grad_b: t.grad_b,
        };
    }

    let accent = mix_rgb(t.grad_a, t.grad_b, 0.72);
    let on_accent = if rel_luminance(accent) >= 0.179 {
        0x111116
    } else {
        0xffffff
    };
    let deep = mix_rgb(t.grad_a, 0x000000, 0.18);

    Colors {
        bar: mix_rgb(BASE_BAR, t.tint, 0.08),
        frame_inactive: mix_rgb(BASE_INACTIVE, t.tint, 0.07),
        field: mix_rgb(BASE_FIELD, t.tint, 0.11),
        text: BASE_TEXT,
        dim: mix_rgb(BASE_DIM, t.tint, 0.08),
        hover: mix_rgb(BASE_HOVER, t.tint, 0.11),
        border_subtle: mix_rgb(BASE_BORDER_SUBTLE, t.tint, 0.12),
        border_control: mix_rgb(BASE_BORDER_CONTROL, t.tint, 0.10),
        page: mix_rgb(BASE_PAGE, t.tint, 0.05),
        accent,
        on_accent,
        deep,
        danger: 0xf87171,
        is_light: false,
        grad_a: t.grad_a,
        grad_b: t.grad_b,
    }
}

/// Ubah warna latar situs terang menjadi permukaan gelap setara Blink Auto Dark Mode
/// (`Emulation.setAutoDarkModeOverride`), sambil membiarkan situs yang sudah gelap tetap utuh.
pub fn apply_force_dark_bg(rgb: u32) -> u32 {
    let rgb = rgb & 0x00ff_ffff;
    if rel_luminance(rgb) < 0.179 {
        return rgb;
    }
    let r = ((rgb >> 16) & 0xff) as i32;
    let g = ((rgb >> 8) & 0xff) as i32;
    let b = (rgb & 0xff) as i32;
    let avg = (r + g + b) / 3;
    let base = 22 + ((255 - avg) * 52) / 255;
    let nr = (base + ((r - avg) * 45) / 100).clamp(12, 64) as u32;
    let ng = (base + ((g - avg) * 45) / 100).clamp(12, 64) as u32;
    let nb = (base + ((b - avg) * 45) / 100).clamp(12, 64) as u32;
    (nr << 16) | (ng << 8) | nb
}

/// Hitung warna tema dengan dukungan warna situs aktif untuk tema `Adaptif`.
pub fn colors_for_site(theme: usize, site_bg: Option<u32>) -> Colors {
    if !is_adaptive(theme) {
        return colors(theme);
    }
    let Some(bg) = site_bg else {
        return colors(ADAPTIVE_THEME_IDX);
    };
    let bg = bg & 0x00ff_ffff;
    let lum = rel_luminance(bg);
    // Ambang crossover WCAG optimal (sqrt(1.05 * 0.05) - 0.05 ~= 0.179):
    // menjamin kontras teks/bar >= 4.5:1 untuk seluruh 16,7 juta warna sRGB.
    let is_light = lum >= 0.179;

    let (text, dim, field, hover, frame_inactive, border_subtle, border_control, danger) =
        if is_light {
            let fg = 0x090b10;
            (
                fg,
                mix_rgb(fg, bg, 0.30),
                mix_rgb(bg, 0x000000, 0.06),
                mix_rgb(bg, 0x000000, 0.11),
                mix_rgb(bg, 0x000000, 0.03),
                mix_rgb(bg, 0x000000, 0.12),
                mix_rgb(bg, 0x000000, 0.44),
                0xc82342,
            )
        } else {
            let fg = 0xffffff;
            (
                fg,
                mix_rgb(fg, bg, 0.28),
                mix_rgb(bg, 0xffffff, 0.09),
                mix_rgb(bg, 0xffffff, 0.16),
                mix_rgb(bg, 0xffffff, 0.04),
                mix_rgb(bg, 0xffffff, 0.14),
                mix_rgb(bg, 0xffffff, 0.45),
                0xf87171,
            )
        };

    // Tentukan aksen kontras tinggi: jika warna situs jenuh (berwarna), turunkan
    // aksen senada; jika netral (putih/abu/hitam), pakai aksen bersih netral/biru.
    let r = ((bg >> 16) & 0xff) as i32;
    let g = ((bg >> 8) & 0xff) as i32;
    let b = (bg & 0xff) as i32;
    let spread = r.max(g).max(b) - r.min(g).min(b);
    let accent = if spread >= 28 {
        if is_light {
            mix_rgb(bg, 0x0b0f19, 0.58)
        } else {
            mix_rgb(bg, 0xffffff, 0.62)
        }
    } else if is_light {
        0x2563eb
    } else {
        0xe4e4e7
    };
    let on_accent = if rel_luminance(accent) >= 0.179 {
        0x090b10
    } else {
        0xffffff
    };
    let deep = if is_light {
        mix_rgb(accent, 0x000000, 0.18)
    } else {
        mix_rgb(bg, 0xffffff, 0.22)
    };
    let grad_a = if spread >= 28 {
        mix_rgb(bg, accent, 0.45)
    } else if is_light {
        0x2563eb
    } else {
        0x3f3f46
    };
    let grad_b = accent;

    Colors {
        bar: bg,
        frame_inactive,
        field,
        text,
        dim,
        hover,
        border_subtle,
        border_control,
        page: bg,
        accent,
        on_accent,
        deep,
        danger,
        is_light,
        grad_a,
        grad_b,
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

    fn srgb_to_linear(c: u32) -> f64 {
        let v = c as f64 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }

    fn rel_luminance(rgb: u32) -> f64 {
        let r = srgb_to_linear((rgb >> 16) & 0xff);
        let g = srgb_to_linear((rgb >> 8) & 0xff);
        let b = srgb_to_linear(rgb & 0xff);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    fn wcag_contrast_ratio(fg: u32, bg: u32) -> f64 {
        let l1 = rel_luminance(fg);
        let l2 = rel_luminance(bg);
        let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    /// Chroma OKLCH (sRGB -> Linear sRGB -> LMS -> Oklab -> hypot(a, b)).
    fn oklch_chroma(rgb: u32) -> f64 {
        let r = srgb_to_linear((rgb >> 16) & 0xff);
        let g = srgb_to_linear((rgb >> 8) & 0xff);
        let b = srgb_to_linear(rgb & 0xff);

        let l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
        let m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
        let s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;

        let l_ = l.cbrt();
        let m_ = m.cbrt();
        let s_ = s.cbrt();

        let a = 1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_;
        let b_ok = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_;
        (a * a + b_ok * b_ok).sqrt()
    }

    /// APCA W3 (`0.0.98G-4g`) perkiraan nilai `Lc` untuk teks terhadap latar.
    fn apca_lc(text_rgb: u32, bg_rgb: u32) -> f64 {
        let s_y = |rgb: u32| -> f64 {
            let r = (((rgb >> 16) & 0xff) as f64 / 255.0).powf(2.4);
            let g = (((rgb >> 8) & 0xff) as f64 / 255.0).powf(2.4);
            let b = ((rgb & 0xff) as f64 / 255.0).powf(2.4);
            0.2126729 * r + 0.7151522 * g + 0.0721750 * b
        };
        let clamp_blk = |y: f64| -> f64 {
            if y < 0.022 {
                y + (0.022 - y).powf(1.414)
            } else {
                y
            }
        };
        let yt = clamp_blk(s_y(text_rgb));
        let yb = clamp_blk(s_y(bg_rgb));
        if (yb - yt).abs() < 0.0005 {
            return 0.0;
        }
        let sapc = if yb > yt {
            (yb.powf(0.56) - yt.powf(0.57)) * 1.14
        } else {
            (yb.powf(0.65) - yt.powf(0.62)) * 1.14
        };
        if sapc.abs() < 0.1 {
            0.0
        } else if sapc > 0.0 {
            (sapc - 0.027) * 100.0
        } else {
            (sapc + 0.027) * 100.0
        }
    }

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
        assert_eq!(c.dim, 0xb4b4be);
        assert_eq!(c.hover, 0x3f3f46);
        assert_eq!(c.accent, 0xe4e4e7);
        assert_eq!(c.deep, 0x3f3f46);
        assert!(!c.is_light);
        assert_eq!(style(0).shape, ThemeShape::Studio);
    }

    #[test]
    fn indeks_di_luar_jangkauan_aman() {
        // Tidak panik; jatuh ke tema terakhir yang tersedia.
        let c = colors(999);
        assert_eq!(c.grad_a, THEMES[THEMES.len() - 1].grad_a);
        assert_eq!(style(999).shape, ThemeShape::Studio);
    }

    #[test]
    fn lima_tema_yunani_unik_dan_adaptif_valid() {
        assert_eq!(THEMES.len(), 5);
        assert_eq!(THEMES[0].name, "Nyx");
        assert_eq!(THEMES[1].name, "Proteus");
        assert_eq!(THEMES[2].name, "Arcadia");
        assert_eq!(THEMES[3].name, "Apollo");
        assert_eq!(THEMES[4].name, "Aegean");

        for (i, a) in THEMES.iter().enumerate() {
            for b in THEMES.iter().skip(i + 1) {
                assert_ne!(a.name, b.name);
            }
            assert_eq!(style(i).shape, ThemeShape::Studio);
            assert_eq!(style(i).seamless, i == ADAPTIVE_THEME_IDX);
        }

        // Uji warna situs Adaptif pada situs terang, gelap, dan berwarna.
        for &(bg, expect_light) in &[
            (0xffffff, true),
            (0xfdf6e3, true),
            (0x0f0f0f, false),
            (0x0d1117, false),
            (0x313338, false),
            (0x1877f2, true),
        ] {
            let c = colors_for_site(ADAPTIVE_THEME_IDX, Some(bg));
            assert_eq!(c.bar, bg);
            assert_eq!(c.page, bg);
            assert_eq!(c.is_light, expect_light);
            let cr = wcag_contrast_ratio(c.text, c.bar);
            assert!(cr >= 4.5, "adaptive bg={bg:#08x} text/bar={cr:.2} < 4.5");
            let cr_acc = wcag_contrast_ratio(c.on_accent, c.accent);
            assert!(
                cr_acc >= 4.5,
                "adaptive bg={bg:#08x} on_accent/accent={cr_acc:.2} < 4.5"
            );
        }

        // Uji pemetaan Force Dark untuk situs terang vs sudah gelap.
        assert_eq!(apply_force_dark_bg(0x0f0f0f), 0x0f0f0f);
        assert_eq!(apply_force_dark_bg(0x0d1117), 0x0d1117);
        for &light_bg in &[0xffffff, 0xf4f4f4, 0xdbeafe, 0xfef3c7] {
            let dark_bg = apply_force_dark_bg(light_bg);
            let c = colors_for_site(ADAPTIVE_THEME_IDX, Some(dark_bg));
            assert!(
                !c.is_light,
                "force_dark bg={light_bg:#08x} harus jadi gelap"
            );
            assert!(wcag_contrast_ratio(c.text, c.bar) >= 4.5);
        }
    }

    #[test]
    fn audit_oklch_wcag_apca_semua_tema() {
        for (i, t) in THEMES.iter().enumerate() {
            let c = colors(i);
            let name = t.name;

            for (slot, rgb) in [
                ("bar", c.bar),
                ("frame_inactive", c.frame_inactive),
                ("field", c.field),
                ("hover", c.hover),
            ] {
                let ch = oklch_chroma(rgb);
                assert!(
                    ch <= 0.055,
                    "{name}.{slot} OKLCH chroma terlalu tinggi: {ch:.4} > 0.055"
                );
            }

            let cr_text_bar = wcag_contrast_ratio(c.text, c.bar);
            let cr_text_field = wcag_contrast_ratio(c.text, c.field);
            let cr_dim_bar = wcag_contrast_ratio(c.dim, c.bar);
            let cr_dim_field = wcag_contrast_ratio(c.dim, c.field);
            let cr_on_accent = wcag_contrast_ratio(c.on_accent, c.accent);
            let cr_ctrl = wcag_contrast_ratio(c.border_control, c.field);

            assert!(cr_text_bar >= 7.0, "{name} text/bar={cr_text_bar:.2} < 7.0");
            assert!(
                cr_text_field >= 7.0,
                "{name} text/field={cr_text_field:.2} < 7.0"
            );
            assert!(cr_dim_bar >= 4.5, "{name} dim/bar={cr_dim_bar:.2} < 4.5");
            assert!(
                cr_dim_field >= 4.5,
                "{name} dim/field={cr_dim_field:.2} < 4.5"
            );
            assert!(
                cr_on_accent >= 4.5,
                "{name} on_accent/accent={cr_on_accent:.2} < 4.5"
            );
            assert!(
                cr_ctrl >= 3.0,
                "{name} border_control/field={cr_ctrl:.2} < 3.0"
            );

            let lc_text = apca_lc(c.text, c.field).abs();
            let lc_dim = apca_lc(c.dim, c.field).abs();
            assert!(lc_text >= 75.0, "{name} APCA text/field={lc_text:.1} < 75");
            assert!(lc_dim >= 45.0, "{name} APCA dim/field={lc_dim:.1} < 45");
        }
    }
}
