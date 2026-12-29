//! Launara Setup — installer & uninstaller single-file native Windows (Lau Studio).
//!
//! Tampilan frameless Direct2D/DirectWrite dengan langit malam piksel,
//! bulan dither, siluet kota, logo resmi AL3 Roda Orbit, toggle bahasa
//! Indonesia/English, dan pemasangan 1-klik tanpa Admin / Inno Setup.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};

use windows::core::{w, Interface, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN,
    D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Factory, ID2D1HwndRenderTarget, ID2D1StrokeStyle,
    D2D1_ANTIALIAS_MODE_ALIASED, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ARC_SEGMENT,
    D2D1_ARC_SIZE_LARGE, D2D1_CAP_STYLE_ROUND, D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_ELLIPSE,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_LINE_JOIN_ROUND,
    D2D1_PRESENT_OPTIONS_NONE, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
    D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES, D2D1_SWEEP_DIRECTION_CLOCKWISE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT};
use windows::Win32::Storage::FileSystem::{
    MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE,
    KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwareness, PROCESS_PER_MONITOR_DPI_AWARE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::Shell::{
    IShellLinkW, SHBrowseForFolderW, SHGetPathFromIDListW, ShellExecuteW, ShellLink,
    BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS, BROWSEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, KillTimer, LoadCursorW, LoadIconW, MessageBoxW,
    PostMessageW, PostQuitMessage, RegisterClassW, SendMessageW, SetCursor, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TranslateMessage, GWLP_USERDATA, HTCAPTION,
    IDC_ARROW, IDC_HAND, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO,
    MSG, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOZORDER, SW_SHOW, WINDOW_EX_STYLE, WM_APP,
    WM_CLOSE, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_NCLBUTTONDOWN, WM_PAINT, WM_SETCURSOR, WM_TIMER, WNDCLASSW, WS_CLIPCHILDREN, WS_POPUP,
    WS_VISIBLE,
};

const EMBEDDED_EXE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/embedded_launara.exe"));
const EMBEDDED_WV2_DLL: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/embedded_webview2loader.dll"));
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_INSTALL_DONE: u32 = WM_APP + 1;
const TIMER_ANIM: usize = 1;

static INSTALL_RESULT: std::sync::Mutex<Option<Result<PathBuf, String>>> =
    std::sync::Mutex::new(None);

const LOGICAL_W: i32 = 640;
const LOGICAL_H: i32 = 472;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    None,
    LangEn,
    LangId,
    WebView2Badge,
    Close,
    ChangeDir,
    ToggleDesktop,
    ToggleDefault,
    ToggleLaunch,
    PrimaryBtn,
    SecondaryBtn,
    UninstallLink,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Installed,
    Installing,
    Done,
}

struct SetupState {
    hwnd: HWND,
    dpi: u32,
    w: i32,
    h: i32,
    en: bool,
    target_dir: PathBuf,
    webview2_ver: Option<String>,
    desktop_shortcut: bool,
    set_default_browser: bool,
    launch_after: bool,
    phase: Phase,
    hover: Hit,
    tick: u32,
    progress: f32,
    error_msg: Option<String>,
    d2d: ID2D1Factory,
    stroke_round: Option<ID2D1StrokeStyle>,
    rt: Option<ID2D1HwndRenderTarget>,
    fmt_title: IDWriteTextFormat,
    fmt_sub: IDWriteTextFormat,
    fmt_btn: IDWriteTextFormat,
    fmt_small: IDWriteTextFormat,
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn col(rgb: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: ((rgb >> 16) & 0xff) as f32 / 255.0,
        g: ((rgb >> 8) & 0xff) as f32 / 255.0,
        b: (rgb & 0xff) as f32 / 255.0,
        a,
    }
}

fn rf(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: l,
        top: t,
        right: r,
        bottom: b,
    }
}

fn rr(l: f32, t: f32, r: f32, b: f32, rad: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: rf(l, t, r, b),
        radiusX: rad,
        radiusY: rad,
    }
}

fn pt<T>(x: f32, y: f32) -> T {
    unsafe { std::mem::transmute_copy(&[x, y]) }
}

fn in_rect(r: D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn install_dir() -> Result<PathBuf, String> {
    let local = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| "Variabel LOCALAPPDATA tidak ditemukan.".to_string())?;
    Ok(PathBuf::from(local).join("Programs").join("Launara"))
}

fn start_menu_lnk() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| {
        PathBuf::from(a)
            .join("Microsoft\\Windows\\Start Menu\\Programs")
            .join("Launara.lnk")
    })
}

fn desktop_lnk() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("Desktop").join("Launara.lnk"))
}

fn is_installed(dir: &Path) -> bool {
    dir.join("launara.exe").exists()
}

/// Cek keberadaan Microsoft Edge WebView2 Runtime dari registry Windows.
fn detect_webview2_runtime() -> Option<String> {
    let subkeys = [
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
        (
            HKEY_CURRENT_USER,
            r"Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
    ];
    for (root, sub) in subkeys {
        let sub_w = to_wide(sub);
        let mut hkey = HKEY::default();
        unsafe {
            if RegOpenKeyExW(root, PCWSTR(sub_w.as_ptr()), Some(0), KEY_READ, &mut hkey).0 != 0 {
                continue;
            }
            let val_name = to_wide("pv");
            let mut buf = vec![0u16; 128];
            let mut cb = (buf.len() * 2) as u32;
            let ok = RegQueryValueExW(
                hkey,
                PCWSTR(val_name.as_ptr()),
                None,
                None,
                Some(buf.as_mut_ptr() as *mut u8),
                Some(&mut cb),
            )
            .0 == 0;
            let _ = RegCloseKey(hkey);
            if ok && cb >= 2 {
                let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                let ver = String::from_utf16_lossy(&buf[..len]).trim().to_string();
                if !ver.is_empty() && ver != "0.0.0.0" {
                    return Some(ver);
                }
            }
        }
    }
    None
}

/// Baca lokasi instalasi yang tersimpan di registry (bila pengguna pernah memilih folder khusus).
fn saved_install_dir() -> Option<PathBuf> {
    let sub_w = to_wide(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Launara");
    let mut hkey = HKEY::default();
    unsafe {
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(sub_w.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
        .0 != 0
        {
            return None;
        }
        let val_name = to_wide("InstallLocation");
        let mut buf = vec![0u16; 520];
        let mut cb = (buf.len() * 2) as u32;
        let ok = RegQueryValueExW(
            hkey,
            PCWSTR(val_name.as_ptr()),
            None,
            None,
            Some(buf.as_mut_ptr() as *mut u8),
            Some(&mut cb),
        )
        .0 == 0;
        let _ = RegCloseKey(hkey);
        if ok && cb >= 2 {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let s = String::from_utf16_lossy(&buf[..len]).trim().to_string();
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
    }
    None
}

/// Dialog pilih folder instalasi native Windows (`SHBrowseForFolderW`).
fn browse_install_dir(owner: HWND, en: bool) -> Option<PathBuf> {
    let title = to_wide(if en {
        "Choose installation folder for Launara"
    } else {
        "Pilih folder instalasi Launara"
    });
    let bi = BROWSEINFOW {
        hwndOwner: owner,
        lpszTitle: PCWSTR(title.as_ptr()),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
        ..Default::default()
    };
    unsafe {
        let pidl = SHBrowseForFolderW(&bi);
        if pidl.is_null() {
            return None;
        }
        let mut path_buf = [0u16; 260];
        let ok = SHGetPathFromIDListW(pidl, &mut path_buf).as_bool();
        windows::Win32::System::Com::CoTaskMemFree(Some(pidl as *const core::ffi::c_void));
        if !ok {
            return None;
        }
        let len = path_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(path_buf.len());
        let picked = PathBuf::from(String::from_utf16_lossy(&path_buf[..len]));
        let is_launara = picked
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.eq_ignore_ascii_case("Launara"))
            .unwrap_or(false);
        Some(if is_launara {
            picked
        } else {
            picked.join("Launara")
        })
    }
}

fn open_shell_uri(uri: &str) {
    let w = to_wide(uri);
    unsafe {
        let _ = ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        );
    }
}

fn reg_set_sz(subkey: &str, name: Option<&str>, value: &str) -> Result<(), String> {
    let sub_w = to_wide(subkey);
    let mut hkey = HKEY::default();
    unsafe {
        let rc = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(sub_w.as_ptr()),
            Some(0),
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        );
        if rc.0 != 0 {
            return Err(format!("RegCreateKeyExW gagal ({subkey}): {}", rc.0));
        }
        let name_w = name.map(to_wide);
        let name_ptr = name_w
            .as_ref()
            .map(|v| PCWSTR(v.as_ptr()))
            .unwrap_or(PCWSTR::null());
        let val_w = to_wide(value);
        let bytes = std::slice::from_raw_parts(val_w.as_ptr() as *const u8, val_w.len() * 2);
        let rc2 = RegSetValueExW(hkey, name_ptr, Some(0), REG_SZ, Some(bytes));
        let _ = RegCloseKey(hkey);
        if rc2.0 != 0 {
            return Err(format!("RegSetValueExW gagal ({subkey}): {}", rc2.0));
        }
    }
    Ok(())
}

fn reg_set_dword(subkey: &str, name: &str, value: u32) -> Result<(), String> {
    let sub_w = to_wide(subkey);
    let mut hkey = HKEY::default();
    unsafe {
        let rc = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(sub_w.as_ptr()),
            Some(0),
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        );
        if rc.0 != 0 {
            return Err(format!("RegCreateKeyExW gagal ({subkey}): {}", rc.0));
        }
        let name_w = to_wide(name);
        let bytes = value.to_le_bytes();
        let rc2 = RegSetValueExW(
            hkey,
            PCWSTR(name_w.as_ptr()),
            Some(0),
            REG_DWORD,
            Some(&bytes),
        );
        let _ = RegCloseKey(hkey);
        if rc2.0 != 0 {
            return Err(format!("RegSetValueExW gagal ({subkey}): {}", rc2.0));
        }
    }
    Ok(())
}

fn create_shortcut(lnk_path: &Path, target: &Path, workdir: &Path) -> Result<(), String> {
    if let Some(parent) = lnk_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("IShellLinkW gagal: {e:?}"))?;
        let target_w = to_wide(&target.to_string_lossy());
        let dir_w = to_wide(&workdir.to_string_lossy());
        let desc_w = to_wide("Launara - Browser desktop native Windows dari Lau Studio");
        link.SetPath(PCWSTR(target_w.as_ptr()))
            .map_err(|e| format!("SetPath gagal: {e:?}"))?;
        link.SetWorkingDirectory(PCWSTR(dir_w.as_ptr()))
            .map_err(|e| format!("SetWorkingDirectory gagal: {e:?}"))?;
        link.SetDescription(PCWSTR(desc_w.as_ptr()))
            .map_err(|e| format!("SetDescription gagal: {e:?}"))?;
        link.SetIconLocation(PCWSTR(target_w.as_ptr()), 0)
            .map_err(|e| format!("SetIconLocation gagal: {e:?}"))?;
        let pf: IPersistFile = link
            .cast()
            .map_err(|e| format!("IPersistFile gagal: {e:?}"))?;
        let lnk_w = to_wide(&lnk_path.to_string_lossy());
        pf.Save(PCWSTR(lnk_w.as_ptr()), true)
            .map_err(|e| format!("Simpan pintasan gagal: {e:?}"))?;
    }
    Ok(())
}

fn register_windows(exe_path: &Path, uninst_path: &Path, dir: &Path) -> Result<(), String> {
    let exe = exe_path.to_string_lossy();
    let icon = format!("{exe},0");
    let open_cmd = format!("\"{exe}\" \"%1\"");
    let uninst_cmd = format!("\"{}\" --uninstall", uninst_path.to_string_lossy());

    let base = r"Software\Clients\StartMenuInternet\Launara";
    reg_set_sz(base, None, "Launara")?;
    reg_set_sz(
        &format!(r"{base}\Capabilities"),
        Some("ApplicationName"),
        "Launara",
    )?;
    reg_set_sz(
        &format!(r"{base}\Capabilities"),
        Some("ApplicationDescription"),
        "Browser desktop native Windows dari Lau Studio.",
    )?;
    reg_set_sz(
        &format!(r"{base}\Capabilities"),
        Some("ApplicationIcon"),
        &icon,
    )?;
    reg_set_sz(
        &format!(r"{base}\Capabilities\URLAssociations"),
        Some("http"),
        "LaunaraURL",
    )?;
    reg_set_sz(
        &format!(r"{base}\Capabilities\URLAssociations"),
        Some("https"),
        "LaunaraURL",
    )?;
    reg_set_sz(
        &format!(r"{base}\Capabilities\FileAssociations"),
        Some(".html"),
        "LaunaraHTML",
    )?;
    reg_set_sz(
        &format!(r"{base}\Capabilities\FileAssociations"),
        Some(".htm"),
        "LaunaraHTML",
    )?;
    reg_set_sz(&format!(r"{base}\DefaultIcon"), None, &icon)?;
    reg_set_sz(&format!(r"{base}\shell\open\command"), None, &open_cmd)?;

    for (prog, desc) in [
        ("LaunaraURL", "Launara URL"),
        ("LaunaraHTML", "Launara HTML Document"),
    ] {
        let cls = format!(r"Software\Classes\{prog}");
        reg_set_sz(&cls, None, desc)?;
        reg_set_sz(&format!(r"{cls}\DefaultIcon"), None, &icon)?;
        reg_set_sz(&format!(r"{cls}\shell\open\command"), None, &open_cmd)?;
    }
    reg_set_sz(
        r"Software\RegisteredApplications",
        Some("Launara"),
        r"Software\Clients\StartMenuInternet\Launara\Capabilities",
    )?;

    let uninst = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Launara";
    let quiet_uninst_cmd = format!("\"{}\" --uninstall --silent", uninst_path.to_string_lossy());
    let est_kb = ((std::fs::metadata(exe_path).map(|m| m.len()).unwrap_or(0)
        + std::fs::metadata(uninst_path).map(|m| m.len()).unwrap_or(0))
        / 1024)
        .max(1) as u32;
    reg_set_sz(uninst, Some("DisplayName"), "Launara")?;
    reg_set_sz(uninst, Some("DisplayVersion"), APP_VERSION)?;
    reg_set_sz(uninst, Some("Publisher"), "Lau Studio")?;
    reg_set_sz(uninst, Some("DisplayIcon"), &icon)?;
    reg_set_sz(uninst, Some("InstallLocation"), &dir.to_string_lossy())?;
    reg_set_sz(uninst, Some("UninstallString"), &uninst_cmd)?;
    reg_set_sz(uninst, Some("QuietUninstallString"), &quiet_uninst_cmd)?;
    reg_set_dword(uninst, "EstimatedSize", est_kb)?;
    reg_set_dword(uninst, "NoModify", 1)?;
    reg_set_dword(uninst, "NoRepair", 1)?;
    Ok(())
}

/// Tulis berkas secara atomik lewat berkas sementara `.new` lalu `MoveFileExW`
/// agar binary tidak pernah rusak/setengah-tulis bila proses terganggu.
fn atomic_replace_bytes(dst: &Path, data: &[u8]) -> Result<(), String> {
    let tmp = PathBuf::from(format!("{}.new", dst.display()));
    std::fs::write(&tmp, data).map_err(|e| format!("Gagal menulis berkas sementara: {e}"))?;
    let src_w = to_wide(&tmp.to_string_lossy());
    let dst_w = to_wide(&dst.to_string_lossy());
    let ok = unsafe {
        MoveFileExW(
            PCWSTR(src_w.as_ptr()),
            PCWSTR(dst_w.as_ptr()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if let Err(e) = ok {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!(
            "Tutup jendela Launara yang sedang aktif terlebih dahulu ({e})"
        ));
    }
    Ok(())
}

fn atomic_copy_exe(src: &Path, dst: &Path) -> Result<(), String> {
    let data = std::fs::read(src).map_err(|e| format!("Gagal membaca {}: {e}", src.display()))?;
    atomic_replace_bytes(dst, &data)
}

fn do_install(dir: &Path, make_desktop: bool) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("Gagal membuat folder: {e}"))?;
    let exe_dst = dir.join("launara.exe");

    if EMBEDDED_EXE.len() > 2 && &EMBEDDED_EXE[..2] == b"MZ" {
        atomic_replace_bytes(&exe_dst, EMBEDDED_EXE)?;
    } else if let Ok(cur) = std::env::current_exe() {
        let sibling = cur.with_file_name("launara.exe");
        if sibling.exists() {
            atomic_copy_exe(&sibling, &exe_dst)?;
        } else {
            return Err("Payload launara.exe tidak ditemukan.".to_string());
        }
    }

    let dll_dst = dir.join("WebView2Loader.dll");
    if EMBEDDED_WV2_DLL.len() > 2 && &EMBEDDED_WV2_DLL[..2] == b"MZ" {
        atomic_replace_bytes(&dll_dst, EMBEDDED_WV2_DLL)?;
    } else if let Ok(cur) = std::env::current_exe() {
        let sibling_dll = cur.with_file_name("WebView2Loader.dll");
        if sibling_dll.exists() {
            let _ = atomic_copy_exe(&sibling_dll, &dll_dst);
        }
    }

    let uninst_dst = dir.join("launara-uninstall.exe");
    if let Ok(cur) = std::env::current_exe() {
        if cur != uninst_dst {
            let _ = atomic_copy_exe(&cur, &uninst_dst);
        }
    }

    if let Some(lnk) = start_menu_lnk() {
        create_shortcut(&lnk, &exe_dst, dir)?;
    }
    if make_desktop {
        if let Some(lnk) = desktop_lnk() {
            let _ = create_shortcut(&lnk, &exe_dst, dir);
        }
    }

    register_windows(&exe_dst, &uninst_dst, dir)?;
    Ok(exe_dst)
}

fn do_uninstall(custom_dir: Option<&Path>) {
    let target = custom_dir
        .map(|p| p.to_path_buf())
        .or_else(saved_install_dir)
        .or_else(|| install_dir().ok());
    if let Some(lnk) = start_menu_lnk() {
        let _ = std::fs::remove_file(lnk);
    }
    if let Some(lnk) = desktop_lnk() {
        let _ = std::fs::remove_file(lnk);
    }
    unsafe {
        for sub in [
            r"Software\Clients\StartMenuInternet\Launara",
            r"Software\Classes\LaunaraURL",
            r"Software\Classes\LaunaraHTML",
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Launara",
        ] {
            let w = to_wide(sub);
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(w.as_ptr()));
        }
        let reg_apps = to_wide(r"Software\RegisteredApplications");
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(reg_apps.as_ptr()),
            Some(0),
            KEY_SET_VALUE,
            &mut hkey,
        )
        .0 == 0
        {
            let name = to_wide("Launara");
            let _ = RegDeleteValueW(hkey, PCWSTR(name.as_ptr()));
            let _ = RegCloseKey(hkey);
        }
    }
    if let Some(dir) = target {
        let _ = std::fs::remove_file(dir.join("launara.exe"));
        let _ = std::fs::remove_file(dir.join("launara.exe.new"));
        let _ = std::fs::remove_file(dir.join("WebView2Loader.dll"));
        let _ = std::fs::remove_file(dir.join("WebView2Loader.dll.new"));
        let _ = std::fs::remove_file(dir.join("launara-uninstall.exe.new"));
        let _ = std::fs::remove_file(dir.join("LICENSE"));
        let _ = std::fs::remove_file(dir.join("README.md"));
        let uninst = dir.join("launara-uninstall.exe");
        if std::fs::remove_file(&uninst).is_err() && uninst.exists() {
            // Self-delete tertunda agar launara-uninstall.exe & folder instalasi
            // bersih tuntas tepat setelah proses uninstaller keluar.
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let raw_cmd = format!(
                "/C \"ping 127.0.0.1 -n 2 >NUL & del /F /Q \"{}\" & rmdir \"{}\"\"",
                uninst.to_string_lossy(),
                dir.to_string_lossy()
            );
            let _ = std::process::Command::new("cmd.exe")
                .raw_arg(raw_cmd)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        } else {
            let _ = std::fs::remove_dir(&dir);
        }
    }
}

fn show_msg(
    parent: Option<HWND>,
    title: &str,
    text: &str,
    flags: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE,
) -> i32 {
    let t = to_wide(title);
    let b = to_wide(text);
    unsafe { MessageBoxW(parent, PCWSTR(b.as_ptr()), PCWSTR(t.as_ptr()), flags).0 }
}

struct SetupRects {
    lang_en: D2D_RECT_F,
    lang_id: D2D_RECT_F,
    wv2_badge: D2D_RECT_F,
    close: D2D_RECT_F,
    dir_box: D2D_RECT_F,
    change_dir: D2D_RECT_F,
    opt_desktop: D2D_RECT_F,
    opt_default: D2D_RECT_F,
    opt_launch: D2D_RECT_F,
    primary: D2D_RECT_F,
    secondary: D2D_RECT_F,
    uninst: D2D_RECT_F,
}

impl SetupState {
    fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0
    }

    fn rects(&self) -> SetupRects {
        let w = self.w as f32 / self.scale();
        let h = self.h as f32 / self.scale();
        let lang_en = rf(14.0, 14.0, 78.0, 40.0);
        let lang_id = rf(84.0, 14.0, 162.0, 40.0);
        let close = rf(w - 42.0, 14.0, w - 14.0, 42.0);
        let wv2_badge = rf(close.left - 168.0, 14.0, close.left - 10.0, 40.0);

        let dir_box = rf(56.0, 260.0, w - 56.0, 290.0);
        let change_dir = rf(
            dir_box.right - 78.0,
            dir_box.top + 3.0,
            dir_box.right - 4.0,
            dir_box.bottom - 3.0,
        );

        let opt_y = 300.0;
        let opt_h = 28.0;
        let opt_gap = 8.0;
        let opt_w = (w - 112.0 - opt_gap * 2.0) / 3.0;
        let opt_desktop = rf(56.0, opt_y, 56.0 + opt_w, opt_y + opt_h);
        let opt_default = rf(
            opt_desktop.right + opt_gap,
            opt_y,
            opt_desktop.right + opt_gap + opt_w,
            opt_y + opt_h,
        );
        let opt_launch = rf(
            opt_default.right + opt_gap,
            opt_y,
            opt_default.right + opt_gap + opt_w,
            opt_y + opt_h,
        );

        let btn_w = 178.0;
        let btn_h = 42.0;
        let gap = 12.0;
        let bx0 = (w - (btn_w * 2.0 + gap)) / 2.0;
        let by = h - 106.0;
        let primary = rf(bx0, by, bx0 + btn_w, by + btn_h);
        let secondary = rf(bx0 + btn_w + gap, by, bx0 + btn_w * 2.0 + gap, by + btn_h);
        let uninst = rf(
            w / 2.0 - 76.0,
            by + btn_h + 10.0,
            w / 2.0 + 76.0,
            by + btn_h + 30.0,
        );
        SetupRects {
            lang_en,
            lang_id,
            wv2_badge,
            close,
            dir_box,
            change_dir,
            opt_desktop,
            opt_default,
            opt_launch,
            primary,
            secondary,
            uninst,
        }
    }

    fn hit_test(&self, px: i32, py: i32) -> Hit {
        let x = px as f32 / self.scale();
        let y = py as f32 / self.scale();
        let r = self.rects();
        if in_rect(r.close, x, y) {
            return Hit::Close;
        }
        if in_rect(r.lang_en, x, y) {
            return Hit::LangEn;
        }
        if in_rect(r.lang_id, x, y) {
            return Hit::LangId;
        }
        if self.webview2_ver.is_none() && in_rect(r.wv2_badge, x, y) {
            return Hit::WebView2Badge;
        }
        if self.phase != Phase::Installing {
            if in_rect(r.change_dir, x, y) {
                return Hit::ChangeDir;
            }
            if in_rect(r.opt_desktop, x, y) {
                return Hit::ToggleDesktop;
            }
            if in_rect(r.opt_default, x, y) {
                return Hit::ToggleDefault;
            }
            if in_rect(r.opt_launch, x, y) {
                return Hit::ToggleLaunch;
            }
            if in_rect(r.primary, x, y) {
                return Hit::PrimaryBtn;
            }
            if in_rect(r.secondary, x, y) {
                return Hit::SecondaryBtn;
            }
            if self.phase != Phase::Ready && in_rect(r.uninst, x, y) {
                return Hit::UninstallLink;
            }
        }
        Hit::None
    }

    fn ensure_rt(&mut self) -> Option<ID2D1HwndRenderTarget> {
        if let Some(rt) = &self.rt {
            return Some(rt.clone());
        }
        let props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: self.dpi as f32,
            dpiY: self.dpi as f32,
            ..Default::default()
        };
        let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd: self.hwnd,
            pixelSize: D2D_SIZE_U {
                width: self.w.max(1) as u32,
                height: self.h.max(1) as u32,
            },
            presentOptions: D2D1_PRESENT_OPTIONS_NONE,
        };
        let rt = unsafe { self.d2d.CreateHwndRenderTarget(&props, &hwnd_props).ok()? };
        self.rt = Some(rt.clone());
        Some(rt)
    }

    fn draw_text(
        &self,
        rt: &ID2D1HwndRenderTarget,
        fmt: &IDWriteTextFormat,
        text: &str,
        rect: D2D_RECT_F,
        color: D2D1_COLOR_F,
    ) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            if let Ok(brush) = rt.CreateSolidColorBrush(&color, None) {
                rt.DrawText(
                    &wide,
                    fmt,
                    &rect,
                    &brush,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                    windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
                );
            }
        }
    }

    fn draw_logo(&self, rt: &ID2D1HwndRenderTarget, cx: f32, cy: f32, side: f32) {
        // Logo resmi Launara AL3 · Roda Orbit varian standar >= 25 px
        // (`launara-symbol-white.svg` / `launara-app-icon.svg`, LAUNARA-AI-BRAND-BRIEF.md §6.2 & §6.5):
        // - Monokrom murni #FFFFFF di atas tile #000000, stroke 7
        // - Busur luar r=76 (-35° sapu 325° CW ke -70°)
        // - Busur dalam terbuka r=54 (120° sapu 330° CW ke 90°)
        // - 4 jari-jari ortogonal 18..50, hub r=12, satelit kanan atas (+66, -58) r=8
        let u = side / 180.0;
        let stroke = (7.0 * u).max(1.4);
        unsafe {
            let Ok(white) = rt.CreateSolidColorBrush(&col(0xFFFFFF, 1.0), None) else {
                return;
            };
            let draw_arc = |r: f32, start_deg: f32, sweep_deg: f32| {
                let a0 = start_deg.to_radians();
                let a1 = (start_deg + sweep_deg).to_radians();
                if let Ok(geo) = self.d2d.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx + r * a0.cos(), cy + r * a0.sin()),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddArc(&D2D1_ARC_SEGMENT {
                            point: pt(cx + r * a1.cos(), cy + r * a1.sin()),
                            size: D2D_SIZE_F {
                                width: r,
                                height: r,
                            },
                            rotationAngle: 0.0,
                            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                            arcSize: D2D1_ARC_SIZE_LARGE,
                        });
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        if sink.Close().is_ok() {
                            rt.DrawGeometry(&geo, &white, stroke, self.stroke_round.as_ref());
                        }
                    }
                }
            };
            // 1. Busur luar r=76 & busur dalam terbuka r=54.
            draw_arc(76.0 * u, -35.0, 325.0);
            draw_arc(54.0 * u, 120.0, 330.0);
            // 2. Empat jari-jari ortogonal (+): 18..50.
            let (r_near, r_far) = (18.0 * u, 50.0 * u);
            for (x1, y1, x2, y2) in [
                (cx, cy - r_far, cx, cy - r_near),
                (cx, cy + r_near, cx, cy + r_far),
                (cx - r_far, cy, cx - r_near, cy),
                (cx + r_near, cy, cx + r_far, cy),
            ] {
                rt.DrawLine(
                    pt(x1, y1),
                    pt(x2, y2),
                    &white,
                    stroke,
                    self.stroke_round.as_ref(),
                );
            }
            // 3. Hub tengah r=12.
            rt.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: 12.0 * u,
                    radiusY: 12.0 * u,
                },
                &white,
                stroke,
                self.stroke_round.as_ref(),
            );
            // 4. Node satelit di kanan atas (+66, -58), r=8.
            rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx + 66.0 * u, cy - 58.0 * u),
                    radiusX: (8.0 * u).max(1.4),
                    radiusY: (8.0 * u).max(1.4),
                },
                &white,
            );
        }
    }

    fn paint(&mut self) {
        let Some(rt) = self.ensure_rt() else {
            return;
        };
        let w = self.w as f32 / self.scale();
        let h = self.h as f32 / self.scale();
        let rc = self.rects();
        let (lang_en, lang_id, close, primary, secondary, uninst) = (
            rc.lang_en,
            rc.lang_id,
            rc.close,
            rc.primary,
            rc.secondary,
            rc.uninst,
        );

        unsafe {
            rt.BeginDraw();
            rt.Clear(Some(&col(0x14101B, 1.0)));

            // --- Langit malam piksel (deterministik, tajam tanpa blur) ---
            rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);

            // 1. Bintang piksel berkelip halus
            if let (Ok(b_hi), Ok(b_mid), Ok(b_lo)) = (
                rt.CreateSolidColorBrush(&col(0xF7F1E8, 0.85), None),
                rt.CreateSolidColorBrush(&col(0xB8AEBE, 0.45), None),
                rt.CreateSolidColorBrush(&col(0x7A7088, 0.26), None),
            ) {
                for i in 0..170u32 {
                    let hx = (i.wrapping_mul(2654435761) ^ (i << 7)) % 640;
                    let hy = (i.wrapping_mul(1597334677) ^ (i >> 3)) % 390;
                    let sz = if i % 9 == 0 { 3.0 } else { 2.0 };
                    let phase = (self.tick / 3 + i) % 12;
                    let brush = if phase == 0 {
                        &b_hi
                    } else if i % 3 == 0 {
                        &b_mid
                    } else {
                        &b_lo
                    };
                    rt.FillRectangle(
                        &rf(hx as f32, hy as f32, hx as f32 + sz, hy as f32 + sz),
                        brush,
                    );
                }
            }

            // 2. Bulan piksel dengan halo dither di kanan atas
            let mx = w - 150.0;
            let my = 104.0;
            if let (Ok(b_halo), Ok(b_moon)) = (
                rt.CreateSolidColorBrush(&col(0xD8D0DC, 0.22), None),
                rt.CreateSolidColorBrush(&col(0xA9A1B2, 0.92), None),
            ) {
                let mut dy = -56i32;
                while dy <= 56 {
                    let mut dx = -56i32;
                    while dx <= 56 {
                        let d2 = dx * dx + dy * dy;
                        if d2 <= 36 * 36 {
                            let x = mx + dx as f32;
                            let y = my + dy as f32;
                            rt.FillRectangle(&rf(x, y, x + 4.0, y + 4.0), &b_moon);
                        } else if d2 <= 54 * 54 && ((dx / 4 + dy / 4) & 1) == 0 {
                            let x = mx + dx as f32;
                            let y = my + dy as f32;
                            rt.FillRectangle(&rf(x, y, x + 3.0, y + 3.0), &b_halo);
                        }
                        dx += 4;
                    }
                    dy += 4;
                }
            }

            // 3. Bukit dither + siluet kota malam di bagian bawah
            if let (Ok(b_hill), Ok(b_city), Ok(b_dith)) = (
                rt.CreateSolidColorBrush(&col(0x1D1726, 0.96), None),
                rt.CreateSolidColorBrush(&col(0x100C16, 1.0), None),
                rt.CreateSolidColorBrush(&col(0x30273D, 0.55), None),
            ) {
                let mut x = 0i32;
                while x < w as i32 {
                    let xf = x as f32;
                    let wave = ((xf * 0.014).sin() * 18.0 + (xf * 0.031).cos() * 8.0) as i32;
                    let hill_y = (h as i32 - 148 + wave) as f32;
                    rt.FillRectangle(&rf(xf, hill_y, xf + 4.0, h), &b_hill);
                    // Pita dither di punggung bukit
                    if ((x / 4) & 1) == 0 {
                        rt.FillRectangle(&rf(xf, hill_y - 4.0, xf + 4.0, hill_y), &b_dith);
                    }
                    x += 4;
                }
                // Siluet gedung kota
                let buildings: [(f32, f32, f32); 16] = [
                    (0.0, 42.0, 86.0),
                    (46.0, 28.0, 118.0),
                    (78.0, 34.0, 94.0),
                    (118.0, 52.0, 76.0),
                    (174.0, 26.0, 106.0),
                    (206.0, 44.0, 82.0),
                    (256.0, 38.0, 92.0),
                    (300.0, 48.0, 74.0),
                    (356.0, 34.0, 98.0),
                    (396.0, 46.0, 80.0),
                    (448.0, 30.0, 114.0),
                    (484.0, 50.0, 88.0),
                    (540.0, 36.0, 102.0),
                    (580.0, 32.0, 84.0),
                    (614.0, 30.0, 96.0),
                    (150.0, 20.0, 90.0),
                ];
                for (bx, bw, bh) in buildings {
                    rt.FillRectangle(&rf(bx, h - bh, bx + bw, h), &b_city);
                }
            }

            // --- Elemen UI halus (Per-Primitive AA) ---
            rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);

            // Tombol bahasa (kiri atas, monokrom murni #FFFFFF / #000000)
            for (r, label, active, hhit) in [
                (lang_en, "English", self.en, Hit::LangEn),
                (lang_id, "Indonesia", !self.en, Hit::LangId),
            ] {
                let bg = if active {
                    col(0xFFFFFF, 1.0)
                } else if self.hover == hhit {
                    col(0x2E2E32, 0.92)
                } else {
                    col(0x1E1E22, 0.85)
                };
                let fg = if active {
                    col(0x000000, 1.0)
                } else {
                    col(0xE0E0E4, 1.0)
                };
                if let Ok(b) = rt.CreateSolidColorBrush(&bg, None) {
                    rt.FillRoundedRectangle(&rr(r.left, r.top, r.right, r.bottom, 6.0), &b);
                }
                self.draw_text(&rt, &self.fmt_small, label, r, fg);
            }

            // Badge status Microsoft Edge WebView2 Runtime (kanan atas sebelum tombol ×)
            {
                let (bg, fg, lbl) = if self.webview2_ver.is_some() {
                    (
                        col(0x163322, 0.88),
                        col(0x4ADE80, 1.0),
                        "WebView2 Runtime ✓",
                    )
                } else {
                    (
                        if self.hover == Hit::WebView2Badge {
                            col(0x523110, 0.95)
                        } else {
                            col(0x3D250C, 0.90)
                        },
                        col(0xFBBF24, 1.0),
                        if self.en {
                            "WebView2 missing · Get"
                        } else {
                            "WebView2 belum ada · Unduh"
                        },
                    )
                };
                if let Ok(b) = rt.CreateSolidColorBrush(&bg, None) {
                    rt.FillRoundedRectangle(
                        &rr(
                            rc.wv2_badge.left,
                            rc.wv2_badge.top,
                            rc.wv2_badge.right,
                            rc.wv2_badge.bottom,
                            6.0,
                        ),
                        &b,
                    );
                }
                self.draw_text(&rt, &self.fmt_small, lbl, rc.wv2_badge, fg);
            }

            // Tombol tutup '×' (kanan atas)
            let close_bg = if self.hover == Hit::Close {
                col(0x3A3A40, 0.95)
            } else {
                col(0x1E1E22, 0.85)
            };
            if let Ok(b) = rt.CreateSolidColorBrush(&close_bg, None) {
                rt.FillRoundedRectangle(
                    &rr(close.left, close.top, close.right, close.bottom, 6.0),
                    &b,
                );
            }
            if let Ok(xb) = rt.CreateSolidColorBrush(&col(0xFFFFFF, 0.92), None) {
                let cx = (close.left + close.right) / 2.0;
                let cy = (close.top + close.bottom) / 2.0;
                rt.DrawLine(
                    pt(cx - 4.5, cy - 4.5),
                    pt(cx + 4.5, cy + 4.5),
                    &xb,
                    1.4,
                    None,
                );
                rt.DrawLine(
                    pt(cx + 4.5, cy - 4.5),
                    pt(cx - 4.5, cy + 4.5),
                    &xb,
                    1.4,
                    None,
                );
            }

            // Kotak ikon Launara di tengah atas (launara-app-icon.svg: #000000 + simbol #FFFFFF)
            let icon_box = rr(w / 2.0 - 40.0, 68.0, w / 2.0 + 40.0, 148.0, 18.0);
            if let (Ok(bg), Ok(bd)) = (
                rt.CreateSolidColorBrush(&col(0x000000, 1.0), None),
                rt.CreateSolidColorBrush(&col(0xFFFFFF, 0.16), None),
            ) {
                rt.FillRoundedRectangle(&icon_box, &bg);
                rt.DrawRoundedRectangle(&icon_box, &bd, 1.0, None);
            }
            self.draw_logo(&rt, w / 2.0, 108.0, 56.0);

            // Judul & subjudul
            let (title, sub) = match (self.phase, self.en) {
                (Phase::Installing, false) => (
                    "Memasang Launara...",
                    format!("Menyalin berkas & mendaftarkan pintasan · v{APP_VERSION}"),
                ),
                (Phase::Installing, true) => (
                    "Installing Launara...",
                    format!("Copying files & registering shortcuts · v{APP_VERSION}"),
                ),
                (Phase::Installed, false) => (
                    "Launara sudah terpasang",
                    format!("Versi {APP_VERSION}, sama dengan installer ini"),
                ),
                (Phase::Installed, true) => (
                    "Launara is already installed",
                    format!("Version {APP_VERSION}, the same as this installer"),
                ),
                (Phase::Done, false) => (
                    "Launara siap dipakai",
                    format!("Berhasil dipasang · Versi {APP_VERSION}"),
                ),
                (Phase::Done, true) => (
                    "Launara is ready",
                    format!("Installed successfully · Version {APP_VERSION}"),
                ),
                (Phase::Ready, false) => (
                    "Pasang Launara",
                    format!("Versi {APP_VERSION} · Browser desktop native dari Lau Studio"),
                ),
                (Phase::Ready, true) => (
                    "Install Launara",
                    format!("Version {APP_VERSION} · Native desktop browser by Lau Studio"),
                ),
            };
            self.draw_text(
                &rt,
                &self.fmt_title,
                title,
                rf(32.0, 186.0, w - 32.0, 226.0),
                col(0xFFFFFF, 1.0),
            );
            let sub_text = self.error_msg.as_deref().unwrap_or(&sub);
            let sub_col = if self.error_msg.is_some() {
                col(0xFCA5A5, 1.0)
            } else {
                col(0xC8C0D2, 0.92)
            };
            self.draw_text(
                &rt,
                &self.fmt_sub,
                sub_text,
                rf(32.0, 228.0, w - 32.0, 254.0),
                sub_col,
            );

            // Baris lokasi instalasi + tombol Ubah folder
            {
                if let (Ok(bg), Ok(bd)) = (
                    rt.CreateSolidColorBrush(&col(0x1D1727, 0.90), None),
                    rt.CreateSolidColorBrush(&col(0xFFFFFF, 0.12), None),
                ) {
                    let dr = rr(
                        rc.dir_box.left,
                        rc.dir_box.top,
                        rc.dir_box.right,
                        rc.dir_box.bottom,
                        7.0,
                    );
                    rt.FillRoundedRectangle(&dr, &bg);
                    rt.DrawRoundedRectangle(&dr, &bd, 1.0, None);
                }
                let path_s = self.target_dir.to_string_lossy();
                let short_path = if path_s.chars().count() > 54 {
                    format!(
                        "...{}",
                        path_s
                            .chars()
                            .skip(path_s.chars().count() - 51)
                            .collect::<String>()
                    )
                } else {
                    path_s.into_owned()
                };
                self.draw_text(
                    &rt,
                    &self.fmt_small,
                    &short_path,
                    rf(
                        rc.dir_box.left + 8.0,
                        rc.dir_box.top,
                        rc.change_dir.left - 6.0,
                        rc.dir_box.bottom,
                    ),
                    col(0xD8D0E2, 0.92),
                );
                let cbg = if self.hover == Hit::ChangeDir {
                    col(0x362C46, 0.96)
                } else {
                    col(0x282035, 0.92)
                };
                if let Ok(b) = rt.CreateSolidColorBrush(&cbg, None) {
                    rt.FillRoundedRectangle(
                        &rr(
                            rc.change_dir.left,
                            rc.change_dir.top,
                            rc.change_dir.right,
                            rc.change_dir.bottom,
                            5.0,
                        ),
                        &b,
                    );
                }
                self.draw_text(
                    &rt,
                    &self.fmt_small,
                    if self.en { "Browse" } else { "Ubah" },
                    rc.change_dir,
                    col(0xFFFFFF, 0.95),
                );
            }

            // Tiga opsi cepat: Pintasan Desktop | Browser Default | Jalankan setelah selesai
            for (r, on, hhit, lbl_id, lbl_en) in [
                (
                    rc.opt_desktop,
                    self.desktop_shortcut,
                    Hit::ToggleDesktop,
                    "Pintasan Desktop",
                    "Desktop Shortcut",
                ),
                (
                    rc.opt_default,
                    self.set_default_browser,
                    Hit::ToggleDefault,
                    "Browser Default",
                    "Default Browser",
                ),
                (
                    rc.opt_launch,
                    self.launch_after,
                    Hit::ToggleLaunch,
                    "Jalankan Selesai",
                    "Launch on Finish",
                ),
            ] {
                let bg = if on {
                    col(0x2A2A2F, 0.95)
                } else if self.hover == hhit {
                    col(0x25252A, 0.90)
                } else {
                    col(0x19191D, 0.85)
                };
                let bd_col = if on {
                    col(0xFFFFFF, 0.72)
                } else {
                    col(0xFFFFFF, 0.14)
                };
                if let (Ok(b), Ok(bd)) = (
                    rt.CreateSolidColorBrush(&bg, None),
                    rt.CreateSolidColorBrush(&bd_col, None),
                ) {
                    let orr = rr(r.left, r.top, r.right, r.bottom, 6.0);
                    rt.FillRoundedRectangle(&orr, &b);
                    rt.DrawRoundedRectangle(&orr, &bd, 1.0, None);
                }
                let text = format!(
                    "{} {}",
                    if on { "✓" } else { "○" },
                    if self.en { lbl_en } else { lbl_id }
                );
                self.draw_text(
                    &rt,
                    &self.fmt_small,
                    &text,
                    r,
                    if on {
                        col(0xFFFFFF, 1.0)
                    } else {
                        col(0xB8AEBE, 0.90)
                    },
                );
            }

            if self.phase == Phase::Installing {
                // Progress bar halus monokrom murni (#FFFFFF di atas track gelap)
                let bw = 360.0;
                let bx = (w - bw) / 2.0;
                let by = primary.top + 16.0;
                let bh = 10.0;
                if let (Ok(track), Ok(fill)) = (
                    rt.CreateSolidColorBrush(&col(0x2A2A30, 0.95), None),
                    rt.CreateSolidColorBrush(&col(0xFFFFFF, 1.0), None),
                ) {
                    rt.FillRoundedRectangle(&rr(bx, by, bx + bw, by + bh, 5.0), &track);
                    let fw = (bw * self.progress.clamp(0.08, 1.0)).max(12.0);
                    rt.FillRoundedRectangle(&rr(bx, by, bx + fw, by + bh, 5.0), &fill);
                }
            } else {
                // Tombol aksi utama (monokrom murni #FFFFFF + teks #000000) & sekunder (gelap outline)
                let (p_label, s_label) = match (self.phase, self.en) {
                    (Phase::Ready, false) => ("Pasang Launara", "Batal"),
                    (Phase::Ready, true) => ("Install Launara", "Cancel"),
                    (_, false) => ("Buka Launara", "Pasang Ulang"),
                    (_, true) => ("Open Launara", "Reinstall"),
                };

                let p_bg = if self.hover == Hit::PrimaryBtn {
                    col(0xE8E8EC, 1.0)
                } else {
                    col(0xFFFFFF, 1.0)
                };
                if let Ok(b) = rt.CreateSolidColorBrush(&p_bg, None) {
                    rt.FillRoundedRectangle(
                        &rr(
                            primary.left,
                            primary.top,
                            primary.right,
                            primary.bottom,
                            8.0,
                        ),
                        &b,
                    );
                }
                self.draw_text(&rt, &self.fmt_btn, p_label, primary, col(0x000000, 1.0));

                let s_bg = if self.hover == Hit::SecondaryBtn {
                    col(0x2F273B, 0.96)
                } else {
                    col(0x211B2B, 0.90)
                };
                if let (Ok(b), Ok(bd)) = (
                    rt.CreateSolidColorBrush(&s_bg, None),
                    rt.CreateSolidColorBrush(&col(0xFFFFFF, 0.16), None),
                ) {
                    let srr = rr(
                        secondary.left,
                        secondary.top,
                        secondary.right,
                        secondary.bottom,
                        8.0,
                    );
                    rt.FillRoundedRectangle(&srr, &b);
                    rt.DrawRoundedRectangle(&srr, &bd, 1.0, None);
                }
                self.draw_text(&rt, &self.fmt_btn, s_label, secondary, col(0xFFFFFF, 0.96));

                // Tautan Uninstall halus bila sudah terpasang
                if self.phase != Phase::Ready {
                    let u_col = if self.hover == Hit::UninstallLink {
                        col(0xFCA5A5, 1.0)
                    } else {
                        col(0x9E95AA, 0.85)
                    };
                    self.draw_text(
                        &rt,
                        &self.fmt_small,
                        if self.en {
                            "Uninstall Launara"
                        } else {
                            "Hapus Launara"
                        },
                        uninst,
                        u_col,
                    );
                }
            }

            // Footer versi
            self.draw_text(
                &rt,
                &self.fmt_small,
                &format!("Launara {APP_VERSION}"),
                rf(0.0, h - 28.0, w, h - 8.0),
                col(0x9E95AA, 0.78),
            );

            // Bingkai luar halus 1px
            if let Ok(bd) = rt.CreateSolidColorBrush(&col(0xFFFFFF, 0.10), None) {
                rt.DrawRoundedRectangle(&rr(0.5, 0.5, w - 0.5, h - 0.5, 8.0), &bd, 1.0, None);
            }

            if rt.EndDraw(None, None).is_err() {
                self.rt = None;
            }
        }
    }

    fn start_install(&mut self) {
        if self.phase == Phase::Installing {
            return;
        }
        self.phase = Phase::Installing;
        self.progress = 0.15;
        self.error_msg = None;
        self.invalidate();
        let dir = self.target_dir.clone();
        let make_desktop = self.desktop_shortcut;
        let hwnd_raw = self.hwnd.0 as usize;
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            std::thread::sleep(std::time::Duration::from_millis(280));
            let res = do_install(&dir, make_desktop);
            unsafe {
                CoUninitialize();
            }
            if let Ok(mut slot) = INSTALL_RESULT.lock() {
                *slot = Some(res);
            }
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(hwnd_raw as *mut core::ffi::c_void)),
                    WM_INSTALL_DONE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        });
    }

    fn on_click(&mut self, hit: Hit) {
        if self.phase == Phase::Installing && hit != Hit::Close {
            return;
        }
        self.error_msg = None;
        match hit {
            Hit::Close => unsafe {
                let _ = DestroyWindow(self.hwnd);
            },
            Hit::LangEn => {
                self.en = true;
                self.invalidate();
            }
            Hit::LangId => {
                self.en = false;
                self.invalidate();
            }
            Hit::WebView2Badge => {
                open_shell_uri("https://developer.microsoft.com/en-us/microsoft-edge/webview2/");
            }
            Hit::ChangeDir => {
                if let Some(dir) = browse_install_dir(self.hwnd, self.en) {
                    self.target_dir = dir;
                    self.phase = if is_installed(&self.target_dir) {
                        Phase::Installed
                    } else {
                        Phase::Ready
                    };
                    self.invalidate();
                }
            }
            Hit::ToggleDesktop => {
                self.desktop_shortcut = !self.desktop_shortcut;
                self.invalidate();
            }
            Hit::ToggleDefault => {
                self.set_default_browser = !self.set_default_browser;
                self.invalidate();
            }
            Hit::ToggleLaunch => {
                self.launch_after = !self.launch_after;
                self.invalidate();
            }
            Hit::PrimaryBtn => match self.phase {
                Phase::Ready => self.start_install(),
                Phase::Installed | Phase::Done => {
                    let _ = std::process::Command::new(self.target_dir.join("launara.exe")).spawn();
                    unsafe {
                        let _ = DestroyWindow(self.hwnd);
                    }
                }
                Phase::Installing => {}
            },
            Hit::SecondaryBtn => match self.phase {
                Phase::Ready => unsafe {
                    let _ = DestroyWindow(self.hwnd);
                },
                Phase::Installed | Phase::Done => self.start_install(),
                Phase::Installing => {}
            },
            Hit::UninstallLink => {
                let ans = show_msg(
                    Some(self.hwnd),
                    "Uninstall Launara",
                    if self.en {
                        "Uninstall Launara from this PC?\n(Your profile & notes in %APPDATA%\\Launara stay safe.)"
                    } else {
                        "Hapus aplikasi Launara dari PC ini?\n(Data profil & catatan di %APPDATA%\\Launara tetap aman.)"
                    },
                    MB_YESNO | MB_ICONQUESTION,
                );
                if ans == IDYES.0 {
                    do_uninstall(Some(&self.target_dir));
                    self.phase = Phase::Ready;
                    self.invalidate();
                }
            }
            Hit::None => {}
        }
    }

    fn invalidate(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, false);
        }
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SetupState;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let st = &mut *ptr;
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let _ = BeginPaint(hwnd, &mut ps);
                st.paint();
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_DPICHANGED => {
                st.dpi = ((wparam.0 & 0xffff) as u32).max(96);
                let suggested = &*(lparam.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                st.w = rc.right - rc.left;
                st.h = rc.bottom - rc.top;
                st.rt = None;
                st.invalidate();
                LRESULT(0)
            }
            WM_TIMER => {
                st.tick = st.tick.wrapping_add(1);
                if st.phase == Phase::Installing {
                    st.progress = (st.progress + 0.08).min(0.92);
                }
                st.invalidate();
                LRESULT(0)
            }
            WM_INSTALL_DONE => {
                let res = INSTALL_RESULT.lock().ok().and_then(|mut s| s.take());
                match res {
                    Some(Ok(exe)) => {
                        st.progress = 1.0;
                        st.phase = Phase::Done;
                        if st.set_default_browser {
                            open_shell_uri("ms-settings:defaultapps");
                        }
                        if st.launch_after {
                            let _ = std::process::Command::new(&exe).spawn();
                        }
                        st.invalidate();
                    }
                    Some(Err(e)) => {
                        st.phase = if is_installed(&st.target_dir) {
                            Phase::Installed
                        } else {
                            Phase::Ready
                        };
                        st.error_msg = Some(e);
                        st.invalidate();
                    }
                    None => {}
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                let h = st.hit_test(x, y);
                if h != st.hover {
                    st.hover = h;
                    st.invalidate();
                }
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                if st.hover != Hit::None {
                    st.hover = Hit::None;
                    st.invalidate();
                }
                LRESULT(0)
            }
            WM_SETCURSOR => {
                let cur = if st.hover != Hit::None {
                    IDC_HAND
                } else {
                    IDC_ARROW
                };
                if let Ok(c) = LoadCursorW(None, cur) {
                    SetCursor(Some(c));
                    return LRESULT(1);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_LBUTTONDOWN => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                let h = st.hit_test(x, y);
                if h == Hit::None {
                    // Seret jendela dari area latar mana pun.
                    let _ = ReleaseCapture();
                    SendMessageW(
                        hwnd,
                        WM_NCLBUTTONDOWN,
                        Some(WPARAM(HTCAPTION as usize)),
                        Some(LPARAM(0)),
                    );
                } else {
                    st.on_click(h);
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => LRESULT(0),
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                let _ = KillTimer(Some(hwnd), TIMER_ANIM);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let _ = Box::from_raw(ptr);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn make_fmt(dwrite: &IDWriteFactory, size: f32, bold: bool) -> Result<IDWriteTextFormat, String> {
    unsafe {
        let fmt = dwrite
            .CreateTextFormat(
                w!("Segoe UI"),
                None,
                if bold {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_NORMAL
                },
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("en-us"),
            )
            .map_err(|e| format!("{e:?}"))?;
        let _ = fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
        let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        Ok(fmt)
    }
}

fn main() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _ = SetProcessDpiAwareness(PROCESS_PER_MONITOR_DPI_AWARE);
    }

    let args: Vec<String> = std::env::args().collect();
    let silent = args.iter().any(|a| a == "--silent");
    if args.iter().any(|a| a == "--uninstall") {
        if silent {
            do_uninstall(None);
        } else {
            let ans = show_msg(
                None,
                "Uninstall Launara",
                "Hapus aplikasi Launara dari PC ini?\n(Data profil & catatan di %APPDATA%\\Launara tetap aman.)",
                MB_YESNO | MB_ICONQUESTION,
            );
            if ans == IDYES.0 {
                do_uninstall(None);
                show_msg(
                    None,
                    "Uninstall Launara",
                    "Launara berhasil dihapus.",
                    MB_OK | MB_ICONINFORMATION,
                );
            }
        }
        unsafe { CoUninitialize() };
        return;
    }

    let update_mode = args.iter().any(|a| a == "--update");
    if update_mode {
        // Hormati folder instalasi kustom dari registry (fallback ke default) + retry loop
        // agar proses Launara lama punya cukup waktu melepas lock WebView2 sebelum swap.
        let target_dir = saved_install_dir().or_else(|| install_dir().ok());
        if let Some(dir) = target_dir {
            for attempt in 0..10 {
                std::thread::sleep(std::time::Duration::from_millis(if attempt == 0 {
                    700
                } else {
                    500
                }));
                if let Ok(exe) = do_install(&dir, false) {
                    let _ = std::process::Command::new(&exe).spawn();
                    break;
                }
            }
        }
        unsafe { CoUninitialize() };
        return;
    }

    if silent {
        if let Some(dir) = saved_install_dir().or_else(|| install_dir().ok()) {
            let _ = do_install(&dir, true);
        }
        unsafe { CoUninitialize() };
        return;
    }

    unsafe {
        let Ok(d2d) = D2D1CreateFactory::<ID2D1Factory>(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
        else {
            show_msg(
                None,
                "Launara Setup",
                "Direct2D gagal diinisialisasi.",
                MB_OK | MB_ICONERROR,
            );
            CoUninitialize();
            return;
        };
        let Ok(dwrite) = DWriteCreateFactory::<IDWriteFactory>(DWRITE_FACTORY_TYPE_SHARED) else {
            CoUninitialize();
            return;
        };
        let (Ok(fmt_title), Ok(fmt_sub), Ok(fmt_btn), Ok(fmt_small)) = (
            make_fmt(&dwrite, 26.0, true),
            make_fmt(&dwrite, 13.5, false),
            make_fmt(&dwrite, 14.0, true),
            make_fmt(&dwrite, 12.0, false),
        ) else {
            CoUninitialize();
            return;
        };

        let instance = GetModuleHandleW(None)
            .map(|h| HINSTANCE(h.0))
            .unwrap_or_default();
        let icon =
            LoadIconW(Some(instance), PCWSTR(std::ptr::without_provenance(1))).unwrap_or_default();

        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: instance,
            hIcon: icon,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: w!("LaunaraSetupWindow"),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let tmp_w = LOGICAL_W;
        let tmp_h = LOGICAL_H;
        let sx = (GetSystemMetrics(SM_CXSCREEN) - tmp_w) / 2;
        let sy = (GetSystemMetrics(SM_CYSCREEN) - tmp_h) / 2;

        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("LaunaraSetupWindow"),
            w!("Launara Setup"),
            WS_POPUP | WS_CLIPCHILDREN | WS_VISIBLE,
            sx.max(0),
            sy.max(0),
            tmp_w,
            tmp_h,
            None,
            None,
            Some(instance),
            None,
        ) else {
            CoUninitialize();
            return;
        };

        let dpi = GetDpiForWindow(hwnd).max(96);
        let phys_w = (LOGICAL_W as f32 * dpi as f32 / 96.0).round() as i32;
        let phys_h = (LOGICAL_H as f32 * dpi as f32 / 96.0).round() as i32;
        let cx = (GetSystemMetrics(SM_CXSCREEN) - phys_w) / 2;
        let cy = (GetSystemMetrics(SM_CYSCREEN) - phys_h) / 2;
        let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(
            hwnd,
            cx.max(0),
            cy.max(0),
            phys_w,
            phys_h,
            false,
        );

        let dark: i32 = 1;
        let corner: i32 = DWMWCP_ROUND.0;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const i32 as *const core::ffi::c_void,
            4,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const i32 as *const core::ffi::c_void,
            4,
        );
        let margins = MARGINS {
            cxLeftWidth: 0,
            cxRightWidth: 0,
            cyTopHeight: 1,
            cyBottomHeight: 0,
        };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);

        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);

        let stroke_round = d2d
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

        let target_dir = saved_install_dir()
            .or_else(|| install_dir().ok())
            .unwrap_or_else(|| PathBuf::from(r"C:\Launara"));
        let installed = is_installed(&target_dir);
        let state = Box::new(SetupState {
            hwnd,
            dpi,
            w: rc.right - rc.left,
            h: rc.bottom - rc.top,
            en: true,
            target_dir,
            webview2_ver: detect_webview2_runtime(),
            desktop_shortcut: true,
            set_default_browser: false,
            launch_after: true,
            phase: if installed {
                Phase::Installed
            } else {
                Phase::Ready
            },
            hover: Hit::None,
            tick: 0,
            progress: 0.0,
            error_msg: None,
            d2d,
            stroke_round,
            rt: None,
            fmt_title,
            fmt_sub,
            fmt_btn,
            fmt_small,
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
        let _ = SetTimer(Some(hwnd), TIMER_ANIM, 80, None);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = InvalidateRect(Some(hwnd), None, false);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        CoUninitialize();
    }
}
