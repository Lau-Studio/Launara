//! Kartu rincian melayang Link Peek (*Intip Tautan*):
//! - Ukuran ringkas (~376×204px; ~376×324px dengan gambar `og:image`; ~448×396px mode Baca Ringkas)
//! - 0 WebView2 (~0 MB RAM), 100% GDI + WIC + WinHTTP di background thread
//! - Anti-SSRF di semua hop redirect (manual max 5 hop), tanpa cookie/autologon Windows, gzip/deflate aktif
//! - Hidden Gems: detektor Tab Duplikat, Dead Link/Login/Paywall, Jebakan Unduhan Berbahaya (.exe/attachment),
//!   Pin + Scroll Baca Ringkas, Buka di Burn Tab, & salin Canonical URL bersih.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen, CreateSolidBrush,
    DeleteDC, DeleteObject, DrawTextW, FillRect, IntersectClipRect, LineTo, MoveToEx, RoundRect,
    SelectClipRgn, SelectObject, SetBkMode, SetStretchBltMode, SetTextColor, StretchDIBits,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
    DEFAULT_PITCH, DIB_RGB_COLORS, DT_CENTER, DT_EDITCONTROL, DT_END_ELLIPSIS, DT_LEFT,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, FF_DONTCARE, FW_NORMAL, FW_SEMIBOLD,
    HALFTONE, HDC, OUT_DEFAULT_PRECIS, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeMedianCut,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::Networking::WinHttp::{
    WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
    WINHTTP_ADDREQ_FLAG_ADD, WINHTTP_AUTOLOGON_SECURITY_LEVEL_HIGH,
    WINHTTP_DECOMPRESSION_FLAG_DEFLATE, WINHTTP_DECOMPRESSION_FLAG_GZIP, WINHTTP_DISABLE_COOKIES,
    WINHTTP_FLAG_SECURE, WINHTTP_OPTION_AUTOLOGON_POLICY, WINHTTP_OPTION_DECOMPRESSION,
    WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_OPTION_REDIRECT_POLICY,
    WINHTTP_OPTION_REDIRECT_POLICY_NEVER, WINHTTP_QUERY_CONTENT_DISPOSITION,
    WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_CONTENT_TYPE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_LOCATION, WINHTTP_QUERY_STATUS_CODE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};

use crate::theme;

pub const CARD_W_LOGICAL: i32 = 384;
pub const CARD_H_LOGICAL: i32 = 204;
pub const CARD_H_WITH_IMG_LOGICAL: i32 = 324;
pub const CARD_W_READER_LOGICAL: i32 = 456;
pub const CARD_H_READER_LOGICAL: i32 = 404;
const BANNER_H_LOGICAL: i32 = 118;

/// Sequence aktif untuk membatalkan fetch latar yang sudah basi.
static ACTIVE_PEEK_SEQ: AtomicU64 = AtomicU64::new(0);
/// Batas konkurensi thread WinHTTP (maks 2 bersamaan).
static ACTIVE_PEEK_FETCHES: AtomicUsize = AtomicUsize::new(0);

pub fn set_active_peek_seq(seq: u64) {
    ACTIVE_PEEK_SEQ.store(seq, Ordering::Relaxed);
}

pub fn try_acquire_fetch_slot() -> bool {
    let mut cur = ACTIVE_PEEK_FETCHES.load(Ordering::Relaxed);
    loop {
        if cur >= 2 {
            return false;
        }
        match ACTIVE_PEEK_FETCHES.compare_exchange_weak(
            cur,
            cur + 1,
            Ordering::AcqRel,
            Ordering::Relaxed,
        ) {
            Ok(_) => return true,
            Err(v) => cur = v,
        }
    }
}

pub struct FetchSlotGuard;
impl Drop for FetchSlotGuard {
    fn drop(&mut self) {
        ACTIVE_PEEK_FETCHES.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Gambar 32bpp BGRA hasil decode WIC (logo favicon atau thumbnail `og:image`).
#[derive(Clone, Debug)]
pub struct DecodedImage {
    pub w: u32,
    pub h: u32,
    pub has_alpha: bool,
    pub bgra: Vec<u8>,
}

/// Tingkat keamanan tautan untuk badge di kartu Link Peek.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SecurityLevel {
    #[default]
    Https,
    Http,
    Suspicious,
}

/// Status akses/peringatan halaman (dead link, paywall, login, atau jebakan unduhan berbahaya).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PageAlert {
    #[default]
    None,
    DeadLink(u32),
    LoginRequired,
    Paywall,
    DirectDownload,
    DangerDownload,
}

/// Konteks lokal dari browser (0 network, 0 ms) untuk memperkaya kartu Link Peek.
#[derive(Clone, Copy, Debug, Default)]
pub struct PeekContext {
    pub dup_tab_idx: Option<usize>,
    pub is_bookmarked: bool,
    pub pinned: bool,
    pub copied_feedback: bool,
    pub read_scroll: i32,
}

/// Hasil pengambilan rincian halaman ringan.
#[derive(Clone, Debug, Default)]
pub struct LinkMeta {
    pub final_url: String,
    pub canonical_url: String,
    pub title: String,
    pub desc: String,
    pub site_name: String,
    pub author: String,
    pub published: String,
    pub read_mins: u8,
    pub reader_text: String,
    pub file_info: String,
    pub security: SecurityLevel,
    pub alert: PageAlert,
    pub og_image_url: String,
    pub favicon_url: String,
    pub favicon: Option<DecodedImage>,
    pub preview_img: Option<DecodedImage>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeekBtn {
    None,
    OpenTab,
    SplitView,
    BurnTab,
    CopyUrl,
    ToggleRead,
    Pin,
    Close,
}

#[derive(Clone, Debug)]
pub struct PeekCardLayout {
    pub header_h: i32,
    pub logo_r: RECT,
    pub badge_r: RECT,
    pub domain_r: RECT,
    pub pin: RECT,
    pub close: RECT,
    pub banner_r: Option<RECT>,
    pub title_r: RECT,
    pub meta_line_r: Option<RECT>,
    pub desc_r: RECT,
    pub url_r: RECT,
    pub open_tab: RECT,
    pub split_view: RECT,
    pub burn_tab: RECT,
    pub copy_url: RECT,
    pub toggle_read: Option<RECT>,
}

fn s(v: i32, dpi: u32) -> i32 {
    (v as f32 * dpi as f32 / 96.0).round() as i32
}

fn contains(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn colorref(rgb: u32) -> COLORREF {
    let r = (rgb >> 16) & 0xff;
    let g = (rgb >> 8) & 0xff;
    let b = rgb & 0xff;
    COLORREF((b << 16) | (g << 8) | r)
}

pub fn card_size(dpi: u32, has_preview_img: bool, reader_expanded: bool) -> (i32, i32) {
    if reader_expanded {
        return (s(CARD_W_READER_LOGICAL, dpi), s(CARD_H_READER_LOGICAL, dpi));
    }
    let h = if has_preview_img {
        CARD_H_WITH_IMG_LOGICAL
    } else {
        CARD_H_LOGICAL
    };
    (s(CARD_W_LOGICAL, dpi), s(h, dpi))
}

#[allow(clippy::too_many_arguments)]
pub fn layout_card(
    w: i32,
    h: i32,
    dpi: u32,
    is_en: bool,
    has_preview_img: bool,
    has_meta_chips: bool,
    has_reader: bool,
    reader_expanded: bool,
) -> PeekCardLayout {
    let pad = s(12, dpi);
    let header_h = s(36, dpi);
    let icon_sz = s(22, dpi);
    let close = RECT {
        left: w - pad - icon_sz,
        top: (header_h - icon_sz) / 2,
        right: w - pad,
        bottom: (header_h + icon_sz) / 2,
    };
    let pin = RECT {
        left: close.left - s(4, dpi) - icon_sz,
        top: (header_h - icon_sz) / 2,
        right: close.left - s(4, dpi),
        bottom: (header_h + icon_sz) / 2,
    };
    let logo_sz = s(18, dpi);
    let logo_r = RECT {
        left: pad,
        top: (header_h - logo_sz) / 2,
        right: pad + logo_sz,
        bottom: (header_h + logo_sz) / 2,
    };
    let badge_w = s(52, dpi);
    let badge_h = s(17, dpi);
    let badge_r = RECT {
        left: pin.left - s(6, dpi) - badge_w,
        top: (header_h - badge_h) / 2,
        right: pin.left - s(6, dpi),
        bottom: (header_h + badge_h) / 2,
    };
    let domain_r = RECT {
        left: logo_r.right + s(8, dpi),
        top: s(4, dpi),
        right: (badge_r.left - s(6, dpi)).max(logo_r.right + s(20, dpi)),
        bottom: header_h - s(4, dpi),
    };

    let banner_r = if has_preview_img && !reader_expanded {
        let bh = s(BANNER_H_LOGICAL, dpi);
        Some(RECT {
            left: 1,
            top: header_h + 1,
            right: (w - 1).max(2),
            bottom: header_h + 1 + bh,
        })
    } else {
        None
    };

    let footer_h = s(42, dpi);
    let footer_top = h - footer_h;
    let btn_h = s(26, dpi);
    let btn_top = footer_top + (footer_h - btn_h) / 2;
    let btn_bot = btn_top + btn_h;
    let gap = s(6, dpi);
    let open_w = s(if is_en { 80 } else { 78 }, dpi);
    let split_w = s(64, dpi);
    let burn_w = s(46, dpi);
    let copy_w = s(if is_en { 56 } else { 58 }, dpi);
    let read_w = s(if is_en { 56 } else { 62 }, dpi);

    let open_tab = RECT {
        left: pad,
        top: btn_top,
        right: pad + open_w,
        bottom: btn_bot,
    };
    let split_view = RECT {
        left: open_tab.right + gap,
        top: btn_top,
        right: open_tab.right + gap + split_w,
        bottom: btn_bot,
    };
    let burn_tab = RECT {
        left: split_view.right + gap,
        top: btn_top,
        right: split_view.right + gap + burn_w,
        bottom: btn_bot,
    };
    let copy_url = RECT {
        left: burn_tab.right + gap,
        top: btn_top,
        right: (burn_tab.right + gap + copy_w).min(w - pad),
        bottom: btn_bot,
    };
    let toggle_read = if has_reader {
        let left = (w - pad - read_w).max(copy_url.right + gap);
        if left + s(38, dpi) <= w - pad {
            Some(RECT {
                left,
                top: btn_top,
                right: w - pad,
                bottom: btn_bot,
            })
        } else {
            None
        }
    } else {
        None
    };

    let body_top = banner_r
        .map(|b| b.bottom + s(8, dpi))
        .unwrap_or(header_h + s(8, dpi));
    let url_h = s(15, dpi);
    let url_r = RECT {
        left: pad,
        top: footer_top - url_h - s(6, dpi),
        right: w - pad,
        bottom: footer_top - s(6, dpi),
    };
    let title_h = s(36, dpi);
    let title_r = RECT {
        left: pad,
        top: body_top,
        right: w - pad,
        bottom: (body_top + title_h).min(url_r.top - s(4, dpi)),
    };
    let (meta_line_r, desc_top) = if has_meta_chips {
        let meta_h = s(16, dpi);
        let mr = RECT {
            left: pad,
            top: title_r.bottom + s(2, dpi),
            right: w - pad,
            bottom: (title_r.bottom + s(2, dpi) + meta_h).min(url_r.top - s(2, dpi)),
        };
        (Some(mr), mr.bottom + s(3, dpi))
    } else {
        (None, title_r.bottom + s(4, dpi))
    };
    let desc_r = RECT {
        left: pad,
        top: desc_top,
        right: w - pad,
        bottom: (url_r.top - s(4, dpi)).max(desc_top),
    };

    PeekCardLayout {
        header_h,
        logo_r,
        badge_r,
        domain_r,
        pin,
        close,
        banner_r,
        title_r,
        meta_line_r,
        desc_r,
        url_r,
        open_tab,
        split_view,
        burn_tab,
        copy_url,
        toggle_read,
    }
}

pub fn hit_test_card(lay: &PeekCardLayout, x: i32, y: i32) -> PeekBtn {
    if contains(&lay.close, x, y) {
        PeekBtn::Close
    } else if contains(&lay.pin, x, y) {
        PeekBtn::Pin
    } else if contains(&lay.open_tab, x, y) {
        PeekBtn::OpenTab
    } else if contains(&lay.split_view, x, y) {
        PeekBtn::SplitView
    } else if contains(&lay.burn_tab, x, y) {
        PeekBtn::BurnTab
    } else if contains(&lay.copy_url, x, y) {
        PeekBtn::CopyUrl
    } else if lay.toggle_read.as_ref().is_some_and(|r| contains(r, x, y)) {
        PeekBtn::ToggleRead
    } else {
        PeekBtn::None
    }
}

/// Cek apakah host adalah alamat lokal/intranet/privat (blokir SSRF di semua hop).
fn is_private_ipv4(v4: std::net::Ipv4Addr) -> bool {
    let o = v4.octets();
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || (o[0] == 100 && (64..=127).contains(&o[1])) // CGNAT 100.64.0.0/10
}

fn is_numeric_ipv4_label(lbl: &str) -> bool {
    if lbl.is_empty() {
        return false;
    }
    if let Some(hex) = lbl.strip_prefix("0x").or_else(|| lbl.strip_prefix("0X")) {
        !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit())
    } else {
        lbl.bytes().all(|b| b.is_ascii_digit())
    }
}

pub fn is_private_or_local_host(host: &str) -> bool {
    let h = host
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if h.is_empty()
        || h == "localhost"
        || h.ends_with(".localhost")
        || h.ends_with(".local")
        || h.ends_with(".internal")
        || h.ends_with(".lan")
    {
        return true;
    }
    if let Ok(ip) = h.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v4) => is_private_ipv4(v4),
            std::net::IpAddr::V6(v6) => {
                let seg = v6.segments();
                v6.is_loopback()
                    || v6.is_unspecified()
                    || (seg[0] & 0xfe00) == 0xfc00 // fc00::/7 ULA
                    || (seg[0] & 0xffc0) == 0xfe80 // fe80::/10 link-local
                    || v6.to_ipv4_mapped().is_some_and(is_private_ipv4)
            }
        };
    }
    // Blokir notasi IPv4 alternatif (desimal 2130706433, hex 0x7f000001, shorthand 127.1).
    let parts: Vec<&str> = h.split('.').collect();
    !parts.is_empty() && parts.len() <= 4 && parts.iter().all(|p| is_numeric_ipv4_label(p))
}

/// Evaluasi keamanan URL (Punycode `xn--`, `@` di authority, IP publik mentah, port non-standar, >4 label subdomain, HTTP).
pub fn classify_url_security(url: &str) -> SecurityLevel {
    let Some((secure, host, port, _)) = parse_http_url(url) else {
        return SecurityLevel::Suspicious;
    };
    let low = host.to_ascii_lowercase();
    let has_punycode = low.split('.').any(|lbl| lbl.starts_with("xn--"));
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or("");
    let auth_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let raw_authority = &rest[..auth_end];
    let is_ip_literal = low
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<std::net::IpAddr>()
        .is_ok();
    let non_std_port = (secure && port != 443) || (!secure && port != 80);
    let deep_subdomains = low.split('.').count() >= 5;
    if has_punycode
        || raw_authority.contains('@')
        || is_ip_literal
        || non_std_port
        || deep_subdomains
    {
        return SecurityLevel::Suspicious;
    }
    if secure {
        SecurityLevel::Https
    } else {
        SecurityLevel::Http
    }
}

fn is_dangerous_download_ext(path_or_name: &str) -> bool {
    let clean = path_or_name
        .split(['?', '#'])
        .next()
        .unwrap_or(path_or_name)
        .to_ascii_lowercase();
    const EXTS: &[&str] = &[
        ".exe", ".msi", ".msix", ".bat", ".cmd", ".ps1", ".vbs", ".js", ".jse", ".scr", ".com",
        ".pif", ".cpl", ".hta", ".iso", ".img", ".dll", ".reg", ".apk",
    ];
    EXTS.iter().any(|e| clean.ends_with(e))
}

fn filename_from_disposition(cd: &str) -> Option<String> {
    let low = cd.to_ascii_lowercase();
    let idx = low.find("filename=")?;
    let rest = cd[idx + 9..].trim();
    let raw = if let Some(stripped) = rest.strip_prefix('"') {
        stripped.split('"').next().unwrap_or("")
    } else {
        rest.split([';', ' ']).next().unwrap_or("")
    };
    let clean = raw.trim();
    if !clean.is_empty() && clean.len() <= 96 {
        Some(clean.to_string())
    } else {
        None
    }
}

fn filename_from_url(url: &str) -> Option<String> {
    let (_, _, _, path) = parse_http_url(url)?;
    let no_q = path.split(['?', '#']).next().unwrap_or(&path);
    let last = no_q.rsplit('/').next().unwrap_or("").trim();
    if !last.is_empty() && last.contains('.') && last.len() <= 80 {
        Some(last.to_string())
    } else {
        None
    }
}

fn format_byte_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 * 1024 {
        format!("{:.1} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    } else if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{} KB", bytes / 1024)
    } else {
        format!("{bytes} B")
    }
}

fn wide_null(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn create_ui_font(px: i32, semibold: bool, mono: bool) -> windows::Win32::Graphics::Gdi::HFONT {
    let face = if mono { "Consolas" } else { "Segoe UI" };
    let face_w = wide_null(face);
    let mut name = [0u16; 32];
    let n = face_w.len().min(31);
    name[..n].copy_from_slice(&face_w[..n]);
    unsafe {
        CreateFontW(
            -px,
            0,
            0,
            0,
            if semibold { FW_SEMIBOLD.0 } else { FW_NORMAL.0 } as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            PCWSTR(name.as_ptr()),
        )
    }
}

/// Gambar `DecodedImage` ke HDC. Zero-copy (tanpa clone) bila gambar sudah opaque (`!has_alpha`).
unsafe fn blit_bgra(hdc: HDC, img: &DecodedImage, dst: &RECT, bg_rgb: u32, aspect_fit: bool) {
    let dw = (dst.right - dst.left).max(1);
    let dh = (dst.bottom - dst.top).max(1);
    if img.w == 0 || img.h == 0 || img.bgra.len() < (img.w * img.h * 4) as usize {
        return;
    }
    let blended_buf: Option<Vec<u8>> = if img.has_alpha {
        let bg_r = (bg_rgb >> 16) & 0xFF;
        let bg_g = (bg_rgb >> 8) & 0xFF;
        let bg_b = bg_rgb & 0xFF;
        let mut comp = img.bgra.clone();
        for px in comp.as_chunks_mut::<4>().0 {
            let a = px[3] as u32;
            if a < 255 {
                let inv = 255 - a;
                px[0] = ((px[0] as u32 * a + bg_b * inv) / 255) as u8;
                px[1] = ((px[1] as u32 * a + bg_g * inv) / 255) as u8;
                px[2] = ((px[2] as u32 * a + bg_r * inv) / 255) as u8;
                px[3] = 255;
            }
        }
        Some(comp)
    } else {
        None
    };
    let pixels_ptr =
        blended_buf.as_deref().unwrap_or(&img.bgra).as_ptr() as *const core::ffi::c_void;

    let (dx, dy, dw_fit, dh_fit) = if aspect_fit {
        let src_ar = img.w as f32 / img.h as f32;
        let dst_ar = dw as f32 / dh as f32;
        let (fw, fh) = if src_ar > dst_ar {
            (dw, ((dw as f32 / src_ar).round() as i32).clamp(1, dh))
        } else {
            (((dh as f32 * src_ar).round() as i32).clamp(1, dw), dh)
        };
        let ox = dst.left + (dw - fw) / 2;
        let oy = dst.top + (dh - fh) / 2;
        let bg_br = CreateSolidBrush(colorref(bg_rgb));
        let _ = FillRect(hdc, dst, bg_br);
        let _ = DeleteObject(bg_br.into());
        (ox, oy, fw, fh)
    } else {
        (dst.left, dst.top, dw, dh)
    };

    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: img.w as i32,
            biHeight: -(img.h as i32), // top-down DIB
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let _ = SetStretchBltMode(hdc, HALFTONE);
    let _ = StretchDIBits(
        hdc,
        dx,
        dy,
        dw_fit,
        dh_fit,
        0,
        0,
        img.w as i32,
        img.h as i32,
        Some(pixels_ptr),
        &bmi,
        DIB_RGB_COLORS,
        SRCCOPY,
    );
}

pub fn build_meta_chips(
    meta: &LinkMeta,
    ctx: &PeekContext,
    sec: SecurityLevel,
    is_en: bool,
) -> Vec<String> {
    let mut chips = Vec::new();
    match meta.alert {
        PageAlert::DangerDownload => chips.push(
            if is_en {
                "! Unverified Direct Download"
            } else {
                "! Unduhan Langsung Berisiko"
            }
            .to_string(),
        ),
        PageAlert::DirectDownload => chips.push(
            if is_en {
                "Direct Download"
            } else {
                "Unduhan Langsung"
            }
            .to_string(),
        ),
        PageAlert::DeadLink(code) => chips.push(if is_en {
            format!("Dead link (HTTP {code})")
        } else {
            format!("Tautan mati (HTTP {code})")
        }),
        PageAlert::LoginRequired => chips.push(
            if is_en {
                "Login required"
            } else {
                "Perlu login"
            }
            .to_string(),
        ),
        PageAlert::Paywall => chips.push(
            if is_en {
                "Paywall / Paid"
            } else {
                "Berbayar / Paywall"
            }
            .to_string(),
        ),
        PageAlert::None => {}
    }
    if sec == SecurityLevel::Suspicious {
        chips.push(
            if is_en {
                "Caution: Suspicious URL"
            } else {
                "Waspada: URL mencurigakan"
            }
            .to_string(),
        );
    }
    if ctx.dup_tab_idx.is_some() {
        chips.push(
            if is_en {
                "Already open"
            } else {
                "Sudah terbuka"
            }
            .to_string(),
        );
    }
    if ctx.is_bookmarked {
        chips.push(if is_en { "Bookmarked" } else { "Di Bookmark" }.to_string());
    }
    if !meta.file_info.is_empty() {
        chips.push(meta.file_info.clone());
    }
    if !meta.author.is_empty() {
        chips.push(meta.author.clone());
    }
    if !meta.published.is_empty() {
        chips.push(meta.published.clone());
    }
    if meta.read_mins > 0 {
        chips.push(if is_en {
            format!("~{} min read", meta.read_mins)
        } else {
            format!("~{} mnt baca", meta.read_mins)
        });
    }
    chips
}

#[allow(clippy::too_many_arguments)]
pub fn paint_card(
    hdc: HDC,
    w: i32,
    h: i32,
    dpi: u32,
    theme_idx: usize,
    c: theme::Colors,
    is_en: bool,
    orig_url: &str,
    meta: &LinkMeta,
    ctx: &PeekContext,
    loading: bool,
    reader_expanded: bool,
    hover: PeekBtn,
) {
    if w <= 0 || h <= 0 {
        return;
    }
    let display_url = if !meta.final_url.is_empty() {
        meta.final_url.as_str()
    } else {
        orig_url
    };
    let sec = if loading {
        classify_url_security(display_url)
    } else {
        meta.security
    };
    let chips = build_meta_chips(meta, ctx, sec, is_en);
    let has_img = meta.preview_img.is_some();
    let has_reader = !meta.reader_text.trim().is_empty();
    let lay = layout_card(
        w,
        h,
        dpi,
        is_en,
        has_img,
        !chips.is_empty(),
        has_reader,
        reader_expanded,
    );
    let st = theme::style(theme_idx);
    let radius = if st.dwm_square { 0 } else { s(10, dpi) };
    let mono = st.is_terminal();

    unsafe {
        let mem = CreateCompatibleDC(Some(hdc));
        let bmp = CreateCompatibleBitmap(hdc, w, h);
        let old_bmp = SelectObject(mem, bmp.into());

        let full_r = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        };
        let bg_br = CreateSolidBrush(colorref(c.bar));
        let _ = FillRect(mem, &full_r, bg_br);
        let _ = DeleteObject(bg_br.into());

        let sep_pen = CreatePen(PS_SOLID, 1, colorref(c.border_subtle));
        let old_pen = SelectObject(mem, sep_pen.into());
        let _ = MoveToEx(mem, 1, lay.header_h, None);
        let _ = LineTo(mem, w - 1, lay.header_h);
        if let Some(br) = lay.banner_r {
            let _ = MoveToEx(mem, 1, br.bottom, None);
            let _ = LineTo(mem, w - 1, br.bottom);
        }
        let footer_y = h - s(42, dpi);
        let _ = MoveToEx(mem, 1, footer_y, None);
        let _ = LineTo(mem, w - 1, footer_y);
        SelectObject(mem, old_pen);
        let _ = DeleteObject(sep_pen.into());

        let _ = SetBkMode(mem, TRANSPARENT);
        let f_badge = create_ui_font(s(9, dpi), true, true);
        let f_dom = create_ui_font(s(12, dpi), true, mono);
        let f_title = create_ui_font(s(14, dpi), true, mono);
        let f_meta = create_ui_font(s(10, dpi), true, mono);
        let f_desc = create_ui_font(s(12, dpi), false, mono);
        let f_url = create_ui_font(s(10, dpi), false, true);
        let f_btn = create_ui_font(s(11, dpi), true, mono);

        // Logo situs (favicon asli via WIC, atau inisial host)
        let domain =
            crate::settings::host_of(display_url).unwrap_or_else(|| display_url.to_string());
        let orig_domain = crate::settings::host_of(orig_url).unwrap_or_default();
        if let Some(fav) = meta.favicon.as_ref() {
            blit_bgra(mem, fav, &lay.logo_r, c.bar, false);
        } else {
            let br = CreateSolidBrush(colorref(c.field));
            let pn = CreatePen(PS_SOLID, 1, colorref(c.border_control));
            let ob = SelectObject(mem, br.into());
            let op = SelectObject(mem, pn.into());
            let lr = if st.dwm_square { 0 } else { s(6, dpi) };
            let _ = RoundRect(
                mem,
                lay.logo_r.left,
                lay.logo_r.top,
                lay.logo_r.right,
                lay.logo_r.bottom,
                lr,
                lr,
            );
            SelectObject(mem, ob);
            SelectObject(mem, op);
            let _ = DeleteObject(br.into());
            let _ = DeleteObject(pn.into());
            let initial = domain
                .trim_start_matches("www.")
                .chars()
                .next()
                .unwrap_or('?')
                .to_ascii_uppercase()
                .to_string();
            let of = SelectObject(mem, f_badge.into());
            let _ = SetTextColor(mem, colorref(c.accent));
            let mut iw: Vec<u16> = initial.encode_utf16().collect();
            let mut ir = lay.logo_r;
            let _ = DrawTextW(
                mem,
                &mut iw,
                &mut ir,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
            SelectObject(mem, of);
        }

        // Nama situs / domain (tampilkan panah unshorten bila redirect ke domain lain)
        let redirected = !orig_domain.is_empty()
            && !domain.eq_ignore_ascii_case(&orig_domain)
            && !domain
                .trim_start_matches("www.")
                .eq_ignore_ascii_case(orig_domain.trim_start_matches("www."));
        let header_label = if redirected {
            format!("{orig_domain} → {domain}")
        } else if !meta.site_name.trim().is_empty() && !meta.site_name.eq_ignore_ascii_case(&domain)
        {
            format!("{} · {domain}", meta.site_name.trim())
        } else {
            domain.clone()
        };
        let old_font = SelectObject(mem, f_dom.into());
        let _ = SetTextColor(mem, colorref(c.text));
        let mut dom_w: Vec<u16> = header_label.encode_utf16().collect();
        let mut dom_r = lay.domain_r;
        let _ = DrawTextW(
            mem,
            &mut dom_w,
            &mut dom_r,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
        );

        // Badge keamanan (kontras WCAG AA di tema terang & gelap)
        let warn_fg = if c.is_light { 0xB45309 } else { 0xF59E0B };
        let is_danger = sec == SecurityLevel::Suspicious
            || matches!(
                meta.alert,
                PageAlert::DangerDownload | PageAlert::DeadLink(_)
            );
        let (badge_txt, badge_fill, badge_border, badge_fg) = if is_danger {
            ("! WARN", c.danger, c.danger, 0xFFFFFF)
        } else if sec == SecurityLevel::Http {
            ("HTTP", c.field, warn_fg, warn_fg)
        } else {
            ("HTTPS", c.field, c.accent, c.accent)
        };
        let br = CreateSolidBrush(colorref(badge_fill));
        let pn = CreatePen(PS_SOLID, 1, colorref(badge_border));
        let ob = SelectObject(mem, br.into());
        let op = SelectObject(mem, pn.into());
        let br_rad = if st.dwm_square { 0 } else { s(5, dpi) };
        let _ = RoundRect(
            mem,
            lay.badge_r.left,
            lay.badge_r.top,
            lay.badge_r.right,
            lay.badge_r.bottom,
            br_rad,
            br_rad,
        );
        SelectObject(mem, ob);
        SelectObject(mem, op);
        let _ = DeleteObject(br.into());
        let _ = DeleteObject(pn.into());

        SelectObject(mem, f_badge.into());
        let _ = SetTextColor(mem, colorref(badge_fg));
        let mut badge_w: Vec<u16> = badge_txt.encode_utf16().collect();
        let mut badge_tr = lay.badge_r;
        let _ = DrawTextW(
            mem,
            &mut badge_w,
            &mut badge_tr,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );

        // Banner gambar pratinjau `og:image` (aspect-fit)
        if let (Some(img), Some(ban_r)) = (meta.preview_img.as_ref(), lay.banner_r) {
            blit_bgra(mem, img, &ban_r, c.field, true);
        }

        // Judul halaman
        let title_str = if !meta.title.trim().is_empty() {
            meta.title.trim()
        } else if loading {
            if is_en {
                "Loading link details..."
            } else {
                "Memuat rincian tautan..."
            }
        } else {
            &domain
        };
        SelectObject(mem, f_title.into());
        let _ = SetTextColor(mem, colorref(c.text));
        let mut t_w: Vec<u16> = title_str.encode_utf16().collect();
        let mut t_r = lay.title_r;
        let _ = DrawTextW(
            mem,
            &mut t_w,
            &mut t_r,
            DT_LEFT | DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS | DT_NOPREFIX,
        );

        // Baris info artikel / keamanan / status lokal (hanya tampil bila ada)
        if let Some(mr) = lay.meta_line_r {
            let meta_str = chips.join(" · ");
            SelectObject(mem, f_meta.into());
            let _ = SetTextColor(mem, colorref(if is_danger { c.danger } else { c.accent }));
            let mut mw: Vec<u16> = meta_str.encode_utf16().collect();
            let mut mr_mut = mr;
            let _ = DrawTextW(
                mem,
                &mut mw,
                &mut mr_mut,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
        }

        // Deskripsi atau teks Baca Ringkas (dengan scroll roda tetikus saat mode expanded)
        let body_str = if reader_expanded && has_reader {
            meta.reader_text.trim()
        } else if !meta.desc.trim().is_empty() {
            meta.desc.trim()
        } else if loading {
            if is_en {
                "Fetching summary, logo & security check..."
            } else {
                "Mengambil ringkasan, logo & cek keamanan..."
            }
        } else if has_reader {
            meta.reader_text.trim()
        } else if is_en {
            "No page summary available."
        } else {
            "Tidak ada ringkasan halaman."
        };
        SelectObject(mem, f_desc.into());
        let _ = SetTextColor(mem, colorref(if reader_expanded { c.text } else { c.dim }));
        let mut d_w: Vec<u16> = body_str.encode_utf16().collect();
        let mut d_r = lay.desc_r;
        if reader_expanded {
            let _ = IntersectClipRect(mem, d_r.left, d_r.top, d_r.right, d_r.bottom);
            d_r.top -= ctx.read_scroll;
            d_r.bottom += s(600, dpi);
            let _ = DrawTextW(
                mem,
                &mut d_w,
                &mut d_r,
                DT_LEFT | DT_WORDBREAK | DT_NOPREFIX,
            );
            let _ = SelectClipRgn(mem, None);
        } else {
            let _ = DrawTextW(
                mem,
                &mut d_w,
                &mut d_r,
                DT_LEFT | DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
        }

        // URL ringkas
        SelectObject(mem, f_url.into());
        let _ = SetTextColor(mem, colorref(c.dim));
        let mut u_w: Vec<u16> = display_url.encode_utf16().collect();
        let mut u_r = lay.url_r;
        let _ = DrawTextW(
            mem,
            &mut u_w,
            &mut u_r,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
        );

        // Tombol aksi
        SelectObject(mem, f_btn.into());
        let primary_label = if ctx.dup_tab_idx.is_some() {
            if is_en {
                "Switch Tab"
            } else {
                "Pindah Tab"
            }
        } else if is_en {
            "Open Tab"
        } else {
            "Buka Tab"
        };
        let copy_label = if ctx.copied_feedback {
            if is_en {
                "Copied ✓"
            } else {
                "Disalin ✓"
            }
        } else if is_en {
            "Copy"
        } else {
            "Salin"
        };
        let mut buttons = vec![
            (PeekBtn::OpenTab, lay.open_tab, primary_label, true),
            (PeekBtn::SplitView, lay.split_view, "Split", false),
            (PeekBtn::BurnTab, lay.burn_tab, "Burn", false),
            (PeekBtn::CopyUrl, lay.copy_url, copy_label, false),
            (PeekBtn::Pin, lay.pin, "", false),
            (PeekBtn::Close, lay.close, "×", false),
        ];
        if let Some(rr) = lay.toggle_read {
            let lbl = if reader_expanded {
                if is_en {
                    "Less"
                } else {
                    "Ringkas"
                }
            } else if is_en {
                "Read"
            } else {
                "Baca"
            };
            buttons.push((PeekBtn::ToggleRead, rr, lbl, false));
        }

        for (kind, r, label, primary) in buttons {
            let is_hover = hover == kind;
            let (fill_rgb, border_rgb, txt_rgb) = if kind == PeekBtn::Close {
                if is_hover {
                    (c.danger, c.danger, 0xFFFFFF)
                } else {
                    (c.bar, c.bar, c.dim)
                }
            } else if kind == PeekBtn::Pin {
                if ctx.pinned {
                    (c.accent, c.accent, c.on_accent)
                } else if is_hover {
                    (c.hover, c.accent, c.text)
                } else {
                    (c.bar, c.bar, c.dim)
                }
            } else if primary || (kind == PeekBtn::ToggleRead && reader_expanded) {
                let hover_fill = theme::mix_rgb(c.accent, c.on_accent, 0.14);
                (
                    if is_hover { hover_fill } else { c.accent },
                    c.accent,
                    c.on_accent,
                )
            } else if kind == PeekBtn::BurnTab && is_hover {
                (0xEA580C, 0xEA580C, 0xFFFFFF)
            } else if is_hover {
                (c.hover, c.accent, c.text)
            } else {
                (c.field, c.border_control, c.text)
            };

            let br = CreateSolidBrush(colorref(fill_rgb));
            let pn = CreatePen(PS_SOLID, 1, colorref(border_rgb));
            let ob = SelectObject(mem, br.into());
            let op = SelectObject(mem, pn.into());
            let _ = RoundRect(mem, r.left, r.top, r.right, r.bottom, radius, radius);
            SelectObject(mem, ob);
            SelectObject(mem, op);
            let _ = DeleteObject(br.into());
            let _ = DeleteObject(pn.into());

            if kind == PeekBtn::Pin {
                // Gambar ikon paku payung (pushpin) vektor monokrom bersih.
                let cx = (r.left + r.right) / 2;
                let cy = (r.top + r.bottom) / 2;
                let pen = CreatePen(PS_SOLID, s(1, dpi).max(1), colorref(txt_rgb));
                let br_pin = CreateSolidBrush(colorref(txt_rgb));
                let op2 = SelectObject(mem, pen.into());
                let ob2 = SelectObject(mem, br_pin.into());
                if ctx.pinned {
                    // Tegak lurus tertancap (aktif)
                    let _ = RoundRect(
                        mem,
                        cx - s(3, dpi),
                        cy - s(5, dpi),
                        cx + s(4, dpi),
                        cy - s(2, dpi),
                        s(2, dpi),
                        s(2, dpi),
                    );
                    let _ = MoveToEx(mem, cx - s(4, dpi), cy, None);
                    let _ = LineTo(mem, cx + s(5, dpi), cy);
                    let _ = MoveToEx(mem, cx - s(2, dpi), cy - s(2, dpi), None);
                    let _ = LineTo(mem, cx - s(2, dpi), cy);
                    let _ = MoveToEx(mem, cx + s(2, dpi), cy - s(2, dpi), None);
                    let _ = LineTo(mem, cx + s(2, dpi), cy);
                    let _ = MoveToEx(mem, cx, cy, None);
                    let _ = LineTo(mem, cx, cy + s(6, dpi));
                } else {
                    // Miring 45° (belum tertancap)
                    let _ = MoveToEx(mem, cx, cy - s(5, dpi), None);
                    let _ = LineTo(mem, cx + s(5, dpi), cy);
                    let _ = MoveToEx(mem, cx + s(1, dpi), cy - s(4, dpi), None);
                    let _ = LineTo(mem, cx - s(2, dpi), cy - s(1, dpi));
                    let _ = MoveToEx(mem, cx + s(4, dpi), cy - s(1, dpi), None);
                    let _ = LineTo(mem, cx + s(1, dpi), cy + s(2, dpi));
                    let _ = MoveToEx(mem, cx - s(3, dpi), cy - s(2, dpi), None);
                    let _ = LineTo(mem, cx + s(2, dpi), cy + s(3, dpi));
                    let _ = MoveToEx(mem, cx - s(1, dpi), cy + s(1, dpi), None);
                    let _ = LineTo(mem, cx - s(5, dpi), cy + s(5, dpi));
                }
                SelectObject(mem, op2);
                SelectObject(mem, ob2);
                let _ = DeleteObject(pen.into());
                let _ = DeleteObject(br_pin.into());
            } else {
                let _ = SetTextColor(mem, colorref(txt_rgb));
                let mut lbl: Vec<u16> = label.encode_utf16().collect();
                let mut tr = r;
                let _ = DrawTextW(
                    mem,
                    &mut lbl,
                    &mut tr,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
            }
        }

        // Bingkai 1px mengelilingi kartu
        let frame_rgb = if is_danger { c.danger } else { c.accent };
        let frame_pen = CreatePen(PS_SOLID, 1, colorref(frame_rgb));
        let op = SelectObject(mem, frame_pen.into());
        let _ = MoveToEx(mem, 0, 0, None);
        let _ = LineTo(mem, w - 1, 0);
        let _ = LineTo(mem, w - 1, h - 1);
        let _ = LineTo(mem, 0, h - 1);
        let _ = LineTo(mem, 0, 0);
        SelectObject(mem, op);
        let _ = DeleteObject(frame_pen.into());

        SelectObject(mem, old_font);
        let _ = DeleteObject(f_badge.into());
        let _ = DeleteObject(f_dom.into());
        let _ = DeleteObject(f_title.into());
        let _ = DeleteObject(f_meta.into());
        let _ = DeleteObject(f_desc.into());
        let _ = DeleteObject(f_url.into());
        let _ = DeleteObject(f_btn.into());

        let _ = BitBlt(hdc, 0, 0, w, h, Some(mem), 0, 0, SRCCOPY);
        SelectObject(mem, old_bmp);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
    }
}

pub fn parse_http_url(url: &str) -> Option<(bool, String, u16, String)> {
    let trimmed = url.trim();
    let (scheme_raw, rest) = trimmed.split_once("://")?;
    let secure = if scheme_raw.eq_ignore_ascii_case("https") {
        true
    } else if scheme_raw.eq_ignore_ascii_case("http") {
        false
    } else {
        return None;
    };
    let rest = rest.split('#').next().unwrap_or(rest);
    let (authority, path) = match rest.find(['/', '?']) {
        Some(idx) => {
            if rest.as_bytes()[idx] == b'?' {
                (&rest[..idx], format!("/{}", &rest[idx..]))
            } else {
                (&rest[..idx], rest[idx..].to_string())
            }
        }
        None => (rest, "/".to_string()),
    };
    let authority = authority.rsplit('@').next().unwrap_or(authority);
    if authority.is_empty() {
        return None;
    }
    let default_port = if secure { 443 } else { 80 };
    let (host, port) = if authority.starts_with('[') {
        let end_br = authority.find(']')?;
        let h = &authority[..=end_br];
        let port = authority[end_br + 1..]
            .strip_prefix(':')
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(default_port);
        (h, port)
    } else if let Some((h, p)) = authority.rsplit_once(':') {
        if let Ok(pn) = p.parse::<u16>() {
            (h, pn)
        } else {
            (authority, default_port)
        }
    } else {
        (authority, default_port)
    };
    if host.is_empty() {
        return None;
    }
    Some((secure, host.to_string(), port, path))
}

pub fn resolve_relative_url(base_url: &str, href: &str) -> Option<String> {
    let raw = href.trim();
    if raw.is_empty()
        || raw.len() > 2048
        || raw.starts_with("data:")
        || raw.starts_with("javascript:")
    {
        return None;
    }
    if raw.len() >= 7
        && (raw[..7].eq_ignore_ascii_case("http://")
            || (raw.len() >= 8 && raw[..8].eq_ignore_ascii_case("https://")))
    {
        return Some(raw.to_string());
    }
    let (secure, host, port, path) = parse_http_url(base_url)?;
    let scheme = if secure { "https" } else { "http" };
    if let Some(rest) = raw.strip_prefix("//") {
        return Some(format!("{scheme}://{rest}"));
    }
    let default_port = if secure { 443 } else { 80 };
    let origin = if port == default_port {
        format!("{scheme}://{host}")
    } else {
        format!("{scheme}://{host}:{port}")
    };
    if raw.starts_with('/') {
        Some(format!("{origin}{raw}"))
    } else {
        // Buang `?query` sebelum mencari direktori dasar agar `/` di query tidak merusak path.
        let path_only = path.split('?').next().unwrap_or("/");
        let dir = match path_only.rfind('/') {
            Some(i) => &path_only[..=i],
            None => "/",
        };
        Some(format!("{origin}{dir}{raw}"))
    }
}

fn decode_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '&' {
            out.push(ch);
            continue;
        }
        let mut ent = String::new();
        let mut closed = false;
        while let Some(&c) = chars.peek() {
            if c == ';' {
                chars.next();
                closed = true;
                break;
            }
            if ent.len() >= 10 || c.is_whitespace() || c == '&' {
                break;
            }
            ent.push(c);
            chars.next();
        }
        if !closed {
            out.push('&');
            out.push_str(&ent);
            continue;
        }
        match ent.as_str() {
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "quot" => out.push('"'),
            "apos" | "#39" | "#x27" => out.push('\''),
            "nbsp" => out.push(' '),
            "mdash" => out.push('—'),
            "ndash" => out.push('–'),
            "hellip" => out.push('…'),
            "rsquo" => out.push('’'),
            "lsquo" => out.push('‘'),
            "rdquo" => out.push('”'),
            "ldquo" => out.push('“'),
            "copy" => out.push('©'),
            "middot" => out.push('·'),
            "bull" => out.push('•'),
            s if s.starts_with("#x") || s.starts_with("#X") => {
                if let Some(c) = u32::from_str_radix(&s[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
                {
                    out.push(c);
                }
            }
            s if s.starts_with('#') => {
                if let Some(c) = s[1..].parse::<u32>().ok().and_then(char::from_u32) {
                    out.push(c);
                }
            }
            _ => {
                out.push('&');
                out.push_str(&ent);
                out.push(';');
            }
        }
    }
    collapse_ws(&out)
}

fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_ws = true;
    for ch in s.chars() {
        if ch.is_whitespace() || ch.is_control() {
            if !prev_ws {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    out.trim().to_string()
}

/// Cari indeks penutup `>` suatu tag HTML dengan menghormati tanda kutip `"`/`'`.
fn find_tag_end(html: &str, start: usize) -> Option<usize> {
    let bytes = html.as_bytes();
    let mut quote: u8 = 0;
    let mut i = start;
    while i < bytes.len() {
        let b = bytes[i];
        if quote != 0 {
            if b == quote {
                quote = 0;
            }
        } else if b == b'"' || b == b'\'' {
            quote = b;
        } else if b == b'>' {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn strip_tags_and_noise(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    decode_html_entities(&out)
}

/// Bersihkan blok `<script>`, `<style>`, `<noscript>`, dan komentar `<!-- ... -->` sebelum ekstrak `<p>`.
fn strip_non_content_blocks(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len());
    let mut pos = 0usize;
    while pos < html.len() {
        let rest = &lower[pos..];
        let next_comment = rest.find("<!--");
        let next_script = rest.find("<script");
        let next_style = rest.find("<style");
        let next_noscript = rest.find("<noscript");
        let best = [
            next_comment.map(|i| (i, "-->")),
            next_script.map(|i| (i, "</script>")),
            next_style.map(|i| (i, "</style>")),
            next_noscript.map(|i| (i, "</noscript>")),
        ]
        .into_iter()
        .flatten()
        .min_by_key(|(i, _)| *i);

        let Some((rel, end_marker)) = best else {
            out.push_str(&html[pos..]);
            break;
        };
        out.push_str(&html[pos..pos + rel]);
        let after = pos + rel + 4;
        if let Some(end_rel) = lower.get(after..).and_then(|s| s.find(end_marker)) {
            pos = after + end_rel + end_marker.len();
        } else {
            break;
        }
    }
    out
}

/// Ekstrak beberapa paragraf `<p>` bermakna untuk mode Baca Ringkas (0 WebView2).
fn extract_reader_paragraphs(html: &str) -> (String, u8) {
    let cleaned = strip_non_content_blocks(html);
    let lower = cleaned.to_ascii_lowercase();
    let start_body = lower.find("<body").unwrap_or(0);
    let mut pos = start_body;
    let mut paras: Vec<String> = Vec::new();
    let mut total_words = 0usize;

    while let Some(rel) = lower[pos..].find("<p") {
        let p_start = pos + rel;
        let next_b = lower.as_bytes().get(p_start + 2).copied().unwrap_or(b' ');
        if !matches!(next_b, b'>' | b' ' | b'\t' | b'\r' | b'\n') {
            pos = p_start + 2;
            continue;
        }
        let Some(gt) = find_tag_end(&cleaned, p_start) else {
            break;
        };
        let body_start = gt + 1;
        let Some(p_end_rel) = lower[body_start..].find("</p>") else {
            break;
        };
        let clean = strip_tags_and_noise(&cleaned[body_start..body_start + p_end_rel]);
        let wc = clean.split_whitespace().count();
        if clean.len() >= 40 && wc >= 7 {
            total_words += wc;
            if paras.len() < 6 {
                paras.push(clean);
            }
        }
        pos = body_start + p_end_rel + 4;
        if paras.len() >= 6 && total_words >= 450 {
            break;
        }
    }
    let text: String = paras.join("\n\n").chars().take(1600).collect();
    let read_mins = if total_words >= 120 {
        total_words.div_ceil(200).min(30) as u8
    } else {
        0
    };
    (text, read_mins)
}

/// Format tanggal ISO `YYYY-MM-DD` secara aman (bebas panic UTF-8).
pub fn format_iso_date(raw: &str) -> String {
    let b = raw.trim().as_bytes();
    if b.len() >= 10
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
    {
        return String::from_utf8_lossy(&b[..10]).into_owned();
    }
    String::new()
}

fn extract_attr_ci(tag: &str, attr: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let needle = format!("{attr}=");
    let mut pos = 0;
    while let Some(rel) = lower[pos..].find(&needle) {
        let idx = pos + rel;
        let boundary_ok = idx == 0
            || lower.as_bytes()[idx - 1].is_ascii_whitespace()
            || lower.as_bytes()[idx - 1] == b'<';
        if boundary_ok {
            let val_start = idx + needle.len();
            let rest = tag[val_start..].trim_start();
            if let Some(q) = rest.chars().next() {
                if q == '"' || q == '\'' {
                    let inner = &rest[1..];
                    if let Some(end) = inner.find(q) {
                        return Some(decode_html_entities(&inner[..end]));
                    }
                } else {
                    let end = rest
                        .find(|c: char| c.is_whitespace() || c == '>')
                        .unwrap_or(rest.len());
                    return Some(decode_html_entities(&rest[..end]));
                }
            }
        }
        pos = idx + needle.len();
    }
    None
}

/// Ekstrak metadata halaman + canonical URL + deteksi paywall + paragraf Baca Ringkas.
pub fn extract_html_meta(html: &str, base_url: &str) -> LinkMeta {
    let lower = html.to_ascii_lowercase();
    let mut title = String::new();
    let mut og_title = String::new();
    let mut desc = String::new();
    let mut og_desc = String::new();
    let mut site_name = String::new();
    let mut author = String::new();
    let mut published = String::new();
    let mut og_image_url = String::new();
    let mut favicon_url = String::new();
    let mut canonical_url = String::new();

    if let Some(t_start) = lower.find("<title") {
        if let Some(gt) = find_tag_end(html, t_start) {
            let body_start = gt + 1;
            if let Some(t_end) = lower[body_start..].find("</title>") {
                title = decode_html_entities(&html[body_start..body_start + t_end]);
            }
        }
    }

    let mut pos = 0;
    while let Some(rel) = lower[pos..].find("<meta") {
        let start = pos + rel;
        let Some(end) = find_tag_end(html, start) else {
            break;
        };
        let tag = &html[start..=end];
        let name = extract_attr_ci(tag, "name")
            .or_else(|| extract_attr_ci(tag, "property"))
            .unwrap_or_default()
            .to_ascii_lowercase();
        if let Some(content) = extract_attr_ci(tag, "content") {
            if !content.is_empty() {
                match name.as_str() {
                    "og:title" | "twitter:title" if og_title.is_empty() => og_title = content,
                    "og:description" | "twitter:description" if og_desc.is_empty() => {
                        og_desc = content;
                    }
                    "description" if desc.is_empty() => desc = content,
                    "og:site_name" | "application-name" if site_name.is_empty() => {
                        site_name = content;
                    }
                    "author" | "article:author" | "dc.creator" if author.is_empty() => {
                        if !content.starts_with("http") {
                            author = content;
                        }
                    }
                    "article:published_time" | "date" | "pubdate" | "dc.date"
                        if published.is_empty() =>
                    {
                        published = format_iso_date(&content);
                    }
                    "og:image" | "twitter:image" | "og:image:secure_url"
                        if og_image_url.is_empty() =>
                    {
                        if let Some(u) = resolve_relative_url(base_url, &content) {
                            og_image_url = u;
                        }
                    }
                    _ => {}
                }
            }
        }
        pos = end + 1;
    }

    pos = 0;
    while let Some(rel) = lower[pos..].find("<link") {
        let start = pos + rel;
        let Some(end) = find_tag_end(html, start) else {
            break;
        };
        let tag = &html[start..=end];
        let rel_attr = extract_attr_ci(tag, "rel")
            .unwrap_or_default()
            .to_ascii_lowercase();
        if rel_attr.contains("icon") {
            if let Some(href) = extract_attr_ci(tag, "href") {
                if !href.to_ascii_lowercase().ends_with(".svg") && favicon_url.is_empty() {
                    if let Some(u) = resolve_relative_url(base_url, &href) {
                        favicon_url = u;
                    }
                }
            }
        } else if rel_attr == "canonical" && canonical_url.is_empty() {
            if let Some(href) = extract_attr_ci(tag, "href") {
                if let Some(u) = resolve_relative_url(base_url, &href) {
                    if let Some((_, chost, _, _)) = parse_http_url(&u) {
                        if !is_private_or_local_host(&chost) {
                            canonical_url = u;
                        }
                    }
                }
            }
        }
        pos = end + 1;
    }
    if favicon_url.is_empty() {
        if let Some(u) = resolve_relative_url(base_url, "/favicon.ico") {
            favicon_url = u;
        }
    }

    let is_paywall = lower.contains("\"isaccessibleforfree\":false")
        || lower.contains("\"isaccessibleforfree\": false");
    let alert = if is_paywall {
        PageAlert::Paywall
    } else {
        PageAlert::None
    };

    let (reader_text, read_mins) = extract_reader_paragraphs(html);
    let final_title = if !og_title.is_empty() {
        og_title
    } else {
        title
    };
    let final_desc = if !og_desc.is_empty() { og_desc } else { desc };
    LinkMeta {
        final_url: base_url.to_string(),
        canonical_url,
        title: final_title.chars().take(160).collect(),
        desc: final_desc.chars().take(260).collect(),
        site_name: site_name.chars().take(48).collect(),
        author: author.chars().take(40).collect(),
        published,
        read_mins,
        reader_text,
        file_info: String::new(),
        security: classify_url_security(base_url),
        alert,
        og_image_url,
        favicon_url,
        favicon: None,
        preview_img: None,
    }
}

struct HttpFetch {
    status: u32,
    content_type: String,
    content_length: Option<u64>,
    content_disposition: String,
    final_url: String,
    body: Vec<u8>,
}

/// Ambil bytes lewat WinHTTP dengan:
/// - manual redirect maks 5 hop (validasi anti-SSRF IP privat di SETIAP hop!),
/// - `WINHTTP_DISABLE_COOKIES` & `WINHTTP_AUTOLOGON_SECURITY_LEVEL_HIGH`,
/// - `WINHTTP_OPTION_DECOMPRESSION` (gzip/deflate otomatis).
fn fetch_bytes_winhttp(
    start_url: &str,
    max_bytes: usize,
    timeout_ms: i32,
    seq: u64,
    block_trackers: bool,
) -> Option<HttpFetch> {
    let mut cur_url = start_url.to_string();
    let ua_w = wide_null("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Launara/2.3");
    let verb_w = wide_null("GET");

    for _hop in 0..5 {
        if ACTIVE_PEEK_SEQ.load(Ordering::Relaxed) != seq {
            return None;
        }
        let (secure, host, port, path) = parse_http_url(&cur_url)?;
        if is_private_or_local_host(&host) {
            return None;
        }
        if block_trackers && crate::settings::should_block_resource(&cur_url, &cur_url, true, &[]) {
            return None;
        }

        let host_w = wide_null(&host);
        let path_w = wide_null(&path);

        unsafe {
            let session = WinHttpOpen(
                PCWSTR(ua_w.as_ptr()),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            );
            if session.is_null() {
                return None;
            }
            let _ = WinHttpSetTimeouts(session, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
            let decomp: u32 = WINHTTP_DECOMPRESSION_FLAG_GZIP | WINHTTP_DECOMPRESSION_FLAG_DEFLATE;
            let _ = WinHttpSetOption(
                Some(session),
                WINHTTP_OPTION_DECOMPRESSION,
                Some(&decomp.to_ne_bytes()),
            );

            let connect = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), port, 0);
            if connect.is_null() {
                let _ = WinHttpCloseHandle(session);
                return None;
            }
            let flags = if secure {
                WINHTTP_FLAG_SECURE
            } else {
                windows::Win32::Networking::WinHttp::WINHTTP_OPEN_REQUEST_FLAGS(0)
            };
            let req = WinHttpOpenRequest(
                connect,
                PCWSTR(verb_w.as_ptr()),
                PCWSTR(path_w.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                flags,
            );
            if req.is_null() {
                let _ = WinHttpCloseHandle(connect);
                let _ = WinHttpCloseHandle(session);
                return None;
            }

            // Matikan auto-redirect (validasi manual tiap hop), cookies, & autologon NTLM.
            let redir_never: u32 = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
            let _ = WinHttpSetOption(
                Some(req),
                WINHTTP_OPTION_REDIRECT_POLICY,
                Some(&redir_never.to_ne_bytes()),
            );
            let no_cookies: u32 = WINHTTP_DISABLE_COOKIES;
            let _ = WinHttpSetOption(
                Some(req),
                WINHTTP_OPTION_DISABLE_FEATURE,
                Some(&no_cookies.to_ne_bytes()),
            );
            let autologon_hi: u32 = WINHTTP_AUTOLOGON_SECURITY_LEVEL_HIGH;
            let _ = WinHttpSetOption(
                Some(req),
                WINHTTP_OPTION_AUTOLOGON_POLICY,
                Some(&autologon_hi.to_ne_bytes()),
            );

            let hdrs = wide_null("Accept: text/html,image/*,*/*;q=0.5\r\n");
            let _ = WinHttpAddRequestHeaders(req, &hdrs[..hdrs.len() - 1], WINHTTP_ADDREQ_FLAG_ADD);

            let ok = WinHttpSendRequest(req, None, None, 0, 0, 0).is_ok()
                && WinHttpReceiveResponse(req, std::ptr::null_mut()).is_ok();
            if !ok {
                let _ = WinHttpCloseHandle(req);
                let _ = WinHttpCloseHandle(connect);
                let _ = WinHttpCloseHandle(session);
                return None;
            }

            let mut status: u32 = 0;
            let mut slen = std::mem::size_of::<u32>() as u32;
            let _ = WinHttpQueryHeaders(
                req,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(),
                Some(&mut status as *mut u32 as *mut core::ffi::c_void),
                &mut slen,
                std::ptr::null_mut(),
            );

            // Tangani redirect 301/302/303/307/308 secara manual dengan validasi anti-SSRF.
            if matches!(status, 301 | 302 | 303 | 307 | 308) {
                let mut loc_buf = [0u16; 1024];
                let mut loc_len = (loc_buf.len() * 2) as u32;
                let loc = if WinHttpQueryHeaders(
                    req,
                    WINHTTP_QUERY_LOCATION,
                    PCWSTR::null(),
                    Some(loc_buf.as_mut_ptr() as *mut core::ffi::c_void),
                    &mut loc_len,
                    std::ptr::null_mut(),
                )
                .is_ok()
                {
                    String::from_utf16_lossy(&loc_buf[..(loc_len as usize / 2)])
                        .trim_end_matches('\0')
                        .to_string()
                } else {
                    String::new()
                };
                let _ = WinHttpCloseHandle(req);
                let _ = WinHttpCloseHandle(connect);
                let _ = WinHttpCloseHandle(session);
                let next = resolve_relative_url(&cur_url, &loc)?;
                cur_url = next;
                continue;
            }

            let mut ct_buf = [0u16; 128];
            let mut ct_len = (ct_buf.len() * 2) as u32;
            let content_type = if WinHttpQueryHeaders(
                req,
                WINHTTP_QUERY_CONTENT_TYPE,
                PCWSTR::null(),
                Some(ct_buf.as_mut_ptr() as *mut core::ffi::c_void),
                &mut ct_len,
                std::ptr::null_mut(),
            )
            .is_ok()
            {
                String::from_utf16_lossy(&ct_buf[..(ct_len as usize / 2)])
                    .trim_end_matches('\0')
                    .to_ascii_lowercase()
            } else {
                String::new()
            };

            let mut cd_buf = [0u16; 256];
            let mut cd_len = (cd_buf.len() * 2) as u32;
            let content_disposition = if WinHttpQueryHeaders(
                req,
                WINHTTP_QUERY_CONTENT_DISPOSITION,
                PCWSTR::null(),
                Some(cd_buf.as_mut_ptr() as *mut core::ffi::c_void),
                &mut cd_len,
                std::ptr::null_mut(),
            )
            .is_ok()
            {
                String::from_utf16_lossy(&cd_buf[..(cd_len as usize / 2)])
                    .trim_end_matches('\0')
                    .to_ascii_lowercase()
            } else {
                String::new()
            };

            let mut cl_buf = [0u16; 32];
            let mut cl_len = (cl_buf.len() * 2) as u32;
            let content_length = if WinHttpQueryHeaders(
                req,
                WINHTTP_QUERY_CONTENT_LENGTH,
                PCWSTR::null(),
                Some(cl_buf.as_mut_ptr() as *mut core::ffi::c_void),
                &mut cl_len,
                std::ptr::null_mut(),
            )
            .is_ok()
            {
                String::from_utf16_lossy(&cl_buf[..(cl_len as usize / 2)])
                    .trim_end_matches('\0')
                    .trim()
                    .parse::<u64>()
                    .ok()
            } else {
                None
            };

            let is_non_html_file = !content_type.is_empty()
                && !content_type.contains("text/html")
                && !content_type.contains("xhtml")
                && !content_type.starts_with("image/");
            let read_cap = if content_type.starts_with("image/") {
                max_bytes.max(320 * 1024)
            } else {
                max_bytes
            };
            let mut body = Vec::with_capacity(read_cap.min(16384));
            if !is_non_html_file && !content_disposition.contains("attachment") {
                while body.len() < read_cap {
                    if ACTIVE_PEEK_SEQ.load(Ordering::Relaxed) != seq {
                        break;
                    }
                    let mut avail = 0u32;
                    if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 {
                        break;
                    }
                    let want = (avail as usize).min(read_cap - body.len());
                    let mut chunk = vec![0u8; want];
                    let mut read = 0u32;
                    if WinHttpReadData(
                        req,
                        chunk.as_mut_ptr() as *mut core::ffi::c_void,
                        want as u32,
                        &mut read,
                    )
                    .is_err()
                        || read == 0
                    {
                        break;
                    }
                    body.extend_from_slice(&chunk[..read as usize]);
                }
            }
            let _ = WinHttpCloseHandle(req);
            let _ = WinHttpCloseHandle(connect);
            let _ = WinHttpCloseHandle(session);
            return Some(HttpFetch {
                status,
                content_type,
                content_length,
                content_disposition,
                final_url: cur_url,
                body,
            });
        }
    }
    None
}

/// Decode gambar (PNG, ICO, JPEG, GIF, WebP, BMP) via WIC ke buffer 32bpp BGRA terskala.
fn decode_image_wic(bytes: &[u8], max_w: u32, max_h: u32) -> Option<DecodedImage> {
    if bytes.is_empty() {
        return None;
    }
    unsafe {
        let wic: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let stream = wic.CreateStream().ok()?;
        stream.InitializeFromMemory(bytes).ok()?;
        let decoder = wic
            .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
            .ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let mut ow = 0u32;
        let mut oh = 0u32;
        frame.GetSize(&mut ow, &mut oh).ok()?;
        if ow == 0 || oh == 0 {
            return None;
        }
        let scale = (max_w as f32 / ow as f32)
            .min(max_h as f32 / oh as f32)
            .min(1.0);
        let tw = ((ow as f32 * scale).round() as u32).max(1);
        let th = ((oh as f32 * scale).round() as u32).max(1);

        let converter = wic.CreateFormatConverter().ok()?;
        if tw != ow || th != oh {
            let scaler = wic.CreateBitmapScaler().ok()?;
            scaler
                .Initialize(&frame, tw, th, WICBitmapInterpolationModeFant)
                .ok()?;
            converter
                .Initialize(
                    &scaler,
                    &GUID_WICPixelFormat32bppBGRA,
                    WICBitmapDitherTypeNone,
                    None,
                    0.0,
                    WICBitmapPaletteTypeMedianCut,
                )
                .ok()?;
        } else {
            converter
                .Initialize(
                    &frame,
                    &GUID_WICPixelFormat32bppBGRA,
                    WICBitmapDitherTypeNone,
                    None,
                    0.0,
                    WICBitmapPaletteTypeMedianCut,
                )
                .ok()?;
        }
        let stride = tw * 4;
        let mut bgra = vec![0u8; (stride * th) as usize];
        converter
            .CopyPixels(std::ptr::null(), stride, &mut bgra)
            .ok()?;
        let has_alpha = bgra.as_chunks::<4>().0.iter().any(|px| px[3] < 255);
        Some(DecodedImage {
            w: tw,
            h: th,
            has_alpha,
            bgra,
        })
    }
}

/// Ambil rincian tautan lengkap di background thread (anti-SSRF, unshorten, keamanan,
/// dead link/login/paywall, jebakan unduhan berbahaya, favicon, og:image, & Baca Ringkas).
pub fn fetch_link_meta(url: &str, is_en: bool, seq: u64, block_trackers: bool) -> LinkMeta {
    let Some((_, host, _, _)) = parse_http_url(url) else {
        return LinkMeta::default();
    };
    if is_private_or_local_host(&host) {
        return LinkMeta {
            final_url: url.to_string(),
            security: SecurityLevel::Suspicious,
            desc: if is_en {
                "Local/private network links are not pre-fetched.".to_string()
            } else {
                "Tautan jaringan lokal/privat tidak diambil otomatis.".to_string()
            },
            ..Default::default()
        };
    }

    let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };

    let mut meta = match fetch_bytes_winhttp(url, 64 * 1024, 2_800, seq, block_trackers) {
        None => LinkMeta {
            final_url: url.to_string(),
            security: classify_url_security(url),
            desc: if is_en {
                "Could not reach site preview.".to_string()
            } else {
                "Pratinjau situs tidak dapat dijangkau.".to_string()
            },
            ..Default::default()
        },
        Some(resp) => {
            let final_url = resp.final_url.clone();
            let sec = classify_url_security(&final_url);
            let is_attachment = resp.content_disposition.contains("attachment");
            let danger_dl = is_dangerous_download_ext(&final_url)
                || is_dangerous_download_ext(&resp.content_disposition)
                || (is_attachment && resp.content_type.contains("octet-stream"));

            if is_attachment
                || (!resp.content_type.is_empty()
                    && !resp.content_type.contains("text/html")
                    && !resp.content_type.contains("xhtml"))
            {
                let mime = resp
                    .content_type
                    .split(';')
                    .next()
                    .unwrap_or(&resp.content_type);
                let size_str = resp
                    .content_length
                    .map(|n| format!(" · {}", format_byte_size(n)))
                    .unwrap_or_default();
                let fname = filename_from_disposition(&resp.content_disposition)
                    .or_else(|| filename_from_url(url))
                    .or_else(|| filename_from_url(&final_url))
                    .unwrap_or_else(|| crate::settings::host_of(&final_url).unwrap_or(host));
                // Hanya eskalasi ke DangerDownload bila unduhan eksekusi juga tidak terenkripsi (HTTP) atau host mencurigakan.
                let is_risky_dl = danger_dl && sec != SecurityLevel::Https;
                let mut m = LinkMeta {
                    final_url: final_url.clone(),
                    title: fname,
                    file_info: format!("{mime}{size_str}"),
                    desc: if is_risky_dl {
                        if is_en {
                            format!("Warning: Unsecured executable download ({mime}{size_str}).")
                        } else {
                            format!(
                                "Peringatan: Unduhan berkas eksekusi tidak terenkripsi ({mime}{size_str})."
                            )
                        }
                    } else {
                        format!(
                            "{} ({mime}{size_str})",
                            if is_en {
                                "Clicking this link downloads the file"
                            } else {
                                "Mengklik tautan ini akan mengunduh berkas"
                            }
                        )
                    },
                    security: sec,
                    alert: if is_risky_dl {
                        PageAlert::DangerDownload
                    } else if danger_dl || is_attachment {
                        PageAlert::DirectDownload
                    } else {
                        PageAlert::None
                    },
                    ..Default::default()
                };
                if resp.content_type.starts_with("image/")
                    && !resp.content_type.contains("svg")
                    && ACTIVE_PEEK_SEQ.load(Ordering::Relaxed) == seq
                {
                    m.preview_img = decode_image_wic(&resp.body, 400, 220);
                }
                m
            } else {
                let html = String::from_utf8_lossy(&resp.body);
                let mut m = extract_html_meta(&html, &final_url);
                m.final_url = final_url.clone();
                m.security = sec;
                let lower_final = final_url.to_ascii_lowercase();
                if matches!(resp.status, 404 | 410) || resp.status >= 500 {
                    m.alert = PageAlert::DeadLink(resp.status);
                } else if resp.status == 402 {
                    m.alert = PageAlert::Paywall;
                } else if matches!(resp.status, 401 | 403)
                    || lower_final.contains("/login")
                    || lower_final.contains("/signin")
                {
                    m.alert = PageAlert::LoginRequired;
                }
                if m.desc.is_empty() && resp.status >= 400 {
                    m.desc = format!("HTTP {}", resp.status);
                }
                m
            }
        }
    };

    if ACTIVE_PEEK_SEQ.load(Ordering::Relaxed) == seq && !meta.favicon_url.is_empty() {
        if let Some(resp) =
            fetch_bytes_winhttp(&meta.favicon_url, 64 * 1024, 1_800, seq, block_trackers)
        {
            if (200..300).contains(&resp.status)
                && !resp.content_type.contains("html")
                && !resp.content_type.contains("svg")
                && ACTIVE_PEEK_SEQ.load(Ordering::Relaxed) == seq
            {
                meta.favicon = decode_image_wic(&resp.body, 36, 36);
            }
        }
    }

    if ACTIVE_PEEK_SEQ.load(Ordering::Relaxed) == seq
        && meta.preview_img.is_none()
        && !meta.og_image_url.is_empty()
    {
        if let Some(resp) =
            fetch_bytes_winhttp(&meta.og_image_url, 320 * 1024, 2_200, seq, block_trackers)
        {
            if (200..300).contains(&resp.status)
                && !resp.content_type.contains("html")
                && !resp.content_type.contains("svg")
                && ACTIVE_PEEK_SEQ.load(Ordering::Relaxed) == seq
            {
                meta.preview_img = decode_image_wic(&resp.body, 440, 220);
            }
        }
    }

    if com_ok {
        unsafe {
            CoUninitialize();
        }
    }
    meta
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_buttons_do_not_overlap_and_hit_test_matches() {
        for (has_img, has_chips, has_reader, expanded) in [
            (false, false, false, false),
            (true, true, true, false),
            (true, true, true, true),
        ] {
            let (w, h) = card_size(96, has_img, expanded);
            let lay = layout_card(w, h, 96, false, has_img, has_chips, has_reader, expanded);
            assert!(lay.open_tab.right < lay.split_view.left);
            assert!(lay.split_view.right < lay.burn_tab.left);
            assert!(lay.burn_tab.right < lay.copy_url.left);
            assert!(lay.pin.right < lay.close.left);
            assert!(lay.title_r.bottom <= lay.url_r.top);
            assert_eq!(
                hit_test_card(&lay, lay.open_tab.left + 4, lay.open_tab.top + 4),
                PeekBtn::OpenTab
            );
            assert_eq!(
                hit_test_card(&lay, lay.burn_tab.left + 4, lay.burn_tab.top + 4),
                PeekBtn::BurnTab
            );
            assert_eq!(
                hit_test_card(&lay, lay.pin.left + 4, lay.pin.top + 4),
                PeekBtn::Pin
            );
            assert_eq!(
                hit_test_card(&lay, lay.close.left + 4, lay.close.top + 4),
                PeekBtn::Close
            );
            if let Some(rr) = lay.toggle_read {
                assert!(lay.copy_url.right < rr.left);
                assert_eq!(
                    hit_test_card(&lay, rr.left + 4, rr.top + 4),
                    PeekBtn::ToggleRead
                );
            }
        }
    }

    #[test]
    fn security_ssrf_and_url_edge_cases() {
        assert!(is_private_or_local_host("localhost"));
        assert!(is_private_or_local_host("127.0.0.1"));
        assert!(is_private_or_local_host("192.168.1.1"));
        assert!(is_private_or_local_host("10.0.0.5"));
        assert!(is_private_or_local_host("169.254.169.254"));
        assert!(is_private_or_local_host("::1"));
        assert!(!is_private_or_local_host("github.com"));

        // Query `?email=a@b.com` tanpa `/` tidak boleh kena false positive Suspicious!
        assert_eq!(
            classify_url_security("https://example.com?email=a@b.com"),
            SecurityLevel::Https
        );
        assert_eq!(
            classify_url_security("HTTPS://GITHUB.COM/Lau-Studio"),
            SecurityLevel::Https
        );
        assert_eq!(
            classify_url_security("http://example.com/news"),
            SecurityLevel::Http
        );
        assert_eq!(
            classify_url_security("https://xn--pple-43d.com/login"),
            SecurityLevel::Suspicious
        );
        assert_eq!(
            classify_url_security("https://google.com@evil.test/phish"),
            SecurityLevel::Suspicious
        );
        assert_eq!(
            classify_url_security("https://45.12.34.56/login"),
            SecurityLevel::Suspicious
        );
        // UTF-8 non-ASCII date tidak boleh panic!
        assert_eq!(format_iso_date("2026年12月30日"), "");
        assert_eq!(format_iso_date("abcd-ef-gh"), "");
        assert_eq!(format_iso_date("2026-12-30T10:00:00Z"), "2026-12-30");
        // resolve_relative_url tidak boleh rusak oleh `/` di query string!
        assert_eq!(
            resolve_relative_url("https://a.com/post?ref=https://x.com/b", "img.png").as_deref(),
            Some("https://a.com/img.png")
        );
    }

    #[test]
    fn extract_html_meta_handles_canonical_paywall_and_quoted_gt() {
        let html = r#"<html><head>
            <title>Rust &amp; Direct2D &rsquo;26</title>
            <meta name="author" content="Raka">
            <meta property="article:published_time" content="2026-12-30T10:00:00Z">
            <meta property="og:description" content="A > B fast clean preview">
            <link rel="canonical" href="https://docs.example.com/clean">
            <script type="application/ld+json">{"isAccessibleForFree":false}</script>
        </head><body>
            <script>var x = "<p>Noise inside script tag should be ignored completely here</p>";</script>
            <p>Launara adalah browser ringan berbahasa Rust yang merender antarmuka native Direct2D dengan penggunaan memori sangat rendah.</p>
        </body></html>"#;
        let m = extract_html_meta(html, "https://docs.example.com/guide?utm_source=x");
        assert_eq!(m.title, "Rust & Direct2D ’26");
        assert_eq!(m.desc, "A > B fast clean preview");
        assert_eq!(m.canonical_url, "https://docs.example.com/clean");
        assert_eq!(m.alert, PageAlert::Paywall);
        assert!(m.reader_text.contains("Launara adalah browser ringan"));
        assert!(!m.reader_text.contains("Noise inside script"));
    }
}
