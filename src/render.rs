//! Renderer chrome Launara: Direct2D + DirectWrite (v0.7).
//!
//! Menggantikan gambar GDI v0.1-v0.6. Semua permukaan chrome,
//! panel samping, popover menu Ruang, Pengaturan, dan first-run
//! digambar lewat `Painter` di modul ini: anti-alias per primitif,
//! teks ClearType, gradien linear, alpha brush, ikon path garis
//! (stroke 1.8, ujung membulat, grid 16px) dan logo AL3 Roda Orbit
//! sebagai geometri D2D. Tidak ada crate UI tambahan; hanya feature
//! `windows` yang bertambah.
//!
//! Koordinat: piksel fisik jendela (tata letak ui.rs sudah
//! diskalakan DPI). Render target dipasang DPI 96 supaya satuan
//! D2D sama dengan piksel fisik dan hit testing tidak bergeser.
//! Ukuran font/radius/stroke diberikan dalam piksel logis dan
//! diskalakan `Painter` mengikuti DPI.
//!
//! Fallback: bila render target hardware gagal dibuat, dicoba
//! render target software (`D2D1_RENDER_TARGET_TYPE_SOFTWARE`).
//! Bila `EndDraw` melaporkan `D2DERR_RECREATE_TARGET` (device
//! loss), target dibuang dan dibuat ulang pada frame berikutnya.
//! Bila factory Direct2D/DirectWrite sendiri gagal, `Renderer::new`
//! mengembalikan None dan jendela tetap hidup tanpa gambar chrome
//! (EDIT dan WebView2 tetap bekerja); batas itu dicatat di README.
//! Tidak ada renderer GDI kedua.

use std::collections::HashMap;

use windows::core::{w, Interface, PCWSTR};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_ALPHA_MODE_UNKNOWN, D2D1_BEZIER_SEGMENT, D2D1_COLOR_F,
    D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED,
    D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_F,
    D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1Bitmap1, ID2D1Device, ID2D1DeviceContext, ID2D1Factory,
    ID2D1Factory1, ID2D1GeometrySink, ID2D1HwndRenderTarget, ID2D1PathGeometry, ID2D1RenderTarget,
    ID2D1SolidColorBrush, ID2D1StrokeStyle, D2D1_ANTIALIAS_MODE_ALIASED,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL,
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
    D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1, D2D1_CAP_STYLE_FLAT, D2D1_CAP_STYLE_ROUND,
    D2D1_DASH_STYLE_SOLID, D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_DRAW_TEXT_OPTIONS_CLIP,
    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_LINE_JOIN_MITER, D2D1_LINE_JOIN_ROUND,
    D2D1_PRESENT_OPTIONS_NONE, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
    D2D1_RENDER_TARGET_TYPE_SOFTWARE, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_SWEEP_DIRECTION_CLOCKWISE, D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
    D2D1_TEXT_ANTIALIAS_MODE_ALIASED, D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteRenderingParams, IDWriteTextFormat,
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_PIXEL_GEOMETRY_FLAT,
    DWRITE_RENDERING_MODE_ALIASED, DWRITE_TEXT_ALIGNMENT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TRIMMING,
    DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_UNKNOWN,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIFactory2, IDXGISurface, IDXGISwapChain1, DXGI_PRESENT, DXGI_SCALING_STRETCH,
    DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
    DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapPaletteTypeMedianCut, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};

use crate::theme::{ThemeShape, ThemeStyle};

/// HRESULT D2DERR_RECREATE_TARGET: target harus dibuat ulang.
const D2DERR_RECREATE_TARGET: i32 = 0x8899_000Cu32 as i32;

/// Bobot teks yang dipakai chrome.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weight {
    Normal,
    SemiBold,
    #[allow(dead_code)]
    Bold,
}

impl Weight {
    fn dwrite(self) -> DWRITE_FONT_WEIGHT {
        match self {
            Weight::Normal => DWRITE_FONT_WEIGHT_NORMAL,
            Weight::SemiBold => DWRITE_FONT_WEIGHT_SEMI_BOLD,
            Weight::Bold => DWRITE_FONT_WEIGHT_BOLD,
        }
    }
}

/// Perataan teks horizontal dalam rect.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Align {
    Left,
    Center,
    Right,
}

impl Align {
    fn dwrite(self) -> DWRITE_TEXT_ALIGNMENT {
        match self {
            Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
            Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
            Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
        }
    }
}

/// Ikon garis grid 16px. Digambar sebagai path D2D sendiri supaya
/// tidak bergantung font ikon (Fluent/MDL2 hanya cadangan yang
/// tidak dipakai selama path ini ada).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Icon {
    Back,
    Forward,
    Home,
    Reload,
    Search,
    Lock,
    Kapsul,
    Eye,
    Shield,
    Moon,
    Leaf,
    Panel,
    Star,
    Gear,
    Minimize,
    Maximize,
    Restore,
    Close,
    Plus,
    #[allow(dead_code)]
    ChevronDown,
    Check,
    Volume,
    VolumeMuted,
    Pin,
    Download,
    Extensions,
    Music,
    Play,
    Pause,
    Sparkle,
    Clock,
    Focus,
    Folder,
}

/// Warna tema `0xRRGGBB` + alpha 0..1 menjadi D2D1_COLOR_F.
fn color_f(c: u32, alpha: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: ((c >> 16) & 0xff) as f32 / 255.0,
        g: ((c >> 8) & 0xff) as f32 / 255.0,
        b: (c & 0xff) as f32 / 255.0,
        a: alpha.clamp(0.0, 1.0),
    }
}

/// Titik D2D (`windows_numerics::Vector2`) tanpa menamai tipenya:
/// crate `windows` tidak mengekspor ulang tipe itu dan dependensi
/// baru tidak boleh ditambah, jadi salin bit dari pasangan f32 yang
/// layout-nya identik; tipe tujuan disimpulkan dari pemanggilan.
fn pt<T>(x: f32, y: f32) -> T {
    // SAFETY: Vector2 adalah repr(C) dua f32 (X, Y); ukuran dan
    // layout sama dengan [f32; 2].
    unsafe { std::mem::transmute_copy(&[x, y]) }
}

fn rect_f(r: &RECT) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.left as f32,
        top: r.top as f32,
        right: r.right as f32,
        bottom: r.bottom as f32,
    }
}

/// Satu render target HWND (jendela utama atau popover) beserta
/// ukuran piksel terakhirnya.
struct Target {
    rt: ID2D1HwndRenderTarget,
    w: u32,
    h: u32,
}

/// Target DirectComposition + DXGI swap-chain alpha premultiplied untuk
/// overlay peek FullScreen agar DWM Acrylic blur 40% tembus di balik background
/// sementara teks & ikon Direct2D tetap 100% tajam.
struct PeekDCompTarget {
    _d3d: ID3D11Device,
    dcomp: IDCompositionDevice,
    _target: IDCompositionTarget,
    _visual: IDCompositionVisual,
    swap_chain: IDXGISwapChain1,
    _d2d_device: ID2D1Device,
    dc: ID2D1DeviceContext,
    w: u32,
    h: u32,
}

impl PeekDCompTarget {
    fn bind_backbuffer(swap_chain: &IDXGISwapChain1, dc: &ID2D1DeviceContext) -> bool {
        unsafe {
            let Ok(surface) = swap_chain.GetBuffer::<IDXGISurface>(0) else {
                return false;
            };
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                colorContext: std::mem::ManuallyDrop::new(None),
            };
            let Ok(bmp): windows::core::Result<ID2D1Bitmap1> =
                dc.CreateBitmapFromDxgiSurface(&surface, Some(&props))
            else {
                return false;
            };
            dc.SetTarget(&bmp);
            true
        }
    }

    fn create(factory: &ID2D1Factory, hwnd: HWND, w: u32, h: u32) -> Option<Self> {
        unsafe {
            let factory1: ID2D1Factory1 = factory.cast().ok()?;
            let mut d3d_opt: Option<ID3D11Device> = None;
            for driver in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
                let res = D3D11CreateDevice(
                    None,
                    driver,
                    Default::default(),
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                    None,
                    D3D11_SDK_VERSION,
                    Some(&mut d3d_opt),
                    None,
                    None,
                );
                if res.is_ok() && d3d_opt.is_some() {
                    break;
                }
            }
            let d3d = d3d_opt?;
            let dxgi_device: IDXGIDevice = d3d.cast().ok()?;
            let d2d_device = factory1.CreateDevice(&dxgi_device).ok()?;
            let dc = d2d_device
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)
                .ok()?;
            let adapter = dxgi_device.GetAdapter().ok()?;
            let dxgi_factory: IDXGIFactory2 = adapter.GetParent().ok()?;
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: w,
                Height: h,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                Stereo: false.into(),
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                Flags: 0,
            };
            let swap_chain = dxgi_factory
                .CreateSwapChainForComposition(&dxgi_device, &desc, None)
                .ok()?;
            if !Self::bind_backbuffer(&swap_chain, &dc) {
                return None;
            }
            let dcomp: IDCompositionDevice = DCompositionCreateDevice(&dxgi_device).ok()?;
            let target = dcomp.CreateTargetForHwnd(hwnd, true).ok()?;
            let visual = dcomp.CreateVisual().ok()?;
            visual.SetContent(&swap_chain).ok()?;
            target.SetRoot(&visual).ok()?;
            dcomp.Commit().ok()?;
            Some(PeekDCompTarget {
                _d3d: d3d,
                dcomp,
                _target: target,
                _visual: visual,
                swap_chain,
                _d2d_device: d2d_device,
                dc,
                w,
                h,
            })
        }
    }

    fn resize(&mut self, w: u32, h: u32) -> bool {
        if self.w == w && self.h == h {
            return true;
        }
        unsafe {
            self.dc.SetTarget(None);
            if self
                .swap_chain
                .ResizeBuffers(0, w, h, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))
                .is_err()
            {
                return false;
            }
            if !Self::bind_backbuffer(&self.swap_chain, &self.dc) {
                return false;
            }
        }
        self.w = w;
        self.h = h;
        true
    }
}

pub struct Renderer {
    factory: ID2D1Factory,
    dwrite: IDWriteFactory,
    dwrite_default: Option<IDWriteRenderingParams>,
    dwrite_aliased: Option<IDWriteRenderingParams>,
    /// Keluarga font terpilih per `ThemeShape` (`Studio`, `PixelArt`, `AnimeTactical`, `AnimeHighKey`, `RetroTerminal`).
    font_families: [String; 5],
    active_shape: ThemeShape,
    /// Format teks per (bentuk tema, ukuran logis x10, bobot, perataan, skala
    /// DPI x100). Dibersihkan saat DPI berubah jauh tidak perlu:
    /// kunci memuat skala.
    formats: HashMap<(ThemeShape, i32, Weight, Align, i32), IDWriteTextFormat>,
    stroke_round: Option<ID2D1StrokeStyle>,
    stroke_square: Option<ID2D1StrokeStyle>,
    /// Geometri ikon per (bentuk tema, ikon, ukuran piksel). Geometri milik
    /// factory, tetap sah sesudah target dibuat ulang.
    icons: HashMap<(ThemeShape, Icon, i32), ID2D1PathGeometry>,
    /// Brush solid per (slot target, warna, alpha x255). Brush milik
    /// target; dibersihkan setiap target dibuat ulang.
    brushes: HashMap<(u8, u32, u8), ID2D1SolidColorBrush>,
    /// WIC factory untuk decode favicon PNG ke ID2D1Bitmap.
    wic: Option<IWICImagingFactory>,
    /// Cache bitmap favicon per (slot target, host). Milik target;
    /// dibersihkan saat target dibuat ulang.
    favicons: HashMap<(u8, String), ID2D1Bitmap>,
    main: Option<Target>,
    popup: Option<Target>,
    peek: Option<Target>,
    peek_dcomp: Option<PeekDCompTarget>,
    /// True bila target terakhir dibuat dengan jalur software.
    pub software: bool,
}

impl Renderer {
    /// Buat factory Direct2D + DirectWrite. None bila salah satu
    /// gagal; pemanggil membiarkan jendela hidup tanpa chrome.
    pub fn new() -> Option<Renderer> {
        unsafe {
            let factory: ID2D1Factory =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).ok()?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).ok()?;
            let font_families = [
                pick_family_among(&dwrite, &["Segoe UI Variable Text", "Segoe UI"]),
                pick_family_among(
                    &dwrite,
                    &[
                        "Terminess Nerd Font Mono",
                        "Terminus (TTF)",
                        "Cascadia Mono",
                        "Consolas",
                    ],
                ),
                pick_family_among(
                    &dwrite,
                    &["Segoe UI Variable Display", "Yu Gothic UI", "Segoe UI"],
                ),
                pick_family_among(
                    &dwrite,
                    &["Segoe UI Variable Text", "Yu Gothic UI", "Segoe UI"],
                ),
                pick_family_among(
                    &dwrite,
                    &[
                        "JetBrainsMono Nerd Font Mono",
                        "Iosevka Nerd Font Mono",
                        "Hack Nerd Font Mono",
                        "Cascadia Mono",
                        "Consolas",
                    ],
                ),
            ];
            let dwrite_default = dwrite.CreateRenderingParams().ok();
            let dwrite_aliased = dwrite
                .CreateCustomRenderingParams(
                    1.8,
                    0.0,
                    0.0,
                    DWRITE_PIXEL_GEOMETRY_FLAT,
                    DWRITE_RENDERING_MODE_ALIASED,
                )
                .ok();
            let stroke_round = factory
                .CreateStrokeStyle(
                    &D2D1_STROKE_STYLE_PROPERTIES {
                        startCap: D2D1_CAP_STYLE_ROUND,
                        endCap: D2D1_CAP_STYLE_ROUND,
                        dashCap: D2D1_CAP_STYLE_ROUND,
                        lineJoin: D2D1_LINE_JOIN_ROUND,
                        miterLimit: 10.0,
                        dashStyle: D2D1_DASH_STYLE_SOLID,
                        dashOffset: 0.0,
                    },
                    None,
                )
                .ok();
            let stroke_square = factory
                .CreateStrokeStyle(
                    &D2D1_STROKE_STYLE_PROPERTIES {
                        startCap: D2D1_CAP_STYLE_FLAT,
                        endCap: D2D1_CAP_STYLE_FLAT,
                        dashCap: D2D1_CAP_STYLE_FLAT,
                        lineJoin: D2D1_LINE_JOIN_MITER,
                        miterLimit: 10.0,
                        dashStyle: D2D1_DASH_STYLE_SOLID,
                        dashOffset: 0.0,
                    },
                    None,
                )
                .ok();
            let wic: Option<IWICImagingFactory> =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok();
            Some(Renderer {
                factory,
                dwrite,
                dwrite_default,
                dwrite_aliased,
                font_families,
                active_shape: ThemeShape::Studio,
                formats: HashMap::new(),
                stroke_round,
                stroke_square,
                icons: HashMap::new(),
                brushes: HashMap::new(),
                wic,
                favicons: HashMap::new(),
                main: None,
                popup: None,
                peek: None,
                peek_dcomp: None,
                software: false,
            })
        }
    }

    pub fn invalidate_favicon(&mut self, host: &str) {
        self.favicons.retain(|(_, h), _| h != host);
    }

    pub fn family(&self) -> &str {
        &self.font_families[self.active_shape.index()]
    }

    pub fn set_theme_shape(&mut self, shape: ThemeShape) {
        self.active_shape = shape;
    }

    #[allow(dead_code)]
    pub fn theme_shape(&self) -> ThemeShape {
        self.active_shape
    }

    fn active_stroke(&self) -> Option<&ID2D1StrokeStyle> {
        match self.active_shape {
            ThemeShape::PixelArt | ThemeShape::RetroTerminal | ThemeShape::AnimeTactical => {
                self.stroke_square.as_ref().or(self.stroke_round.as_ref())
            }
            ThemeShape::Studio | ThemeShape::AnimeHighKey => self.stroke_round.as_ref(),
        }
    }

    /// Buat (atau pakai ulang) target untuk HWND dan mulai frame.
    /// Mengembalikan None bila target gagal dibuat di kedua jalur;
    /// frame dilewati, jendela tetap hidup.
    pub fn begin(
        &mut self,
        hwnd: HWND,
        w: i32,
        h: i32,
        popup: bool,
        scale: f32,
    ) -> Option<Painter<'_>> {
        self.begin_slot(hwnd, w, h, if popup { 1 } else { 0 }, scale)
    }

    /// Mulai frame Direct2D untuk slot target (`0` = main, `1` = popup, `2` = peek overlay).
    pub fn begin_slot(
        &mut self,
        hwnd: HWND,
        w: i32,
        h: i32,
        slot_id: u8,
        scale: f32,
    ) -> Option<Painter<'_>> {
        let w = w.max(1) as u32;
        let h = h.max(1) as u32;
        // Slot 2 (peek overlay FullScreen): pakai DirectComposition + DXGI swap-chain
        // premultiplied alpha supaya DWM Acrylic blur 40% benar-benar tembus di balik sidebar.
        if slot_id == 2 {
            if self.peek_dcomp.is_none() && self.peek.is_none() {
                if let Some(dc_target) = PeekDCompTarget::create(&self.factory, hwnd, w, h) {
                    self.brushes.retain(|(p, _, _), _| *p != 2);
                    self.favicons.retain(|(p, _), _| *p != 2);
                    self.peek_dcomp = Some(dc_target);
                }
            }
            if let Some(dcomp) = self.peek_dcomp.as_mut() {
                if !dcomp.resize(w, h) {
                    self.peek_dcomp = None;
                    self.brushes.retain(|(p, _, _), _| *p != 2);
                    self.favicons.retain(|(p, _), _| *p != 2);
                    return None;
                }
                let rt: ID2D1RenderTarget = dcomp.dc.clone().into();
                unsafe {
                    rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                    // Grayscale AA menghindari halo warna ClearType pada latar alpha=0.
                    rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
                    rt.BeginDraw();
                }
                return Some(Painter {
                    r: self,
                    rt,
                    popup: 2,
                    scale,
                });
            }
        }
        let need = match slot_id {
            1 => self.popup.is_none(),
            2 => self.peek.is_none(),
            _ => self.main.is_none(),
        };
        if need {
            let made = self.create_target(hwnd, w, h, slot_id == 2);
            if made.is_some() {
                self.brushes.retain(|(p, _, _), _| *p != slot_id);
                self.favicons.retain(|(p, _), _| *p != slot_id);
            }
            match slot_id {
                1 => self.popup = made,
                2 => self.peek = made,
                _ => self.main = made,
            }
        }
        let slot = match slot_id {
            1 => &mut self.popup,
            2 => &mut self.peek,
            _ => &mut self.main,
        };
        let target = slot.as_mut()?;
        if target.w != w || target.h != h {
            let size = D2D_SIZE_U {
                width: w,
                height: h,
            };
            unsafe {
                if target.rt.Resize(&size).is_err() {
                    *slot = None;
                    return None;
                }
            }
            target.w = w;
            target.h = h;
        }
        let rt: ID2D1RenderTarget = target.rt.clone().into();
        unsafe {
            rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            // ClearType di permukaan solid (jendela utama & popup) agar teks kecil
            // 11–13px tajam setara Edge/VS Code; Grayscale hanya di overlay transparan.
            rt.SetTextAntialiasMode(if slot_id == 2 {
                D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE
            } else {
                D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE
            });
            rt.BeginDraw();
        }
        Some(Painter {
            r: self,
            rt,
            popup: slot_id,
            scale,
        })
    }

    pub fn end(&mut self, popup: bool) -> bool {
        self.end_slot(if popup { 1 } else { 0 })
    }

    pub fn end_slot(&mut self, slot_id: u8) -> bool {
        if slot_id == 2 {
            if let Some(dcomp) = self.peek_dcomp.as_ref() {
                let result = unsafe { dcomp.dc.EndDraw(None, None) };
                match result {
                    Ok(()) => {
                        unsafe {
                            let _ = dcomp.swap_chain.Present(1, DXGI_PRESENT(0));
                            let _ = dcomp.dcomp.Commit();
                        }
                        return false;
                    }
                    Err(e) => {
                        if e.code().0 == D2DERR_RECREATE_TARGET {
                            self.peek_dcomp = None;
                            self.brushes.retain(|(p, _, _), _| *p != 2);
                            self.favicons.retain(|(p, _), _| *p != 2);
                        }
                        return true;
                    }
                }
            }
        }
        let slot = match slot_id {
            1 => &mut self.popup,
            2 => &mut self.peek,
            _ => &mut self.main,
        };
        let Some(target) = slot.as_ref() else {
            return false;
        };
        let result = unsafe { target.rt.EndDraw(None, None) };
        match result {
            Ok(()) => false,
            Err(e) => {
                if e.code().0 == D2DERR_RECREATE_TARGET {
                    *slot = None;
                    self.brushes.retain(|(p, _, _), _| *p != slot_id);
                    self.favicons.retain(|(p, _), _| *p != slot_id);
                }
                true
            }
        }
    }

    fn create_target(&mut self, hwnd: HWND, w: u32, h: u32, transparent: bool) -> Option<Target> {
        // Jalur utama hardware (DEFAULT), cadangan software/WARP.
        for (kind, software) in [
            (D2D1_RENDER_TARGET_TYPE_DEFAULT, false),
            (D2D1_RENDER_TARGET_TYPE_SOFTWARE, true),
        ] {
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: kind,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: if transparent {
                        DXGI_FORMAT_B8G8R8A8_UNORM
                    } else {
                        DXGI_FORMAT_UNKNOWN
                    },
                    alphaMode: if transparent {
                        D2D1_ALPHA_MODE_PREMULTIPLIED
                    } else {
                        D2D1_ALPHA_MODE_UNKNOWN
                    },
                },
                // DPI 96: satuan D2D = piksel fisik tata letak.
                dpiX: 96.0,
                dpiY: 96.0,
                usage: Default::default(),
                minLevel: Default::default(),
            };
            let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd,
                pixelSize: D2D_SIZE_U {
                    width: w,
                    height: h,
                },
                presentOptions: D2D1_PRESENT_OPTIONS_NONE,
            };
            let made = unsafe { self.factory.CreateHwndRenderTarget(&props, &hwnd_props) };
            if let Ok(rt) = made {
                self.software = software;
                return Some(Target { rt, w, h });
            }
        }
        None
    }

    fn brush(
        &mut self,
        rt: &ID2D1RenderTarget,
        popup: u8,
        c: u32,
        alpha: f32,
    ) -> Option<ID2D1SolidColorBrush> {
        let key = (popup, c, (alpha.clamp(0.0, 1.0) * 255.0).round() as u8);
        if let Some(b) = self.brushes.get(&key) {
            return Some(b.clone());
        }
        let brush = unsafe { rt.CreateSolidColorBrush(&color_f(c, alpha), None).ok()? };
        self.brushes.insert(key, brush.clone());
        Some(brush)
    }

    fn format(
        &mut self,
        size_logis: f32,
        weight: Weight,
        align: Align,
        scale: f32,
    ) -> Option<IDWriteTextFormat> {
        let shape = self.active_shape;
        let key = (
            shape,
            (size_logis * 10.0).round() as i32,
            weight,
            align,
            (scale * 100.0).round() as i32,
        );
        if let Some(f) = self.formats.get(&key) {
            return Some(f.clone());
        }
        let family_name = &self.font_families[shape.index()];
        let wide: Vec<u16> = family_name
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let format = unsafe {
            self.dwrite
                .CreateTextFormat(
                    PCWSTR(wide.as_ptr()),
                    None,
                    weight.dwrite(),
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size_logis * scale,
                    w!("en-us"),
                )
                .ok()?
        };
        unsafe {
            let _ = format.SetTextAlignment(align.dwrite());
            let _ = format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            // Ellipsis di ujung bila teks lebih lebar dari rect,
            // sama seperti DT_END_ELLIPSIS pada GDI lama.
            if let Ok(sign) = self.dwrite.CreateEllipsisTrimmingSign(&format) {
                let trimming = DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    delimiter: 0,
                    delimiterCount: 0,
                };
                let _ = format.SetTrimming(&trimming, Some(&sign));
            }
        }
        self.formats.insert(key, format.clone());
        Some(format)
    }

    fn icon_geometry(&mut self, icon: Icon, size_px: i32) -> Option<ID2D1PathGeometry> {
        let shape = self.active_shape;
        let key = (shape, icon, size_px);
        if let Some(g) = self.icons.get(&key) {
            return Some(g.clone());
        }
        let angular = matches!(shape, ThemeShape::RetroTerminal | ThemeShape::AnimeTactical);
        let geometry = build_icon(&self.factory, icon, size_px as f32, angular)?;
        self.icons.insert(key, geometry.clone());
        Some(geometry)
    }
}

/// Pilih keluarga font pertama yang tersedia di koleksi font sistem DirectWrite.
fn pick_family_among(dwrite: &IDWriteFactory, candidates: &[&str]) -> String {
    unsafe {
        let mut collection = None;
        if dwrite
            .GetSystemFontCollection(&mut collection, false)
            .is_ok()
        {
            if let Some(collection) = collection {
                for &name in candidates {
                    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
                    let mut index = 0u32;
                    let mut exists = windows::core::BOOL(0);
                    if collection
                        .FindFamilyName(PCWSTR(wide.as_ptr()), &mut index, &mut exists)
                        .is_ok()
                        && exists.as_bool()
                    {
                        return name.to_string();
                    }
                }
            }
        }
    }
    candidates.last().copied().unwrap_or("Segoe UI").to_string()
}

/// Alat gambar satu frame. Rect dalam piksel fisik; radius, lebar
/// stroke, dan ukuran font dalam piksel logis (diskalakan DPI).
pub struct Painter<'a> {
    r: &'a mut Renderer,
    rt: ID2D1RenderTarget,
    popup: u8,
    scale: f32,
}

impl Painter<'_> {
    fn s(&self, v: f32) -> f32 {
        v * self.scale
    }

    pub fn clear(&mut self, c: u32) {
        unsafe {
            self.rt.Clear(Some(&color_f(c, 1.0)));
        }
    }

    /// Bersihkan target ke transparan penuh (alpha = 0) agar DWM Acrylic Blur tembus.
    pub fn clear_transparent(&mut self) {
        unsafe {
            self.rt.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));
        }
    }

    pub fn fill(&mut self, rect: &RECT, c: u32) {
        self.fill_alpha(rect, c, 1.0);
    }

    pub fn fill_alpha(&mut self, rect: &RECT, c: u32, alpha: f32) {
        if let Some(brush) = self.r.brush(&self.rt, self.popup, c, alpha) {
            unsafe {
                self.rt.FillRectangle(&rect_f(rect), &brush);
            }
        }
    }

    /// Gambar favicon PNG asli situs (di-decode via WIC lalu di-cache
    /// sebagai `ID2D1Bitmap` per host). Mengembalikan false bila gagal
    /// agar pemanggil jatuh ke fallback huruf inisial.
    pub fn favicon(&mut self, host: &str, png: &[u8], rect: &RECT, alpha: f32) -> bool {
        if host.is_empty() || png.is_empty() {
            return false;
        }
        let key = (self.popup, host.to_string());
        if !self.r.favicons.contains_key(&key) {
            let Some(wic) = self.r.wic.as_ref() else {
                return false;
            };
            let decoded = unsafe {
                (|| -> Option<ID2D1Bitmap> {
                    let stream = wic.CreateStream().ok()?;
                    stream.InitializeFromMemory(png).ok()?;
                    let decoder = wic
                        .CreateDecoderFromStream(
                            &stream,
                            std::ptr::null(),
                            WICDecodeMetadataCacheOnDemand,
                        )
                        .ok()?;
                    let frame = decoder.GetFrame(0).ok()?;
                    let converter = wic.CreateFormatConverter().ok()?;
                    converter
                        .Initialize(
                            &frame,
                            &GUID_WICPixelFormat32bppPBGRA,
                            WICBitmapDitherTypeNone,
                            None,
                            0.0,
                            WICBitmapPaletteTypeMedianCut,
                        )
                        .ok()?;
                    self.rt.CreateBitmapFromWicBitmap(&converter, None).ok()
                })()
            };
            let Some(bmp) = decoded else {
                return false;
            };
            self.r.favicons.insert(key.clone(), bmp);
        }
        if let Some(bmp) = self.r.favicons.get(&key) {
            unsafe {
                self.rt.DrawBitmap(
                    bmp,
                    Some(&rect_f(rect)),
                    alpha.clamp(0.0, 1.0),
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
            }
            return true;
        }
        false
    }

    /// Clamp radius seperti CSS border-radius: maks setengah sisi
    /// terpendek agar radius besar (mis. 999) menjadi kapsul, bukan
    /// elips/lensa memanjang di Direct2D.
    fn clamp_radius(&self, rf: &D2D_RECT_F, radius: f32) -> f32 {
        let max_r = ((rf.right - rf.left).max(0.0) / 2.0).min((rf.bottom - rf.top).max(0.0) / 2.0);
        self.s(radius).min(max_r)
    }

    pub fn set_theme_shape(&mut self, shape: ThemeShape) {
        self.r.set_theme_shape(shape);
    }

    pub fn round_fill(&mut self, rect: &RECT, radius: f32, c: u32) {
        self.round_fill_alpha(rect, radius, c, 1.0);
    }

    pub fn round_fill_alpha(&mut self, rect: &RECT, radius: f32, c: u32, alpha: f32) {
        if let Some(brush) = self.r.brush(&self.rt, self.popup, c, alpha) {
            let rf = rect_f(rect);
            let r = self.clamp_radius(&rf, radius);
            unsafe {
                if r <= 0.5
                    || matches!(
                        self.r.active_shape,
                        ThemeShape::PixelArt | ThemeShape::RetroTerminal
                    )
                {
                    self.rt.FillRectangle(&rf, &brush);
                } else {
                    let rr = D2D1_ROUNDED_RECT {
                        rect: rf,
                        radiusX: r,
                        radiusY: r,
                    };
                    self.rt.FillRoundedRectangle(&rr, &brush);
                }
            }
        }
    }

    pub fn round_outline(&mut self, rect: &RECT, radius: f32, c: u32, width: f32) {
        self.round_outline_alpha(rect, radius, c, width, 1.0);
    }

    pub fn round_outline_alpha(
        &mut self,
        rect: &RECT,
        radius: f32,
        c: u32,
        width: f32,
        alpha: f32,
    ) {
        let stroke = self.r.active_stroke().cloned();
        if let Some(brush) = self.r.brush(&self.rt, self.popup, c, alpha) {
            // Garis 1px digeser setengah piksel supaya tajam.
            let inset = width * self.scale / 2.0;
            let mut rf = rect_f(rect);
            rf.left += inset;
            rf.top += inset;
            rf.right -= inset;
            rf.bottom -= inset;
            let r = self.clamp_radius(&rf, radius);
            unsafe {
                if r <= 0.5
                    || matches!(
                        self.r.active_shape,
                        ThemeShape::PixelArt | ThemeShape::RetroTerminal
                    )
                {
                    self.rt
                        .DrawRectangle(&rf, &brush, self.s(width), stroke.as_ref());
                } else {
                    let rr = D2D1_ROUNDED_RECT {
                        rect: rf,
                        radiusX: r,
                        radiusY: r,
                    };
                    self.rt
                        .DrawRoundedRectangle(&rr, &brush, self.s(width), stroke.as_ref());
                }
            }
        }
    }

    /// Gambar isi persegi panjang dengan potongan sudut chamfer 45° (kiri atas & kanan bawah).
    pub fn chamfer_fill(&mut self, r: &RECT, cut: f32, c: u32, alpha: f32) {
        let Some(geom) = build_chamfer_rect(&self.r.factory, rect_f(r), self.s(cut)) else {
            self.fill_alpha(r, c, alpha);
            return;
        };
        if let Some(brush) = self.r.brush(&self.rt, self.popup, c, alpha) {
            unsafe {
                self.rt.FillGeometry(
                    &geom,
                    &brush,
                    None::<&windows::Win32::Graphics::Direct2D::ID2D1Brush>,
                );
            }
        }
    }

    /// Gambar garis luar persegi panjang chamfer 45° (kiri atas & kanan bawah).
    pub fn chamfer_outline(&mut self, r: &RECT, cut: f32, c: u32, width: f32, alpha: f32) {
        let inset = width * self.scale / 2.0;
        let mut rf = rect_f(r);
        rf.left += inset;
        rf.top += inset;
        rf.right -= inset;
        rf.bottom -= inset;
        let Some(geom) = build_chamfer_rect(&self.r.factory, rf, self.s(cut)) else {
            self.round_outline_alpha(r, 0.0, c, width, alpha);
            return;
        };
        let stroke = self.r.active_stroke().cloned();
        if let Some(brush) = self.r.brush(&self.rt, self.popup, c, alpha) {
            unsafe {
                self.rt
                    .DrawGeometry(&geom, &brush, self.s(width), stroke.as_ref());
            }
        }
    }

    /// Kartu adaptif sesuai `ThemeStyle`: hard pixel shadow + bevel 2-tone (Pixel Art),
    /// chamfer 45° (Anime Tactical), siku tajam (Retro Terminal), atau rounded (Studio/High-Key).
    pub fn themed_card(&mut self, r: &RECT, st: ThemeStyle, base_r: f32, fill: u32, border: u32) {
        if st.bevel {
            let off = self.s(st.shadow_offset).round().max(1.0) as i32;
            if st.shadow_offset > 0.0 {
                let sh = RECT {
                    left: r.left + off,
                    top: r.top + off,
                    right: r.right + off,
                    bottom: r.bottom + off,
                };
                self.fill(&sh, 0x05050a);
            }
            self.fill(r, fill);
            // Bevel 2-tone 16-bit di dalam border.
            let bw = self.s(st.border_w).round().max(1.0) as i32;
            let il = r.left + bw;
            let it = r.top + bw;
            let ir = r.right - bw;
            let ib = r.bottom - bw;
            if ir > il + 2 && ib > it + 2 {
                self.line_alpha((il, it), (ir - 1, it), 0xffffff, 1.0, 0.14);
                self.line_alpha((il, it), (il, ib - 1), 0xffffff, 1.0, 0.14);
                self.line_alpha((il, ib - 1), (ir - 1, ib - 1), 0x000000, 1.0, 0.28);
                self.line_alpha((ir - 1, it), (ir - 1, ib - 1), 0x000000, 1.0, 0.28);
            }
            self.round_outline(r, 0.0, border, st.border_w);
        } else if st.chamfer > 0.0 {
            self.chamfer_fill(r, st.chamfer, fill, 1.0);
            self.chamfer_outline(r, st.chamfer, border, st.border_w, 1.0);
        } else if st.is_terminal() {
            self.fill(r, fill);
            self.round_outline(r, 0.0, border, st.border_w);
        } else {
            let rad = st.r(base_r);
            self.round_fill(r, rad, fill);
            self.round_outline(r, rad, border, st.border_w);
        }
    }

    pub fn line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, c: u32, width: f32) {
        self.line_alpha((x1, y1), (x2, y2), c, width, 1.0);
    }

    pub fn line_alpha(&mut self, from: (i32, i32), to: (i32, i32), c: u32, width: f32, alpha: f32) {
        let (x1, y1) = from;
        let (x2, y2) = to;
        let stroke = self.r.active_stroke().cloned();
        if let Some(brush) = self.r.brush(&self.rt, self.popup, c, alpha) {
            unsafe {
                self.rt.DrawLine(
                    pt(x1 as f32, y1 as f32),
                    pt(x2 as f32, y2 as f32),
                    &brush,
                    self.s(width),
                    stroke.as_ref(),
                );
            }
        }
    }

    pub fn ellipse_fill(&mut self, cx: i32, cy: i32, rx: f32, ry: f32, c: u32) {
        if let Some(brush) = self.r.brush(&self.rt, self.popup, c, 1.0) {
            let e = D2D1_ELLIPSE {
                point: pt(cx as f32, cy as f32),
                radiusX: self.s(rx),
                radiusY: self.s(ry),
            };
            unsafe {
                self.rt.FillEllipse(&e, &brush);
            }
        }
    }

    /// Gradien linear horizontal a -> b mengisi rect membulat.
    /// Hanya untuk aksen kecil: garis tab aktif, tombol utama,
    /// meter, swatch/banner/miniatur tema, badge.
    pub fn gradient_round(&mut self, rect: &RECT, radius: f32, a: u32, b: u32) {
        self.gradient(rect, Some(radius), a, b);
    }

    fn gradient(&mut self, rect: &RECT, radius: Option<f32>, a: u32, b: u32) {
        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: color_f(a, 1.0),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: color_f(b, 1.0),
            },
        ];
        unsafe {
            let Ok(collection) = self.rt.CreateGradientStopCollection(
                &stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            ) else {
                return;
            };
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: pt(rect.left as f32, rect.top as f32),
                endPoint: pt(rect.right as f32, rect.top as f32),
            };
            let Ok(brush) = self.rt.CreateLinearGradientBrush(&props, None, &collection) else {
                return;
            };
            match radius {
                Some(radius)
                    if radius > 0.5
                        && !matches!(
                            self.r.active_shape,
                            ThemeShape::PixelArt | ThemeShape::RetroTerminal
                        ) =>
                {
                    let rf = rect_f(rect);
                    let r = self.clamp_radius(&rf, radius);
                    let rr = D2D1_ROUNDED_RECT {
                        rect: rf,
                        radiusX: r,
                        radiusY: r,
                    };
                    self.rt.FillRoundedRectangle(&rr, &brush);
                }
                _ => {
                    self.rt.FillRectangle(&rect_f(rect), &brush);
                }
            }
        }
    }

    /// Teks satu baris, vertikal di tengah rect, ellipsis bila
    /// kepanjangan. Ukuran dalam piksel logis.
    pub fn text(&mut self, s: &str, rect: &RECT, c: u32, size: f32, weight: Weight, align: Align) {
        self.text_alpha(s, rect, c, size, weight, align, 1.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_alpha(
        &mut self,
        s: &str,
        rect: &RECT,
        c: u32,
        size: f32,
        weight: Weight,
        align: Align,
        alpha: f32,
    ) {
        if s.is_empty() || rect.right <= rect.left {
            return;
        }
        let aliased = self.r.active_shape == ThemeShape::PixelArt;
        let draw_size = if aliased {
            size.round().clamp(10.0, 24.0)
        } else {
            size
        };
        let Some(format) = self.r.format(draw_size, weight, align, self.scale) else {
            return;
        };
        let Some(brush) = self.r.brush(&self.rt, self.popup, c, alpha) else {
            return;
        };
        let wide: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            if aliased {
                self.rt
                    .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_ALIASED);
                if let Some(rp) = self.r.dwrite_aliased.as_ref() {
                    self.rt.SetTextRenderingParams(rp);
                }
            }
            // DrawText dengan format yang sudah dipasang trimming
            // ellipsis + perataan; opsi CLIP menjaga teks di rect.
            self.rt.DrawText(
                &wide,
                &format,
                &rect_f(rect),
                &brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                Default::default(), // DWRITE_MEASURING_MODE_NATURAL
            );
            if aliased {
                self.rt.SetTextAntialiasMode(if self.popup == 2 {
                    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE
                } else {
                    D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE
                });
                if let Some(rp) = self.r.dwrite_default.as_ref() {
                    self.rt.SetTextRenderingParams(rp);
                }
            }
        }
    }

    /// Ikon garis 16px di tengah (cx, cy) piksel fisik. `size`
    /// logis (16 bawaan prototipe), stroke berjenjang per ukuran.
    pub fn icon(&mut self, icon: Icon, cx: i32, cy: i32, size: f32, c: u32) {
        self.icon_alpha(icon, cx, cy, size, c, 1.0);
    }

    fn draw_pixel_icon(&mut self, icon: Icon, cx: i32, cy: i32, size: f32, c: u32, alpha: f32) {
        let rows = pixel_icon_rows_16(icon);
        let cell = (self.s(size) / 16.0).round().max(1.0);
        let total = cell * 16.0;
        let ox = (cx as f32 - total * 0.5).round();
        let oy = (cy as f32 - total * 0.5).round();
        let Some(brush) = self.r.brush(&self.rt, self.popup, c, alpha) else {
            return;
        };
        unsafe {
            self.rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
            for (ry, &mask) in rows.iter().enumerate() {
                for rx in 0..16 {
                    if (mask & (0x8000u16 >> rx)) != 0 {
                        let x0 = ox + rx as f32 * cell;
                        let y0 = oy + ry as f32 * cell;
                        let r = D2D_RECT_F {
                            left: x0,
                            top: y0,
                            right: x0 + cell,
                            bottom: y0 + cell,
                        };
                        self.rt.FillRectangle(&r, &brush);
                    }
                }
            }
            self.rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
    }

    fn draw_terminal_glyph(&mut self, icon: Icon, cx: i32, cy: i32, size: f32, c: u32, alpha: f32) {
        let g = terminal_icon_glyph(icon);
        let hw = (self.s(size) * 0.85).ceil().max(10.0) as i32;
        let hh = (self.s(size) * 0.70).ceil().max(10.0) as i32;
        let r = RECT {
            left: cx - hw,
            top: cy - hh,
            right: cx + hw,
            bottom: cy + hh,
        };
        self.text_alpha(
            g,
            &r,
            c,
            (size * 0.88).clamp(10.0, 18.0),
            Weight::SemiBold,
            Align::Center,
            alpha,
        );
    }

    pub fn icon_alpha(&mut self, icon: Icon, cx: i32, cy: i32, size: f32, c: u32, alpha: f32) {
        let shape = self.r.active_shape;
        if shape == ThemeShape::PixelArt {
            self.draw_pixel_icon(icon, cx, cy, size, c, alpha);
            return;
        }
        if shape == ThemeShape::RetroTerminal {
            self.draw_terminal_glyph(icon, cx, cy, size, c, alpha);
            return;
        }
        let size_px = self.s(size).round().max(1.0) as i32;
        let Some(geometry) = self.r.icon_geometry(icon, size_px) else {
            return;
        };
        let stroke = self.r.active_stroke().cloned();
        let stroke_w = tiered_stroke(shape, size);
        let opt_x = optical_offset_x(icon, size_px as f32);
        let duotone = shape == ThemeShape::AnimeTactical && icon_has_duotone_fill(icon);
        let fill_brush = if duotone {
            self.r.brush(&self.rt, self.popup, c, alpha * 0.22)
        } else {
            None
        };
        let Some(brush) = self.r.brush(&self.rt, self.popup, c, alpha) else {
            return;
        };
        unsafe {
            // Geometri dibangun di kotak (0,0)-(size,size); geser
            // ke posisi tengah + kompensasi pusat massa optik.
            let half = size_px as f32 / 2.0;
            let tx = (cx as f32 - half + opt_x).round();
            let ty = (cy as f32 - half).round();
            let transform: [f32; 6] = [1.0, 0.0, 0.0, 1.0, tx, ty];
            self.rt
                .SetTransform(&std::mem::transmute_copy::<[f32; 6], _>(&transform));
            if let Some(fb) = fill_brush.as_ref() {
                self.rt.FillGeometry(
                    &geometry,
                    fb,
                    None::<&windows::Win32::Graphics::Direct2D::ID2D1Brush>,
                );
            }
            self.rt
                .DrawGeometry(&geometry, &brush, self.s(stroke_w), stroke.as_ref());
            let identity: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
            self.rt
                .SetTransform(&std::mem::transmute_copy::<[f32; 6], _>(&identity));
        }
    }

    /// Ikon terisi (bintang bookmark aktif, bulan tab tidur, Fluent Filled aktif).
    pub fn icon_filled(&mut self, icon: Icon, cx: i32, cy: i32, size: f32, c: u32) {
        let shape = self.r.active_shape;
        if shape == ThemeShape::PixelArt {
            self.draw_pixel_icon(icon, cx, cy, size, c, 1.0);
            return;
        }
        if shape == ThemeShape::RetroTerminal {
            self.draw_terminal_glyph(icon, cx, cy, size, c, 1.0);
            return;
        }
        let size_px = self.s(size).round().max(1.0) as i32;
        let Some(geometry) = self.r.icon_geometry(icon, size_px) else {
            return;
        };
        let stroke = self.r.active_stroke().cloned();
        let stroke_w = tiered_stroke(shape, size) * 0.85;
        let opt_x = optical_offset_x(icon, size_px as f32);
        let Some(brush) = self.r.brush(&self.rt, self.popup, c, 1.0) else {
            return;
        };
        unsafe {
            let half = size_px as f32 / 2.0;
            let tx = (cx as f32 - half + opt_x).round();
            let ty = (cy as f32 - half).round();
            let transform: [f32; 6] = [1.0, 0.0, 0.0, 1.0, tx, ty];
            self.rt
                .SetTransform(&std::mem::transmute_copy::<[f32; 6], _>(&transform));
            self.rt.FillGeometry(
                &geometry,
                &brush,
                None::<&windows::Win32::Graphics::Direct2D::ID2D1Brush>,
            );
            self.rt
                .DrawGeometry(&geometry, &brush, self.s(stroke_w), stroke.as_ref());
            let identity: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
            self.rt
                .SetTransform(&std::mem::transmute_copy::<[f32; 6], _>(&identity));
        }
    }

    /// Logo resmi AL3 Roda Orbit (geometri `launara-symbol-small` §6.4/§6.5
    /// untuk ukuran 16–24px: busur luar -35° sapu 325° celah kanan atas,
    /// lingkaran dalam r=54, 4 jari-jari ortogonal +, cincin hub berlubang,
    /// Logo resmi Launara AL3 · Roda Orbit (LAUNARA-AI-BRAND-BRIEF.md §2 & §6):
    /// - Monokrom murni: `#FFFFFF` di latar gelap, `#000000` di latar terang (§2.5 & §2.8).
    /// - `< 25 px` logis: varian optis kecil (`launara-symbol-small*.svg`, stroke 13, r=82, lingkaran dalam penuh).
    /// - `>= 25 px` logis: varian standar (`launara-symbol*.svg`, stroke 7, r=76, busur dalam terbuka 330°).
    pub fn logo(&mut self, rect: &RECT, bg_hint: u32, _grad_a: u32, _grad_b: u32) {
        let side = (rect.right - rect.left).min(rect.bottom - rect.top) as f32;
        if side <= 6.0 {
            return;
        }
        let cx = (rect.left + rect.right) as f32 / 2.0;
        let cy = (rect.top + rect.bottom) as f32 / 2.0;
        let logical_side = side / self.scale.max(0.5);
        // Kontras monokrom murni (§2.8): latar terang -> #000000, latar gelap -> #FFFFFF.
        let lum = 0.2126 * ((bg_hint >> 16) & 0xff) as f32
            + 0.7152 * ((bg_hint >> 8) & 0xff) as f32
            + 0.0722 * (bg_hint & 0xff) as f32;
        let col: u32 = if lum > 140.0 { 0x000000 } else { 0xffffff };
        // ViewBox 256x256 dengan translate(-54,-54) scale(1.4222) -> rentang 180 unit.
        let u = side / 180.0;

        if logical_side < 25.0 {
            // Varian kecil 16–24 px (launara-symbol-small*.svg)
            let stroke_px = (13.0 * u).max(1.2);
            let stroke_logis = stroke_px / self.scale.max(0.5);
            self.arc((cx, cy), 82.0 * u, -35.0, 325.0, col, stroke_logis);
            let Some(brush) = self.r.brush(&self.rt, self.popup, col, 1.0) else {
                return;
            };
            unsafe {
                self.rt.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: 54.0 * u,
                        radiusY: 54.0 * u,
                    },
                    &brush,
                    stroke_px,
                    self.r.stroke_round.as_ref(),
                );
                let (r_near, r_far) = (17.0 * u, 54.0 * u);
                for (x1, y1, x2, y2) in [
                    (cx, cy - r_far, cx, cy - r_near),
                    (cx, cy + r_near, cx, cy + r_far),
                    (cx - r_far, cy, cx - r_near, cy),
                    (cx + r_near, cy, cx + r_far, cy),
                ] {
                    self.rt.DrawLine(
                        pt(x1, y1),
                        pt(x2, y2),
                        &brush,
                        stroke_px,
                        self.r.stroke_round.as_ref(),
                    );
                }
                self.rt.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: 12.0 * u,
                        radiusY: 12.0 * u,
                    },
                    &brush,
                    (10.0 * u).max(1.0),
                    self.r.stroke_round.as_ref(),
                );
                self.rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx + 74.0 * u, cy - 66.0 * u),
                        radiusX: (13.0 * u).max(1.2),
                        radiusY: (13.0 * u).max(1.2),
                    },
                    &brush,
                );
            }
        } else {
            // Varian standar >= 25 px (launara-symbol*.svg)
            let stroke_px = (7.0 * u).max(1.2);
            let stroke_logis = stroke_px / self.scale.max(0.5);
            // Busur luar r=76 (-35° sapu 325° CW ke -70°) & busur dalam terbuka r=54 (120° sapu 330° CW ke 90°)
            self.arc((cx, cy), 76.0 * u, -35.0, 325.0, col, stroke_logis);
            self.arc((cx, cy), 54.0 * u, 120.0, 330.0, col, stroke_logis);
            let Some(brush) = self.r.brush(&self.rt, self.popup, col, 1.0) else {
                return;
            };
            unsafe {
                let (r_near, r_far) = (18.0 * u, 50.0 * u);
                for (x1, y1, x2, y2) in [
                    (cx, cy - r_far, cx, cy - r_near),
                    (cx, cy + r_near, cx, cy + r_far),
                    (cx - r_far, cy, cx - r_near, cy),
                    (cx + r_near, cy, cx + r_far, cy),
                ] {
                    self.rt.DrawLine(
                        pt(x1, y1),
                        pt(x2, y2),
                        &brush,
                        stroke_px,
                        self.r.stroke_round.as_ref(),
                    );
                }
                self.rt.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: 12.0 * u,
                        radiusY: 12.0 * u,
                    },
                    &brush,
                    stroke_px,
                    self.r.stroke_round.as_ref(),
                );
                self.rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx + 66.0 * u, cy - 58.0 * u),
                        radiusX: (8.0 * u).max(1.2),
                        radiusY: (8.0 * u).max(1.2),
                    },
                    &brush,
                );
            }
        }
    }

    /// Busur lingkaran sebagai path geometry satu figur.
    fn arc(
        &mut self,
        center: (f32, f32),
        radius: f32,
        start_deg: f32,
        sweep_deg: f32,
        c: u32,
        width: f32,
    ) {
        let (cx, cy) = center;
        let Some(brush) = self.r.brush(&self.rt, self.popup, c, 1.0) else {
            return;
        };
        unsafe {
            let Ok(geometry) = self.r.factory.CreatePathGeometry() else {
                return;
            };
            let Ok(sink) = geometry.Open() else {
                return;
            };
            let start = start_deg.to_radians();
            let end = (start_deg + sweep_deg).to_radians();
            sink.BeginFigure(
                pt(cx + start.cos() * radius, cy + start.sin() * radius),
                D2D1_FIGURE_BEGIN_HOLLOW,
            );
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: pt(cx + end.cos() * radius, cy + end.sin() * radius),
                size: D2D_SIZE_F {
                    width: radius,
                    height: radius,
                },
                rotationAngle: 0.0,
                sweepDirection: if sweep_deg >= 0.0 {
                    D2D1_SWEEP_DIRECTION_CLOCKWISE
                } else {
                    D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE
                },
                arcSize: if sweep_deg.abs() > 180.0 {
                    D2D1_ARC_SIZE_LARGE
                } else {
                    D2D1_ARC_SIZE_SMALL
                },
            });
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            let _ = sink.Close();
            self.rt.DrawGeometry(
                &geometry,
                &brush,
                self.s(width),
                self.r.stroke_round.as_ref(),
            );
        }
    }

    /// Klip gambar ke rect (isi panel tergulir). Pasangan
    /// push_clip/pop_clip wajib seimbang.
    pub fn push_clip(&mut self, rect: &RECT) {
        unsafe {
            self.rt
                .PushAxisAlignedClip(&rect_f(rect), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
    }

    pub fn pop_clip(&mut self) {
        unsafe {
            self.rt.PopAxisAlignedClip();
        }
    }
}

/// Pembangun path ikon di grid 16x16, diskalakan ke `size` piksel.
struct Path {
    sink: ID2D1GeometrySink,
    k: f32,
    angular: bool,
}

impl Path {
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (x * self.k, y * self.k)
    }
    fn begin(&self, x: f32, y: f32, filled: bool) {
        let (x, y) = self.p(x, y);
        unsafe {
            self.sink.BeginFigure(
                pt(x, y),
                if filled {
                    D2D1_FIGURE_BEGIN_FILLED
                } else {
                    D2D1_FIGURE_BEGIN_HOLLOW
                },
            );
        }
    }
    fn line(&self, x: f32, y: f32) {
        let (x, y) = self.p(x, y);
        unsafe {
            self.sink.AddLine(pt(x, y));
        }
    }
    fn arc(&self, x: f32, y: f32, rx: f32, ry: f32, large: bool, clockwise: bool) {
        if self.angular {
            self.line(x, y);
            return;
        }
        let (x, y) = self.p(x, y);
        unsafe {
            self.sink.AddArc(&D2D1_ARC_SEGMENT {
                point: pt(x, y),
                size: D2D_SIZE_F {
                    width: rx * self.k,
                    height: ry * self.k,
                },
                rotationAngle: 0.0,
                sweepDirection: if clockwise {
                    D2D1_SWEEP_DIRECTION_CLOCKWISE
                } else {
                    D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE
                },
                arcSize: if large {
                    D2D1_ARC_SIZE_LARGE
                } else {
                    D2D1_ARC_SIZE_SMALL
                },
            });
        }
    }
    fn bezier(&self, x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32) {
        if self.angular {
            self.line(x3, y3);
            return;
        }
        let (x1, y1) = self.p(x1, y1);
        let (x2, y2) = self.p(x2, y2);
        let (x3, y3) = self.p(x3, y3);
        unsafe {
            self.sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: pt(x1, y1),
                point2: pt(x2, y2),
                point3: pt(x3, y3),
            });
        }
    }
    fn circle(&self, cx: f32, cy: f32, r: f32, filled: bool) {
        if self.angular {
            self.begin(cx - r, cy - r, filled);
            self.line(cx + r, cy - r);
            self.line(cx + r, cy + r);
            self.line(cx - r, cy + r);
            self.end(true);
            return;
        }
        self.begin(cx - r, cy, filled);
        self.arc(cx + r, cy, r, r, false, true);
        self.arc(cx - r, cy, r, r, false, true);
        self.end(true);
    }
    fn round_rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, filled: bool) {
        if self.angular {
            self.begin(x, y, filled);
            self.line(x + w, y);
            self.line(x + w, y + h);
            self.line(x, y + h);
            self.end(true);
            return;
        }
        let r = r.min(w * 0.5).min(h * 0.5);
        self.begin(x + r, y, filled);
        self.line(x + w - r, y);
        self.arc(x + w, y + r, r, r, false, true);
        self.line(x + w, y + h - r);
        self.arc(x + w - r, y + h, r, r, false, true);
        self.line(x + r, y + h);
        self.arc(x, y + h - r, r, r, false, true);
        self.line(x, y + r);
        self.arc(x + r, y, r, r, false, true);
        self.end(true);
    }
    fn end(&self, closed: bool) {
        unsafe {
            self.sink.EndFigure(if closed {
                D2D1_FIGURE_END_CLOSED
            } else {
                D2D1_FIGURE_END_OPEN
            });
        }
    }
}

/// Buat geometri persegi panjang dengan potongan sudut chamfer 45°
/// pada sudut kiri atas dan kanan bawah.
fn build_chamfer_rect(
    factory: &ID2D1Factory,
    rf: D2D_RECT_F,
    cut: f32,
) -> Option<ID2D1PathGeometry> {
    let w = (rf.right - rf.left).max(0.0);
    let h = (rf.bottom - rf.top).max(0.0);
    let c = cut.min(w * 0.35).min(h * 0.35).max(0.0);
    if c < 0.5 {
        return None;
    }
    unsafe {
        let geometry = factory.CreatePathGeometry().ok()?;
        let sink = geometry.Open().ok()?;
        sink.BeginFigure(pt(rf.left + c, rf.top), D2D1_FIGURE_BEGIN_FILLED);
        sink.AddLine(pt(rf.right, rf.top));
        sink.AddLine(pt(rf.right, rf.bottom - c));
        sink.AddLine(pt(rf.right - c, rf.bottom));
        sink.AddLine(pt(rf.left, rf.bottom));
        sink.AddLine(pt(rf.left, rf.top + c));
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close().ok()?;
        Some(geometry)
    }
}

/// Definisikan geometri satu ikon. Semua koordinat grid 16x16,
/// garis tengah stroke 1.8, margin aman sekitar 1.5.
fn build_icon(
    factory: &ID2D1Factory,
    icon: Icon,
    size: f32,
    angular: bool,
) -> Option<ID2D1PathGeometry> {
    unsafe {
        let geometry = factory.CreatePathGeometry().ok()?;
        let sink = geometry.Open().ok()?;
        let p = Path {
            sink,
            k: size / 16.0,
            angular,
        };
        match icon {
            Icon::Back => {
                p.begin(10.0, 3.2, false);
                p.line(5.4, 8.0);
                p.line(10.0, 12.8);
                p.end(false);
            }
            Icon::Forward => {
                p.begin(6.0, 3.2, false);
                p.line(10.6, 8.0);
                p.line(6.0, 12.8);
                p.end(false);
            }
            Icon::ChevronDown => {
                p.begin(4.0, 6.0, false);
                p.line(8.0, 10.0);
                p.line(12.0, 6.0);
                p.end(false);
            }
            Icon::Home => {
                p.begin(2.4, 7.6, false);
                p.line(8.0, 2.6);
                p.line(13.6, 7.6);
                p.end(false);
                p.begin(4.0, 6.4, true);
                p.line(4.0, 13.2);
                p.line(12.0, 13.2);
                p.line(12.0, 6.4);
                p.end(true);
                p.begin(6.5, 13.2, false);
                p.line(6.5, 9.6);
                p.line(9.5, 9.6);
                p.line(9.5, 13.2);
                p.end(false);
            }
            Icon::Reload => {
                // Busur 290 derajat tepat di pusat (8,8) r=5.0 (+30° ke -40° CW).
                p.begin(12.33, 10.50, false);
                p.arc(11.83, 4.79, 5.0, 5.0, true, true);
                p.end(false);
                p.begin(11.83, 2.0, false);
                p.line(11.83, 4.79);
                p.line(9.0, 4.79);
                p.end(false);
            }
            Icon::Search => {
                p.circle(7.0, 7.0, 4.4, false);
                p.begin(10.2, 10.2, false);
                p.line(13.6, 13.6);
                p.end(false);
            }
            Icon::Lock => {
                p.round_rect(3.4, 7.2, 9.2, 6.4, 1.4, true);
                p.begin(5.5, 7.2, false);
                p.line(5.5, 5.2);
                p.arc(10.5, 5.2, 2.5, 2.5, false, true);
                p.line(10.5, 7.2);
                p.end(false);
            }
            Icon::Kapsul => {
                // Kapsul diagonal: dua busur ujung + garis sisi.
                p.begin(10.8, 2.6, true);
                p.arc(13.4, 5.2, 2.6, 2.6, false, true);
                p.line(5.2, 13.4);
                p.arc(2.6, 10.8, 2.6, 2.6, false, true);
                p.line(10.8, 2.6);
                p.end(true);
                p.begin(7.4, 4.4, false);
                p.line(11.6, 8.6);
                p.end(false);
            }
            Icon::Eye => {
                p.begin(1.6, 8.0, true);
                p.bezier(4.2, 3.6, 11.8, 3.6, 14.4, 8.0);
                p.bezier(11.8, 12.4, 4.2, 12.4, 1.6, 8.0);
                p.end(true);
                p.circle(8.0, 8.0, 2.1, false);
            }
            Icon::Shield => {
                p.begin(8.0, 1.8, true);
                p.line(13.0, 3.8);
                p.line(13.0, 8.0);
                p.bezier(13.0, 11.4, 10.8, 13.4, 8.0, 14.4);
                p.bezier(5.2, 13.4, 3.0, 11.4, 3.0, 8.0);
                p.line(3.0, 3.8);
                p.end(true);
                p.begin(5.8, 8.0, false);
                p.line(7.4, 9.6);
                p.line(10.4, 6.2);
                p.end(false);
            }
            Icon::Moon => {
                p.begin(13.2, 10.2, true);
                p.arc(6.0, 2.8, 6.4, 6.4, true, false);
                p.arc(13.2, 10.2, 5.0, 5.0, false, true);
                p.end(true);
            }
            Icon::Leaf => {
                p.begin(13.4, 2.6, true);
                p.bezier(8.6, 2.4, 3.6, 4.4, 3.2, 9.4);
                p.bezier(3.0, 12.2, 4.6, 13.4, 7.2, 13.2);
                p.bezier(11.4, 12.8, 13.6, 8.2, 13.4, 2.6);
                p.end(true);
                p.begin(3.4, 13.6, false);
                p.bezier(5.4, 10.2, 8.6, 6.8, 12.4, 3.8);
                p.end(false);
            }
            Icon::Panel => {
                p.round_rect(2.2, 2.8, 11.6, 10.4, 1.8, true);
                p.begin(6.2, 2.8, false);
                p.line(6.2, 13.2);
                p.end(false);
            }
            Icon::Extensions => {
                // Ikon 4 blok ekstensi (gaya Blocks, tajam di 16x16).
                p.round_rect(2.4, 2.4, 4.6, 4.6, 1.0, true);
                p.round_rect(2.4, 9.0, 4.6, 4.6, 1.0, true);
                p.round_rect(9.0, 9.0, 4.6, 4.6, 1.0, true);
                p.round_rect(9.4, 2.0, 4.4, 4.4, 1.0, true);
            }
            Icon::Star => {
                // Bintang lima sudut dari pusat (8,8) r luar 6.2.
                let mut first = true;
                for i in 0..10 {
                    let ang = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                    let rad = if i % 2 == 0 { 6.2 } else { 2.7 };
                    let x = 8.0 + ang.cos() * rad;
                    let y = 8.0 + ang.sin() * rad;
                    if first {
                        p.begin(x, y, true);
                        first = false;
                    } else {
                        p.line(x, y);
                    }
                }
                p.end(true);
            }
            Icon::Gear => {
                p.circle(8.0, 8.0, 2.6, false);
                for i in 0..8 {
                    let ang = i as f32 * std::f32::consts::PI / 4.0;
                    p.begin(8.0 + ang.cos() * 4.2, 8.0 + ang.sin() * 4.2, false);
                    p.line(8.0 + ang.cos() * 6.2, 8.0 + ang.sin() * 6.2);
                    p.end(false);
                }
                p.circle(8.0, 8.0, 4.2, true);
            }
            Icon::Minimize => {
                p.begin(3.5, 8.0, false);
                p.line(12.5, 8.0);
                p.end(false);
            }
            Icon::Maximize => {
                p.round_rect(3.6, 3.6, 8.8, 8.8, 1.2, false);
            }
            Icon::Restore => {
                p.round_rect(3.2, 5.6, 8.4, 8.4, 1.2, false);
                p.begin(5.6, 5.6, false);
                p.line(5.6, 4.4);
                p.arc(6.8, 3.2, 1.2, 1.2, false, true);
                p.line(12.0, 3.2);
                p.arc(13.2, 4.4, 1.2, 1.2, false, true);
                p.line(13.2, 9.6);
                p.arc(12.0, 10.8, 1.2, 1.2, false, true);
                p.line(11.6, 10.8);
                p.end(false);
            }
            Icon::Close => {
                p.begin(4.0, 4.0, false);
                p.line(12.0, 12.0);
                p.end(false);
                p.begin(12.0, 4.0, false);
                p.line(4.0, 12.0);
                p.end(false);
            }
            Icon::Plus => {
                p.begin(8.0, 3.5, false);
                p.line(8.0, 12.5);
                p.end(false);
                p.begin(3.5, 8.0, false);
                p.line(12.5, 8.0);
                p.end(false);
            }
            Icon::Check => {
                p.begin(3.2, 8.6, false);
                p.line(6.6, 12.0);
                p.line(12.8, 4.4);
                p.end(false);
            }
            Icon::Volume => {
                p.begin(2.4, 6.2, false);
                p.line(5.2, 6.2);
                p.line(8.6, 3.4);
                p.line(8.6, 12.6);
                p.line(5.2, 9.8);
                p.line(2.4, 9.8);
                p.end(true);
                p.begin(11.0, 5.8, false);
                p.bezier(12.4, 7.0, 12.4, 9.0, 11.0, 10.2);
                p.end(false);
                p.begin(12.8, 4.0, false);
                p.bezier(14.8, 6.2, 14.8, 9.8, 12.8, 12.0);
                p.end(false);
            }
            Icon::VolumeMuted => {
                p.begin(2.4, 6.2, false);
                p.line(5.2, 6.2);
                p.line(8.6, 3.4);
                p.line(8.6, 12.6);
                p.line(5.2, 9.8);
                p.line(2.4, 9.8);
                p.end(true);
                p.begin(10.8, 6.0, false);
                p.line(14.2, 10.0);
                p.end(false);
                p.begin(14.2, 6.0, false);
                p.line(10.8, 10.0);
                p.end(false);
            }
            Icon::Pin => {
                p.begin(9.8, 2.4, true);
                p.line(13.6, 6.2);
                p.line(11.4, 8.4);
                p.line(9.6, 8.0);
                p.line(7.2, 10.4);
                p.line(5.6, 8.8);
                p.line(8.0, 6.4);
                p.line(7.6, 4.6);
                p.end(true);
                p.begin(6.4, 9.6, false);
                p.line(2.6, 13.4);
                p.end(false);
            }
            Icon::Download => {
                p.begin(8.0, 2.4, false);
                p.line(8.0, 10.2);
                p.end(false);
                p.begin(5.0, 7.4, false);
                p.line(8.0, 10.4);
                p.line(11.0, 7.4);
                p.end(false);
                p.begin(2.6, 10.8, false);
                p.line(2.6, 13.2);
                p.line(13.4, 13.2);
                p.line(13.4, 10.8);
                p.end(false);
            }
            Icon::Music => {
                p.begin(6.0, 11.4, false);
                p.line(6.0, 3.6);
                p.line(12.6, 2.4);
                p.line(12.6, 10.0);
                p.end(false);
                p.circle(4.6, 11.8, 1.8, true);
                p.circle(11.2, 10.4, 1.8, true);
            }
            Icon::Play => {
                p.begin(5.2, 3.2, true);
                p.line(12.8, 8.0);
                p.line(5.2, 12.8);
                p.end(true);
            }
            Icon::Pause => {
                p.begin(5.6, 3.2, false);
                p.line(5.6, 12.8);
                p.end(false);
                p.begin(10.4, 3.2, false);
                p.line(10.4, 12.8);
                p.end(false);
            }
            Icon::Sparkle => {
                p.begin(8.0, 2.0, true);
                p.line(9.6, 6.4);
                p.line(14.0, 8.0);
                p.line(9.6, 9.6);
                p.line(8.0, 14.0);
                p.line(6.4, 9.6);
                p.line(2.0, 8.0);
                p.line(6.4, 6.4);
                p.end(true);
            }
            Icon::Clock => {
                p.circle(8.0, 8.0, 5.6, true);
                p.begin(8.0, 4.6, false);
                p.line(8.0, 8.2);
                p.line(10.6, 9.8);
                p.end(false);
            }
            Icon::Focus => {
                p.begin(2.6, 5.8, false);
                p.line(2.6, 2.6);
                p.line(5.8, 2.6);
                p.end(false);
                p.begin(10.2, 2.6, false);
                p.line(13.4, 2.6);
                p.line(13.4, 5.8);
                p.end(false);
                p.begin(13.4, 10.2, false);
                p.line(13.4, 13.4);
                p.line(10.2, 13.4);
                p.end(false);
                p.begin(5.8, 13.4, false);
                p.line(2.6, 13.4);
                p.line(2.6, 10.2);
                p.end(false);
            }
            Icon::Folder => {
                // Ikon folder vektor garis tajam bergaya Lucide (16x16).
                p.begin(2.2, 4.0, false);
                p.line(6.2, 4.0);
                p.line(7.5, 5.5);
                p.line(13.8, 5.5);
                p.line(13.8, 12.6);
                p.line(2.2, 12.6);
                p.end(true);
            }
        }
        p.sink.Close().ok()?;
        Some(geometry)
    }
}

/// Ketebalan stroke berjenjang per ukuran ikon (mengikuti standar Lucide/Fluent agar tajam).
fn tiered_stroke(shape: ThemeShape, size: f32) -> f32 {
    if size <= 13.5 {
        if shape == ThemeShape::AnimeTactical {
            1.40
        } else {
            1.35
        }
    } else if size <= 20.5 {
        if shape == ThemeShape::AnimeTactical {
            1.70
        } else {
            1.65
        }
    } else {
        2.0
    }
}

/// Pergeseran pusat massa optik horizontal untuk ikon asimetris.
fn optical_offset_x(icon: Icon, size_px: f32) -> f32 {
    match icon {
        Icon::Play => size_px * 0.06,
        Icon::Back => -size_px * 0.03,
        Icon::Forward => size_px * 0.03,
        _ => 0.0,
    }
}

/// Ikon siluet tertutup yang mendapat bidang isi Duotone 22% di tema Anime Tactical.
fn icon_has_duotone_fill(icon: Icon) -> bool {
    matches!(
        icon,
        Icon::Home
            | Icon::Lock
            | Icon::Kapsul
            | Icon::Eye
            | Icon::Shield
            | Icon::Moon
            | Icon::Leaf
            | Icon::Panel
            | Icon::Star
            | Icon::Gear
            | Icon::Pin
            | Icon::Extensions
            | Icon::Music
            | Icon::Play
            | Icon::Clock
            | Icon::Sparkle
    )
}

/// Glyph Monospace / ASCII TUI untuk tema `Retro Terminal`.
fn terminal_icon_glyph(icon: Icon) -> &'static str {
    match icon {
        Icon::Back => "<",
        Icon::Forward => ">",
        Icon::Home => "~",
        Icon::Reload => "@",
        Icon::Search => "/",
        Icon::Lock => "#",
        Icon::Kapsul => "¶",
        Icon::Eye => "o",
        Icon::Shield => "S",
        Icon::Moon => "z",
        Icon::Leaf => "%",
        Icon::Panel => "[|",
        Icon::Star => "★",
        Icon::Gear => "≡",
        Icon::Minimize => "_",
        Icon::Maximize => "[]",
        Icon::Restore => "=",
        Icon::Close => "x",
        Icon::Plus => "+",
        Icon::ChevronDown => "v",
        Icon::Check => "✓",
        Icon::Volume => "♪",
        Icon::VolumeMuted => "×",
        Icon::Pin => "!",
        Icon::Download => "↓",
        Icon::Extensions => "{}",
        Icon::Music => "♪",
        Icon::Play => ">",
        Icon::Pause => "||",
        Icon::Sparkle => "*",
        Icon::Clock => "t",
        Icon::Focus => "<>",
        Icon::Folder => "[]",
    }
}

/// Bitmap piksel 16×16 asli (margin 1–2 px, outline 1 art-pixel seragam)
/// untuk tema `Pixel Art` (bit `0x8000` = kolom paling kiri).
fn pixel_icon_rows_16(icon: Icon) -> [u16; 16] {
    match icon {
        Icon::Back => [
            0x0000, 0x0000, 0x00C0, 0x0180, 0x0300, 0x0600, 0x0C00, 0x1800, 0x1800, 0x0C00, 0x0600,
            0x0300, 0x0180, 0x00C0, 0x0000, 0x0000,
        ],
        Icon::Forward => [
            0x0000, 0x0000, 0x0300, 0x0180, 0x00C0, 0x0060, 0x0030, 0x0018, 0x0018, 0x0030, 0x0060,
            0x00C0, 0x0180, 0x0300, 0x0000, 0x0000,
        ],
        Icon::ChevronDown => [
            0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x300C, 0x1818, 0x0C30, 0x0660, 0x03C0, 0x0180,
            0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        ],
        Icon::Home => [
            0x0000, 0x0180, 0x03C0, 0x0660, 0x0C30, 0x1818, 0x300C, 0x7FFE, 0x1008, 0x1008, 0x13C8,
            0x1248, 0x1248, 0x1FF8, 0x0000, 0x0000,
        ],
        Icon::Reload => [
            0x0000, 0x03C0, 0x0C30, 0x1008, 0x200E, 0x2006, 0x400E, 0x4000, 0x4002, 0x4002, 0x2004,
            0x2004, 0x1008, 0x0C30, 0x03C0, 0x0000,
        ],
        Icon::Search => [
            0x0000, 0x0780, 0x1860, 0x2010, 0x2010, 0x4008, 0x4008, 0x4008, 0x2010, 0x2010, 0x1878,
            0x079C, 0x000E, 0x0007, 0x0002, 0x0000,
        ],
        Icon::Lock => [
            0x0000, 0x03C0, 0x0420, 0x0810, 0x0810, 0x0810, 0x3FFC, 0x2004, 0x2004, 0x2184, 0x2184,
            0x2004, 0x2004, 0x3FFC, 0x0000, 0x0000,
        ],
        Icon::Kapsul => [
            0x0000, 0x0038, 0x0044, 0x0082, 0x0102, 0x0204, 0x04F8, 0x0910, 0x1220, 0x2440, 0x4880,
            0x4100, 0x4200, 0x3C00, 0x0000, 0x0000,
        ],
        Icon::Eye => [
            0x0000, 0x0000, 0x0000, 0x07E0, 0x1818, 0x2004, 0x43C2, 0x8241, 0x8241, 0x43C2, 0x2004,
            0x1818, 0x07E0, 0x0000, 0x0000, 0x0000,
        ],
        Icon::Shield => [
            0x0000, 0x0180, 0x0E70, 0x300C, 0x2004, 0x2004, 0x2004, 0x2004, 0x1008, 0x1008, 0x0810,
            0x0420, 0x0240, 0x0180, 0x0000, 0x0000,
        ],
        Icon::Moon => [
            0x0000, 0x01C0, 0x0600, 0x0C00, 0x1800, 0x1800, 0x3000, 0x3000, 0x3000, 0x3008, 0x1818,
            0x1830, 0x0CE0, 0x07C0, 0x0000, 0x0000,
        ],
        Icon::Leaf => [
            0x0000, 0x003C, 0x00C4, 0x0304, 0x0408, 0x0808, 0x1010, 0x1020, 0x2040, 0x2180, 0x2600,
            0x3800, 0x4000, 0x8000, 0x0000, 0x0000,
        ],
        Icon::Panel => [
            0x0000, 0x7FFE, 0x4202, 0x4202, 0x4202, 0x4202, 0x4202, 0x4202, 0x4202, 0x4202, 0x4202,
            0x4202, 0x4202, 0x7FFE, 0x0000, 0x0000,
        ],
        Icon::Star => [
            0x0000, 0x0180, 0x0180, 0x0240, 0x0240, 0x7FFE, 0x2004, 0x1008, 0x0810, 0x0810, 0x1428,
            0x1248, 0x2184, 0x4002, 0x0000, 0x0000,
        ],
        Icon::Gear => [
            0x0000, 0x03C0, 0x0240, 0x1C38, 0x1008, 0x23C4, 0x6426, 0x4422, 0x4422, 0x6426, 0x23C4,
            0x1008, 0x1C38, 0x0240, 0x03C0, 0x0000,
        ],
        Icon::Minimize => [
            0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x3FFC, 0x3FFC, 0x0000, 0x0000,
            0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        ],
        Icon::Maximize => [
            0x0000, 0x0000, 0x3FFC, 0x2004, 0x2004, 0x2004, 0x2004, 0x2004, 0x2004, 0x2004, 0x2004,
            0x2004, 0x2004, 0x3FFC, 0x0000, 0x0000,
        ],
        Icon::Restore => [
            0x0000, 0x0FFC, 0x0804, 0x0804, 0x3FF4, 0x2014, 0x2014, 0x2014, 0x201C, 0x2010, 0x2010,
            0x2010, 0x3FF0, 0x0000, 0x0000, 0x0000,
        ],
        Icon::Close => [
            0x0000, 0x0000, 0x4002, 0x2004, 0x1008, 0x0810, 0x0420, 0x03C0, 0x03C0, 0x0420, 0x0810,
            0x1008, 0x2004, 0x4002, 0x0000, 0x0000,
        ],
        Icon::Plus => [
            0x0000, 0x0000, 0x0180, 0x0180, 0x0180, 0x0180, 0x0180, 0x3FFC, 0x3FFC, 0x0180, 0x0180,
            0x0180, 0x0180, 0x0180, 0x0000, 0x0000,
        ],
        Icon::Check => [
            0x0000, 0x0000, 0x0000, 0x0002, 0x0006, 0x000C, 0x0018, 0x0030, 0x4060, 0x60C0, 0x3180,
            0x1B00, 0x0E00, 0x0400, 0x0000, 0x0000,
        ],
        Icon::Volume => [
            0x0000, 0x0080, 0x0180, 0x0280, 0x04A0, 0x3890, 0x2090, 0x2090, 0x2090, 0x2090, 0x3890,
            0x04A0, 0x0280, 0x0180, 0x0080, 0x0000,
        ],
        Icon::VolumeMuted => [
            0x0000, 0x0080, 0x0180, 0x0280, 0x0480, 0x3882, 0x2084, 0x2088, 0x2090, 0x2088, 0x3884,
            0x0482, 0x0280, 0x0180, 0x0080, 0x0000,
        ],
        Icon::Pin => [
            0x0000, 0x0030, 0x0048, 0x0084, 0x0102, 0x0204, 0x0408, 0x0BF0, 0x0C40, 0x0880, 0x1100,
            0x2200, 0x4400, 0x8000, 0x0000, 0x0000,
        ],
        Icon::Download => [
            0x0000, 0x0180, 0x0180, 0x0180, 0x0180, 0x0180, 0x0990, 0x0DB0, 0x07E0, 0x03C0, 0x2184,
            0x2004, 0x3FFC, 0x0000, 0x0000, 0x0000,
        ],
        Icon::Extensions => [
            0x0000, 0x03C0, 0x0240, 0x3FFC, 0x2004, 0x2004, 0x2006, 0x2002, 0x2006, 0x2004, 0x2004,
            0x3FFC, 0x0000, 0x0000, 0x0000, 0x0000,
        ],
        Icon::Music => [
            0x0000, 0x003C, 0x01FC, 0x0604, 0x0404, 0x0404, 0x0404, 0x0404, 0x0404, 0x041C, 0x1C24,
            0x2424, 0x2418, 0x1800, 0x0000, 0x0000,
        ],
        Icon::Play => [
            0x0000, 0x0000, 0x1800, 0x1C00, 0x1600, 0x1300, 0x1180, 0x10C0, 0x10C0, 0x1180, 0x1300,
            0x1600, 0x1C00, 0x1800, 0x0000, 0x0000,
        ],
        Icon::Pause => [
            0x0000, 0x0000, 0x1C38, 0x1428, 0x1428, 0x1428, 0x1428, 0x1428, 0x1428, 0x1428, 0x1428,
            0x1428, 0x1428, 0x1C38, 0x0000, 0x0000,
        ],
        Icon::Sparkle => [
            0x0000, 0x0180, 0x0180, 0x0240, 0x0240, 0x0420, 0x0810, 0x3FFC, 0x3FFC, 0x0810, 0x0420,
            0x0240, 0x0240, 0x0180, 0x0180, 0x0000,
        ],
        Icon::Clock => [
            0x0000, 0x07E0, 0x1818, 0x2004, 0x2104, 0x4102, 0x4102, 0x4182, 0x40C2, 0x4042, 0x2004,
            0x2004, 0x1818, 0x07E0, 0x0000, 0x0000,
        ],
        Icon::Focus => [
            0x0000, 0x3C3C, 0x2004, 0x2004, 0x2004, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
            0x2004, 0x2004, 0x2004, 0x3C3C, 0x0000,
        ],
        Icon::Folder => [
            0x0000, 0x0000, 0x0000, 0x3E00, 0x2100, 0x20FC, 0x2004, 0x2004, 0x2004, 0x2004, 0x2004,
            0x2004, 0x3FFC, 0x0000, 0x0000, 0x0000,
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_icons_not_empty() {
        let all = [
            Icon::Back,
            Icon::Forward,
            Icon::Home,
            Icon::Reload,
            Icon::Search,
            Icon::Lock,
            Icon::Kapsul,
            Icon::Eye,
            Icon::Shield,
            Icon::Moon,
            Icon::Leaf,
            Icon::Panel,
            Icon::Star,
            Icon::Gear,
            Icon::Minimize,
            Icon::Maximize,
            Icon::Restore,
            Icon::Close,
            Icon::Plus,
            Icon::ChevronDown,
            Icon::Check,
            Icon::Volume,
            Icon::VolumeMuted,
            Icon::Pin,
            Icon::Download,
            Icon::Extensions,
            Icon::Music,
            Icon::Play,
            Icon::Pause,
            Icon::Sparkle,
            Icon::Clock,
            Icon::Focus,
        ];
        for ic in all {
            let rows = pixel_icon_rows_16(ic);
            assert!(rows.iter().any(|&r| r != 0), "empty pixel icon: {ic:?}");
            assert!(
                !terminal_icon_glyph(ic).is_empty(),
                "empty terminal glyph: {ic:?}"
            );
        }
        let rail = [
            Icon::Panel,
            Icon::Focus,
            Icon::Sparkle,
            Icon::Kapsul,
            Icon::Clock,
            Icon::Eye,
            Icon::Shield,
            Icon::Download,
            Icon::Music,
            Icon::Extensions,
            Icon::Moon,
            Icon::Gear,
        ];
        for (i, a) in rail.iter().enumerate() {
            for b in rail.iter().skip(i + 1) {
                assert_ne!(
                    terminal_icon_glyph(*a),
                    terminal_icon_glyph(*b),
                    "duplicate terminal rail glyph between {a:?} and {b:?}"
                );
            }
        }
    }
}
