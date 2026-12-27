//! Launara Setup — installer & uninstaller single-file native Windows (Lau Studio).
//!
//! - Menanam `launara.exe` langsung di dalam binary (tanpa Inno Setup / PowerShell).
//! - Memasang ke `%LOCALAPPDATA%\Programs\Launara\` (per-user, tanpa butuh Admin).
//! - Membuat pintasan Start Menu & Desktop via COM `IShellLinkW`.
//! - Mendaftarkan Launara di Windows Default Apps & Settings > Installed Apps.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};

use windows::core::{w, Interface, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, CreateSolidBrush, DeleteObject, GetStockObject, SetBkColor, SetBkMode,
    SetTextColor, DEFAULT_GUI_FONT, FONT_CHARSET, FONT_CLIP_PRECISION, FONT_OUTPUT_PRECISION,
    FONT_QUALITY, FW_BOLD, FW_NORMAL, HBRUSH, HDC, HFONT, OPAQUE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::UI::HiDpi::{SetProcessDpiAwareness, PROCESS_PER_MONITOR_DPI_AWARE};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, LoadCursorW, LoadIconW, MessageBoxW, PostQuitMessage,
    RegisterClassW, SendMessageW, SetWindowLongPtrW, SetWindowTextW, ShowWindow, TranslateMessage,
    BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_DEFPUSHBUTTON, BS_PUSHBUTTON, GWLP_USERDATA,
    IDC_ARROW, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO, MSG,
    SM_CXSCREEN, SM_CYSCREEN, SW_SHOW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_COMMAND,
    WM_CTLCOLORBTN, WM_CTLCOLORSTATIC, WM_DESTROY, WM_SETFONT, WNDCLASSW, WS_CAPTION, WS_CHILD,
    WS_MINIMIZEBOX, WS_SYSMENU, WS_VISIBLE,
};

const EMBEDDED_EXE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/embedded_launara.exe"));
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

const ID_BTN_INSTALL: usize = 101;
const ID_BTN_UNINSTALL: usize = 102;
const ID_CHK_DESKTOP: usize = 103;
const BST_CHECKED: usize = 1;

const BG_COLOR: u32 = 0x0020_1218; // #181220 (BGR)
const TEXT_COLOR: u32 = 0x00FF_FFFF; // #FFFFFF

struct SetupUi {
    chk_desktop: HWND,
    lbl_status: HWND,
    bg_brush: HBRUSH,
    font_title: HFONT,
    font_body: HFONT,
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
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
        let rc2 = RegSetValueExW(hkey, PCWSTR(name_w.as_ptr()), Some(0), REG_DWORD, Some(&bytes));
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

    // Registrasi Default Browser (HKCU)
    let base = r"Software\Clients\StartMenuInternet\Launara";
    reg_set_sz(base, None, "Launara")?;
    reg_set_sz(&format!(r"{base}\Capabilities"), Some("ApplicationName"), "Launara")?;
    reg_set_sz(
        &format!(r"{base}\Capabilities"),
        Some("ApplicationDescription"),
        "Browser desktop native Windows dari Lau Studio.",
    )?;
    reg_set_sz(&format!(r"{base}\Capabilities"), Some("ApplicationIcon"), &icon)?;
    reg_set_sz(&format!(r"{base}\Capabilities\URLAssociations"), Some("http"), "LaunaraURL")?;
    reg_set_sz(&format!(r"{base}\Capabilities\URLAssociations"), Some("https"), "LaunaraURL")?;
    reg_set_sz(&format!(r"{base}\Capabilities\FileAssociations"), Some(".html"), "LaunaraHTML")?;
    reg_set_sz(&format!(r"{base}\Capabilities\FileAssociations"), Some(".htm"), "LaunaraHTML")?;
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

    // Registrasi Settings > Installed Apps / Add or Remove Programs (HKCU)
    let uninst = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Launara";
    reg_set_sz(uninst, Some("DisplayName"), "Launara")?;
    reg_set_sz(uninst, Some("DisplayVersion"), APP_VERSION)?;
    reg_set_sz(uninst, Some("Publisher"), "Lau Studio")?;
    reg_set_sz(uninst, Some("DisplayIcon"), &icon)?;
    reg_set_sz(uninst, Some("InstallLocation"), &dir.to_string_lossy())?;
    reg_set_sz(uninst, Some("UninstallString"), &uninst_cmd)?;
    reg_set_dword(uninst, "NoModify", 1)?;
    reg_set_dword(uninst, "NoRepair", 1)?;
    Ok(())
}

fn do_install(make_desktop: bool) -> Result<PathBuf, String> {
    let dir = install_dir()?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Gagal membuat folder: {e}"))?;
    let exe_dst = dir.join("launara.exe");

    if EMBEDDED_EXE.len() > 2 && &EMBEDDED_EXE[..2] == b"MZ" {
        std::fs::write(&exe_dst, EMBEDDED_EXE).map_err(|e| {
            format!("Gagal menulis launara.exe (pastikan Launara tidak sedang terbuka): {e}")
        })?;
    } else if let Ok(cur) = std::env::current_exe() {
        let sibling = cur.with_file_name("launara.exe");
        if sibling.exists() {
            std::fs::copy(&sibling, &exe_dst)
                .map_err(|e| format!("Gagal menyalin launara.exe: {e}"))?;
        } else {
            return Err("Payload launara.exe tidak ditemukan.".to_string());
        }
    }

    // Salin setup ini sebagai uninstaller permanen di folder instalasi.
    let uninst_dst = dir.join("launara-uninstall.exe");
    if let Ok(cur) = std::env::current_exe() {
        if cur != uninst_dst {
            let _ = std::fs::copy(&cur, &uninst_dst);
        }
    }

    if let Some(lnk) = start_menu_lnk() {
        create_shortcut(&lnk, &exe_dst, &dir)?;
    }
    if make_desktop {
        if let Some(lnk) = desktop_lnk() {
            let _ = create_shortcut(&lnk, &exe_dst, &dir);
        }
    }

    register_windows(&exe_dst, &uninst_dst, &dir)?;
    Ok(exe_dst)
}

fn do_uninstall() -> Result<(), String> {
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
    if let Ok(dir) = install_dir() {
        let _ = std::fs::remove_file(dir.join("launara.exe"));
        let _ = std::fs::remove_file(dir.join("LICENSE"));
        let _ = std::fs::remove_file(dir.join("README.md"));
        let _ = std::fs::remove_dir(&dir);
    }
    Ok(())
}

fn show_msg(parent: Option<HWND>, title: &str, text: &str, flags: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE) -> i32 {
    let t = to_wide(title);
    let b = to_wide(text);
    unsafe { MessageBoxW(parent, PCWSTR(b.as_ptr()), PCWSTR(t.as_ptr()), flags).0 }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SetupUi;
        match msg {
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                if !ptr.is_null() {
                    let hdc = HDC(wparam.0 as *mut core::ffi::c_void);
                    SetTextColor(hdc, COLORREF(TEXT_COLOR));
                    SetBkColor(hdc, COLORREF(BG_COLOR));
                    SetBkMode(hdc, OPAQUE);
                    return LRESULT((*ptr).bg_brush.0 as isize);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_COMMAND => {
                let id = wparam.0 & 0xffff;
                if id == ID_BTN_INSTALL && !ptr.is_null() {
                    let ui = &*ptr;
                    let checked = SendMessageW(ui.chk_desktop, BM_GETCHECK, None, None).0 as usize
                        == BST_CHECKED;
                    let busy = to_wide("Memasang Launara...");
                    let _ = SetWindowTextW(ui.lbl_status, PCWSTR(busy.as_ptr()));
                    match do_install(checked) {
                        Ok(exe) => {
                            let done = to_wide("Launara berhasil dipasang!");
                            let _ = SetWindowTextW(ui.lbl_status, PCWSTR(done.as_ptr()));
                            let _ = std::process::Command::new(&exe).spawn();
                            let _ = DestroyWindow(hwnd);
                        }
                        Err(e) => {
                            let err = to_wide("Instalasi gagal.");
                            let _ = SetWindowTextW(ui.lbl_status, PCWSTR(err.as_ptr()));
                            show_msg(Some(hwnd), "Launara Setup", &e, MB_OK | MB_ICONERROR);
                        }
                    }
                    return LRESULT(0);
                }
                if id == ID_BTN_UNINSTALL {
                    let ans = show_msg(
                        Some(hwnd),
                        "Uninstall Launara",
                        "Hapus aplikasi Launara dari PC ini?\n(Data profil & catatan di %APPDATA%\\Launara tetap aman.)",
                        MB_YESNO | MB_ICONQUESTION,
                    );
                    if ans == IDYES.0 {
                        let _ = do_uninstall();
                        show_msg(
                            Some(hwnd),
                            "Uninstall Launara",
                            "Launara berhasil dihapus.",
                            MB_OK | MB_ICONINFORMATION,
                        );
                        let _ = DestroyWindow(hwnd);
                    }
                    return LRESULT(0);
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                if !ptr.is_null() {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    let ui = Box::from_raw(ptr);
                    let _ = DeleteObject(ui.bg_brush.into());
                    let _ = DeleteObject(ui.font_title.into());
                    let _ = DeleteObject(ui.font_body.into());
                }
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn main() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _ = SetProcessDpiAwareness(PROCESS_PER_MONITOR_DPI_AWARE);
    }

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--uninstall") {
        let ans = show_msg(
            None,
            "Uninstall Launara",
            "Hapus aplikasi Launara dari PC ini?\n(Data profil & catatan di %APPDATA%\\Launara tetap aman.)",
            MB_YESNO | MB_ICONQUESTION,
        );
        if ans == IDYES.0 {
            let _ = do_uninstall();
            show_msg(
                None,
                "Uninstall Launara",
                "Launara berhasil dihapus.",
                MB_OK | MB_ICONINFORMATION,
            );
        }
        unsafe { CoUninitialize() };
        return;
    }

    if args.iter().any(|a| a == "--silent") {
        let _ = do_install(true);
        unsafe { CoUninitialize() };
        return;
    }

    unsafe {
        let instance = GetModuleHandleW(None)
            .map(|h| HINSTANCE(h.0))
            .unwrap_or_default();
        let icon = LoadIconW(Some(instance), PCWSTR(std::ptr::without_provenance(1)))
            .unwrap_or_default();
        let bg_brush = CreateSolidBrush(COLORREF(BG_COLOR));

        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: instance,
            hIcon: icon,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: bg_brush,
            lpszClassName: w!("LaunaraSetupWindow"),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let win_w = 460;
        let win_h = 270;
        let sx = (GetSystemMetrics(SM_CXSCREEN) - win_w) / 2;
        let sy = (GetSystemMetrics(SM_CYSCREEN) - win_h) / 2;

        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("LaunaraSetupWindow"),
            w!("Launara Setup"),
            WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_VISIBLE,
            sx.max(0),
            sy.max(0),
            win_w,
            win_h,
            None,
            None,
            Some(instance),
            None,
        ) else {
            CoUninitialize();
            return;
        };

        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const i32 as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );

        let font_title = CreateFontW(
            -22,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            FONT_CHARSET(0),
            FONT_OUTPUT_PRECISION(0),
            FONT_CLIP_PRECISION(0),
            FONT_QUALITY(5),
            0,
            w!("Segoe UI"),
        );
        let font_body = CreateFontW(
            -14,
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            FONT_CHARSET(0),
            FONT_OUTPUT_PRECISION(0),
            FONT_CLIP_PRECISION(0),
            FONT_QUALITY(5),
            0,
            w!("Segoe UI"),
        );
        let fallback_font = GetStockObject(DEFAULT_GUI_FONT);
        let ft = if font_title.is_invalid() {
            fallback_font.0 as usize
        } else {
            font_title.0 as usize
        };
        let fb = if font_body.is_invalid() {
            fallback_font.0 as usize
        } else {
            font_body.0 as usize
        };

        let installed = install_dir().map(|d| d.join("launara.exe").exists()).unwrap_or(false);
        let title_str = to_wide(&format!("Launara v{APP_VERSION}"));
        let sub_str = to_wide("Browser desktop native Windows dari Lau Studio");
        let dir_str = to_wide(&format!(
            "Lokasi: {}",
            install_dir()
                .map(|d| d.to_string_lossy().into_owned())
                .unwrap_or_default()
        ));
        let btn_str = to_wide(if installed {
            "Perbarui Launara"
        } else {
            "Pasang Launara"
        });

        let lbl_title = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            PCWSTR(title_str.as_ptr()),
            WS_CHILD | WS_VISIBLE,
            28,
            22,
            390,
            32,
            Some(hwnd),
            None,
            Some(instance),
            None,
        )
        .unwrap_or_default();
        SendMessageW(lbl_title, WM_SETFONT, Some(WPARAM(ft)), Some(LPARAM(1)));

        let lbl_sub = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            PCWSTR(sub_str.as_ptr()),
            WS_CHILD | WS_VISIBLE,
            28,
            56,
            390,
            22,
            Some(hwnd),
            None,
            Some(instance),
            None,
        )
        .unwrap_or_default();
        SendMessageW(lbl_sub, WM_SETFONT, Some(WPARAM(fb)), Some(LPARAM(1)));

        let lbl_dir = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            PCWSTR(dir_str.as_ptr()),
            WS_CHILD | WS_VISIBLE,
            28,
            84,
            395,
            22,
            Some(hwnd),
            None,
            Some(instance),
            None,
        )
        .unwrap_or_default();
        SendMessageW(lbl_dir, WM_SETFONT, Some(WPARAM(fb)), Some(LPARAM(1)));

        let chk_desktop = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("BUTTON"),
            w!("Buat pintasan di Desktop"),
            WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
            28,
            116,
            260,
            24,
            Some(hwnd),
            Some(windows::Win32::UI::WindowsAndMessaging::HMENU(
                ID_CHK_DESKTOP as *mut core::ffi::c_void,
            )),
            Some(instance),
            None,
        )
        .unwrap_or_default();
        SendMessageW(chk_desktop, WM_SETFONT, Some(WPARAM(fb)), Some(LPARAM(1)));
        SendMessageW(chk_desktop, BM_SETCHECK, Some(WPARAM(BST_CHECKED)), None);

        let lbl_status = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            w!("Siap dipasang tanpa hak Administrator."),
            WS_CHILD | WS_VISIBLE,
            28,
            148,
            395,
            20,
            Some(hwnd),
            None,
            Some(instance),
            None,
        )
        .unwrap_or_default();
        SendMessageW(lbl_status, WM_SETFONT, Some(WPARAM(fb)), Some(LPARAM(1)));

        let btn_install = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("BUTTON"),
            PCWSTR(btn_str.as_ptr()),
            WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
            28,
            182,
            170,
            36,
            Some(hwnd),
            Some(windows::Win32::UI::WindowsAndMessaging::HMENU(
                ID_BTN_INSTALL as *mut core::ffi::c_void,
            )),
            Some(instance),
            None,
        )
        .unwrap_or_default();
        SendMessageW(btn_install, WM_SETFONT, Some(WPARAM(fb)), Some(LPARAM(1)));

        if installed {
            let btn_uninst = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("BUTTON"),
                w!("Uninstall"),
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_PUSHBUTTON as u32),
                212,
                182,
                110,
                36,
                Some(hwnd),
                Some(windows::Win32::UI::WindowsAndMessaging::HMENU(
                    ID_BTN_UNINSTALL as *mut core::ffi::c_void,
                )),
                Some(instance),
                None,
            )
            .unwrap_or_default();
            SendMessageW(btn_uninst, WM_SETFONT, Some(WPARAM(fb)), Some(LPARAM(1)));
        }

        let _ = RECT::default();
        let ui = Box::new(SetupUi {
            chk_desktop,
            lbl_status,
            bg_brush,
            font_title,
            font_body,
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(ui) as isize);
        let _ = ShowWindow(hwnd, SW_SHOW);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        CoUninitialize();
    }
}
