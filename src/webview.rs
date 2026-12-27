//! Lapisan WebView2: environment, satu controller per tab, navigasi,
//! dan event yang diteruskan ke jendela utama sebagai pesan Win32.
//!
//! Pembuatan environment/controller memakai `wait_for_async_operation`
//! dari webview2-com, yang memompa message loop sampai operasi selesai.
//! Itu membuat alur pembuatan tab sinkron dan sederhana; pemanggil
//! (app.rs) menjaga agar tidak terjadi reentransi saat memompa.

use windows::core::{w, Error as WinError, PCWSTR, PWSTR};
use windows::Win32::Foundation::{E_POINTER, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_LMENU};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2Environment, CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2,
    ICoreWebView2Controller, ICoreWebView2Deferral, ICoreWebView2Environment,
    ICoreWebView2PermissionRequestedEventArgs, ICoreWebView2_15, ICoreWebView2_19, ICoreWebView2_2,
    ICoreWebView2_3, ICoreWebView2_8, COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG,
    COREWEBVIEW2_KEY_EVENT_KIND, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
    COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, COREWEBVIEW2_PERMISSION_KIND,
    COREWEBVIEW2_PERMISSION_STATE_ALLOW, COREWEBVIEW2_PERMISSION_STATE_DENY,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT,
};
use webview2_com::{
    AcceleratorKeyPressedEventHandler, CoTaskMemPWSTR,
    ContainsFullScreenElementChangedEventHandler, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, DocumentTitleChangedEventHandler,
    ExecuteScriptCompletedHandler, FaviconChangedEventHandler, GetFaviconCompletedHandler,
    IsDocumentPlayingAudioChangedEventHandler, IsMutedChangedEventHandler,
    NavigationCompletedEventHandler, NewWindowRequestedEventHandler,
    PermissionRequestedEventHandler, SourceChangedEventHandler, TrySuspendCompletedHandler,
    WebMessageReceivedEventHandler, WebResourceRequestedEventHandler,
};

/// Pesan kustom saat panel samping HTML/CSS mengirim aksi via postMessage.
pub const WM_PANEL_MSG: u32 = WM_APP + 10;
/// Pesan kustom saat pintasan keyboard browser ditekan di dalam WebView2.
/// `wparam` = virtual key code, `lparam` = bitmask ACCEL_*.
pub const WM_ACCELERATOR: u32 = WM_APP + 11;
pub const ACCEL_CTRL: isize = 1;
pub const ACCEL_SHIFT: isize = 2;
pub const ACCEL_ALT: isize = 4;

/// Pintasan tingkat browser yang tetap aktif walau fokus di dalam WebView2.
/// Sengaja tidak mencegat Ctrl+C/V/X/A/Z/F atau tombol ketik halaman.
pub fn is_browser_accelerator(ctrl: bool, shift: bool, alt: bool, vk: u16) -> bool {
    if !ctrl && !alt && (vk == 0x75 || vk == 0x7A) {
        // F6 (fokus chrome) / F11 (fullscreen browser)
        return true;
    }
    if ctrl && !alt {
        return match vk {
            0x54 | 0x57 | 0x4C | 0x52 | 0x44 | 0x4A | 0xBC => true, // T (+Shift+T), W, L, R, D, J, ','
            0xBB | 0x6B | 0xBD | 0x6D | 0x30 | 0x60 => true,        // Zoom + / - / 0
            0x4B | 0x41 if shift => true,                           // Ctrl+Shift+K, Ctrl+Shift+A
            _ => false,
        };
    }
    if alt && !ctrl {
        return vk == 0x25 || vk == 0x27; // Alt+Left, Alt+Right
    }
    false
}

static PANEL_MESSAGES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub fn take_panel_messages() -> Vec<String> {
    match PANEL_MESSAGES.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    }
}

/// Pesan kustom: event WebView2 untuk tab `wparam` (id tab),
/// jenisnya di `lparam` (konstanta EVENT_* di bawah).
pub const WM_TAB_EVENT: u32 = WM_APP + 1;
pub const EVENT_SOURCE: isize = 1;
pub const EVENT_TITLE: isize = 2;
pub const EVENT_NAV_DONE: isize = 3;
/// TrySuspend selesai dan tab benar-benar beku.
pub const EVENT_SLEEP_OK: isize = 4;
/// TrySuspend ditolak WebView2 (mis. audio berjalan); app.rs jatuh
/// ke level memori LOW untuk tab itu.
pub const EVENT_SLEEP_FAIL: isize = 5;
/// Halaman meminta jendela baru (tautan target baru, Ctrl+klik,
/// window.open). URL tujuan antre di `take_new_windows`; app.rs
/// membukanya sebagai tab anak dari tab `wparam` (Jejak Tab F2).
pub const EVENT_NEW_WINDOW: isize = 6;
/// Hasil ExecuteScript antre di `take_script_results`.
pub const EVENT_SCRIPT: isize = 7;
/// Permintaan izin situs tanpa keputusan tersimpan; permintaan
/// ditahan dengan deferral sampai pengguna memutuskan di panel
/// Izin. Antre di `take_permission_requests`.
pub const EVENT_PERMISSION: isize = 8;
/// Favicon PNG asli situs siap diambil lewat `take_favicons`.
pub const EVENT_FAVICON: isize = 9;
/// Elemen halaman (mis. video YouTube) masuk/keluar fullscreen.
pub const EVENT_FULLSCREEN: isize = 10;
/// Status audio (memutar suara / mute) tab berubah.
pub const EVENT_AUDIO: isize = 11;

/// Antrean favicon PNG: (id tab, byte PNG).
static FAVICONS: std::sync::Mutex<Vec<(usize, Vec<u8>)>> = std::sync::Mutex::new(Vec::new());

pub fn take_favicons() -> Vec<(usize, Vec<u8>)> {
    match FAVICONS.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    }
}

fn attach_accelerator_handler(
    controller: &ICoreWebView2Controller,
    parent: HWND,
) -> Result<i64, String> {
    let mut token = 0i64;
    unsafe {
        controller
            .add_AcceleratorKeyPressed(
                &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else {
                        return Ok(());
                    };
                    let mut kind = COREWEBVIEW2_KEY_EVENT_KIND(0);
                    if args.KeyEventKind(&mut kind).is_err() {
                        return Ok(());
                    }
                    if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                        && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
                    {
                        return Ok(());
                    }
                    let mut vk = 0u32;
                    if args.VirtualKey(&mut vk).is_err() {
                        return Ok(());
                    }
                    let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
                    let shift = GetKeyState(0x10) < 0;
                    let alt = GetKeyState(VK_LMENU.0 as i32) < 0;
                    if is_browser_accelerator(ctrl, shift, alt, vk as u16) {
                        let _ = args.SetHandled(true);
                        let mods = if ctrl { ACCEL_CTRL } else { 0 }
                            | if shift { ACCEL_SHIFT } else { 0 }
                            | if alt { ACCEL_ALT } else { 0 };
                        let _ = PostMessageW(
                            Some(parent),
                            WM_ACCELERATOR,
                            WPARAM(vk as usize),
                            LPARAM(mods),
                        );
                    }
                    Ok(())
                })),
                &mut token,
            )
            .map_err(|e| format!("{e:?}"))?;
    }
    Ok(token)
}

fn request_favicon_png(wv15: &ICoreWebView2_15, parent: HWND, tab_id: usize) {
    let handler = GetFaviconCompletedHandler::create(Box::new(move |error_code, stream| {
        if error_code.is_err() {
            return Ok(());
        }
        let Some(stream) = stream else {
            return Ok(());
        };
        const MAX_FAVICON_BYTES: usize = 256 * 1024;
        let mut data = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let mut read = 0u32;
            let hr = unsafe {
                stream.Read(
                    buf.as_mut_ptr() as *mut core::ffi::c_void,
                    buf.len() as u32,
                    Some(&mut read),
                )
            };
            if hr.is_err() || read == 0 {
                break;
            }
            let take = (read as usize).min(MAX_FAVICON_BYTES.saturating_sub(data.len()));
            data.extend_from_slice(&buf[..take]);
            if data.len() >= MAX_FAVICON_BYTES || (read as usize) < buf.len() {
                break;
            }
        }
        if !data.is_empty() {
            if let Ok(mut q) = FAVICONS.lock() {
                q.push((tab_id, data));
            }
            let _ = unsafe {
                PostMessageW(
                    Some(parent),
                    WM_TAB_EVENT,
                    WPARAM(tab_id),
                    LPARAM(EVENT_FAVICON),
                )
            };
        }
        Ok(())
    }));
    unsafe {
        let _ = wv15.GetFavicon(COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, &handler);
    }
}

/// Tujuan hasil ExecuteScript.
pub const SCRIPT_KAPSUL: usize = 1;
pub const SCRIPT_PANTAU_AWAL: usize = 2;
pub const SCRIPT_PANTAU_CEK: usize = 3;
/// Ambil teks terpilih / cuplikan teks halaman untuk disalin ke
/// clipboard panel AI (F10). Hanya berjalan saat pengguna menekan
/// tombol kirim/salin konteks secara eksplisit.
pub const SCRIPT_AI_KONTEKS: usize = 4;

/// Antrean hasil skrip: (id tab, tujuan, hasil JSON mentah).
static SCRIPT_RESULTS: std::sync::Mutex<Vec<(usize, usize, String)>> =
    std::sync::Mutex::new(Vec::new());

pub fn take_script_results() -> Vec<(usize, usize, String)> {
    match SCRIPT_RESULTS.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    }
}

/// Keputusan izin tersimpan yang diketahui handler: (domain, jenis,
/// izinkan). App.rs menyinkronkannya setiap kali berubah; handler
/// COM tidak bisa membaca state App langsung.
static PERMISSION_DECISIONS: std::sync::Mutex<Vec<(String, i32, bool)>> =
    std::sync::Mutex::new(Vec::new());

/// State pemblokir pelacak ringan yang disinkronkan dari App.
static BLOCKER_ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static BLOCKER_ALLOW: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
static BLOCKED_COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn set_tracker_blocker(enabled: bool, allowed: Vec<String>) {
    BLOCKER_ENABLED.store(enabled, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut list) = BLOCKER_ALLOW.lock() {
        *list = allowed;
    }
}

pub fn blocked_tracker_count() -> u64 {
    BLOCKED_COUNT.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_permission_decisions(decisions: Vec<(String, i32, bool)>) {
    if let Ok(mut d) = PERMISSION_DECISIONS.lock() {
        *d = decisions;
    }
}

/// Permintaan izin yang menunggu keputusan pengguna. Args dan
/// deferral disimpan supaya SetState bisa dipanggil setelah
/// pengguna klik Izinkan/Tolak di panel Izin.
struct PendingPermission {
    req_id: usize,
    args: ICoreWebView2PermissionRequestedEventArgs,
    deferral: ICoreWebView2Deferral,
}

// Handler dan app berjalan di thread UI yang sama; tipe COM ini
// tidak pernah dikirim antar-thread, jadi Send aman di sini.
unsafe impl Send for PendingPermission {}

static PENDING_PERMISSIONS: std::sync::Mutex<Vec<PendingPermission>> =
    std::sync::Mutex::new(Vec::new());
static PERMISSION_QUEUE: std::sync::Mutex<Vec<(usize, usize, String, i32)>> =
    std::sync::Mutex::new(Vec::new());
static NEXT_PERMISSION_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

/// Ambil permintaan izin baru: (id permintaan, id tab, uri, jenis).
pub fn take_permission_requests() -> Vec<(usize, usize, String, i32)> {
    match PERMISSION_QUEUE.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    }
}

/// Selesaikan permintaan izin yang ditahan deferral.
pub fn resolve_permission(req_id: usize, allow: bool) {
    let pending = match PENDING_PERMISSIONS.lock() {
        Ok(mut q) => q
            .iter()
            .position(|p| p.req_id == req_id)
            .map(|pos| q.remove(pos)),
        Err(_) => None,
    };
    if let Some(p) = pending {
        unsafe {
            let _ = p.args.SetState(if allow {
                COREWEBVIEW2_PERMISSION_STATE_ALLOW
            } else {
                COREWEBVIEW2_PERMISSION_STATE_DENY
            });
            let _ = p.deferral.Complete();
        }
    }
}

/// Tolak semua permintaan izin yang masih menggantung (aplikasi
/// ditutup / data dihapus) supaya halaman tidak menunggu selamanya.
pub fn deny_all_pending_permissions() {
    let pending = match PENDING_PERMISSIONS.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    };
    for p in pending {
        unsafe {
            let _ = p.args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
            let _ = p.deferral.Complete();
        }
    }
}

/// Antrean permintaan jendela baru: (id tab induk, URL tujuan).
/// Handler COM berjalan di thread UI yang sama, tetapi URL berupa
/// String tidak bisa lewat WPARAM/LPARAM, jadi dititipkan di sini
/// dan diambil app.rs saat pesan EVENT_NEW_WINDOW diproses.
static NEW_WINDOWS: std::sync::Mutex<Vec<(usize, String)>> = std::sync::Mutex::new(Vec::new());

/// Ambil semua permintaan jendela baru yang antre.
pub fn take_new_windows() -> Vec<(usize, String)> {
    match NEW_WINDOWS.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    }
}

/// Satu tab yang hidup: controller + webview + token event untuk dilepas.
pub struct TabView {
    controller: ICoreWebView2Controller,
    webview: ICoreWebView2,
    token_source: i64,
    token_title: i64,
    token_nav: i64,
    token_new_window: i64,
    token_permission: i64,
    token_web_resource: i64,
    token_accel: i64,
    token_favicon: Option<i64>,
    token_fullscreen: i64,
    token_audio: Option<i64>,
    token_muted: Option<i64>,
}

/// Buat environment WebView2 bersama untuk semua tab.
/// Bila `user_data_folder` diberikan (mis. `%APPDATA%\Launara\WebView2`),
/// profil WebView2 disimpan di sana alih-alih di samping `launara.exe`.
/// Gagal bila WebView2 Runtime tidak terpasang di mesin pengguna.
pub fn create_environment(
    user_data_folder: Option<&std::path::Path>,
) -> Result<ICoreWebView2Environment, String> {
    let udf = user_data_folder.and_then(|dir| {
        let _ = std::fs::create_dir_all(dir);
        dir.to_str().map(|s| s.to_string())
    });
    let (tx, rx) = std::sync::mpsc::channel();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            if let Some(dir) = udf.as_deref() {
                let wide = CoTaskMemPWSTR::from(dir);
                CreateCoreWebView2EnvironmentWithOptions(
                    PCWSTR::null(),
                    *wide.as_ref().as_pcwstr(),
                    None,
                    &handler,
                )
                .map_err(webview2_com::Error::WindowsError)
            } else {
                CreateCoreWebView2Environment(&handler).map_err(webview2_com::Error::WindowsError)
            }
        }),
        Box::new(move |error_code, environment| {
            error_code?;
            let env = environment.ok_or_else(|| WinError::from(E_POINTER))?;
            tx.send(env).expect("kirim environment");
            Ok(())
        }),
    )
    .map_err(|e| format!("{e:?}"))?;
    rx.recv()
        .map_err(|_| "environment tidak terkirim".to_string())
}

/// Buat controller baru untuk satu tab di dalam jendela `parent`,
/// daftarkan event, lalu navigasi ke `url`.
pub fn create_tab_view(
    env: &ICoreWebView2Environment,
    parent: HWND,
    tab_id: usize,
    url: &str,
) -> Result<TabView, String> {
    let env_for_res = env.clone();
    let env = env.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            env.CreateCoreWebView2Controller(parent, &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error_code, controller| {
            error_code?;
            let controller = controller.ok_or_else(|| WinError::from(E_POINTER))?;
            tx.send(controller).expect("kirim controller");
            Ok(())
        }),
    )
    .map_err(|e| format!("{e:?}"))?;
    let controller = rx
        .recv()
        .map_err(|_| "controller tidak terkirim".to_string())?;

    let webview = unsafe { controller.CoreWebView2() }.map_err(|e| format!("{e:?}"))?;

    // Event diteruskan sebagai pesan ke jendela utama supaya seluruh
    // perubahan state terjadi di satu tempat (wndproc app.rs).
    let post = move |kind: isize| {
        let _ = unsafe { PostMessageW(Some(parent), WM_TAB_EVENT, WPARAM(tab_id), LPARAM(kind)) };
    };
    let (
        mut token_source,
        mut token_title,
        mut token_nav,
        mut token_new_window,
        mut token_permission,
        mut token_web_resource,
    ) = (0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    unsafe {
        let p = post;
        webview
            .add_SourceChanged(
                &SourceChangedEventHandler::create(Box::new(move |_, _| {
                    p(EVENT_SOURCE);
                    Ok(())
                })),
                &mut token_source,
            )
            .map_err(|e| format!("{e:?}"))?;
        let p = post;
        webview
            .add_DocumentTitleChanged(
                &DocumentTitleChangedEventHandler::create(Box::new(move |_, _| {
                    p(EVENT_TITLE);
                    Ok(())
                })),
                &mut token_title,
            )
            .map_err(|e| format!("{e:?}"))?;
        let p = post;
        webview
            .add_NavigationCompleted(
                &NavigationCompletedEventHandler::create(Box::new(move |_, _| {
                    p(EVENT_NAV_DONE);
                    Ok(())
                })),
                &mut token_nav,
            )
            .map_err(|e| format!("{e:?}"))?;
        // Tautan yang meminta jendela baru tidak dibuka sebagai
        // jendela popup WebView2; Launara membukanya sebagai tab anak
        // supaya Jejak Tab mencatat induknya (F2). SetHandled(true)
        // menahan popup bawaan. Konsekuensi jujur: window.open dari
        // situs (mis. jendela login OAuth) juga menjadi tab biasa.
        webview
            .add_NewWindowRequested(
                &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        {
                            let mut pwstr = PWSTR::null();
                            let uri = if args.Uri(&mut pwstr).is_ok() {
                                CoTaskMemPWSTR::from(pwstr).to_string()
                            } else {
                                String::new()
                            };
                            let _ = args.SetHandled(true);
                            if !uri.is_empty() {
                                if let Ok(mut q) = NEW_WINDOWS.lock() {
                                    q.push((tab_id, uri));
                                }
                                post(EVENT_NEW_WINDOW);
                            }
                        }
                    }
                    Ok(())
                })),
                &mut token_new_window,
            )
            .map_err(|e| format!("{e:?}"))?;
        // Izin Terlihat (F6): keputusan tersimpan diterapkan
        // langsung; permintaan baru ditahan deferral dan diteruskan
        // ke panel Izin. Selama menunggu, izin BELUM diberikan
        // (keadaan aman), halaman menunggu keputusan pengguna.
        webview
            .add_PermissionRequested(
                &PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        let mut pwstr = PWSTR::null();
                        let uri = if args.Uri(&mut pwstr).is_ok() {
                            CoTaskMemPWSTR::from(pwstr).to_string()
                        } else {
                            String::new()
                        };
                        let mut kind = COREWEBVIEW2_PERMISSION_KIND(0);
                        let _ = args.PermissionKind(&mut kind);
                        let domain = crate::bukti::domain_of(&uri).unwrap_or_default();
                        let decision = PERMISSION_DECISIONS.lock().ok().and_then(|d| {
                            let izins: Vec<crate::bukti::Izin> = d
                                .iter()
                                .map(|(domain, kind, allow)| crate::bukti::Izin {
                                    domain: domain.clone(),
                                    kind: *kind,
                                    allow: *allow,
                                })
                                .collect();
                            crate::bukti::permission_decision(&izins, &domain, kind.0)
                        });
                        match decision {
                            Some(allow) => {
                                let _ = args.SetState(if allow {
                                    COREWEBVIEW2_PERMISSION_STATE_ALLOW
                                } else {
                                    COREWEBVIEW2_PERMISSION_STATE_DENY
                                });
                            }
                            None => {
                                if let Ok(deferral) = args.GetDeferral() {
                                    let req_id = NEXT_PERMISSION_ID
                                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                    if let Ok(mut q) = PENDING_PERMISSIONS.lock() {
                                        q.push(PendingPermission {
                                            req_id,
                                            args,
                                            deferral,
                                        });
                                    }
                                    if let Ok(mut q) = PERMISSION_QUEUE.lock() {
                                        q.push((req_id, tab_id, uri, kind.0));
                                    }
                                    post(EVENT_PERMISSION);
                                } else {
                                    // Tanpa deferral tidak bisa menunggu:
                                    // tolak, jangan beri diam-diam.
                                    let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                                }
                            }
                        }
                    }
                    Ok(())
                })),
                &mut token_permission,
            )
            .map_err(|e| format!("{e:?}"))?;
        // Pemblokir pelacak & iklan pihak ketiga ringan (WebResourceRequested).
        let _ = webview.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
        let _ = webview.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |sender, args| {
                if !BLOCKER_ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
                    return Ok(());
                }
                let Some(args) = args else {
                    return Ok(());
                };
                let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT(0);
                if args.ResourceContext(&mut ctx).is_ok()
                    && ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT
                {
                    return Ok(());
                }
                let req_url = if let Ok(req) = args.Request() {
                    let mut pwstr = PWSTR::null();
                    if req.Uri(&mut pwstr).is_ok() {
                        CoTaskMemPWSTR::from(pwstr).to_string()
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };
                if req_url.is_empty() {
                    return Ok(());
                }
                let page_url = if let Some(wv) = sender {
                    let mut pwstr = PWSTR::null();
                    if wv.Source(&mut pwstr).is_ok() {
                        CoTaskMemPWSTR::from(pwstr).to_string()
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };
                let allowed = BLOCKER_ALLOW
                    .lock()
                    .map(|l| l.clone())
                    .unwrap_or_default();
                if crate::settings::should_block_resource(&req_url, &page_url, true, &allowed) {
                    if let Ok(resp) = env_for_res.CreateWebResourceResponse(
                        None,
                        204,
                        w!("No Content"),
                        w!(""),
                    ) {
                        let _ = args.SetResponse(&resp);
                        BLOCKED_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                }
                Ok(())
            })),
            &mut token_web_resource,
        );
    }

    let token_accel = attach_accelerator_handler(&controller, parent)?;
    let mut token_fullscreen = 0i64;
    unsafe {
        let p = post;
        webview
            .add_ContainsFullScreenElementChanged(
                &ContainsFullScreenElementChangedEventHandler::create(Box::new(move |_, _| {
                    p(EVENT_FULLSCREEN);
                    Ok(())
                })),
                &mut token_fullscreen,
            )
            .map_err(|e| format!("{e:?}"))?;
    }
    let mut token_audio = None;
    let mut token_muted = None;
    {
        use windows::core::Interface;
        if let Ok(wv8) = webview.cast::<ICoreWebView2_8>() {
            let mut ta = 0i64;
            let p = post;
            if unsafe {
                wv8.add_IsDocumentPlayingAudioChanged(
                    &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |_, _| {
                        p(EVENT_AUDIO);
                        Ok(())
                    })),
                    &mut ta,
                )
            }
            .is_ok()
            {
                token_audio = Some(ta);
            }
            let mut tm = 0i64;
            let p = post;
            if unsafe {
                wv8.add_IsMutedChanged(
                    &IsMutedChangedEventHandler::create(Box::new(move |_, _| {
                        p(EVENT_AUDIO);
                        Ok(())
                    })),
                    &mut tm,
                )
            }
            .is_ok()
            {
                token_muted = Some(tm);
            }
        }
    }
    let mut token_favicon = None;
    {
        use windows::core::Interface;
        if let Ok(wv15) = webview.cast::<ICoreWebView2_15>() {
            let mut tok = 0i64;
            let res = unsafe {
                wv15.add_FaviconChanged(
                    &FaviconChangedEventHandler::create(Box::new(move |sender, _| {
                        if let Some(wv) = sender {
                            if let Ok(wv15) = wv.cast::<ICoreWebView2_15>() {
                                request_favicon_png(&wv15, parent, tab_id);
                            }
                        }
                        Ok(())
                    })),
                    &mut tok,
                )
            };
            if res.is_ok() {
                token_favicon = Some(tok);
            }
        }
    }

    let view = TabView {
        controller,
        webview,
        token_source,
        token_title,
        token_nav,
        token_new_window,
        token_permission,
        token_web_resource,
        token_accel,
        token_favicon,
        token_fullscreen,
        token_audio,
        token_muted,
    };
    view.navigate(url);
    Ok(view)
}

impl TabView {
    pub fn navigate(&self, url: &str) {
        let wide = CoTaskMemPWSTR::from(url);
        unsafe {
            let _ = self.webview.Navigate(*wide.as_ref().as_pcwstr());
        }
    }

    pub fn go_back(&self) {
        unsafe {
            let _ = self.webview.GoBack();
        }
    }

    pub fn go_forward(&self) {
        unsafe {
            let _ = self.webview.GoForward();
        }
    }

    pub fn reload(&self) {
        unsafe {
            let _ = self.webview.Reload();
        }
    }

    pub fn can_go_back(&self) -> bool {
        let mut value = windows::core::BOOL(0);
        unsafe { self.webview.CanGoBack(&mut value).is_ok() && value.as_bool() }
    }

    pub fn can_go_forward(&self) -> bool {
        let mut value = windows::core::BOOL(0);
        unsafe { self.webview.CanGoForward(&mut value).is_ok() && value.as_bool() }
    }

    /// URL saat ini menurut WebView2 (setelah redirect dan sebagainya).
    pub fn source(&self) -> Option<String> {
        let mut pwstr = PWSTR::null();
        unsafe {
            self.webview.Source(&mut pwstr).ok()?;
        }
        Some(CoTaskMemPWSTR::from(pwstr).to_string())
    }

    /// Judul dokumen saat ini.
    pub fn title(&self) -> Option<String> {
        let mut pwstr = PWSTR::null();
        unsafe {
            self.webview.DocumentTitle(&mut pwstr).ok()?;
        }
        Some(CoTaskMemPWSTR::from(pwstr).to_string())
    }

    pub fn set_bounds(&self, rect: RECT) {
        unsafe {
            let _ = self.controller.SetBounds(rect);
        }
    }

    pub fn set_visible(&self, visible: bool) {
        unsafe {
            let _ = self.controller.SetIsVisible(visible);
        }
    }

    /// Minta WebView2 membekukan tab ini (`ICoreWebView2_3::TrySuspend`,
    /// mekanisme sleeping tabs Edge): timer/animasi berhenti, memori
    /// renderer bisa diambil OS, DOM dan posisi scroll tetap utuh.
    /// Syarat API: controller harus tidak terlihat, jadi pemanggil
    /// memastikan tab ini bukan tab aktif. Hasilnya asinkron: handler
    /// meneruskan EVENT_SLEEP_OK / EVENT_SLEEP_FAIL ke jendela utama.
    /// Mengembalikan false bila permintaan bahkan tidak bisa dikirim
    /// (antarmuka _3 tidak tersedia di runtime lama).
    pub fn try_suspend(&self, parent: HWND, tab_id: usize) -> bool {
        use windows::core::Interface;
        let Ok(webview3) = self.webview.cast::<ICoreWebView2_3>() else {
            return false;
        };
        let handler = TrySuspendCompletedHandler::create(Box::new(move |error, success| {
            let kind = if error.is_ok() && success {
                EVENT_SLEEP_OK
            } else {
                EVENT_SLEEP_FAIL
            };
            let _ =
                unsafe { PostMessageW(Some(parent), WM_TAB_EVENT, WPARAM(tab_id), LPARAM(kind)) };
            Ok(())
        }));
        unsafe { webview3.TrySuspend(&handler).is_ok() }
    }

    /// Bangunkan tab beku tanpa reload. WebView2 juga otomatis resume
    /// saat controller dibuat terlihat, tetapi memanggil Resume
    /// eksplisit membuat urutannya jelas sebelum tab ditampilkan.
    pub fn resume(&self) {
        use windows::core::Interface;
        if let Ok(webview3) = self.webview.cast::<ICoreWebView2_3>() {
            unsafe {
                let _ = webview3.Resume();
            }
        }
        // Resume pada tab beku mengembalikan level ke NORMAL sendiri;
        // untuk tab yang hanya LOW (tidak beku) harus dikembalikan
        // manual, jadi selalu set NORMAL di sini.
        self.set_low_memory(false);
    }

    /// Turunkan/naikkan target pemakaian memori (`ICoreWebView2_19`).
    /// LOW adalah jalan tengah untuk tab yang menolak dibekukan:
    /// skrip tetap jalan, memori ditekan sebisa mungkin.
    pub fn set_low_memory(&self, low: bool) {
        use windows::core::Interface;
        if let Ok(webview19) = self.webview.cast::<ICoreWebView2_19>() {
            let level = if low {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            } else {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
            };
            unsafe {
                let _ = webview19.SetMemoryUsageTargetLevel(level);
            }
        }
    }

    /// Hapus semua cookie profil WebView2 (Pengaturan > Privasi).
    /// CookieManager melekat pada profil bersama, jadi memanggilnya
    /// dari satu tab menghapus cookie semua tab/ruang. Mengembalikan
    /// false bila antarmuka tidak tersedia di runtime lama.
    pub fn delete_all_cookies(&self) -> bool {
        use windows::core::Interface;
        let Ok(webview2) = self.webview.cast::<ICoreWebView2_2>() else {
            return false;
        };
        unsafe {
            match webview2.CookieManager() {
                Ok(manager) => manager.DeleteAllCookies().is_ok(),
                Err(_) => false,
            }
        }
    }

    /// Jalankan skrip di halaman; hasil JSON antre dan diteruskan
    /// sebagai EVENT_SCRIPT dengan tujuan `purpose` (SCRIPT_*).
    pub fn execute_script(&self, parent: HWND, tab_id: usize, purpose: usize, script: &str) {
        let js = CoTaskMemPWSTR::from(script);
        let handler = ExecuteScriptCompletedHandler::create(Box::new(move |error, result| {
            // result sudah String JSON hasil konversi macro crate.
            let text = if error.is_ok() { result } else { String::new() };
            if let Ok(mut q) = SCRIPT_RESULTS.lock() {
                q.push((tab_id, purpose, text));
            }
            let _ = unsafe {
                PostMessageW(
                    Some(parent),
                    WM_TAB_EVENT,
                    WPARAM(tab_id),
                    LPARAM(EVENT_SCRIPT),
                )
            };
            Ok(())
        }));
        unsafe {
            let _ = self
                .webview
                .ExecuteScript(*js.as_ref().as_pcwstr(), &handler);
        }
    }

    /// Minta favicon PNG situs saat ini dari WebView2 secara asinkron.
    pub fn fetch_favicon(&self, parent: HWND, tab_id: usize) {
        use windows::core::Interface;
        if let Ok(wv15) = self.webview.cast::<ICoreWebView2_15>() {
            request_favicon_png(&wv15, parent, tab_id);
        }
    }

    /// True bila halaman saat ini menampilkan elemen fullscreen (mis. video).
    pub fn contains_fullscreen(&self) -> bool {
        let mut val = windows::core::BOOL(0);
        unsafe {
            self.webview
                .ContainsFullScreenElement(&mut val)
                .is_ok()
                && val.as_bool()
        }
    }

    /// Atur faktor zoom WebView2 (mis. 1.0 = 100%, 1.25 = 125%).
    pub fn set_zoom(&self, factor: f64) {
        unsafe {
            let _ = self.controller.SetZoomFactor(factor);
        }
    }

    /// True bila tab sedang memutar audio.
    pub fn is_playing_audio(&self) -> bool {
        use windows::core::Interface;
        let Ok(wv8) = self.webview.cast::<ICoreWebView2_8>() else {
            return false;
        };
        let mut val = windows::core::BOOL(0);
        unsafe { wv8.IsDocumentPlayingAudio(&mut val).is_ok() && val.as_bool() }
    }

    /// True bila tab sedang di-mute.
    pub fn is_muted(&self) -> bool {
        use windows::core::Interface;
        let Ok(wv8) = self.webview.cast::<ICoreWebView2_8>() else {
            return false;
        };
        let mut val = windows::core::BOOL(0);
        unsafe { wv8.IsMuted(&mut val).is_ok() && val.as_bool() }
    }

    /// Mute atau unmute audio tab ini.
    pub fn set_muted(&self, muted: bool) {
        use windows::core::Interface;
        if let Ok(wv8) = self.webview.cast::<ICoreWebView2_8>() {
            unsafe {
                let _ = wv8.SetIsMuted(muted);
            }
        }
    }

    /// Lepas event dan tutup controller. Dipanggil saat tab ditutup
    /// atau tab di-discard Mode Hemat (view menjadi None).
    pub fn close(self) {
        unsafe {
            let _ = self.webview.remove_SourceChanged(self.token_source);
            let _ = self.webview.remove_DocumentTitleChanged(self.token_title);
            let _ = self.webview.remove_NavigationCompleted(self.token_nav);
            let _ = self
                .webview
                .remove_NewWindowRequested(self.token_new_window);
            let _ = self
                .webview
                .remove_PermissionRequested(self.token_permission);
            let _ = self
                .webview
                .remove_WebResourceRequested(self.token_web_resource);
            let _ = self
                .webview
                .remove_ContainsFullScreenElementChanged(self.token_fullscreen);
            if self.token_audio.is_some() || self.token_muted.is_some() {
                use windows::core::Interface;
                if let Ok(wv8) = self.webview.cast::<ICoreWebView2_8>() {
                    if let Some(ta) = self.token_audio {
                        let _ = wv8.remove_IsDocumentPlayingAudioChanged(ta);
                    }
                    if let Some(tm) = self.token_muted {
                        let _ = wv8.remove_IsMutedChanged(tm);
                    }
                }
            }
            if let Some(tok) = self.token_favicon {
                use windows::core::Interface;
                if let Ok(wv15) = self.webview.cast::<ICoreWebView2_15>() {
                    let _ = wv15.remove_FaviconChanged(tok);
                }
            }
            let _ = self
                .controller
                .remove_AcceleratorKeyPressed(self.token_accel);
            let _ = self.controller.Close();
        }
    }
}

/// Controller WebView2 ringan khusus isi panel samping modern (HTML/CSS lokal).
/// Hanya dibuat saat panel dibuka dan ditutup penuh saat panel ditutup.
pub struct PanelView {
    controller: ICoreWebView2Controller,
    webview: ICoreWebView2,
    token_msg: i64,
    token_accel: i64,
}

pub fn create_panel_view(
    env: &ICoreWebView2Environment,
    parent: HWND,
) -> Result<PanelView, String> {
    let env = env.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            env.CreateCoreWebView2Controller(parent, &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error_code, controller| {
            error_code?;
            let controller = controller.ok_or_else(|| WinError::from(E_POINTER))?;
            tx.send(controller).expect("kirim panel controller");
            Ok(())
        }),
    )
    .map_err(|e| format!("{e:?}"))?;
    let controller = rx
        .recv()
        .map_err(|_| "panel controller tidak terkirim".to_string())?;
    let webview = unsafe { controller.CoreWebView2() }.map_err(|e| format!("{e:?}"))?;

    let mut token_msg = 0i64;
    unsafe {
        webview
            .add_WebMessageReceived(
                &WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        let mut raw = PWSTR::null();
                        if args.TryGetWebMessageAsString(&mut raw).is_ok() && !raw.is_null() {
                            let s = raw.to_string().unwrap_or_default();
                            windows::Win32::System::Com::CoTaskMemFree(Some(
                                raw.0 as *const core::ffi::c_void,
                            ));
                            if !s.is_empty() {
                                if let Ok(mut q) = PANEL_MESSAGES.lock() {
                                    q.push(s);
                                }
                                let _ = PostMessageW(
                                    Some(parent),
                                    WM_PANEL_MSG,
                                    WPARAM(0),
                                    LPARAM(0),
                                );
                            }
                        }
                    }
                    Ok(())
                })),
                &mut token_msg,
            )
            .map_err(|e| format!("{e:?}"))?;
    }
    let token_accel = attach_accelerator_handler(&controller, parent)?;
    Ok(PanelView {
        controller,
        webview,
        token_msg,
        token_accel,
    })
}

impl PanelView {
    pub fn set_html(&self, html: &str) {
        let wide = CoTaskMemPWSTR::from(html);
        unsafe {
            let _ = self.webview.NavigateToString(*wide.as_ref().as_pcwstr());
        }
    }

    pub fn set_bounds(&self, bounds: RECT) {
        unsafe {
            let _ = self.controller.SetBounds(bounds);
        }
    }

    pub fn set_visible(&self, visible: bool) {
        unsafe {
            let _ = self.controller.SetIsVisible(visible);
        }
    }

    pub fn close(self) {
        unsafe {
            let _ = self.webview.remove_WebMessageReceived(self.token_msg);
            let _ = self
                .controller
                .remove_AcceleratorKeyPressed(self.token_accel);
            let _ = self.controller.Close();
        }
    }
}

/// Pesan ramah bila WebView2 Runtime tidak ada.
pub fn runtime_missing_message() -> &'static str {
    "WebView2 Runtime tidak ditemukan. Pasang Microsoft Edge WebView2 Runtime, lalu jalankan Launara lagi."
}

#[cfg(test)]
mod tests {
    use super::is_browser_accelerator;

    #[test]
    fn browser_accelerator_filter() {
        assert!(is_browser_accelerator(true, false, false, 0x54)); // Ctrl+T
        assert!(is_browser_accelerator(true, false, false, 0x57)); // Ctrl+W
        assert!(is_browser_accelerator(true, false, false, 0x4C)); // Ctrl+L
        assert!(is_browser_accelerator(true, false, false, 0x52)); // Ctrl+R
        assert!(is_browser_accelerator(true, true, false, 0x4B)); // Ctrl+Shift+K
        assert!(is_browser_accelerator(true, true, false, 0x41)); // Ctrl+Shift+A
        assert!(is_browser_accelerator(false, false, true, 0x25)); // Alt+Left
        assert!(is_browser_accelerator(false, false, false, 0x75)); // F6
        assert!(is_browser_accelerator(false, false, false, 0x7A)); // F11
        assert!(is_browser_accelerator(true, true, false, 0x54)); // Ctrl+Shift+T
        assert!(is_browser_accelerator(true, false, false, 0xBB)); // Ctrl++
        assert!(is_browser_accelerator(true, false, false, 0xBD)); // Ctrl+-
        assert!(is_browser_accelerator(true, false, false, 0x30)); // Ctrl+0
        // Tombol milik halaman tidak boleh dicegat
        assert!(!is_browser_accelerator(true, false, false, 0x43)); // Ctrl+C
        assert!(!is_browser_accelerator(true, false, false, 0x56)); // Ctrl+V
        assert!(!is_browser_accelerator(true, false, false, 0x41)); // Ctrl+A
        assert!(!is_browser_accelerator(false, false, false, 0x41)); // 'a'
    }
}
