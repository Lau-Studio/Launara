//! Renderer Direct2D + UpdateLayeredWindow (premultiplied alpha per-pixel)
//! untuk Launara Pet & Radial Frosted-Glass Arc Menu.
//! - ~360 KB RAM (1 DIB 32-bit + ID2D1DCRenderTarget, tanpa D3D11/DXGI kedua).
//! - Klik otomatis tembus di piksel transparan (alpha == 0).
//! - Mendukung sprite PNG opsional (`assets/pet/*.png` atau `<data_dir>/pet/*.png`)
//!   lewat WIC, dengan fallback maskot vektor Direct2D sinkron ThemeShape.

use std::path::Path;

use windows::core::HSTRING;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED,
    D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1DCRenderTarget, ID2D1Factory, ID2D1RenderTarget,
    ID2D1SolidColorBrush, ID2D1StrokeStyle, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE,
    D2D1_ARC_SIZE_SMALL, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES,
    D2D1_CAP_STYLE_ROUND, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_LINE_JOIN_ROUND,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE,
    D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES, D2D1_SWEEP_DIRECTION_CLOCKWISE,
    D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_MEDIUM,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA,
    AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC,
    HGDIOBJ,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
    WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, ULW_ALPHA};

use crate::theme::{Colors, ThemeShape};

use super::{
    bubble_rect_dip, peek_offset_x, radial_arc_span, PetMetrics, PetMood, PetState, RadialAction,
    RADIAL_COUNT,
};

struct Chibi2dAssets {
    idle: &'static [u8],
    idle_play: &'static [u8],
    walk: [&'static [u8]; 4],
    jump: &'static [u8],
    peek: &'static [u8],
    happy: &'static [u8],
    typing: &'static [u8],
    sleep: &'static [u8],
    music: &'static [u8],
    music_2: &'static [u8],
    drag: &'static [u8],
    alert: &'static [u8],
}

macro_rules! embed_chibi2d {
    ($name:ident, $dir:literal) => {
        static $name: Chibi2dAssets = Chibi2dAssets {
            idle: include_bytes!(concat!($dir, "/idle.png")),
            idle_play: include_bytes!(concat!($dir, "/idle_play.png")),
            walk: [
                include_bytes!(concat!($dir, "/walk_1.png")),
                include_bytes!(concat!($dir, "/walk_2.png")),
                include_bytes!(concat!($dir, "/walk_3.png")),
                include_bytes!(concat!($dir, "/walk_4.png")),
            ],
            jump: include_bytes!(concat!($dir, "/jump.png")),
            peek: include_bytes!(concat!($dir, "/peek.png")),
            happy: include_bytes!(concat!($dir, "/happy.png")),
            typing: include_bytes!(concat!($dir, "/typing.png")),
            sleep: include_bytes!(concat!($dir, "/sleep.png")),
            music: include_bytes!(concat!($dir, "/music.png")),
            music_2: include_bytes!(concat!($dir, "/music_2.png")),
            drag: include_bytes!(concat!($dir, "/drag.png")),
            alert: include_bytes!(concat!($dir, "/alert.png")),
        };
    };
}

// Skin 0: Chibi Sora (cewek, juga mendukung override Folder Skin Custom)
// Skin 1: Chibi Ren (cowok)
// Skin 2: Kai (Skater Semi-Chibi — mengayuh & meluncur di skateboard)
// Skin 3: Sera (Angel Semi-Chibi — sayap mengepak melayang saat idle & jalan)
// Skin 4: Noel (Vampire Aristocrat Semi-Chibi)
embed_chibi2d!(CHIBI_SORA, "../../assets/pet_chibi_sora");
embed_chibi2d!(CHIBI_REN, "../../assets/pet_chibi_ren");
embed_chibi2d!(SEMI_KAI, "../../assets/pet_kai");
embed_chibi2d!(SEMI_SERA, "../../assets/pet_sera");
embed_chibi2d!(SEMI_NOEL, "../../assets/pet_noel");

/// Cache 12 slot cukup menampung penuh 10 frame jalan / 6 frame musik (0% cache-miss thrashing!)
/// dengan downscale WIC ke maks 176px untuk frame 3D -> total RAM tetap < 1.5 MiB!
const MAX_CACHED_BITMAPS: usize = 12;

struct CachedBitmap {
    key: (u8, u16),
    bmp: ID2D1Bitmap,
}

pub struct PetRenderer {
    factory: ID2D1Factory,
    dwrite: IDWriteFactory,
    wic: Option<IWICImagingFactory>,
    dc_rt: ID2D1DCRenderTarget,
    stroke_round: Option<ID2D1StrokeStyle>,
    font_label: Option<IDWriteTextFormat>,
    font_bubble: Option<IDWriteTextFormat>,
    mem_dc: HDC,
    dib: HBITMAP,
    old_obj: HGDIOBJ,
    buf_w: i32,
    buf_h: i32,
    bitmap_cache: Vec<CachedBitmap>,
    user_pet_dir: Option<std::path::PathBuf>,
}

impl Drop for PetRenderer {
    fn drop(&mut self) {
        unsafe {
            if !self.mem_dc.0.is_null() {
                if !self.old_obj.0.is_null() {
                    SelectObject(self.mem_dc, self.old_obj);
                }
                if !self.dib.0.is_null() {
                    let _ = DeleteObject(HGDIOBJ(self.dib.0));
                }
                let _ = DeleteDC(self.mem_dc);
            }
        }
    }
}

fn c_rgba(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: a.clamp(0.0, 1.0),
    }
}

fn c_rgb_u32(rgb: u32, a: f32) -> D2D1_COLOR_F {
    let r = ((rgb >> 16) & 0xFF) as u8;
    let g = ((rgb >> 8) & 0xFF) as u8;
    let b = (rgb & 0xFF) as u8;
    c_rgba(r, g, b, a)
}

fn pt<T>(x: f32, y: f32) -> T {
    // SAFETY: windows_numerics::Vector2 adalah repr(C) dua f32 (X, Y).
    unsafe { std::mem::transmute_copy(&[x, y]) }
}

fn mat3x2<T>(m: [f32; 6]) -> T {
    // SAFETY: windows_numerics::Matrix3x2 adalah repr(C) enam f32.
    unsafe { std::mem::transmute_copy(&m) }
}

fn polar_xy(cx: f32, cy: f32, r: f32, deg: f32) -> (f32, f32) {
    let rad = deg.to_radians();
    (cx + rad.cos() * r, cy + rad.sin() * r)
}

fn polar<T>(cx: f32, cy: f32, r: f32, deg: f32) -> T {
    let (x, y) = polar_xy(cx, cy, r, deg);
    pt(x, y)
}

fn decode_png_with_wic(
    wic: &IWICImagingFactory,
    bytes: &[u8],
    max_dim: u32,
) -> Option<(u32, u32, Vec<u8>)> {
    if bytes.is_empty() {
        return None;
    }
    unsafe {
        let stream = wic.CreateStream().ok()?;
        stream.InitializeFromMemory(bytes).ok()?;
        let decoder = wic
            .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnLoad)
            .ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let mut w = 0u32;
        let mut h = 0u32;
        frame.GetSize(&mut w, &mut h).ok()?;
        if w == 0 || h == 0 || w > 512 || h > 512 {
            return None;
        }
        let conv = wic.CreateFormatConverter().ok()?;
        if max_dim > 0 && (w > max_dim || h > max_dim) {
            let scale = (max_dim as f32 / w.max(h) as f32).min(1.0);
            w = ((w as f32 * scale).round() as u32).max(1);
            h = ((h as f32 * scale).round() as u32).max(1);
            let scaler = wic.CreateBitmapScaler().ok()?;
            scaler
                .Initialize(&frame, w, h, WICBitmapInterpolationModeFant)
                .ok()?;
            conv.Initialize(
                &scaler,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
            .ok()?;
        } else {
            conv.Initialize(
                &frame,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
            .ok()?;
        }
        let stride = w * 4;
        let mut pbgra = vec![0u8; (stride * h) as usize];
        conv.CopyPixels(std::ptr::null(), stride, &mut pbgra).ok()?;
        Some((w, h, pbgra))
    }
}

impl PetRenderer {
    pub fn new() -> Option<Self> {
        unsafe {
            let factory: ID2D1Factory =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).ok()?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).ok()?;
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let dc_rt = factory.CreateDCRenderTarget(&props).ok()?;
            let stroke_round = factory
                .CreateStrokeStyle(
                    &D2D1_STROKE_STYLE_PROPERTIES {
                        startCap: D2D1_CAP_STYLE_ROUND,
                        endCap: D2D1_CAP_STYLE_ROUND,
                        lineJoin: D2D1_LINE_JOIN_ROUND,
                        ..Default::default()
                    },
                    None,
                )
                .ok();
            let font_label = dwrite
                .CreateTextFormat(
                    &HSTRING::from("Segoe UI"),
                    None,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    11.0,
                    &HSTRING::from("en-us"),
                )
                .ok();
            if let Some(f) = &font_label {
                let _ = f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            }
            let font_bubble = dwrite
                .CreateTextFormat(
                    &HSTRING::from("Segoe UI"),
                    None,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    12.0,
                    &HSTRING::from("en-us"),
                )
                .ok();
            if let Some(f) = &font_bubble {
                let _ = f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP);
            }
            let wic: Option<IWICImagingFactory> =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok();
            Some(Self {
                factory,
                dwrite,
                wic,
                dc_rt,
                stroke_round,
                font_label,
                font_bubble,
                mem_dc: HDC::default(),
                dib: HBITMAP::default(),
                old_obj: HGDIOBJ::default(),
                buf_w: 0,
                buf_h: 0,
                bitmap_cache: Vec::with_capacity(MAX_CACHED_BITMAPS),
                user_pet_dir: None,
            })
        }
    }

    pub fn set_user_data_dir(&mut self, data_dir: &Path) {
        if self.user_pet_dir.is_none() {
            self.user_pet_dir = Some(data_dir.join("pet"));
        }
    }

    fn select_chibi2d(
        pet: &PetState,
        set: &'static Chibi2dAssets,
        allow_custom: bool,
    ) -> (u16, &'static [u8], &'static str) {
        if pet.edge_peek != 0 && pet.peek_slide > 0.45 && !pet.dragging {
            return (70, set.peek, if allow_custom { "peek.png" } else { "" });
        }
        if !pet.dragging
            && pet
                .happy_until
                .is_some_and(|t| std::time::Instant::now() < t)
        {
            return (71, set.happy, if allow_custom { "happy.png" } else { "" });
        }
        match pet.mood {
            PetMood::Walking => {
                let norm = (pet.anim_phase / std::f32::consts::TAU).rem_euclid(1.0);
                // Kai (skin 2): 1x kayuh skateboard (walk_1 = 28% siklus) lalu 72% meluncur halus (walk_2..4)!
                let idx = if pet.data.skin == 2 {
                    if norm < 0.28 {
                        0
                    } else if norm < 0.45 {
                        1
                    } else if norm < 0.78 {
                        2
                    } else {
                        3
                    }
                } else {
                    (norm * 4.0) as usize % 4
                };
                let fname = if allow_custom {
                    match idx {
                        0 => "walk_1.png",
                        1 => "walk_2.png",
                        2 => "walk_3.png",
                        _ => "walk_4.png",
                    }
                } else {
                    ""
                };
                (100 + idx as u16, set.walk[idx], fname)
            }
            PetMood::Hopping | PetMood::Falling => {
                (20, set.jump, if allow_custom { "jump.png" } else { "" })
            }
            PetMood::Sleeping | PetMood::Calm => {
                (30, set.sleep, if allow_custom { "sleep.png" } else { "" })
            }
            PetMood::Vibing => {
                let m2 = pet.anim_phase.sin() >= 0.0;
                if m2 {
                    (
                        41,
                        set.music_2,
                        if allow_custom { "music_2.png" } else { "" },
                    )
                } else {
                    (40, set.music, if allow_custom { "music.png" } else { "" })
                }
            }
            PetMood::Dragging => (50, set.drag, if allow_custom { "drag.png" } else { "" }),
            PetMood::Alert => (60, set.alert, if allow_custom { "alert.png" } else { "" }),
            PetMood::Idle => {
                let focusing = pet.pomodoro_end_unix > 0
                    || pet
                        .typing_until
                        .is_some_and(|t| std::time::Instant::now() < t);
                if focusing {
                    (72, set.typing, if allow_custom { "typing.png" } else { "" })
                } else if pet.data.skin == 3 && !pet.calm_mode {
                    // Sera (Angel): kepakan sayap lembut saat melayang idle (periodik 2*PI tanpa loncat).
                    if pet.anim_phase.sin() >= 0.0 {
                        (1, set.idle, "")
                    } else {
                        (2, set.idle_play, "")
                    }
                } else if pet.idle_alt_pose {
                    (
                        2,
                        set.idle_play,
                        if allow_custom { "idle_play.png" } else { "" },
                    )
                } else {
                    (1, set.idle, if allow_custom { "idle.png" } else { "" })
                }
            }
        }
    }

    fn select_frame(pet: &PetState) -> (u16, &'static [u8], &'static str) {
        match pet.data.skin.min(4) {
            1 => Self::select_chibi2d(pet, &CHIBI_REN, false),
            2 => Self::select_chibi2d(pet, &SEMI_KAI, false),
            3 => Self::select_chibi2d(pet, &SEMI_SERA, false),
            4 => Self::select_chibi2d(pet, &SEMI_NOEL, false),
            _ => Self::select_chibi2d(pet, &CHIBI_SORA, true),
        }
    }

    fn get_or_decode_bitmap(
        &mut self,
        rt: &ID2D1RenderTarget,
        skin: u8,
        frame_key: u16,
        embedded: &[u8],
        custom_name: &str,
    ) -> Option<ID2D1Bitmap> {
        let key = (skin, frame_key);
        if let Some(pos) = self.bitmap_cache.iter().position(|c| c.key == key) {
            return Some(self.bitmap_cache[pos].bmp.clone());
        }
        let wic = self.wic.as_ref()?;
        let custom_bytes = if skin == 0 && !custom_name.is_empty() {
            self.user_pet_dir
                .as_ref()
                .and_then(|d| std::fs::read(d.join(custom_name)).ok())
        } else {
            None
        };
        // Frame 2D chibi HD di-cache pada 176px (tajam & ringan < 1 MB RAM).
        // Jika skin custom rusak / >512px, fallback aman ke sprite bawaan agar Pet tidak pernah hilang.
        let max_dim = 176;
        let (w, h, pbgra) = custom_bytes
            .as_deref()
            .and_then(|b| decode_png_with_wic(wic, b, max_dim))
            .or_else(|| decode_png_with_wic(wic, embedded, max_dim))?;
        let bmp_props = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
        };
        let bmp: ID2D1Bitmap = unsafe {
            rt.CreateBitmap(
                windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U {
                    width: w,
                    height: h,
                },
                Some(pbgra.as_ptr() as *const std::ffi::c_void),
                w * 4,
                &bmp_props,
            )
            .ok()?
        };
        if self.bitmap_cache.len() >= MAX_CACHED_BITMAPS {
            self.bitmap_cache.remove(0);
        }
        self.bitmap_cache.push(CachedBitmap {
            key,
            bmp: bmp.clone(),
        });
        Some(bmp)
    }

    fn ensure_surface(&mut self, w: i32, h: i32) -> bool {
        let w = w.max(64);
        let h = h.max(64);
        if self.buf_w == w && self.buf_h == h && !self.mem_dc.0.is_null() {
            return true;
        }
        unsafe {
            if !self.mem_dc.0.is_null() {
                if !self.old_obj.0.is_null() {
                    SelectObject(self.mem_dc, self.old_obj);
                }
                if !self.dib.0.is_null() {
                    let _ = DeleteObject(HGDIOBJ(self.dib.0));
                }
                let _ = DeleteDC(self.mem_dc);
                self.mem_dc = HDC::default();
                self.dib = HBITMAP::default();
                self.old_obj = HGDIOBJ::default();
            }
            let mem_dc = CreateCompatibleDC(None);
            if mem_dc.0.is_null() {
                return false;
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
            let Ok(dib) = CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
            else {
                let _ = DeleteDC(mem_dc);
                return false;
            };
            let old_obj = SelectObject(mem_dc, HGDIOBJ(dib.0));
            self.mem_dc = mem_dc;
            self.dib = dib;
            self.old_obj = old_obj;
            self.buf_w = w;
            self.buf_h = h;
            true
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &mut self,
        hwnd: HWND,
        win_x: i32,
        win_y: i32,
        scale: f32,
        pet: &PetState,
        colors: &Colors,
        _shape: ThemeShape,
        id_lang: bool,
        music_playing: bool,
    ) {
        let _ = &self.dwrite;
        let m = pet.metrics();
        let w = (m.win_w * scale).round() as i32;
        let h = (m.win_h * scale).round() as i32;
        if !self.ensure_surface(w, h) {
            return;
        }
        let rc = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        };
        unsafe {
            if self.dc_rt.BindDC(self.mem_dc, &rc).is_err() {
                return;
            }
            let rt: ID2D1RenderTarget = self.dc_rt.clone().into();
            rt.SetDpi(96.0 * scale, 96.0 * scale);
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            rt.BeginDraw();
            rt.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));

            // 1. Radial Frosted-Glass Arc Menu (jika terbuka / animasi).
            if pet.menu_anim > 0.02 {
                self.draw_radial_menu(&rt, pet, m, colors, id_lang, music_playing);
            } else if let Some(prog) = pet.pomodoro_progress(crate::store::now_unix()) {
                self.draw_pomodoro_ring(&rt, m, prog, colors);
            }

            // 2. Gelembung notifikasi (jika menu radial tertutup).
            if pet.menu_anim <= 0.05 {
                if let Some(bubble) = &pet.bubble {
                    self.draw_bubble(
                        &rt,
                        m,
                        pet.edge_peek,
                        pet.data.dock_rel_x,
                        &bubble.text,
                        bubble.urgent,
                        colors,
                    );
                }
            }

            // 3. Badan Pet (Sliding-Window ID2D1Bitmap cache untuk 3 skin sprite PNG).
            self.draw_pet_body(&rt, pet, m, colors);

            // 4. Partikel hidup melayang (`♥`, `♪`, `✦`, `z`).
            self.draw_particles(&rt, pet, m, colors);

            let _ = rt.EndDraw(None, None);

            let pt_dst = POINT { x: win_x, y: win_y };
            let sz = SIZE { cx: w, cy: h };
            let pt_src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = UpdateLayeredWindow(
                hwnd,
                None,
                Some(&pt_dst),
                Some(&sz),
                Some(self.mem_dc),
                Some(&pt_src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
        }
    }

    fn brush(&self, rt: &ID2D1RenderTarget, color: D2D1_COLOR_F) -> Option<ID2D1SolidColorBrush> {
        unsafe { rt.CreateSolidColorBrush(&color, None).ok() }
    }

    fn draw_radial_menu(
        &self,
        rt: &ID2D1RenderTarget,
        pet: &PetState,
        m: PetMetrics,
        colors: &Colors,
        id_lang: bool,
        music_playing: bool,
    ) {
        let a = pet.menu_anim.clamp(0.0, 1.0);
        let cx = m.center_x;
        let cy = m.arc_y;
        let r_in = m.radial_inner * (0.86 + 0.14 * a);
        let r_out = m.radial_outer * (0.86 + 0.14 * a);
        let cap_r = (r_out - r_in) * 0.5;
        let (start, span) = radial_arc_span(pet.edge_peek);
        let end = start + span;

        let is_light = colors.is_light;
        let glass_fill = if is_light {
            c_rgba(244, 246, 252, 0.78 * a)
        } else {
            c_rgba(32, 34, 44, 0.72 * a)
        };
        let glass_shadow = c_rgba(8, 10, 16, 0.30 * a);
        let rim_outer = if is_light {
            c_rgba(255, 255, 255, 0.78 * a)
        } else {
            c_rgba(255, 255, 255, 0.40 * a)
        };
        let divider_col = if is_light {
            c_rgba(40, 44, 60, 0.16 * a)
        } else {
            c_rgba(255, 255, 255, 0.16 * a)
        };
        let hover_col = if is_light {
            c_rgb_u32(colors.accent, 0.22 * a)
        } else {
            c_rgba(255, 255, 255, 0.22 * a)
        };
        let icon_col = if is_light {
            c_rgba(24, 26, 36, 0.94 * a)
        } else {
            c_rgba(255, 255, 255, 0.94 * a)
        };

        // Bangun path tapal kuda dengan ujung melingkar (rounded caps).
        if let Some(shell) = self.build_horseshoe_path(cx, cy, r_in, r_out, start, end, cap_r) {
            unsafe {
                if let Some(sh) = self.brush(rt, glass_shadow) {
                    if let Some(sh_path) = self.build_horseshoe_path(
                        cx,
                        cy + 4.0,
                        r_in,
                        r_out + 1.5,
                        start,
                        end,
                        cap_r,
                    ) {
                        rt.FillGeometry(&sh_path, &sh, None);
                    }
                }
                if let Some(fill) = self.brush(rt, glass_fill) {
                    rt.FillGeometry(&shell, &fill, None);
                }
                // Highlight wedge aktif.
                if let Some(hw) = pet.hover_wedge {
                    if hw < RADIAL_COUNT {
                        let step = span / RADIAL_COUNT as f32;
                        let w0 = start + hw as f32 * step;
                        let w1 = w0 + step;
                        if let Some(wpath) = self.build_wedge_path(
                            cx,
                            cy,
                            r_in + 1.0,
                            r_out - 1.0,
                            w0,
                            w1,
                            hw == 0,
                            hw == RADIAL_COUNT - 1,
                        ) {
                            if let Some(hb) = self.brush(rt, hover_col) {
                                rt.FillGeometry(&wpath, &hb, None);
                            }
                        }
                    }
                }
                // Garis pemisah tipis antar 6 segmen.
                if let Some(db) = self.brush(rt, divider_col) {
                    let step = span / RADIAL_COUNT as f32;
                    for i in 1..RADIAL_COUNT {
                        let deg = start + i as f32 * step;
                        let p0 = polar(cx, cy, r_in + 2.0, deg);
                        let p1 = polar(cx, cy, r_out - 2.0, deg);
                        rt.DrawLine(p0, p1, &db, 1.0, None);
                    }
                }
                // Bingkai kaca terang di tepi luar & dalam tapal kuda.
                if let Some(rb) = self.brush(rt, rim_outer) {
                    rt.DrawGeometry(&shell, &rb, 1.35, self.stroke_round.as_ref());
                }
            }
        }

        // Gambar ikon garis putih minimalis rapi di tengah tiap wedge (tanpa teks menabrak ikon!).
        let step = span / RADIAL_COUNT as f32;
        let mid_r = (r_in + r_out) * 0.5;
        if let Some(ib) = self.brush(rt, icon_col) {
            for i in 0..RADIAL_COUNT {
                let deg = start + (i as f32 + 0.5) * step;
                let (ic_x, ic_y) = polar_xy(cx, cy, mid_r, deg);
                self.draw_wedge_icon(rt, i, ic_x, ic_y, &ib, pet.calm_mode, music_playing);
            }
            // Tampilkan 1 pil label bersih di atas busur HANYA saat segmen di-hover.
            if let Some(hw) = pet.hover_wedge {
                if let (Some(action), Some(fmt)) = (RadialAction::from_index(hw), &self.font_label)
                {
                    let lbl = action.label(id_lang, pet.calm_mode, music_playing);
                    let pill_w = 104.0;
                    let pill_h = 22.0;
                    let pill_top = (cy - r_out - pill_h - 6.0).max(4.0);
                    let pill_rc = D2D_RECT_F {
                        left: cx - pill_w * 0.5,
                        top: pill_top,
                        right: cx + pill_w * 0.5,
                        bottom: pill_top + pill_h,
                    };
                    let rr = D2D1_ROUNDED_RECT {
                        rect: pill_rc,
                        radiusX: 11.0,
                        radiusY: 11.0,
                    };
                    unsafe {
                        if let Some(pb) = self.brush(rt, glass_fill) {
                            rt.FillRoundedRectangle(&rr, &pb);
                        }
                        if let Some(rb) = self.brush(rt, rim_outer) {
                            rt.DrawRoundedRectangle(&rr, &rb, 1.0, None);
                        }
                        let wide: Vec<u16> = lbl.encode_utf16().collect();
                        rt.DrawText(
                            &wide,
                            fmt,
                            &pill_rc,
                            &ib,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            Default::default(),
                        );
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build_horseshoe_path(
        &self,
        cx: f32,
        cy: f32,
        r_in: f32,
        r_out: f32,
        start_deg: f32,
        end_deg: f32,
        cap_r: f32,
    ) -> Option<windows::Win32::Graphics::Direct2D::ID2D1PathGeometry> {
        unsafe {
            let geo = self.factory.CreatePathGeometry().ok()?;
            let sink = geo.Open().ok()?;
            let p_out_start = polar(cx, cy, r_out, start_deg);
            let p_out_end = polar(cx, cy, r_out, end_deg);
            let p_in_end = polar(cx, cy, r_in, end_deg);
            let p_in_start = polar(cx, cy, r_in, start_deg);
            let span = (end_deg - start_deg).abs();
            let arc_size = if span > 180.0 {
                D2D1_ARC_SIZE_LARGE
            } else {
                D2D1_ARC_SIZE_SMALL
            };

            sink.BeginFigure(p_out_start, D2D1_FIGURE_BEGIN_FILLED);
            // Busur luar searah jarum jam.
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: p_out_end,
                size: D2D_SIZE_F {
                    width: r_out,
                    height: r_out,
                },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: arc_size,
            });
            // Tutup melingkar kanan-bawah.
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: p_in_end,
                size: D2D_SIZE_F {
                    width: cap_r,
                    height: cap_r,
                },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: D2D1_ARC_SIZE_SMALL,
            });
            // Busur dalam berlawanan jarum jam.
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: p_in_start,
                size: D2D_SIZE_F {
                    width: r_in,
                    height: r_in,
                },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                arcSize: arc_size,
            });
            // Tutup melingkar kiri-bawah.
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: p_out_start,
                size: D2D_SIZE_F {
                    width: cap_r,
                    height: cap_r,
                },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: D2D1_ARC_SIZE_SMALL,
            });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close().ok()?;
            Some(geo)
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build_wedge_path(
        &self,
        cx: f32,
        cy: f32,
        r_in: f32,
        r_out: f32,
        deg0: f32,
        deg1: f32,
        round_start: bool,
        round_end: bool,
    ) -> Option<windows::Win32::Graphics::Direct2D::ID2D1PathGeometry> {
        unsafe {
            let geo = self.factory.CreatePathGeometry().ok()?;
            let sink = geo.Open().ok()?;
            let p_out0 = polar(cx, cy, r_out, deg0);
            let p_out1 = polar(cx, cy, r_out, deg1);
            let p_in1 = polar(cx, cy, r_in, deg1);
            let p_in0 = polar(cx, cy, r_in, deg0);
            let cap_r = (r_out - r_in) * 0.5;

            sink.BeginFigure(p_out0, D2D1_FIGURE_BEGIN_FILLED);
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: p_out1,
                size: D2D_SIZE_F {
                    width: r_out,
                    height: r_out,
                },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: D2D1_ARC_SIZE_SMALL,
            });
            if round_end {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: p_in1,
                    size: D2D_SIZE_F {
                        width: cap_r,
                        height: cap_r,
                    },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            } else {
                sink.AddLine(p_in1);
            }
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: p_in0,
                size: D2D_SIZE_F {
                    width: r_in,
                    height: r_in,
                },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                arcSize: D2D1_ARC_SIZE_SMALL,
            });
            if round_start {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: p_out0,
                    size: D2D_SIZE_F {
                        width: cap_r,
                        height: cap_r,
                    },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            } else {
                sink.AddLine(p_out0);
            }
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close().ok()?;
            Some(geo)
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_wedge_icon(
        &self,
        rt: &ID2D1RenderTarget,
        idx: usize,
        x: f32,
        y: f32,
        brush: &ID2D1SolidColorBrush,
        calm_on: bool,
        music_playing: bool,
    ) {
        let st = self.stroke_round.as_ref();
        // Skala ikon 0.72x berporos di (x, y) agar pas & mungil di dalam busur radial ramping.
        let s = 0.72f32;
        unsafe {
            rt.SetTransform(&mat3x2([s, 0.0, 0.0, s, x * (1.0 - s), y * (1.0 - s)]));
            match idx {
                // 0: Edge-Peek (panah parkir ke tepi ->|)
                0 => {
                    rt.DrawLine(pt(x - 6.0, y), pt(x + 2.5, y), brush, 1.8, st);
                    rt.DrawLine(pt(x - 1.0, y - 4.0), pt(x + 3.0, y), brush, 1.8, st);
                    rt.DrawLine(pt(x - 1.0, y + 4.0), pt(x + 3.0, y), brush, 1.8, st);
                    rt.DrawLine(pt(x + 6.0, y - 5.5), pt(x + 6.0, y + 5.5), brush, 1.8, st);
                }
                // 1: Clipboard
                1 => {
                    let board = D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: x - 6.5,
                            top: y - 5.5,
                            right: x + 6.5,
                            bottom: y + 8.0,
                        },
                        radiusX: 2.0,
                        radiusY: 2.0,
                    };
                    rt.DrawRoundedRectangle(&board, brush, 1.6, st);
                    let clip = D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: x - 3.5,
                            top: y - 8.0,
                            right: x + 3.5,
                            bottom: y - 4.0,
                        },
                        radiusX: 1.5,
                        radiusY: 1.5,
                    };
                    rt.DrawRoundedRectangle(&clip, brush, 1.5, st);
                    rt.DrawLine(pt(x - 3.2, y + 0.5), pt(x + 3.2, y + 0.5), brush, 1.4, st);
                    rt.DrawLine(pt(x - 3.2, y + 4.0), pt(x + 2.0, y + 4.0), brush, 1.4, st);
                }
                // 2: Timer / Reminder
                2 => {
                    rt.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(x, y + 1.0),
                            radiusX: 7.0,
                            radiusY: 7.0,
                        },
                        brush,
                        1.7,
                        st,
                    );
                    rt.DrawLine(pt(x - 2.5, y - 8.0), pt(x + 2.5, y - 8.0), brush, 1.7, st);
                    rt.DrawLine(pt(x, y + 1.0), pt(x, y - 3.0), brush, 1.7, st);
                    rt.DrawLine(pt(x, y + 1.0), pt(x + 3.5, y + 2.5), brush, 1.7, st);
                }
                // 3: Music / Pause
                3 => {
                    if music_playing {
                        rt.DrawLine(pt(x - 3.0, y - 6.0), pt(x - 3.0, y + 6.0), brush, 2.2, st);
                        rt.DrawLine(pt(x + 3.0, y - 6.0), pt(x + 3.0, y + 6.0), brush, 2.2, st);
                    } else {
                        rt.DrawLine(pt(x - 3.0, y + 4.0), pt(x - 3.0, y - 6.0), brush, 1.7, st);
                        rt.DrawLine(pt(x + 4.5, y + 2.5), pt(x + 4.5, y - 7.0), brush, 1.7, st);
                        rt.DrawLine(pt(x - 3.0, y - 6.0), pt(x + 4.5, y - 7.0), brush, 2.0, st);
                        rt.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(x - 5.0, y + 4.5),
                                radiusX: 2.4,
                                radiusY: 1.9,
                            },
                            brush,
                        );
                        rt.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(x + 2.5, y + 3.0),
                                radiusX: 2.4,
                                radiusY: 1.9,
                            },
                            brush,
                        );
                    }
                }
                // 4: Calm Mode (Crescent / Sun)
                4 => {
                    if calm_on {
                        rt.DrawEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(x, y),
                                radiusX: 4.0,
                                radiusY: 4.0,
                            },
                            brush,
                            1.7,
                            st,
                        );
                        for k in 0..4 {
                            let a = (k as f32) * 90.0;
                            rt.DrawLine(polar(x, y, 6.0, a), polar(x, y, 8.2, a), brush, 1.6, st);
                        }
                    } else {
                        rt.DrawEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(x, y),
                                radiusX: 6.5,
                                radiusY: 6.5,
                            },
                            brush,
                            1.6,
                            st,
                        );
                        rt.DrawLine(pt(x - 2.5, y - 1.0), pt(x + 2.5, y - 1.0), brush, 1.5, st);
                        rt.DrawLine(pt(x - 2.5, y + 2.5), pt(x + 2.5, y + 2.5), brush, 1.5, st);
                    }
                }
                // 5: More (...)
                _ => {
                    for dx in [-6.0, 0.0, 6.0] {
                        rt.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(x + dx, y),
                                radiusX: 1.9,
                                radiusY: 1.9,
                            },
                            brush,
                        );
                    }
                }
            }
            rt.SetTransform(&mat3x2([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_bubble(
        &self,
        rt: &ID2D1RenderTarget,
        m: PetMetrics,
        edge_peek: i8,
        dock_rel_x: f32,
        text: &str,
        urgent: bool,
        colors: &Colors,
    ) {
        let (left, top, right, bottom) = bubble_rect_dip(m, edge_peek, dock_rel_x);
        let rect = D2D_RECT_F {
            left,
            top,
            right,
            bottom,
        };
        let rrect = D2D1_ROUNDED_RECT {
            rect,
            radiusX: 12.0,
            radiusY: 12.0,
        };
        let dark = !colors.is_light;
        let bg = if urgent {
            c_rgb_u32(colors.accent, 0.92)
        } else if dark {
            c_rgba(26, 28, 36, 0.88)
        } else {
            c_rgba(248, 250, 254, 0.94)
        };
        let border = if dark {
            c_rgba(255, 255, 255, 0.34)
        } else {
            c_rgba(30, 34, 48, 0.22)
        };
        let accent_luma = 0.299 * (((colors.accent >> 16) & 0xFF) as f32)
            + 0.587 * (((colors.accent >> 8) & 0xFF) as f32)
            + 0.114 * ((colors.accent & 0xFF) as f32);
        let fg = if urgent {
            if accent_luma >= 150.0 {
                c_rgba(17, 17, 22, 0.98)
            } else {
                c_rgba(255, 255, 255, 0.98)
            }
        } else if dark {
            c_rgba(255, 255, 255, 0.98)
        } else {
            c_rgba(22, 24, 34, 0.95)
        };
        unsafe {
            if let Some(bg_b) = self.brush(rt, bg) {
                rt.FillRoundedRectangle(&rrect, &bg_b);
            }
            if let Some(bd_b) = self.brush(rt, border) {
                rt.DrawRoundedRectangle(&rrect, &bd_b, 1.2, None);
            }
            if let (Some(fg_b), Some(fmt)) = (self.brush(rt, fg), &self.font_bubble) {
                let pad_rect = D2D_RECT_F {
                    left: rect.left + 10.0,
                    top: rect.top + 4.0,
                    right: rect.right - 10.0,
                    bottom: rect.bottom - 4.0,
                };
                let wide: Vec<u16> = text.encode_utf16().collect();
                rt.DrawText(
                    &wide,
                    fmt,
                    &pad_rect,
                    &fg_b,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    Default::default(),
                );
            }
        }
    }

    fn draw_pomodoro_ring(
        &self,
        rt: &ID2D1RenderTarget,
        m: PetMetrics,
        progress: f32,
        colors: &Colors,
    ) {
        let r = m.body_r + 12.0;
        let cx = m.center_x;
        let cy = m.center_y;
        unsafe {
            if let Some(track) = self.brush(rt, c_rgba(255, 255, 255, 0.16)) {
                rt.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: r,
                        radiusY: r,
                    },
                    &track,
                    2.5,
                    None,
                );
            }
            let span = (progress.clamp(0.02, 0.995)) * 360.0;
            let start = -90.0;
            let end = start + span;
            if let Ok(geo) = self.factory.CreatePathGeometry() {
                if let Ok(sink) = geo.Open() {
                    sink.BeginFigure(
                        polar(cx, cy, r, start),
                        windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_HOLLOW,
                    );
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: polar(cx, cy, r, end),
                        size: D2D_SIZE_F {
                            width: r,
                            height: r,
                        },
                        rotationAngle: 0.0,
                        sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                        arcSize: if span > 180.0 {
                            D2D1_ARC_SIZE_LARGE
                        } else {
                            D2D1_ARC_SIZE_SMALL
                        },
                    });
                    sink.EndFigure(
                        windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_OPEN,
                    );
                    let _ = sink.Close();
                    if let Some(ab) = self.brush(rt, c_rgb_u32(colors.accent, 0.92)) {
                        rt.DrawGeometry(&geo, &ab, 3.0, self.stroke_round.as_ref());
                    }
                }
            }
        }
    }

    fn draw_pet_body(
        &mut self,
        rt: &ID2D1RenderTarget,
        pet: &PetState,
        m: PetMetrics,
        colors: &Colors,
    ) {
        let cx = m.center_x;
        let feet_y = m.feet_y;
        let bob = match pet.mood {
            PetMood::Walking if pet.data.skin == 2 => {
                // Kai meluncur rata di atas roda skateboard (hampir tanpa pantulan kaki).
                -(pet.anim_phase * 2.0).sin().abs()
            }
            PetMood::Walking if pet.data.skin == 3 => {
                // Sera melayang halus saat terbang.
                -7.0 + pet.anim_phase.sin() * 4.5
            }
            PetMood::Walking => pet.anim_phase.sin().abs() * -4.0 * pet.data.pet_scale.min(1.4),
            PetMood::Idle if pet.data.skin == 3 && !pet.calm_mode && pet.edge_peek == 0 => {
                // Sera melayang naik-turun pelan saat Idle (periodik 2*PI tanpa snap).
                -6.0 + pet.anim_phase.sin() * 4.5
            }
            PetMood::Vibing => (pet.anim_phase * 2.0).sin().abs() * -1.8,
            PetMood::Alert => pet.anim_phase.sin().abs() * -5.5,
            PetMood::Dragging => -3.0,
            _ => 0.0,
        };

        // Bayangan lembut di bawah kaki Pet (mengecil saat melompat/jatuh/diseret/melayang).
        let shadow_alpha = match pet.mood {
            PetMood::Dragging | PetMood::Falling | PetMood::Hopping => 0.10,
            PetMood::Idle | PetMood::Walking if pet.data.skin == 3 && !pet.calm_mode => 0.13,
            _ => 0.24,
        };
        if let Some(sh) = self.brush(rt, c_rgba(0, 0, 0, shadow_alpha)) {
            unsafe {
                rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, feet_y + 1.0),
                        radiusX: m.sprite_size * 0.26,
                        radiusY: 5.0,
                    },
                    &sh,
                );
            }
        }

        // Ambil bitmap dari Sliding-Window Cache (hanya 1-3 frame aktif di memori).
        let (frame_key, embedded, custom_name) = Self::select_frame(pet);
        if let Some(b) =
            self.get_or_decode_bitmap(rt, pet.data.skin, frame_key, embedded, custom_name)
        {
            let half = m.sprite_size * 0.5;
            let dst = D2D_RECT_F {
                left: (cx - half).round(),
                top: (feet_y - m.sprite_size + bob).round(),
                right: (cx + half).round(),
                bottom: (feet_y + bob).round(),
            };
            let beat_sq = if pet.mood == PetMood::Vibing {
                (pet.anim_phase * 2.0).cos() * 0.018
            } else {
                0.0
            };
            let sx_mag = 1.0 + (pet.squash + beat_sq) * 0.55;
            let sy = 1.0 - (pet.squash + beat_sq) * 0.55;
            let flip_sign = if pet.edge_peek != 0 && pet.peek_slide > 0.45 && !pet.dragging {
                if pet.edge_peek < 0 {
                    -1.0f32
                } else {
                    1.0f32
                }
            } else if matches!(
                pet.mood,
                PetMood::Idle | PetMood::Walking | PetMood::Hopping
            ) && pet.facing_left
            {
                -1.0f32
            } else {
                1.0f32
            };
            // Efek kepala mengintip halus dari tepi saat Edge-Peek (`peek_slide` 0..1).
            let peek_ox = peek_offset_x(pet.edge_peek, pet.peek_slide, m);
            let sx = sx_mag * flip_sign;
            let rad = pet.tilt_deg.to_radians();
            let cos_a = rad.cos();
            let sin_a = rad.sin();
            let px = cx + peek_ox;
            let py = feet_y;
            let m11 = sx * cos_a;
            let m12 = sx * sin_a;
            let m21 = -sy * sin_a;
            let m22 = sy * cos_a;
            let m31 = px - cx * m11 - py * m21;
            let m32 = py - cx * m12 - py * m22;
            let interp = D2D1_BITMAP_INTERPOLATION_MODE_LINEAR;
            let opacity = if pet.edge_peek != 0 && pet.peek_slide > 0.2 {
                1.0 - 0.18 * pet.peek_slide
            } else if pet.calm_mode {
                0.85
            } else {
                1.0
            };
            unsafe {
                rt.SetTransform(&mat3x2([m11, m12, m21, m22, m31, m32]));
                rt.DrawBitmap(&b, Some(&dst), opacity, interp, None);
                rt.SetTransform(&mat3x2([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
            }
        }
        self.draw_mood_overlay(rt, cx, feet_y - m.sprite_size + 14.0, pet, colors);
    }

    fn draw_mood_overlay(
        &self,
        rt: &ID2D1RenderTarget,
        cx: f32,
        head_y: f32,
        pet: &PetState,
        colors: &Colors,
    ) {
        if pet.menu_anim > 0.1 {
            return;
        }
        let col = c_rgb_u32(colors.accent, 0.95);
        let Some(br) = self.brush(rt, col) else {
            return;
        };
        let Some(fmt) = &self.font_label else {
            return;
        };
        // Efek gelombang suara (sound waves) & mini equalizer saat joget mendengarkan musik!
        if pet.mood == PetMood::Vibing {
            self.draw_music_waves(rt, cx, head_y + 18.0, pet.anim_phase, colors);
        }
        let tag: Option<&str> = match pet.mood {
            PetMood::Sleeping => Some("zZ"),
            PetMood::Vibing => Some("♫"),
            _ => None,
        };
        if let Some(txt) = tag {
            let drift = (pet.anim_phase).sin() * 3.0;
            let rc = D2D_RECT_F {
                left: cx + 22.0,
                top: head_y + drift,
                right: cx + 52.0,
                bottom: head_y + 20.0 + drift,
            };
            let wide: Vec<u16> = txt.encode_utf16().collect();
            unsafe {
                rt.DrawText(
                    &wide,
                    fmt,
                    &rc,
                    &br,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    Default::default(),
                );
            }
        }
    }

    fn draw_music_waves(
        &self,
        rt: &ID2D1RenderTarget,
        cx: f32,
        cy: f32,
        phase: f32,
        colors: &Colors,
    ) {
        // 2 gelombang suara melengkung kiri & kanan kepala yang memancar ritmis mengikuti beat.
        let pulse = (phase / std::f32::consts::TAU).rem_euclid(1.0);
        for ring in 0..2 {
            let t = (pulse + ring as f32 * 0.5) % 1.0;
            let r = 24.0 + t * 22.0;
            let alpha = (1.0 - t) * 0.72;
            let Some(br) = self.brush(rt, c_rgb_u32(colors.accent, alpha)) else {
                continue;
            };
            // Busur kanan (-35..+35 deg) & busur kiri (145..215 deg)
            for (a0, a1) in [(-32.0f32, 32.0f32), (148.0f32, 212.0f32)] {
                unsafe {
                    if let Ok(geo) = self.factory.CreatePathGeometry() {
                        if let Ok(sink) = geo.Open() {
                            sink.BeginFigure(
                                polar(cx, cy, r, a0),
                                windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_HOLLOW,
                            );
                            sink.AddArc(&D2D1_ARC_SEGMENT {
                                point: polar(cx, cy, r, a1),
                                size: D2D_SIZE_F {
                                    width: r,
                                    height: r,
                                },
                                rotationAngle: 0.0,
                                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                                arcSize: D2D1_ARC_SIZE_SMALL,
                            });
                            sink.EndFigure(
                                windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_OPEN,
                            );
                            let _ = sink.Close();
                            rt.DrawGeometry(&geo, &br, 1.8, self.stroke_round.as_ref());
                        }
                    }
                }
            }
        }
    }

    fn draw_particles(
        &self,
        rt: &ID2D1RenderTarget,
        pet: &PetState,
        m: PetMetrics,
        colors: &Colors,
    ) {
        if pet.particles.is_empty() {
            return;
        }
        let Some(fmt) = &self.font_bubble else {
            return;
        };
        for p in &pet.particles {
            let alpha = (1.0 - (p.life / p.max_life).clamp(0.0, 1.0)).powf(0.8);
            let col = if p.kind == '♥' {
                c_rgba(255, 118, 160, alpha)
            } else {
                c_rgb_u32(colors.accent, alpha)
            };
            let Some(br) = self.brush(rt, col) else {
                continue;
            };
            let px = m.center_x + p.ox;
            let py = m.center_y + p.oy;
            let rc = D2D_RECT_F {
                left: px - 14.0,
                top: py - 14.0,
                right: px + 14.0,
                bottom: py + 14.0,
            };
            let mut buf = [0u16; 2];
            let slice = p.kind.encode_utf16(&mut buf);
            unsafe {
                rt.DrawText(
                    slice,
                    fmt,
                    &rc,
                    &br,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    Default::default(),
                );
            }
        }
    }
}
