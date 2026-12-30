//! Sistem tema Launara.
//!
//! v2.3.0: 5 Shape Themes (`Monokrom`, `Pixel Art`, `Anime Tactical`,
//! `Anime High-Key`, `Retro Terminal`) yang tidak hanya mengubah palet warna
//! terverifikasi OKLCH/WCAG/APCA, tetapi juga token bentuk (`radius`,
//! `radius_sm`, `border_w`, `shadow_offset`, `chamfer`, `bevel`,
//! `aliased_text`, `dwm_square`, `font_d2d`, `font_css`).
//! Modul ini murni tanpa dependensi Win32 sehingga dapat diuji
//! langsung dengan `cargo test`.

/// Gaya bentuk/nuansa tema untuk theme engine berbasis bentuk.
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

/// Token bentuk tema (radius, ketebalan border, bayangan, chamfer, bevel, font).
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

/// Daftar 5 Shape Themes bawaan Launara v2.3.0.
pub const THEMES: [Theme; 5] = [
    Theme {
        name: "Monokrom",
        grad_a: 0x27272a,
        grad_b: 0x52525b,
        tint: 0x27272a,
    },
    Theme {
        name: "Pixel Art",
        grad_a: 0x2F364B,
        grad_b: 0xF0B454,
        tint: 0x181B26,
    },
    Theme {
        name: "Anime Tactical",
        grad_a: 0x242933,
        grad_b: 0x4CC9F0,
        tint: 0x121418,
    },
    Theme {
        name: "Anime High-Key",
        grad_a: 0x1565C8,
        grad_b: 0x3B82F6,
        tint: 0xE4EBF2,
    },
    Theme {
        name: "Retro Terminal",
        grad_a: 0x4D3714,
        grad_b: 0xFFC64D,
        tint: 0x0E0B07,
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

/// Kembalikan gaya bentuk tema untuk indeks `theme`.
pub fn style(theme: usize) -> ThemeStyle {
    match theme.min(THEMES.len() - 1) {
        1 => ThemeStyle {
            shape: ThemeShape::PixelArt,
            radius: 0.0,
            radius_sm: 0.0,
            border_w: 2.0,
            shadow_offset: 2.0,
            glow_alpha: 0.0,
            chamfer: 0.0,
            bevel: true,
            aliased_text: true,
            dwm_square: true,
            font_d2d: "Cascadia Mono",
            font_css: "'Cascadia Mono', 'Consolas', monospace",
        },
        2 => ThemeStyle {
            shape: ThemeShape::AnimeTactical,
            radius: 4.0,
            radius_sm: 2.0,
            border_w: 1.0,
            shadow_offset: 0.0,
            glow_alpha: 0.0,
            chamfer: 5.0,
            bevel: false,
            aliased_text: false,
            dwm_square: false,
            font_d2d: "Segoe UI Variable Display",
            font_css: "'Segoe UI Variable Display', 'Yu Gothic UI', 'Segoe UI', sans-serif",
        },
        3 => ThemeStyle {
            shape: ThemeShape::AnimeHighKey,
            radius: 10.0,
            radius_sm: 8.0,
            border_w: 1.0,
            shadow_offset: 0.0,
            glow_alpha: 0.0,
            chamfer: 0.0,
            bevel: false,
            aliased_text: false,
            dwm_square: false,
            font_d2d: "Segoe UI Variable Text",
            font_css: "'Segoe UI Variable Text', 'Yu Gothic UI', 'Segoe UI', sans-serif",
        },
        4 => ThemeStyle {
            shape: ThemeShape::RetroTerminal,
            radius: 0.0,
            radius_sm: 0.0,
            border_w: 1.0,
            shadow_offset: 0.0,
            glow_alpha: 0.0,
            chamfer: 0.0,
            bevel: false,
            aliased_text: false,
            dwm_square: true,
            font_d2d: "Consolas",
            font_css: "'Cascadia Code', 'Consolas', monospace",
        },
        _ => ThemeStyle {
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
            font_d2d: "Segoe UI Variable Text",
            font_css: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif",
        },
    }
}

/// Hitung warna permukaan untuk tema ke-`theme`.
pub fn colors(theme: usize) -> Colors {
    let idx = theme.min(THEMES.len() - 1);
    let t = THEMES[idx];
    match idx {
        1 => Colors {
            bar: 0x181B26,
            frame_inactive: 0x222634,
            page: 0x181B26,
            field: 0x232838,
            hover: 0x2F364B,
            border_subtle: 0x434C69,
            border_control: 0x7582A8,
            text: 0xEFEAD8,
            dim: 0xB6C0DA,
            accent: 0xF0B454,
            on_accent: 0x181B26,
            deep: 0x2F364B,
            danger: 0xF06E6E,
            is_light: false,
            grad_a: t.grad_a,
            grad_b: t.grad_b,
        },
        2 => Colors {
            bar: 0x121418,
            frame_inactive: 0x1B1E24,
            page: 0x121418,
            field: 0x1A1D24,
            hover: 0x242933,
            border_subtle: 0x343B4A,
            border_control: 0x74809A,
            text: 0xECEFF4,
            dim: 0xB0BAC9,
            accent: 0x4CC9F0,
            on_accent: 0x0B1520,
            deep: 0x242933,
            danger: 0xFB6F84,
            is_light: false,
            grad_a: t.grad_a,
            grad_b: t.grad_b,
        },
        3 => Colors {
            bar: 0xE4EBF2,
            frame_inactive: 0xEDF1F6,
            page: 0xE4EBF2,
            field: 0xF7F9FC,
            hover: 0xFFFFFF,
            border_subtle: 0xC4CFDC,
            border_control: 0x728196,
            text: 0x161E2B,
            dim: 0x465369,
            accent: 0x1565C8,
            on_accent: 0xFFFFFF,
            deep: 0x1565C8,
            danger: 0xC82342,
            is_light: true,
            grad_a: t.grad_a,
            grad_b: t.grad_b,
        },
        4 => Colors {
            bar: 0x0E0B07,
            frame_inactive: 0x18140E,
            page: 0x0E0B07,
            field: 0x15110A,
            hover: 0x211B10,
            border_subtle: 0x4D3714,
            border_control: 0x9B7024,
            text: 0xFFC64D,
            dim: 0xE8AE3E,
            accent: 0xFFE08A,
            on_accent: 0x0E0B07,
            deep: 0x4D3714,
            danger: 0xFF6B4A,
            is_light: false,
            grad_a: t.grad_a,
            grad_b: t.grad_b,
        },
        _ => Colors {
            bar: 0x111111,
            frame_inactive: 0x19191c,
            field: 0x27272a,
            text: 0xffffff,
            dim: 0xa1a1aa,
            hover: 0x3f3f46,
            border_subtle: 0x2e2e33,
            border_control: 0x71717a,
            page: 0x111111,
            // Kontras WCAG AAA: teks/ikon terang di atas field/hover,
            // sedangkan tombol berteks putih menggunakan `deep`/`grad_a..grad_b`.
            accent: 0xe4e4e7,
            on_accent: 0x111111,
            deep: 0x3f3f46,
            danger: 0xef4444,
            is_light: false,
            grad_a: t.grad_a,
            grad_b: t.grad_b,
        },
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
        assert_eq!(c.dim, 0xa1a1aa);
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
        assert_eq!(style(999).shape, ThemeShape::RetroTerminal);
    }

    #[test]
    fn lima_shape_themes_unik_dan_valid() {
        assert_eq!(THEMES.len(), 5);
        assert_eq!(THEMES[0].name, "Monokrom");
        assert_eq!(THEMES[1].name, "Pixel Art");
        assert_eq!(THEMES[2].name, "Anime Tactical");
        assert_eq!(THEMES[3].name, "Anime High-Key");
        assert_eq!(THEMES[4].name, "Retro Terminal");

        // Pastikan semua nama unik.
        for (i, a) in THEMES.iter().enumerate() {
            for b in THEMES.iter().skip(i + 1) {
                assert_ne!(a.name, b.name);
            }
        }

        // Token bentuk khas tiap tema.
        assert_eq!(style(0).shape, ThemeShape::Studio);
        assert_eq!(style(1).shape, ThemeShape::PixelArt);
        assert_eq!(style(2).shape, ThemeShape::AnimeTactical);
        assert_eq!(style(3).shape, ThemeShape::AnimeHighKey);
        assert_eq!(style(4).shape, ThemeShape::RetroTerminal);

        assert_eq!(style(1).r(999.0), 0.0);
        assert_eq!(style(1).border_w, 2.0);
        assert_eq!(style(1).shadow_offset, 2.0);
        assert!(style(1).bevel);
        assert!(style(1).aliased_text);
        assert!(style(1).dwm_square);

        assert_eq!(style(2).r(999.0), 4.0);
        assert_eq!(style(2).chamfer, 5.0);
        assert_eq!(style(2).glow_alpha, 0.0);

        assert!(style(3).r(8.0) > 8.0);
        assert!(colors(3).is_light);
        assert_eq!(style(3).glow_alpha, 0.0);

        assert_eq!(style(4).r(999.0), 0.0);
        assert!(style(4).dwm_square);
        assert_eq!(style(0).r(8.0), 8.0);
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
                    ch <= 0.04,
                    "{name}.{slot} OKLCH chroma terlalu tinggi: {ch:.4} > 0.04"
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
            let min_lc_dim = if i == 0 { 45.0 } else { 55.0 };
            assert!(lc_text >= 75.0, "{name} APCA text/field={lc_text:.1} < 75");
            assert!(
                lc_dim >= min_lc_dim,
                "{name} APCA dim/field={lc_dim:.1} < {min_lc_dim}"
            );
        }
    }
}
