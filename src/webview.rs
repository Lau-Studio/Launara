//! Lapisan WebView2: environment, satu controller per tab, navigasi,
//! dan event yang diteruskan ke jendela utama sebagai pesan Win32.
//!
//! Pembuatan environment/controller memakai `wait_for_async_operation`
//! dari webview2-com, yang memompa message loop sampai operasi selesai.
//! Itu membuat alur pembuatan tab sinkron dan sederhana; pemanggil
//! (app.rs) menjaga agar tidak terjadi reentransi saat memompa.

use windows::core::{w, Error as WinError, PCWSTR, PWSTR};
use windows::Win32::Foundation::{E_POINTER, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2Environment, CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2,
    ICoreWebView2Controller, ICoreWebView2Controller2, ICoreWebView2Deferral,
    ICoreWebView2DownloadOperation, ICoreWebView2Environment, ICoreWebView2Environment10,
    ICoreWebView2Environment8, ICoreWebView2Environment9, ICoreWebView2EnvironmentOptions,
    ICoreWebView2NewWindowRequestedEventArgs, ICoreWebView2PermissionRequestedEventArgs,
    ICoreWebView2Profile2, ICoreWebView2Profile3, ICoreWebView2Profile7, ICoreWebView2Settings2,
    ICoreWebView2Settings4, ICoreWebView2_11, ICoreWebView2_13, ICoreWebView2_15, ICoreWebView2_16,
    ICoreWebView2_19, ICoreWebView2_2, ICoreWebView2_3, ICoreWebView2_4, ICoreWebView2_8,
    COREWEBVIEW2_COLOR, COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND,
    COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON, COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED,
    COREWEBVIEW2_DOWNLOAD_STATE, COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED,
    COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED, COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG,
    COREWEBVIEW2_KEY_EVENT_KIND, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
    COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC,
    COREWEBVIEW2_PERMISSION_KIND, COREWEBVIEW2_PERMISSION_STATE_ALLOW,
    COREWEBVIEW2_PERMISSION_STATE_DENY, COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK,
    COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT, COREWEBVIEW2_PRINT_DIALOG_KIND_BROWSER,
    COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE, COREWEBVIEW2_PROCESS_KIND,
    COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BALANCED, COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_NONE,
    COREWEBVIEW2_WEB_ERROR_STATUS, COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED,
    COREWEBVIEW2_WEB_ERROR_STATUS_CLIENT_CERTIFICATE_CONTAINS_ERRORS,
    COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED,
    COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET, COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED,
    COREWEBVIEW2_WEB_ERROR_STATUS_ERROR_HTTP_INVALID_SERVER_RESPONSE,
    COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED,
    COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED,
    COREWEBVIEW2_WEB_ERROR_STATUS_REDIRECT_FAILED,
    COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE, COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT,
    COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN,
    COREWEBVIEW2_WEB_ERROR_STATUS_VALID_AUTHENTICATION_CREDENTIALS_REQUIRED,
    COREWEBVIEW2_WEB_ERROR_STATUS_VALID_PROXY_AUTHENTICATION_REQUIRED,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT,
};
use webview2_com::{
    AcceleratorKeyPressedEventHandler, AddScriptToExecuteOnDocumentCreatedCompletedHandler,
    BrowserExtensionEnableCompletedHandler, BrowserExtensionRemoveCompletedHandler,
    BytesReceivedChangedEventHandler, CallDevToolsProtocolMethodCompletedHandler,
    ClearBrowsingDataCompletedHandler, CoTaskMemPWSTR,
    ContainsFullScreenElementChangedEventHandler, ContextMenuRequestedEventHandler,
    CoreWebView2EnvironmentOptions, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, CustomItemSelectedEventHandler,
    DocumentTitleChangedEventHandler, DownloadStartingEventHandler, ExecuteScriptCompletedHandler,
    FaviconChangedEventHandler, GetFaviconCompletedHandler, HistoryChangedEventHandler,
    IsDocumentPlayingAudioChangedEventHandler, IsMutedChangedEventHandler,
    NavigationCompletedEventHandler, NavigationStartingEventHandler,
    NewWindowRequestedEventHandler, PermissionRequestedEventHandler, ProcessFailedEventHandler,
    ProfileAddBrowserExtensionCompletedHandler, ProfileGetBrowserExtensionsCompletedHandler,
    SourceChangedEventHandler, StateChangedEventHandler, TrySuspendCompletedHandler,
    WebMessageReceivedEventHandler, WebResourceRequestedEventHandler,
    WindowCloseRequestedEventHandler, ZoomFactorChangedEventHandler,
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
/// Sengaja tidak mencegat Ctrl+C/V/X/A/Z atau tombol ketik halaman.
static FULLSCREEN_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_fullscreen_active(on: bool) {
    FULLSCREEN_ACTIVE.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_fullscreen_active() -> bool {
    FULLSCREEN_ACTIVE.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn is_browser_accelerator(ctrl: bool, shift: bool, alt: bool, vk: u16) -> bool {
    if !ctrl && !shift && !alt && vk == 0x1B && (is_zap_picker_armed() || is_fullscreen_active()) {
        // Esc saat Element Picker (Zap Mode) atau fullscreen aktif diteruskan ke host.
        return true;
    }
    if !ctrl && !alt && matches!(vk, 0x74 | 0x75 | 0x7A) {
        // F5 (muat ulang) / F6 (fokus chrome) / F11 (fullscreen browser)
        return true;
    }
    if ctrl && !alt {
        return match vk {
            0x09 | 0x21 | 0x22 => true,    // Ctrl+Tab (+Shift), Ctrl+PgUp, Ctrl+PgDn
            0x31..=0x39 if !shift => true, // Ctrl+1..9 (lompat tab)
            0x42 | 0x54 | 0x4B | 0x50 => true, // B, T, K, P (aktif baik tanpa maupun dengan Shift)
            0x57 | 0x4C | 0x52 | 0x44 | 0x46 | 0x48 | 0x4A | 0xBC if !shift => true, // W, L, R, D, F, H (History), J, ',' (tanpa Shift agar Ctrl+Shift+F/H/J/R tetap milik halaman/DevTools)
            0xBB | 0x6B | 0xBD | 0x6D | 0x30 | 0x60 => true, // Zoom + / - / 0
            0x41 | 0x45 | 0x4E | 0x47 | 0x53 | 0x55 if shift => true, // Ctrl+Shift+A, E (Extensions), N (InPrivate), G (Tab Group), S (Split View), U (Burn Tab)
            _ => false,
        };
    }
    if alt && !ctrl {
        return matches!(vk, 0x25 | 0x27 | 0x44 | 0x50 | 0x52); // Alt+Left, Alt+Right, Alt+D, Alt+P (PiP), Alt+R (Reader)
    }
    false
}

static PANEL_MESSAGES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
static MUSIC_TAB_IDS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<usize>>> =
    std::sync::OnceLock::new();

pub fn set_music_tab(tab_id: usize, is_music: bool) {
    let lock =
        MUSIC_TAB_IDS.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
    if let Ok(mut set) = lock.lock() {
        if is_music {
            set.insert(tab_id);
        } else {
            set.remove(&tab_id);
        }
    }
}

fn is_music_tab(tab_id: usize) -> bool {
    MUSIC_TAB_IDS
        .get()
        .and_then(|m| m.lock().ok())
        .is_some_and(|set| set.contains(&tab_id))
}

pub fn take_panel_messages() -> Vec<String> {
    match PANEL_MESSAGES.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    }
}

pub fn post_panel_message(target: HWND, msg: String) {
    if let Ok(mut q) = PANEL_MESSAGES.lock() {
        q.push(msg);
    }
    unsafe {
        let _ = PostMessageW(Some(target), WM_PANEL_MSG, WPARAM(0), LPARAM(0));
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
/// Pembaruan progres atau status unduhan antre di `take_download_updates`.
pub const EVENT_DOWNLOAD: isize = 12;
/// Permintaan popup OAuth/window.open dengan `window.opener` antre di `take_popup_requests`.
pub const EVENT_POPUP_WINDOW: isize = 13;
/// Proses renderer WebView2 crash (`ProcessFailed`) — app.rs pulihkan otomatis.
pub const EVENT_PROCESS_FAILED: isize = 14;
/// Halaman memanggil `window.close()` — tutup tab dengan aman.
pub const EVENT_WINDOW_CLOSE: isize = 15;
/// Faktor zoom berubah (mis. Ctrl+Scroll / pinch) — sinkronkan state tab.
pub const EVENT_ZOOM_CHANGED: isize = 16;
/// Riwayat Back/Forward berubah (termasuk SPA `pushState`).
pub const EVENT_HISTORY_CHANGED: isize = 17;
/// Navigasi gagal (jaringan/DNS/SSL) — tampilkan halaman error kustom Launara.
pub const EVENT_NAV_ERROR: isize = 18;
/// Item menu klik kanan "Simpan ke Kapsul Bukti" dipilih pengguna.
pub const EVENT_CONTEXT_KAPSUL: isize = 19;
/// Proses browser utama WebView2 berhenti (`BROWSER_PROCESS_EXITED`) — environment harus dibuat ulang.
pub const EVENT_BROWSER_PROCESS_EXITED: isize = 20;

/// Klasifikasikan `COREWEBVIEW2_PROCESS_FAILED_KIND`:
/// - `BROWSER_PROCESS_EXITED` -> buat ulang environment & controller aktif.
/// - `RENDER_PROCESS_EXITED` / `RENDER_PROCESS_UNRESPONSIVE` -> muat ulang tab tersebut.
/// - Subframe/GPU/Utility/Sandbox (`FRAME_RENDER_PROCESS_EXITED`, `GPU_PROCESS_EXITED`, dll.) ->
///   dipulihkan otomatis oleh Chromium tanpa me-reload paksa halaman utama pengguna.
pub fn classify_process_failed_kind(kind: i32) -> Option<isize> {
    match COREWEBVIEW2_PROCESS_FAILED_KIND(kind) {
        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => {
            Some(EVENT_BROWSER_PROCESS_EXITED)
        }
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
        | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE => {
            Some(EVENT_PROCESS_FAILED)
        }
        _ => None,
    }
}

static CONTEXT_KAPSULS: std::sync::Mutex<Vec<(usize, String)>> = std::sync::Mutex::new(Vec::new());
static CONTEXT_MENU_EN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static LINK_PEEK_DELAY_MS: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(700);
static LINK_PEEK_NONCE: std::sync::OnceLock<u64> = std::sync::OnceLock::new();

pub fn set_context_menu_en(en: bool) {
    CONTEXT_MENU_EN.store(en, std::sync::atomic::Ordering::Relaxed);
}

pub fn set_link_peek_delay_ms(ms: u16) {
    LINK_PEEK_DELAY_MS.store(ms, std::sync::atomic::Ordering::Relaxed);
}

pub fn link_peek_delay_ms() -> u16 {
    LINK_PEEK_DELAY_MS.load(std::sync::atomic::Ordering::Relaxed)
}

fn link_peek_nonce() -> u64 {
    *LINK_PEEK_NONCE.get_or_init(|| {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        let pid = std::process::id() as u64;
        let mut x = nanos ^ (pid.wrapping_mul(0xBF58_476D_1CE4_E5B9));
        x ^= x >> 30;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 27;
        x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    })
}

/// Validasi ketat URL untuk Link Peek (case-insensitive `http://` atau `https://`, <= 2048 byte,
/// tanpa karakter kontrol, dan menolak alamat lokal/intranet untuk mencegah SSRF).
pub fn is_peekable_url(url: &str) -> bool {
    let u = url.trim();
    if u.len() < 10 || u.len() > 2048 {
        return false;
    }
    if u.bytes().any(|b| b < 0x20 || b == 0x7F) {
        return false;
    }
    let Some((_, host, _, _)) = crate::ui::link_peek_view::parse_http_url(u) else {
        return false;
    };
    !crate::ui::link_peek_view::is_private_or_local_host(&host)
}

/// Skrip event-driven Link Peek (0 polling, 0 timer saat diam).
/// - Hover biasa: hanya tautan teks murni ke domain eksternal (bukan kartu/media/nav/header/footer/aside).
/// - `Shift + Hover`: intip instan (~120ms), termasuk tautan same-domain (mis. Wikipedia / GitHub Issues).
pub fn build_link_peek_init_js(delay_ms: u16) -> String {
    let nonce = link_peek_nonce();
    format!(
        r#"(function(){{
if(window!==window.top||window.__launaraPeekInit)return;
window.__launaraPeekInit=1;
window.__launaraPeekDelay={delay_ms};
var T=null,A=null,H='',SX=0,SY=0;
function clr(){{if(T){{clearTimeout(T);T=null;}}A=null;H='';}}
function isMediaOrCtrl(el){{
  if(!el||!el.tagName)return true;
  var t=el.tagName.toUpperCase();
  return t==='IMG'||t==='VIDEO'||t==='SVG'||t==='PATH'||t==='CANVAS'||t==='PICTURE'||t==='INPUT'||t==='BUTTON'||t==='SELECT'||t==='TEXTAREA'||t==='IFRAME';
}}
function validLink(a,target,allowSame){{
  if(!a||!a.href||isMediaOrCtrl(target))return '';
  if(a.hasAttribute('download'))return '';
  if(a.isContentEditable||a.closest('[contenteditable="true"]'))return '';
  var role=(a.getAttribute('role')||'').toLowerCase();
  if(role==='button'||role==='tab'||role==='menuitem'||a.hasAttribute('aria-haspopup'))return '';
  if(a.closest('nav,header,footer,aside,[role="navigation"],[role="banner"],[role="menubar"],[role="menu"],[role="tablist"],[role="toolbar"]'))return '';
  if(a.querySelector('div,img,video,picture,svg,canvas,figure,article,section,ul,ol,table,form,button,input'))return '';
  var cs=window.getComputedStyle?window.getComputedStyle(a):null;
  if(cs){{
    var dp=cs.display||'';
    if(dp.indexOf('flex')>=0||dp.indexOf('grid')>=0)return '';
  }}
  var txt=(a.innerText||a.textContent||'').trim();
  if(txt.length<2)return '';
  var r=a.getBoundingClientRect();
  if(r.width<=0||r.height<=0||r.height>60)return '';
  var h=a.href;
  if(!/^https?:\/\//i.test(h)||h.length>2048)return '';
  try{{
    var u=new URL(h);
    var lh=u.hostname.toLowerCase().replace(/^www\./,'');
    var ch=(location.hostname||'').toLowerCase().replace(/^www\./,'');
    if(!lh)return '';
    if(!allowSame&&lh===ch)return '';
    if(allowSame&&h.split('#')[0]===location.href.split('#')[0])return '';
  }}catch(_e){{return '';}}
  return h;
}}
function arm(a,h,x,y,d){{
  clr();
  A=a;H=h;SX=x;SY=y;
  T=setTimeout(function(){{
    var url=H,lbl=A?(A.innerText||A.textContent||'').replace(/\s+/g,' ').trim().slice(0,120):'';
    clr();
    if(url&&window.chrome&&window.chrome.webview){{
      window.chrome.webview.postMessage('peek:{nonce:016x}:'+url+(lbl?'\t'+lbl:''));
    }}
  }},d);
}}
document.addEventListener('pointerover',function(e){{
  var d=window.__launaraPeekDelay|0;
  if(d<=0||e.buttons!==0||e.pointerType==='touch')return;
  var shift=!!e.shiftKey;
  var a=e.target&&e.target.closest?e.target.closest('a[href]'):null;
  var h=validLink(a,e.target,shift);
  if(!h){{if(A&&(!a||a!==A))clr();return;}}
  if(a===A&&h===H)return;
  arm(a,h,e.clientX,e.clientY,shift?120:d);
}},true);
document.addEventListener('pointermove',function(e){{
  if(!A||!T)return;
  var d=window.__launaraPeekDelay|0;
  if(d<=0){{clr();return;}}
  if(Math.abs(e.clientX-SX)>5||Math.abs(e.clientY-SY)>5){{
    arm(A,H,e.clientX,e.clientY,e.shiftKey?120:d);
  }}
}},{{capture:true,passive:true}});
document.addEventListener('pointerout',function(e){{
  if(!A)return;
  var rel=e.relatedTarget;
  if(!rel||!A.contains(rel))clr();
}},true);
document.addEventListener('pointerdown',clr,true);
document.addEventListener('wheel',clr,{{capture:true,passive:true}});
document.addEventListener('scroll',clr,{{capture:true,passive:true}});
document.addEventListener('keydown',function(e){{if(e.key!=='Shift')clr();}},true);
window.addEventListener('blur',clr);
document.addEventListener('visibilitychange',clr);
}})();"#,
    )
}

/// Skrip ringan (0 polling) untuk mendeteksi warna latar/header aktual yang
/// menyentuh tepi atas & kiri viewport bagi tema `Adaptif` (seamless).
pub fn build_site_color_init_js() -> String {
    let nonce = link_peek_nonce();
    format!(
        r#"(function(){{
if(!window.__launaraBgOpenInit){{
  window.__launaraBgOpenInit=1;
  document.addEventListener('mousedown',function(e){{
    if(e.button===1||(e.button===0&&(e.ctrlKey||e.metaKey))){{
      if(e.target&&e.target.closest&&e.target.closest('a[href],area[href]')){{
        if(window.chrome&&window.chrome.webview){{
          window.chrome.webview.postMessage('bgopen:{nonce:016x}');
        }}
      }}
    }}
  }},{{capture:true,passive:true}});
}}
if(window!==window.top||window.__launaraSiteColorInit)return;
window.__launaraSiteColorInit=1;
var last='',tm=null;
function parseRgb(str){{
  if(!str)return null;
  var m=str.match(/rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)(?:\s*,\s*([0-9.]+))?\s*\)/i);
  if(!m)return null;
  var a=m[4]===undefined?1:parseFloat(m[4]);
  if(isNaN(a)||a<0.85)return null;
  var r=Math.max(0,Math.min(255,parseInt(m[1],10)));
  var g=Math.max(0,Math.min(255,parseInt(m[2],10)));
  var b=Math.max(0,Math.min(255,parseInt(m[3],10)));
  return ((1<<24)|(r<<16)|(g<<8)|b).toString(16).slice(1);
}}
function samplePoint(x,y){{
  if(!document.elementsFromPoint)return null;
  var vw=window.innerWidth||1;
  var els=document.elementsFromPoint(x,y);
  for(var i=0;i<els.length;i++){{
    var el=els[i];
    if(!el||el.nodeType!==1)continue;
    var isRoot=(el===document.body||el===document.documentElement);
    if(!isRoot){{
      var rc=el.getBoundingClientRect();
      if(rc.width<vw*0.45||rc.height<20)continue;
    }}
    var cs=getComputedStyle(el);
    if(!cs)continue;
    var c=parseRgb(cs.backgroundColor);
    if(c)return c;
  }}
  return null;
}}
function isRootInverted(){{
  try{{
    var f=getComputedStyle(document.documentElement).filter||'';
    var m=f.match(/invert\(\s*([0-9.]+)(%?)\s*\)/i);
    if(!m)return false;
    var v=parseFloat(m[1]);
    return m[2]==='%'?v>=60:v>=0.6;
  }}catch(_e){{return false;}}
}}
function invertHex(hex){{
  var r=255-parseInt(hex.slice(0,2),16);
  var g=255-parseInt(hex.slice(2,4),16);
  var b=255-parseInt(hex.slice(4,6),16);
  return ((1<<24)|(r<<16)|(g<<8)|b).toString(16).slice(1);
}}
function isDarkCanvas(){{
  try{{
    var cs=(getComputedStyle(document.documentElement).colorScheme||'').toLowerCase();
    if(cs.indexOf('dark')!==-1){{
      if(cs.indexOf('light')===-1)return true;
      return !!(window.matchMedia&&window.matchMedia('(prefers-color-scheme: dark)').matches);
    }}
  }}catch(_e){{}}
  return false;
}}
function detect(force){{
  try{{
    if(!document.documentElement)return;
    var vw=window.innerWidth||800;
    // 1. Prioritas utama: warna aktual yang benar-benar tergambar di tepi atas & kiri viewport
    //    (menghindari <meta name="theme-color"> yang sering berbeda dari latar halaman, mis. GitHub/YouTube).
    var hex=samplePoint(Math.min(24,vw*0.1),12)
      ||samplePoint(vw*0.5,12)
      ||samplePoint(12,80);
    // 2. Fallback: computed background body -> html.
    if(!hex&&document.body)hex=parseRgb(getComputedStyle(document.body).backgroundColor);
    if(!hex)hex=parseRgb(getComputedStyle(document.documentElement).backgroundColor);
    // 3. Fallback kanvas standar browser (ikuti color-scheme dark/light) untuk dokumen tanpa background eksplisit.
    if(!hex&&document.body&&location.protocol!=='about:')hex=isDarkCanvas()?'121212':'ffffff';
    if(hex&&isRootInverted())hex=invertHex(hex);
    if(hex&&(force||hex!==last)&&window.chrome&&window.chrome.webview){{
      last=hex;
      window.chrome.webview.postMessage('sitecolor:{nonce:016x}:'+hex);
    }}
  }}catch(_e){{}}
}}
window.__launaraDetectSiteColor=function(){{detect(true);}};
function sched(ms){{
  if(tm)clearTimeout(tm);
  tm=setTimeout(function(){{tm=null;detect(false);}},ms);
}}
function attachObservers(){{
  try{{
    var mo=new MutationObserver(function(){{sched(200);}});
    if(document.documentElement)mo.observe(document.documentElement,{{attributes:true,attributeFilter:['class','style','data-theme','data-color-mode','data-bs-theme','data-mode','data-darkreader-scheme','data-darkreader-mode','dark']}});
    if(document.body)mo.observe(document.body,{{attributes:true,attributeFilter:['class','style','data-theme','data-mode']}});
    if(document.head){{
      var hmo=new MutationObserver(function(muts){{
        for(var i=0;i<muts.length;i++){{
          var nodes=muts[i].addedNodes;
          for(var j=0;j<nodes.length;j++){{
            var tag=nodes[j].tagName;
            if(tag==='STYLE'||tag==='LINK'){{sched(250);return;}}
          }}
        }}
      }});
      hmo.observe(document.head,{{childList:true}});
    }}
  }}catch(_e){{}}
}}
if(document.readyState==='loading'){{
  document.addEventListener('DOMContentLoaded',function(){{attachObservers();detect(false);sched(450);}},{{once:true}});
}}else{{
  attachObservers();detect(false);sched(450);
}}
window.addEventListener('load',function(){{detect(false);sched(500);}},{{once:true}});
window.addEventListener('popstate',function(){{sched(300);}});
window.addEventListener('hashchange',function(){{sched(300);}});
}})();"#,
    )
}

pub fn take_context_kapsuls() -> Vec<(usize, String)> {
    match CONTEXT_KAPSULS.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    }
}

/// Helper ringan khusus halaman Chrome Web Store:
/// 1) menyembunyikan banner "Switch to Chrome to install extensions and themes",
/// 2) menambahkan tombol 1-klik "+ Add to Launara" di halaman detail ekstensi.
pub const CWS_HELPER_JS: &str = r#"(function(){
if(window.__launaraCwsHelper) return;
window.__launaraCwsHelper = true;
function findExtId(){
  var m = location.pathname.match(/\/([a-p]{32})(?:\/|$)/i);
  return m ? m[1].toLowerCase() : null;
}
function hideSwitchBanner(){
  var nodes = document.querySelectorAll('div, section, aside, [role="alert"], [role="banner"]');
  for(var i=0;i<nodes.length;i++){
    var el = nodes[i];
    if(el.dataset && el.dataset.launaraKeep) continue;
    var txt = (el.innerText || '').trim();
    if(txt.length > 0 && txt.length < 180 && /switch to chrome/i.test(txt) && /install chrome/i.test(txt)){
      if(el.clientHeight > 0 && el.clientHeight < 120){
        el.style.setProperty('display', 'none', 'important');
      }
    }
  }
}
function syncButton(){
  hideSwitchBanner();
  var id = findExtId();
  var btn = document.getElementById('launara-cws-install-btn');
  if(!id){
    if(btn) btn.remove();
    return;
  }
  if(!btn){
    btn = document.createElement('button');
    btn.id = 'launara-cws-install-btn';
    btn.dataset.launaraKeep = '1';
    btn.style.cssText = 'position:fixed;top:14px;right:20px;z-index:2147483647;background:#111;color:#fff;border:1px solid rgba(255,255,255,.28);border-radius:999px;padding:9px 18px;font:600 13px/1 system-ui,-apple-system,Segoe UI,sans-serif;cursor:pointer;box-shadow:0 6px 20px rgba(0,0,0,.38);display:flex;align-items:center;gap:8px;transition:transform .12s,opacity .12s;';
    btn.onmouseenter = function(){ btn.style.transform = 'scale(1.03)'; };
    btn.onmouseleave = function(){ btn.style.transform = 'scale(1)'; };
    document.body.appendChild(btn);
  }
  if(btn.dataset.extId !== id){
    btn.dataset.extId = id;
    btn.disabled = false;
    btn.textContent = '+ Add to Launara';
    btn.onclick = function(){
      if(window.chrome && window.chrome.webview){
        btn.disabled = true;
        btn.textContent = 'Installing in Launara...';
        window.chrome.webview.postMessage('ext:install_cws:' + id);
        setTimeout(function(){ btn.disabled = false; btn.textContent = '+ Add to Launara'; }, 6000);
      }
    };
  }
}
syncButton();
var timer = null;
var obs = new MutationObserver(function(){
  if(timer) return;
  timer = setTimeout(function(){ timer = null; syncButton(); }, 250);
});
obs.observe(document.documentElement, { childList: true, subtree: true });
window.addEventListener('popstate', syncButton);
})();"#;

/// Skrip toggle Mode Baca (`Alt+R`): overlay bersih bebas distraksi.
pub const READER_MODE_JS: &str = r#"(function(){
  var id='__launara_reader__';
  var ex=document.getElementById(id);
  if(ex){ex.remove();return;}
  var root=document.querySelector('article,main,[role=main]')||document.body;
  var title=document.title||'Reader';
  var parts=[];
  root.querySelectorAll('h1,h2,h3,p,blockquote,li').forEach(function(el){
    var t=(el.innerText||'').trim();
    if(t.length>25) parts.push('<'+el.tagName.toLowerCase()+'>'+t.replace(/&/g,'&amp;').replace(/</g,'&lt;')+'</'+el.tagName.toLowerCase()+'>');
  });
  if(!parts.length) parts.push('<p>'+(root.innerText||'').slice(0,20000).replace(/&/g,'&amp;').replace(/</g,'&lt;')+'</p>');
  var ov=document.createElement('div');
  ov.id=id;
  ov.style.cssText='position:fixed;inset:0;z-index:2147483647;overflow:auto;background:#141518;color:#e8eaed;font:18px/1.75 Georgia,serif;padding:48px 20px';
  ov.innerHTML='<div style="max-width:700px;margin:0 auto"><div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:24px;font-family:system-ui,sans-serif"><span style="font-size:12px;opacity:.6">Launara Reader (Alt+R)</span><button onclick="document.getElementById(\''+id+'\').remove()" style="background:#2b2d31;color:#fff;border:1px solid #444;border-radius:8px;padding:6px 14px;cursor:pointer">Close</button></div><h1 style="font-size:28px;line-height:1.3;margin-bottom:20px">'+title.replace(/&/g,'&amp;').replace(/</g,'&lt;')+'</h1>'+parts.join('')+'</div>';
  (document.body||document.documentElement).appendChild(ov);
})();"#;

/// Skrip toggle Picture-in-Picture (`Alt+P`) untuk video aktif di halaman.
pub const PIP_TOGGLE_JS: &str = r#"(function(){
  if(document.pictureInPictureElement){document.exitPictureInPicture().catch(function(){});return;}
  var vids=Array.from(document.querySelectorAll('video')).filter(function(v){return v.readyState>=2;});
  vids.sort(function(a,b){return (b.paused?0:1)-(a.paused?0:1) || (b.videoWidth*b.videoHeight)-(a.videoWidth*a.videoHeight);});
  if(vids[0] && vids[0].requestPictureInPicture){vids[0].requestPictureInPicture().catch(function(){});}
})();"#;

static NAV_ERRORS: std::sync::Mutex<Vec<(usize, i32)>> = std::sync::Mutex::new(Vec::new());

pub fn take_nav_errors() -> Vec<(usize, i32)> {
    match NAV_ERRORS.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    }
}

/// Susun flag startup Chromium WebView2 untuk menghemat RAM, memangkas
/// proses latar belakang, membatasi buffer video/audio MSE, dan mengaktifkan
/// Fluent Overlay Scrollbar. `ram_cache` dan `no_gpu` bersifat opt-in.
pub fn build_chromium_args(ram_cache: bool, no_gpu: bool) -> String {
    let mut args = String::from(
        "--process-per-site \
         --autoplay-policy=no-user-gesture-required \
         --disable-background-networking \
         --disable-component-update \
         --disable-sync \
         --mse-video-buffer-size-limit-mb=60 \
         --mse-audio-buffer-size-limit-mb=6 \
         --enable-features=BackForwardCache:max_size/1/time_to_live_in_seconds/60,msWebOOUI,FluentOverlayScrollbar",
    );
    if ram_cache {
        args.push_str(" --disk-cache-size=1");
    } else {
        args.push_str(" --disk-cache-size=104857600");
    }
    if no_gpu {
        args.push_str(" --disable-gpu");
    }
    args
}

/// Hapus token `Edg/<versi>` dari User-Agent bawaan WebView2 agar situs
/// melihat UA Chromium bersih tanpa identitas Edge.
pub fn clean_user_agent(ua: &str) -> String {
    ua.split_whitespace()
        .filter(|tok| !tok.starts_with("Edg/"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Baca daftar `(pid, process_kind)` proses anak WebView2 melalui
/// `ICoreWebView2Environment8::GetProcessInfos()`.
pub fn process_infos(env: &ICoreWebView2Environment) -> Vec<(u32, i32)> {
    use windows::core::Interface;
    let Ok(env8) = env.cast::<ICoreWebView2Environment8>() else {
        return Vec::new();
    };
    let Ok(col) = (unsafe { env8.GetProcessInfos() }) else {
        return Vec::new();
    };
    let mut count = 0u32;
    if unsafe { col.Count(&mut count) }.is_err() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(count as usize);
    for i in 0..count {
        if let Ok(info) = unsafe { col.GetValueAtIndex(i) } {
            let mut pid = 0i32;
            let mut kind = COREWEBVIEW2_PROCESS_KIND(0);
            if unsafe { info.ProcessId(&mut pid) }.is_ok() && pid > 0 {
                let _ = unsafe { info.Kind(&mut kind) };
                out.push((pid as u32, kind.0));
            }
        }
    }
    out
}

/// True untuk status `COREWEBVIEW2_WEB_ERROR_STATUS` yang bukan kegagalan nyata
/// (`UNKNOWN`, `CONNECTION_ABORTED`, `OPERATION_CANCELED`).
pub fn is_ignorable_nav_error(status: i32) -> bool {
    matches!(
        COREWEBVIEW2_WEB_ERROR_STATUS(status),
        COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN
            | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED
            | COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED
    )
}

/// Halaman error ramah sinkron tema Launara & bahasa EN/ID saat navigasi gagal.
pub fn render_error_page(status: i32, url: &str, c: &crate::theme::Colors, en: bool) -> String {
    let hex = |v: u32| format!("#{:06x}", v & 0xffffff);
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let (title, detail) = match COREWEBVIEW2_WEB_ERROR_STATUS(status) {
        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT
        | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED
        | COREWEBVIEW2_WEB_ERROR_STATUS_CLIENT_CERTIFICATE_CONTAINS_ERRORS
        | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED
        | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID => (
            if en {
                "Connection is not private"
            } else {
                "Koneksi tidak aman (SSL)"
            },
            if en {
                "The site's security certificate could not be verified."
            } else {
                "Sertifikat keamanan situs ini tidak dapat diverifikasi."
            },
        ),
        COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE
        | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET
        | COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT => (
            if en {
                "Could not connect to server"
            } else {
                "Gagal terhubung ke server"
            },
            if en {
                "The server refused or reset the connection."
            } else {
                "Server menolak atau memutus sambungan."
            },
        ),
        COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT => (
            if en {
                "Connection timed out"
            } else {
                "Waktu koneksi habis"
            },
            if en {
                "The site took too long to respond."
            } else {
                "Situs terlalu lama merespons."
            },
        ),
        COREWEBVIEW2_WEB_ERROR_STATUS_ERROR_HTTP_INVALID_SERVER_RESPONSE => (
            if en {
                "Invalid server response"
            } else {
                "Respons server tidak valid"
            },
            if en {
                "The server returned an unreadable or malformed response."
            } else {
                "Server mengembalikan respons yang rusak atau tidak dikenali."
            },
        ),
        COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED => (
            if en {
                "No internet connection"
            } else {
                "Tidak ada koneksi internet"
            },
            if en {
                "You appear to be offline. Reconnect and try again."
            } else {
                "Perangkat sedang offline. Sambungkan ulang lalu coba lagi."
            },
        ),
        COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED => (
            if en {
                "Site cannot be reached"
            } else {
                "Situs tidak ditemukan"
            },
            if en {
                "Check the address spelling or your internet connection."
            } else {
                "Periksa ejaan alamat atau koneksi internet Anda."
            },
        ),
        COREWEBVIEW2_WEB_ERROR_STATUS_REDIRECT_FAILED => (
            if en {
                "Too many redirects"
            } else {
                "Pengalihan halaman gagal"
            },
            if en {
                "This page redirected too many times or to an invalid address."
            } else {
                "Halaman ini mengalihkan terlalu banyak kali atau ke alamat yang tidak valid."
            },
        ),
        COREWEBVIEW2_WEB_ERROR_STATUS_VALID_AUTHENTICATION_CREDENTIALS_REQUIRED
        | COREWEBVIEW2_WEB_ERROR_STATUS_VALID_PROXY_AUTHENTICATION_REQUIRED => (
            if en {
                "Authentication required"
            } else {
                "Autentikasi diperlukan"
            },
            if en {
                "This server or proxy requires valid sign-in credentials."
            } else {
                "Server atau proxy ini memerlukan kredensial masuk yang valid."
            },
        ),
        _ => (
            if en {
                "Page failed to load"
            } else {
                "Halaman gagal dimuat"
            },
            if en {
                "An error occurred while loading this page."
            } else {
                "Terjadi kesalahan saat memuat halaman ini."
            },
        ),
    };
    let retry_lbl = if en { "Try again" } else { "Coba lagi" };
    let back_lbl = if en { "Go back" } else { "Kembali" };
    let safe_url = esc(url);
    let low_url = url.trim().to_ascii_lowercase();
    let retry_el = if low_url.starts_with("http://")
        || low_url.starts_with("https://")
        || low_url.starts_with("file://")
    {
        format!(r#"<a class="pri" href="{safe_url}">{retry_lbl}</a>"#)
    } else {
        format!(r#"<button class="pri" onclick="location.reload()">{retry_lbl}</button>"#)
    };
    format!(
        r#"<!doctype html><!--launara-error--><html><head><meta charset="utf-8"><title>{title}</title><style>
*{{box-sizing:border-box}}
body{{margin:0;min-height:100vh;display:grid;place-items:center;background:{bg};color:{text};font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif;padding:24px}}
.card{{max-width:460px;width:100%;background:{bar};border:1px solid {hover};border-radius:14px;padding:28px}}
h1{{margin:0 0 8px;font-size:20px;font-weight:700}}
p{{margin:0 0 14px;color:{dim};font-size:13.5px;line-height:1.55}}
.url{{font-family:Consolas,monospace;font-size:12px;color:{dim};background:{field};padding:8px 10px;border-radius:8px;word-break:break-all;margin-bottom:18px}}
.row{{display:flex;gap:10px}}
button,a.pri{{border:0;border-radius:8px;padding:9px 16px;font-size:13px;font-weight:600;cursor:pointer;text-decoration:none;display:inline-block;font-family:inherit}}
.pri{{background:{accent};color:#fff}}
.sec{{background:{field};color:{text};border:1px solid {hover}}}
</style></head><body><div class="card">
<h1>{title}</h1>
<p>{detail}</p>
<div class="url">{safe_url} (ERR_{status})</div>
<div class="row">
  {retry_el}
  <button class="sec" onclick="history.back()">{back_lbl}</button>
</div>
</div></body></html>"#,
        bg = hex(c.bar),
        bar = hex(c.field),
        field = hex(c.bar),
        hover = hex(c.hover),
        text = hex(c.text),
        dim = hex(c.dim),
        accent = hex(c.accent),
    )
}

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
                    let shift = GetKeyState(VK_SHIFT.0 as i32) < 0;
                    let alt = GetKeyState(VK_MENU.0 as i32) < 0;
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
pub const SCRIPT_FIND: usize = 5;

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

/// State pemblokir pelacak & privasi ringan yang disinkronkan dari App.
static BLOCKER_ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static BLOCKER_ALLOW: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
static BLOCKED_COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static TAB_BLOCKED_COUNTS: std::sync::OnceLock<
    std::sync::Mutex<std::collections::HashMap<usize, u64>>,
> = std::sync::OnceLock::new();
static ZAP_PICKER_TARGET: std::sync::Mutex<Option<(usize, String)>> = std::sync::Mutex::new(None);

fn inc_tab_blocked(tab_id: usize) {
    let map =
        TAB_BLOCKED_COUNTS.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    if let Ok(mut m) = map.lock() {
        *m.entry(tab_id).or_insert(0) += 1;
    }
}

pub fn tab_blocked_count(tab_id: usize) -> u64 {
    TAB_BLOCKED_COUNTS
        .get()
        .and_then(|map| map.lock().ok().and_then(|m| m.get(&tab_id).copied()))
        .unwrap_or(0)
}

pub fn reset_tab_blocked_count(tab_id: usize) {
    if let Some(map) = TAB_BLOCKED_COUNTS.get() {
        if let Ok(mut m) = map.lock() {
            m.remove(&tab_id);
        }
    }
}

pub fn arm_zap_picker(tab_id: usize, host: String) {
    if let Ok(mut target) = ZAP_PICKER_TARGET.lock() {
        *target = Some((tab_id, host));
    }
}

pub fn disarm_zap_picker() -> Option<usize> {
    ZAP_PICKER_TARGET
        .lock()
        .ok()
        .and_then(|mut target| target.take().map(|(id, _)| id))
}

pub fn is_zap_picker_armed() -> bool {
    ZAP_PICKER_TARGET
        .lock()
        .map(|g| g.is_some())
        .unwrap_or(false)
}
static PRIVACY_FORCE_HTTPS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static PRIVACY_STRIP_TRACKERS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static PRIVACY_PASSWORD_AUTOSAVE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);

pub fn set_tracker_blocker(enabled: bool, allowed: Vec<String>) {
    BLOCKER_ENABLED.store(enabled, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut list) = BLOCKER_ALLOW.lock() {
        *list = allowed;
    }
}

pub fn set_privacy_flags(force_https: bool, strip_trackers: bool, password_autosave: bool) {
    PRIVACY_FORCE_HTTPS.store(force_https, std::sync::atomic::Ordering::Relaxed);
    PRIVACY_STRIP_TRACKERS.store(strip_trackers, std::sync::atomic::Ordering::Relaxed);
    PRIVACY_PASSWORD_AUTOSAVE.store(password_autosave, std::sync::atomic::Ordering::Relaxed);
}

/// Skrip Cosmetic Ad Hiding ringan (adoptedStyleSheets + fallback style,
/// tanpa polling `setInterval` boros CPU). Dipanggil hanya bila situs tidak
/// masuk daftar pengecualian whitelist Launara.
pub const COSMETIC_AD_HIDE_JS: &str = r#"(function(){
if(window.__launaraCosmetic)return;window.__launaraCosmetic=1;
const css="ins.adsbygoogle,[id^='google_ads_iframe'],[id^='div-gpt-ad'],[data-ad-slot],[data-ad-client],.adsbygoogle,.ad-slot,.ad-banner,.ad-container,.sponsored-ad,ytd-ad-slot-renderer,ytd-display-ad-renderer,ytd-promoted-sparkles-web-renderer,ytd-action-companion-ad-renderer,ytd-in-feed-ad-layout-renderer,ytd-promoted-video-renderer,ytd-banner-promo-renderer,#masthead-ad,#player-ads,.ytp-ad-overlay-container,.ytp-ad-message-container{display:none!important;visibility:hidden!important;height:0!important;min-height:0!important;}";
try{if(document.adoptedStyleSheets){const s=new CSSStyleSheet();s.replaceSync(css);document.adoptedStyleSheets=[...document.adoptedStyleSheets,s];return;}}catch(e){}
try{const st=document.createElement('style');st.id='launara-cosmetic-css';st.textContent=css;(document.head||document.documentElement).appendChild(st);}catch(e){}
})();"#;

/// Bangun skrip document-start YouTube sesuai status Adblock & daftar whitelist
/// (termasuk pengecualian subdomain seperti `music.youtube.com` / `m.youtube.com`).
pub fn build_yt_doc_start_js(enabled: bool, allow: &[String]) -> Option<String> {
    if !enabled || crate::settings::is_whitelisted(allow, "https://youtube.com/") {
        return None;
    }
    let skip_hosts: Vec<String> = allow
        .iter()
        .filter_map(|raw| {
            let norm = crate::settings::normalize_domain(raw)?;
            if crate::settings::is_youtube_host(&format!("https://{norm}/")) {
                Some(format!("\"{}\"", norm.to_ascii_lowercase()))
            } else {
                None
            }
        })
        .collect();
    let skip_js = skip_hosts.join(",");
    Some(format!(
        r#"(function(){{
const h=location.hostname.toLowerCase();
if(!/^(?:[\w-]+\.)?youtube\.com$/.test(h))return;
const skip=[{skip_js}];
if(skip.some(d=>h===d||h.endsWith('.'+d)))return;
if(window.__launaraYtDocStart)return;window.__launaraYtDocStart=1;
const prune=o=>{{
  if(!o||typeof o!=='object')return o;
  try{{delete o.adPlacements;delete o.playerAds;delete o.adSlots;}}catch(_){{}}
  return o;
}};
try{{
  let _ipr=prune(window.ytInitialPlayerResponse);
  Object.defineProperty(window,'ytInitialPlayerResponse',{{
    configurable:true,
    get(){{return _ipr;}},
    set(v){{_ipr=prune(v);}}
  }});
}}catch(_){{}}
try{{
  const origFetch=window.fetch;
  if(typeof origFetch==='function'){{
    window.fetch=function(input,init){{
      const url=typeof input==='string'?input:(input&&input.url)||'';
      const p=origFetch.apply(this,arguments);
      if(!url.includes('/youtubei/v1/player'))return p;
      return p.then(async res=>{{
        try{{
          const ct=(res.headers&&res.headers.get('content-type'))||'';
          if(!ct.includes('json'))return res;
          const clone=res.clone();
          const data=prune(await clone.json());
          const hdr=new Headers(res.headers);
          hdr.delete('content-encoding');
          hdr.delete('content-length');
          return new Response(JSON.stringify(data),{{status:res.status,statusText:res.statusText,headers:hdr}});
        }}catch(_){{return res;}}
      }});
    }};
  }}
}}catch(_){{}}
}})();"#
    ))
}

/// YouTube Ad-Mitigation ringan event-driven (`MutationObserver` throttled 80ms +
/// event media `<video>` + `yt-navigate-finish`, tanpa `setInterval`).
/// Otomatis klik tombol Skip, bisukan + percepat 16x + lompati akhir `.ad-showing`,
/// serta tutup overlay promo / popup enforcement anti-adblock.
pub const YOUTUBE_AD_MITIGATION_JS: &str = r#"(function(){
if(window.__launaraYtAd)return;window.__launaraYtAd=1;
let savedMuted=null,savedRate=null,pending=false;
const bindVideo=video=>{
  if(!video||video.__launaraBound)return;
  video.__launaraBound=1;
  ['loadedmetadata','durationchange','playing'].forEach(ev=>{
    video.addEventListener(ev,sched,{passive:true});
  });
  video.addEventListener('timeupdate',()=>{
    const p=document.querySelector('#movie_player');
    if(savedMuted!==null||savedRate!==null||(p&&(p.classList.contains('ad-showing')||p.classList.contains('ad-interrupting')))){
      sched();
    }
  },{passive:true});
};
const run=()=>{
  const player=document.querySelector('#movie_player');
  const video=document.querySelector('video.html5-main-video');
  bindVideo(video);
  document.querySelectorAll('.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button,.ytp-skip-ad-button__text,.ytp-ad-overlay-close-button').forEach(btn=>{try{btn.click();}catch(_){}});
  const adShowing=!!(player&&(player.classList.contains('ad-showing')||player.classList.contains('ad-interrupting')));
  if(adShowing&&video){
    if(savedMuted===null)savedMuted=video.muted;
    if(savedRate===null)savedRate=video.playbackRate||1;
    try{
      video.muted=true;
      video.playbackRate=16;
      if(isFinite(video.duration)&&video.duration>0&&video.currentTime<video.duration-0.1){
        video.currentTime=video.duration;
      }
    }catch(_){}
  }else if(!adShowing&&video&&(savedMuted!==null||savedRate!==null)){
    try{
      if(savedMuted!==null)video.muted=savedMuted;
      if(savedRate!==null)video.playbackRate=savedRate;
    }catch(_){}
    savedMuted=null;savedRate=null;
  }
  document.querySelectorAll('tp-yt-paper-dialog').forEach(d=>{
    if(d.querySelector('ytd-enforcement-message-view-model')){
      try{d.style.display='none';const dismiss=d.querySelector('#dismiss-button,button[aria-label="Close"]');if(dismiss)dismiss.click();}catch(_){}
    }
  });
};
const sched=()=>{if(pending)return;pending=true;setTimeout(()=>{pending=false;run();},80);};
const root=document.documentElement||document.body;
if(root){
  const obs=new MutationObserver(sched);
  obs.observe(root,{childList:true,subtree:true,attributes:true,attributeFilter:['class']});
}
window.addEventListener('yt-navigate-finish',sched,{passive:true});
run();
})();"#;

/// Element Picker (Zap Mode) monokrom untuk menyembunyikan banner/popup permanen per domain.
pub const ELEMENT_PICKER_JS: &str = r#"(function(){
if(window.__launaraZapCleanup){window.__launaraZapCleanup();}
const esc=s=>window.CSS&&CSS.escape?CSS.escape(s):s.replace(/[^a-zA-Z0-9_-]/g,'\\$&');
const selfSel=el=>{
  if(!el||el===document.body||el===document.documentElement)return '';
  if(el.id&&!/^\d/.test(el.id)&&el.id.length<64)return '#'+esc(el.id);
  const tag=el.tagName.toLowerCase();
  if(typeof el.className==='string'){
    const cls=el.className.trim().split(/\s+/).filter(c=>c&&c.length<40&&!/^[0-9]/.test(c)).slice(0,2);
    if(cls.length)return tag+'.'+cls.map(esc).join('.');
  }
  return '';
};
const makeSel=el=>{
  if(!el||el===document.body||el===document.documentElement)return '';
  const direct=selfSel(el);
  if(direct)return direct;
  const tag=el.tagName.toLowerCase();
  const p=el.parentElement;
  let nth='';
  if(p){
    const same=[...p.children].filter(c=>c.tagName===el.tagName);
    if(same.length>1)nth=':nth-of-type('+(same.indexOf(el)+1)+')';
  }
  let cur=p;
  for(let i=0;i<5&&cur&&cur!==document.body&&cur!==document.documentElement;i++,cur=cur.parentElement){
    const ps=selfSel(cur);
    if(ps)return ps+' '+tag+nth;
  }
  return '';
};
const banner=document.createElement('div');
banner.id='__launara-zap-banner';
banner.style.cssText='position:fixed;top:12px;left:50%;transform:translateX(-50%);z-index:2147483647;background:#111;color:#fff;border:1px solid rgba(255,255,255,.25);border-radius:999px;padding:6px 10px 6px 14px;font:600 12px/1.2 Segoe UI,sans-serif;display:flex;align-items:center;gap:10px;pointer-events:auto;box-shadow:0 6px 24px rgba(0,0,0,.4)';
const label=document.createElement('span');
label.textContent='Launara Zap Mode — Click element to hide';
const cancelBtn=document.createElement('button');
cancelBtn.id='__launara-zap-cancel';
cancelBtn.type='button';
cancelBtn.textContent='Cancel (Esc)';
cancelBtn.style.cssText='background:rgba(255,255,255,.14);color:#fff;border:1px solid rgba(255,255,255,.28);border-radius:999px;padding:3px 9px;font:600 11px/1.2 Segoe UI,sans-serif;cursor:pointer';
banner.appendChild(label);
banner.appendChild(cancelBtn);
(document.body||document.documentElement).appendChild(banner);
let lastEl=null,prevOutline='';
const clearHover=()=>{if(lastEl){try{lastEl.style.outline=prevOutline;}catch(_){}lastEl=null;}};
const onMove=e=>{
  const t=e.target;
  if(!t||t===banner||banner.contains(t)||t===document.body||t===document.documentElement)return;
  if(t===lastEl)return;
  clearHover();
  lastEl=t;
  prevOutline=t.style.outline||'';
  t.style.outline='2px solid #fff';
};
const cleanup=()=>{
  clearHover();
  banner.remove();
  document.removeEventListener('mousemove',onMove,true);
  document.removeEventListener('click',onClick,true);
  document.removeEventListener('keydown',onKey,true);
  window.removeEventListener('keydown',onKey,true);
  window.__launaraZapCleanup=null;
};
const cancel=()=>{
  cleanup();
  try{window.chrome.webview.postMessage('adblock:zap_cancel');}catch(_){}
};
cancelBtn.addEventListener('click',e=>{e.preventDefault();e.stopPropagation();e.stopImmediatePropagation();cancel();},true);
const onClick=e=>{
  const t=e.target;
  if(!t||t===banner||banner.contains(t))return;
  e.preventDefault();e.stopPropagation();e.stopImmediatePropagation();
  const sel=makeSel(t);
  cleanup();
  if(sel){
    try{t.style.setProperty('display','none','important');}catch(_){}
    try{window.chrome.webview.postMessage('adblock:zap:'+sel);}catch(_){}
  }else{
    try{window.chrome.webview.postMessage('adblock:zap_cancel');}catch(_){}
  }
};
const onKey=e=>{
  if(e.key==='Escape'){
    e.preventDefault();e.stopPropagation();cancel();
  }
};
document.addEventListener('mousemove',onMove,true);
document.addEventListener('click',onClick,true);
document.addEventListener('keydown',onKey,true);
window.addEventListener('keydown',onKey,true);
window.__launaraZapCleanup=cleanup;
})();"#;

/// Skrip blokir autoplay media (event-driven, pause media yang mulai otomatis
/// sebelum ada interaksi pengguna klik/sentuh/keyboard).
pub const AUTOPLAY_BLOCK_JS: &str = r#"(function(){
if(window.__launaraAutoplay)return;window.__launaraAutoplay=1;
let interacted=false;
const unlock=()=>{interacted=true;};
['pointerdown','keydown','touchstart'].forEach(ev=>window.addEventListener(ev,unlock,{capture:true,once:true,passive:true}));
document.addEventListener('play',e=>{if(!interacted&&e.target&&typeof e.target.pause==='function'){try{e.target.pause();}catch(_){}}},true);
document.querySelectorAll('video,audio').forEach(m=>{if(!interacted&&!m.paused){try{m.pause();}catch(_){}}});
})();"#;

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
static NEW_WINDOWS: std::sync::Mutex<Vec<(usize, String, bool)>> =
    std::sync::Mutex::new(Vec::new());

/// Stem waktu (ms) klik tengah / Ctrl+klik terakhir di dalam halaman WebView2.
static LAST_BG_CLICK_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn bg_click_now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Ambil semua permintaan jendela baru yang antre: `(parent_tab_id, url, in_background)`.
pub fn take_new_windows() -> Vec<(usize, String, bool)> {
    match NEW_WINDOWS.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    }
}

/// Status satu unduhan yang sedang berjalan / dijeda / selesai / dibatalkan.
#[derive(Clone, Debug)]
pub struct DownloadItem {
    pub id: usize,
    pub uri: String,
    pub path: String,
    pub filename: String,
    pub received: i64,
    pub total: i64,
    /// 0 = berjalan, 1 = dibatalkan/terputus, 2 = selesai.
    pub state: u8,
    pub paused: bool,
    pub speed_bps: u64,
    pub eta_secs: u64,
}

struct DownloadOpHolder {
    op: ICoreWebView2DownloadOperation,
    path: String,
    token_bytes: i64,
    token_state: i64,
}
unsafe impl Send for DownloadOpHolder {}

static NEXT_DOWNLOAD_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
static DOWNLOAD_OPS: std::sync::Mutex<Vec<(usize, DownloadOpHolder)>> =
    std::sync::Mutex::new(Vec::new());
static DOWNLOAD_UPDATES: std::sync::Mutex<Vec<DownloadItem>> = std::sync::Mutex::new(Vec::new());
static DOWNLOAD_SPEEDS: std::sync::Mutex<Vec<(usize, i64, std::time::Instant, u64)>> =
    std::sync::Mutex::new(Vec::new());
static DOWNLOAD_PAUSED: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());
static DOWNLOAD_ASK_PATH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static DOWNLOAD_CUSTOM_DIR: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Perbarui preferensi unduhan ("Tanya lokasi simpan" & folder kustom).
pub fn set_download_config(ask_path: bool, custom_dir: String) {
    DOWNLOAD_ASK_PATH.store(ask_path, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut d) = DOWNLOAD_CUSTOM_DIR.lock() {
        *d = custom_dir;
    }
}

/// Tulis NTFS Alternate Data Stream `:Zone.Identifier` (Mark-of-the-Web)
/// pada berkas hasil unduhan agar Windows SmartScreen tetap mengenalinya.
fn write_zone_identifier(path: &str, uri: &str) {
    if path.is_empty() || !std::path::Path::new(path).is_file() {
        return;
    }
    let ads = format!("{path}:Zone.Identifier");
    let body = format!("[ZoneTransfer]\r\nZoneId=3\r\nHostUrl={uri}\r\n");
    let _ = std::fs::write(ads, body);
}

/// Petakan status WebView2 download ke `(ui_state, is_paused)`:
/// - `ui_state`: 0 = berjalan / dijeda, 1 = terputus / dibatalkan, 2 = selesai.
/// - Saat `op.Pause()` dipanggil, WebView2 mengubah `State` menjadi `INTERRUPTED` (1)
///   dengan `InterruptReason == USER_PAUSED` (28) dan `CanResume == true`.
pub fn classify_download_state(
    raw_state: i32,
    interrupt_reason: i32,
    can_resume: bool,
    was_paused: bool,
) -> (u8, bool) {
    if raw_state == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED.0 {
        (2, false)
    } else if raw_state == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED.0 {
        if interrupt_reason == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED.0
            || (was_paused && can_resume)
        {
            (0, true)
        } else {
            (1, false)
        }
    } else {
        (0, was_paused)
    }
}

fn snapshot_download(id: usize, op: &ICoreWebView2DownloadOperation, path: &str) -> DownloadItem {
    let mut uri_pw = PWSTR::null();
    let uri = unsafe {
        if op.Uri(&mut uri_pw).is_ok() {
            CoTaskMemPWSTR::from(uri_pw).to_string()
        } else {
            String::new()
        }
    };
    let mut received = 0i64;
    let mut total = 0i64;
    let mut st = COREWEBVIEW2_DOWNLOAD_STATE(0);
    let mut reason = COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON(0);
    let mut can_resume = windows::core::BOOL(0);
    unsafe {
        let _ = op.BytesReceived(&mut received);
        let _ = op.TotalBytesToReceive(&mut total);
        let _ = op.State(&mut st);
        let _ = op.InterruptReason(&mut reason);
        let _ = op.CanResume(&mut can_resume);
    }
    let received = received.max(0);
    let total = total.max(0);
    let was_paused = DOWNLOAD_PAUSED
        .lock()
        .map(|p| p.contains(&id))
        .unwrap_or(false);
    let (state, paused) = classify_download_state(st.0, reason.0, can_resume.as_bool(), was_paused);
    if state == 0 && paused {
        if let Ok(mut ps) = DOWNLOAD_PAUSED.lock() {
            if !ps.contains(&id) {
                ps.push(id);
            }
        }
    }
    let mut speed_bps = 0u64;
    if state == 0 && !paused {
        let now = std::time::Instant::now();
        if let Ok(mut sp) = DOWNLOAD_SPEEDS.lock() {
            if let Some(entry) = sp.iter_mut().find(|e| e.0 == id) {
                let dt = now.duration_since(entry.2).as_secs_f64();
                if dt >= 0.35 {
                    let db = (received - entry.1).max(0) as f64;
                    let cur = (db / dt) as u64;
                    entry.3 = if entry.3 == 0 {
                        cur
                    } else {
                        (entry.3 * 3 + cur) / 4
                    };
                    entry.1 = received;
                    entry.2 = now;
                }
                speed_bps = entry.3;
            } else {
                sp.push((id, received, now, 0));
            }
        }
    } else if state != 0 {
        if let Ok(mut sp) = DOWNLOAD_SPEEDS.lock() {
            sp.retain(|e| e.0 != id);
        }
        if let Ok(mut ps) = DOWNLOAD_PAUSED.lock() {
            ps.retain(|&x| x != id);
        }
        if state == 2 {
            write_zone_identifier(path, &uri);
        }
    }
    let eta_secs = if state == 0 && !paused && speed_bps > 0 && total > received {
        ((total - received) as u64) / speed_bps
    } else {
        0
    };
    let filename = std::path::Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            uri.rsplit('/')
                .next()
                .unwrap_or("unduhan")
                .split('?')
                .next()
                .unwrap_or("unduhan")
                .to_string()
        });
    DownloadItem {
        id,
        uri,
        path: path.to_string(),
        filename,
        received,
        total,
        state,
        paused,
        speed_bps,
        eta_secs,
    }
}

/// Ambil semua pembaruan unduhan yang antre.
pub fn take_download_updates() -> Vec<DownloadItem> {
    match DOWNLOAD_UPDATES.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    }
}

/// True bila masih ada unduhan yang sedang berjalan (tidak sedang di-pause).
pub fn has_unpaused_downloads() -> bool {
    let paused = DOWNLOAD_PAUSED
        .lock()
        .map(|p| p.clone())
        .unwrap_or_default();
    DOWNLOAD_OPS
        .lock()
        .map(|ops| ops.iter().any(|(id, _)| !paused.contains(id)))
        .unwrap_or(false)
}

/// True bila masih ada unduhan yang sedang berjalan.
pub fn has_active_downloads() -> bool {
    DOWNLOAD_OPS
        .lock()
        .map(|ops| !ops.is_empty())
        .unwrap_or(false)
}

/// Periksa status terbaru unduhan aktif secara berkala sebagai pengaman bila event
/// `StateChanged` dari WebView2 terlewat atau digabung (mencegah macet di X / X MB).
pub fn poll_active_downloads() {
    let active: Vec<(usize, ICoreWebView2DownloadOperation, String)> = match DOWNLOAD_OPS.lock() {
        Ok(ops) => ops
            .iter()
            .map(|(id, h)| (*id, h.op.clone(), h.path.clone()))
            .collect(),
        Err(_) => return,
    };
    if active.is_empty() {
        return;
    }
    for (dl_id, op, path) in active {
        let snap = snapshot_download(dl_id, &op, &path);
        let done = snap.state != 0;
        if let Ok(mut upd) = DOWNLOAD_UPDATES.lock() {
            upd.push(snap);
        }
        if done {
            let removed = if let Ok(mut ops) = DOWNLOAD_OPS.lock() {
                ops.iter()
                    .position(|(id, _)| *id == dl_id)
                    .map(|idx| ops.remove(idx).1)
            } else {
                None
            };
            if let Some(holder) = removed {
                unsafe {
                    if holder.token_bytes != 0 {
                        let _ = holder.op.remove_BytesReceivedChanged(holder.token_bytes);
                    }
                    if holder.token_state != 0 {
                        let _ = holder.op.remove_StateChanged(holder.token_state);
                    }
                }
            }
        }
    }
}

/// Jeda unduhan yang sedang berjalan (tandai paused dan lepas lock sebelum panggil COM).
pub fn pause_download(id: usize) {
    let op = DOWNLOAD_OPS.lock().ok().and_then(|ops| {
        ops.iter()
            .find(|(did, _)| *did == id)
            .map(|(_, h)| h.op.clone())
    });
    if let Some(op) = op {
        if let Ok(mut ps) = DOWNLOAD_PAUSED.lock() {
            if !ps.contains(&id) {
                ps.push(id);
            }
        }
        unsafe {
            if op.Pause().is_err() {
                if let Ok(mut ps) = DOWNLOAD_PAUSED.lock() {
                    ps.retain(|&x| x != id);
                }
            }
        }
    }
}

/// Lanjutkan unduhan yang dijeda (hapus flag paused dan lepas lock sebelum panggil COM).
pub fn resume_download(id: usize) {
    let op = DOWNLOAD_OPS.lock().ok().and_then(|ops| {
        ops.iter()
            .find(|(did, _)| *did == id)
            .map(|(_, h)| h.op.clone())
    });
    if let Some(op) = op {
        if let Ok(mut ps) = DOWNLOAD_PAUSED.lock() {
            ps.retain(|&x| x != id);
        }
        unsafe {
            if op.Resume().is_err() {
                if let Ok(mut ps) = DOWNLOAD_PAUSED.lock() {
                    if !ps.contains(&id) {
                        ps.push(id);
                    }
                }
            }
        }
    }
}

/// Batalkan unduhan yang sedang berjalan berdasarkan id.
/// Penting: `ICoreWebView2DownloadOperation::Cancel()` memicu `StateChanged` secara sinkron
/// di thread UI yang sama, sehingga `DOWNLOAD_OPS` wajib dilepas sebelum `Cancel()` dipanggil.
pub fn cancel_download(id: usize) {
    let op = DOWNLOAD_OPS.lock().ok().and_then(|ops| {
        ops.iter()
            .find(|(did, _)| *did == id)
            .map(|(_, h)| h.op.clone())
    });
    if let Ok(mut ps) = DOWNLOAD_PAUSED.lock() {
        ps.retain(|&x| x != id);
    }
    if let Some(op) = op {
        unsafe {
            let _ = op.Cancel();
        }
    }
}

/// Batalkan semua unduhan aktif dan lepas event token COM sebelum proses keluar.
pub fn cancel_all_downloads() {
    let drained = match DOWNLOAD_OPS.lock() {
        Ok(mut ops) => std::mem::take(&mut *ops),
        Err(_) => Vec::new(),
    };
    for (_, holder) in drained {
        unsafe {
            if holder.token_bytes != 0 {
                let _ = holder.op.remove_BytesReceivedChanged(holder.token_bytes);
            }
            if holder.token_state != 0 {
                let _ = holder.op.remove_StateChanged(holder.token_state);
            }
            let _ = holder.op.Cancel();
        }
    }
}

/// Deteksi apakah permintaan jendela baru adalah popup OAuth / dialog
/// `window.open` berukuran khusus yang membutuhkan `window.opener`.
pub fn is_oauth_or_popup(uri: &str, has_pos: bool, has_size: bool) -> bool {
    if has_pos || has_size {
        return true;
    }
    let low = uri.to_ascii_lowercase();
    let patterns = [
        "accounts.google.com/o/oauth",
        "accounts.google.com/gsi/",
        "github.com/login/oauth",
        "appleid.apple.com/auth/authorize",
        "/oauth/",
        "/oauth2/",
        "authorize?",
        "auth/popup",
    ];
    patterns.iter().any(|p| low.contains(p))
}

/// Permintaan popup OAuth yang ditahan deferral sampai jendela popup dibuat.
pub struct PendingPopup {
    args: ICoreWebView2NewWindowRequestedEventArgs,
    deferral: ICoreWebView2Deferral,
    pub tab_id: usize,
    pub uri: String,
    pub width: i32,
    pub height: i32,
    completed: bool,
}
unsafe impl Send for PendingPopup {}

impl Drop for PendingPopup {
    fn drop(&mut self) {
        if !self.completed {
            self.completed = true;
            unsafe {
                let _ = self.args.SetHandled(true);
                let _ = self.deferral.Complete();
            }
        }
    }
}

static PENDING_POPUPS: std::sync::Mutex<Vec<PendingPopup>> = std::sync::Mutex::new(Vec::new());

/// Ambil semua permintaan popup OAuth yang antre.
pub fn take_popup_requests() -> Vec<PendingPopup> {
    match PENDING_POPUPS.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    }
}

/// Lepas semua deferral popup yang masih menunggu saat aplikasi ditutup.
pub fn complete_all_pending_popups() {
    let pending = take_popup_requests();
    drop(pending);
}

/// Controller WebView2 milik jendela popup OAuth (mempertahankan `window.opener`).
pub struct PopupView {
    controller: ICoreWebView2Controller,
    webview: ICoreWebView2,
    token_close: i64,
    token_title: i64,
}

/// Pasang WebView2 baru ke jendela popup Win32 dengan profil Ruang & status InPrivate
/// yang sama persis dengan tab pembuka agar `args.SetNewWindow` mempertahankan `window.opener`.
pub fn attach_popup_window(
    env: &ICoreWebView2Environment,
    popup_hwnd: HWND,
    mut req: PendingPopup,
    profile_name: Option<&str>,
    is_private: bool,
) -> Result<PopupView, String> {
    let env = env.clone();
    let profile_owned = profile_name.map(|s| s.to_string());
    let (tx, rx) = std::sync::mpsc::channel();
    let create_res = CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            use windows::core::Interface;
            if let Ok(env10) = env.cast::<ICoreWebView2Environment10>() {
                if let Ok(opts) = env10.CreateCoreWebView2ControllerOptions() {
                    if let Some(ref pname) = profile_owned {
                        let wide = CoTaskMemPWSTR::from(pname.as_str());
                        let _ = opts.SetProfileName(*wide.as_ref().as_pcwstr());
                    }
                    let _ = opts.SetIsInPrivateModeEnabled(is_private);
                    return env10
                        .CreateCoreWebView2ControllerWithOptions(popup_hwnd, &opts, &handler)
                        .map_err(webview2_com::Error::WindowsError);
                }
            }
            env.CreateCoreWebView2Controller(popup_hwnd, &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error_code, controller| {
            error_code?;
            let controller = controller.ok_or_else(|| WinError::from(E_POINTER))?;
            let _ = tx.send(controller);
            Ok(())
        }),
    );
    let controller = create_res
        .and_then(|_| rx.recv().map_err(|_| webview2_com::Error::TaskCanceled))
        .map_err(|e| format!("{e:?}"))?;
    let webview = match unsafe { controller.CoreWebView2() } {
        Ok(w) => w,
        Err(e) => {
            unsafe {
                let _ = controller.Close();
            }
            return Err(format!("{e:?}"));
        }
    };
    configure_webview_defaults(&webview);
    let mut token_close = 0i64;
    let mut token_title = 0i64;
    unsafe {
        let _ = webview.add_WindowCloseRequested(
            &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                let _ = PostMessageW(
                    Some(popup_hwnd),
                    windows::Win32::UI::WindowsAndMessaging::WM_CLOSE,
                    WPARAM(0),
                    LPARAM(0),
                );
                Ok(())
            })),
            &mut token_close,
        );
        let _ = webview.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(wv) = sender {
                    let mut pwstr = PWSTR::null();
                    if wv.DocumentTitle(&mut pwstr).is_ok() {
                        let title = CoTaskMemPWSTR::from(pwstr).to_string();
                        if !title.is_empty() {
                            let full = format!("{title} — Launara");
                            let wide: Vec<u16> = full.encode_utf16().chain(Some(0)).collect();
                            let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowTextW(
                                popup_hwnd,
                                PCWSTR(wide.as_ptr()),
                            );
                        }
                    }
                }
                Ok(())
            })),
            &mut token_title,
        );
        let linked = req.args.SetNewWindow(&webview).is_ok();
        let _ = req.args.SetHandled(true);
        let _ = req.deferral.Complete();
        req.completed = true;
        if !linked && !req.uri.is_empty() {
            let wide_url = CoTaskMemPWSTR::from(req.uri.as_str());
            let _ = webview.Navigate(*wide_url.as_ref().as_pcwstr());
        }
    }
    Ok(PopupView {
        controller,
        webview,
        token_close,
        token_title,
    })
}

/// Pasang WebView2 baru ke jendela popup kecil untuk halaman popup ekstensi
/// (`chrome-extension://<wv_id>/<popup>`), berbagi profil Ruang yang sama.
pub fn attach_url_popup_window(
    env: &ICoreWebView2Environment,
    popup_hwnd: HWND,
    url: &str,
    profile_name: Option<&str>,
    is_private: bool,
) -> Result<PopupView, String> {
    let env = env.clone();
    let profile_owned = profile_name.map(|s| s.to_string());
    let (tx, rx) = std::sync::mpsc::channel();
    let create_res = CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            use windows::core::Interface;
            if let Ok(env10) = env.cast::<ICoreWebView2Environment10>() {
                if let Ok(opts) = env10.CreateCoreWebView2ControllerOptions() {
                    if let Some(ref pname) = profile_owned {
                        let wide = CoTaskMemPWSTR::from(pname.as_str());
                        let _ = opts.SetProfileName(*wide.as_ref().as_pcwstr());
                    }
                    let _ = opts.SetIsInPrivateModeEnabled(is_private);
                    return env10
                        .CreateCoreWebView2ControllerWithOptions(popup_hwnd, &opts, &handler)
                        .map_err(webview2_com::Error::WindowsError);
                }
            }
            env.CreateCoreWebView2Controller(popup_hwnd, &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error_code, controller| {
            error_code?;
            let controller = controller.ok_or_else(|| WinError::from(E_POINTER))?;
            let _ = tx.send(controller);
            Ok(())
        }),
    );
    let controller = create_res
        .and_then(|_| rx.recv().map_err(|_| webview2_com::Error::TaskCanceled))
        .map_err(|e| format!("{e:?}"))?;
    let webview = match unsafe { controller.CoreWebView2() } {
        Ok(w) => w,
        Err(e) => {
            unsafe {
                let _ = controller.Close();
            }
            return Err(format!("{e:?}"));
        }
    };
    configure_webview_defaults(&webview);
    let mut token_close = 0i64;
    let mut token_title = 0i64;
    unsafe {
        let _ = webview.add_WindowCloseRequested(
            &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                let _ = PostMessageW(
                    Some(popup_hwnd),
                    windows::Win32::UI::WindowsAndMessaging::WM_CLOSE,
                    WPARAM(0),
                    LPARAM(0),
                );
                Ok(())
            })),
            &mut token_close,
        );
        let _ = webview.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(wv) = sender {
                    let mut pwstr = PWSTR::null();
                    if wv.DocumentTitle(&mut pwstr).is_ok() {
                        let title = CoTaskMemPWSTR::from(pwstr).to_string();
                        if !title.is_empty() {
                            let wide: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
                            let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowTextW(
                                popup_hwnd,
                                PCWSTR(wide.as_ptr()),
                            );
                        }
                    }
                }
                Ok(())
            })),
            &mut token_title,
        );
        let wide_url = CoTaskMemPWSTR::from(url);
        let _ = webview.Navigate(*wide_url.as_ref().as_pcwstr());
    }
    Ok(PopupView {
        controller,
        webview,
        token_close,
        token_title,
    })
}

impl PopupView {
    pub fn set_default_bg(&self, bg_rgb: u32) {
        use windows::core::Interface;
        if let Ok(c2) = self.controller.cast::<ICoreWebView2Controller2>() {
            let color = COREWEBVIEW2_COLOR {
                A: 255,
                R: ((bg_rgb >> 16) & 0xff) as u8,
                G: ((bg_rgb >> 8) & 0xff) as u8,
                B: (bg_rgb & 0xff) as u8,
            };
            unsafe {
                let _ = c2.SetDefaultBackgroundColor(color);
            }
        }
    }

    pub fn set_bounds(&self, bounds: RECT) {
        unsafe {
            let _ = self.controller.SetBounds(bounds);
        }
    }

    pub fn close(self) {
        unsafe {
            let _ = self.webview.remove_WindowCloseRequested(self.token_close);
            let _ = self.webview.remove_DocumentTitleChanged(self.token_title);
            let _ = self.controller.Close();
        }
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
    token_download: Option<i64>,
    token_context_menu: Option<i64>,
    token_process_failed: i64,
    token_window_close: i64,
    token_zoom_changed: i64,
    token_history_changed: i64,
    token_nav_starting: i64,
    token_web_msg: i64,
    yt_script: std::sync::Arc<std::sync::Mutex<YtDocScriptState>>,
    link_peek_script_id: std::sync::Arc<std::sync::Mutex<Option<String>>>,
}

#[derive(Default)]
struct YtDocScriptState {
    desired: Option<String>,
    registered_id: Option<String>,
    registered_js: Option<String>,
    in_flight: bool,
}

fn reconcile_yt_doc_script(
    webview: ICoreWebView2,
    slot: std::sync::Arc<std::sync::Mutex<YtDocScriptState>>,
) {
    let remove_id = {
        let Ok(mut g) = slot.lock() else {
            return;
        };
        if g.in_flight {
            return;
        }
        if g.registered_id.is_some() && g.registered_js != g.desired {
            g.registered_js = None;
            g.registered_id.take()
        } else {
            None
        }
    };
    if let Some(old_id) = remove_id {
        let wide = CoTaskMemPWSTR::from(old_id.as_str());
        unsafe {
            let _ = webview.RemoveScriptToExecuteOnDocumentCreated(*wide.as_ref().as_pcwstr());
        }
    }
    let add_js = {
        let Ok(mut g) = slot.lock() else {
            return;
        };
        if g.in_flight || g.registered_id.is_some() {
            return;
        }
        match g.desired.clone() {
            Some(js) => {
                g.in_flight = true;
                js
            }
            None => return,
        }
    };
    let wv_cb = webview.clone();
    let slot_cb = slot.clone();
    let js_cb = add_js.clone();
    let js_wide = CoTaskMemPWSTR::from(add_js.as_str());
    let handler = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(
        move |hr, id_pwstr| {
            let need_reconcile = if let Ok(mut g) = slot_cb.lock() {
                g.in_flight = false;
                if hr.is_ok() {
                    let id = id_pwstr.to_string();
                    if !id.is_empty() {
                        g.registered_id = Some(id);
                        g.registered_js = Some(js_cb.clone());
                    }
                }
                g.desired != g.registered_js
            } else {
                false
            };
            if need_reconcile {
                reconcile_yt_doc_script(wv_cb.clone(), slot_cb.clone());
            }
            Ok(())
        },
    ));
    unsafe {
        if webview
            .AddScriptToExecuteOnDocumentCreated(*js_wide.as_ref().as_pcwstr(), &handler)
            .is_err()
        {
            if let Ok(mut g) = slot.lock() {
                g.in_flight = false;
            }
        }
    }
}

/// Buat environment WebView2 bersama untuk semua tab dengan flag
/// tuning Chromium hemat RAM.
pub fn create_environment(
    user_data_folder: Option<&std::path::Path>,
    ram_cache: bool,
    no_gpu: bool,
) -> Result<ICoreWebView2Environment, String> {
    let udf = user_data_folder.and_then(|dir| {
        let _ = std::fs::create_dir_all(dir);
        dir.to_str().map(|s| s.to_string())
    });
    let extra_args = build_chromium_args(ram_cache, no_gpu);
    let (tx, rx) = std::sync::mpsc::channel();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            let options = CoreWebView2EnvironmentOptions::default();
            options.set_additional_browser_arguments(extra_args);
            options.set_are_browser_extensions_enabled(true);
            let opts: ICoreWebView2EnvironmentOptions = options.into();
            if let Some(dir) = udf.as_deref() {
                let wide = CoTaskMemPWSTR::from(dir);
                CreateCoreWebView2EnvironmentWithOptions(
                    PCWSTR::null(),
                    *wide.as_ref().as_pcwstr(),
                    &opts,
                    &handler,
                )
                .map_err(webview2_com::Error::WindowsError)
            } else {
                CreateCoreWebView2EnvironmentWithOptions(
                    PCWSTR::null(),
                    PCWSTR::null(),
                    &opts,
                    &handler,
                )
                .or_else(|_| CreateCoreWebView2Environment(&handler))
                .map_err(webview2_com::Error::WindowsError)
            }
        }),
        Box::new(move |error_code, environment| {
            error_code?;
            let env = environment.ok_or_else(|| WinError::from(E_POINTER))?;
            let _ = tx.send(env);
            Ok(())
        }),
    )
    .map_err(|e| format!("{e:?}"))?;
    rx.recv()
        .map_err(|_| "environment tidak terkirim".to_string())
}

/// Nama profil WebView2 terisolasi per Ruang (atau `"inprivate"` di jendela Privat).
pub fn profile_name_for_ruang(ruang_id: usize, is_private: bool) -> String {
    if is_private {
        "inprivate".to_string()
    } else {
        format!("ruang-{ruang_id}")
    }
}

/// Buat controller baru untuk satu tab di dalam jendela `parent`,
/// dengan isolasi profil per Ruang (`ICoreWebView2Environment10`) atau
/// mode InPrivate bila `is_private = true`, lalu navigasi ke `url`.
pub fn create_tab_view(
    env: &ICoreWebView2Environment,
    parent: HWND,
    tab_id: usize,
    url: &str,
    profile_name: Option<&str>,
    is_private: bool,
) -> Result<TabView, String> {
    let env_for_res = env.clone();
    let env_for_ctx = env.clone();
    let env = env.clone();
    let profile_owned = profile_name.map(|s| s.to_string());
    let (tx, rx) = std::sync::mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            use windows::core::Interface;
            if let Ok(env10) = env.cast::<ICoreWebView2Environment10>() {
                if let Ok(opts) = env10.CreateCoreWebView2ControllerOptions() {
                    if let Some(ref pname) = profile_owned {
                        let wide = CoTaskMemPWSTR::from(pname.as_str());
                        let _ = opts.SetProfileName(*wide.as_ref().as_pcwstr());
                    }
                    let _ = opts.SetIsInPrivateModeEnabled(is_private);
                    return env10
                        .CreateCoreWebView2ControllerWithOptions(parent, &opts, &handler)
                        .map_err(webview2_com::Error::WindowsError);
                }
            }
            env.CreateCoreWebView2Controller(parent, &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error_code, controller| {
            error_code?;
            let controller = controller.ok_or_else(|| WinError::from(E_POINTER))?;
            let _ = tx.send(controller);
            Ok(())
        }),
    )
    .map_err(|e| format!("{e:?}"))?;
    let controller = rx
        .recv()
        .map_err(|_| "controller tidak terkirim".to_string())?;

    let webview = match unsafe { controller.CoreWebView2() } {
        Ok(w) => w,
        Err(e) => {
            unsafe {
                let _ = controller.Close();
            }
            return Err(format!("{e:?}"));
        }
    };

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
                &NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        let mut ok = windows::core::BOOL(1);
                        let mut status = COREWEBVIEW2_WEB_ERROR_STATUS(0);
                        let _ = args.IsSuccess(&mut ok);
                        let _ = args.WebErrorStatus(&mut status);
                        // Abaikan pembatalan navigasi (9 = CONNECTION_ABORTED, 14 = OPERATION_CANCELED).
                        if !ok.as_bool() && !is_ignorable_nav_error(status.0) {
                            if let Ok(mut q) = NAV_ERRORS.lock() {
                                q.push((tab_id, status.0));
                            }
                            p(EVENT_NAV_ERROR);
                            return Ok(());
                        }
                    }
                    p(EVENT_NAV_DONE);
                    Ok(())
                })),
                &mut token_nav,
            )
            .map_err(|e| format!("{e:?}"))?;
        // Tautan target="_blank" biasa dibuka sebagai tab anak supaya
        // Jejak Tab mencatat induknya (F2). Namun popup OAuth / dialog
        // window.open berukuran khusus ditahan deferral dan dibuka di
        // jendela popup ringan agar `window.opener` tetap hidup.
        webview
            .add_NewWindowRequested(
                &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        // Blokir popup iklan yang tidak dipicu klik pengguna (`IsUserInitiated`).
                        let mut user_init = windows::core::BOOL(1);
                        if args.IsUserInitiated(&mut user_init).is_ok() && !user_init.as_bool() {
                            let _ = args.SetHandled(true);
                            BLOCKED_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            inc_tab_blocked(tab_id);
                            return Ok(());
                        }
                        let mut pwstr = PWSTR::null();
                        let uri = if args.Uri(&mut pwstr).is_ok() {
                            CoTaskMemPWSTR::from(pwstr).to_string()
                        } else {
                            String::new()
                        };
                        let (mut has_pos, mut has_size, mut w, mut h) =
                            (false, false, 540i32, 680i32);
                        if let Ok(feat) = args.WindowFeatures() {
                            let mut bp = windows::core::BOOL(0);
                            let mut bs = windows::core::BOOL(0);
                            let mut fw = 0u32;
                            let mut fh = 0u32;
                            if feat.HasPosition(&mut bp).is_ok() {
                                has_pos = bp.as_bool();
                            }
                            if feat.HasSize(&mut bs).is_ok() {
                                has_size = bs.as_bool();
                            }
                            if has_size {
                                if feat.Width(&mut fw).is_ok() && fw > 0 {
                                    w = fw as i32;
                                }
                                if feat.Height(&mut fh).is_ok() && fh > 0 {
                                    h = fh as i32;
                                }
                            }
                        }
                        if is_oauth_or_popup(&uri, has_pos, has_size) {
                            if let Ok(deferral) = args.GetDeferral() {
                                if let Ok(mut q) = PENDING_POPUPS.lock() {
                                    q.push(PendingPopup {
                                        args,
                                        deferral,
                                        tab_id,
                                        uri,
                                        width: w.clamp(380, 960),
                                        height: h.clamp(420, 820),
                                        completed: false,
                                    });
                                }
                                post(EVENT_POPUP_WINDOW);
                                return Ok(());
                            }
                        }
                        let _ = args.SetHandled(true);
                        if !uri.is_empty() {
                            let recent_bg = bg_click_now_ms().saturating_sub(
                                LAST_BG_CLICK_MS.load(std::sync::atomic::Ordering::Relaxed),
                            ) <= 900;
                            let mod_bg = {
                                use windows::Win32::UI::Input::KeyboardAndMouse::{
                                    GetKeyState, VK_CONTROL, VK_MBUTTON,
                                };
                                (GetKeyState(VK_MBUTTON.0 as i32) as u16 & 0x8000) != 0
                                    || (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0
                            };
                            let in_bg = recent_bg || mod_bg;
                            if let Ok(mut q) = NEW_WINDOWS.lock() {
                                q.push((tab_id, uri, in_bg));
                            }
                            post(EVENT_NEW_WINDOW);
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
        // Pemblokir pelacak & iklan pihak ketiga per-domain (0 overhead IPC
        // untuk semua request normal non-pelacak).
        for domain in crate::settings::TRACKER_AD_DOMAINS {
            let exact = CoTaskMemPWSTR::from(format!("*://{domain}/*").as_str());
            let sub = CoTaskMemPWSTR::from(format!("*://*.{domain}/*").as_str());
            let _ = webview.AddWebResourceRequestedFilter(
                *exact.as_ref().as_pcwstr(),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            );
            let _ = webview.AddWebResourceRequestedFilter(
                *sub.as_ref().as_pcwstr(),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            );
        }
        for pat in crate::settings::YOUTUBE_AD_URL_FILTERS {
            let filter = CoTaskMemPWSTR::from(*pat);
            let _ = webview.AddWebResourceRequestedFilter(
                *filter.as_ref().as_pcwstr(),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            );
        }
        for pat in crate::settings::AD_URL_PATH_FILTERS {
            let filter = CoTaskMemPWSTR::from(*pat);
            let _ = webview.AddWebResourceRequestedFilter(
                *filter.as_ref().as_pcwstr(),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            );
        }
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
                let allowed = BLOCKER_ALLOW.lock().map(|l| l.clone()).unwrap_or_default();
                if crate::settings::should_block_resource(&req_url, &page_url, true, &allowed) {
                    if let Ok(resp) =
                        env_for_res.CreateWebResourceResponse(None, 204, w!("No Content"), w!(""))
                    {
                        let _ = args.SetResponse(&resp);
                        BLOCKED_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        inc_tab_blocked(tab_id);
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

    let mut token_download = None;
    {
        use windows::core::Interface;
        if let Ok(wv4) = webview.cast::<ICoreWebView2_4>() {
            let mut tok = 0i64;
            let p = post;
            let res = unsafe {
                wv4.add_DownloadStarting(
                    &DownloadStartingEventHandler::create(Box::new(move |_, args| {
                        let Some(args) = args else {
                            return Ok(());
                        };
                        // Sembunyikan popup unduhan bawaan Edge agar panel Unduhan Launara yang menangani.
                        let _ = args.SetHandled(true);
                        let mut path_pw = PWSTR::null();
                        let mut path = if args.ResultFilePath(&mut path_pw).is_ok() {
                            CoTaskMemPWSTR::from(path_pw).to_string()
                        } else {
                            String::new()
                        };
                        // Terapkan folder unduhan kustom bila diatur pengguna.
                        if let Ok(custom) = DOWNLOAD_CUSTOM_DIR.lock() {
                            if !custom.trim().is_empty() {
                                if let Some(fname) = std::path::Path::new(&path).file_name() {
                                    let _ = std::fs::create_dir_all(custom.as_str());
                                    let joined = std::path::Path::new(custom.as_str()).join(fname);
                                    if let Some(s) = joined.to_str() {
                                        path = s.to_string();
                                        let wide = CoTaskMemPWSTR::from(path.as_str());
                                        let _ = args.SetResultFilePath(*wide.as_ref().as_pcwstr());
                                    }
                                }
                            }
                        }
                        // Opsi "Tanya lokasi simpan" via dialog Save As Windows.
                        if DOWNLOAD_ASK_PATH.load(std::sync::atomic::Ordering::Relaxed) {
                            use windows::Win32::UI::Controls::Dialogs::{
                                GetSaveFileNameW, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT,
                                OFN_PATHMUSTEXIST, OPENFILENAMEW,
                            };
                            let mut buf = vec![0u16; 520];
                            for (dst, src) in buf.iter_mut().zip(path.encode_utf16()) {
                                *dst = src;
                            }
                            let filter: Vec<u16> =
                                "All Files (*.*)\0*.*\0\0".encode_utf16().collect();
                            let mut ofn = OPENFILENAMEW {
                                lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
                                hwndOwner: parent,
                                lpstrFilter: PCWSTR(filter.as_ptr()),
                                lpstrFile: PWSTR(buf.as_mut_ptr()),
                                nMaxFile: buf.len() as u32,
                                Flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
                                ..Default::default()
                            };
                            if GetSaveFileNameW(&mut ofn).as_bool() {
                                let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                                path = String::from_utf16_lossy(&buf[..end]);
                                let wide = CoTaskMemPWSTR::from(path.as_str());
                                let _ = args.SetResultFilePath(*wide.as_ref().as_pcwstr());
                            } else {
                                let _ = args.SetCancel(true);
                                return Ok(());
                            }
                        }
                        if let Ok(op) = args.DownloadOperation() {
                            let dl_id =
                                NEXT_DOWNLOAD_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let snap = snapshot_download(dl_id, &op, &path);
                            if let Ok(mut upd) = DOWNLOAD_UPDATES.lock() {
                                upd.push(snap);
                            }

                            let path_b = path.clone();
                            let mut tb = 0i64;
                            let _ = op.add_BytesReceivedChanged(
                                &BytesReceivedChangedEventHandler::create(Box::new(
                                    move |sender, _| {
                                        if let Some(op) = sender {
                                            let snap = snapshot_download(dl_id, &op, &path_b);
                                            if let Ok(mut upd) = DOWNLOAD_UPDATES.lock() {
                                                upd.push(snap);
                                            }
                                            p(EVENT_DOWNLOAD);
                                        }
                                        Ok(())
                                    },
                                )),
                                &mut tb,
                            );
                            let path_s = path.clone();
                            let mut ts = 0i64;
                            let _ = op.add_StateChanged(
                                &StateChangedEventHandler::create(Box::new(move |sender, _| {
                                    if let Some(op) = sender {
                                        let snap = snapshot_download(dl_id, &op, &path_s);
                                        let done = snap.state != 0;
                                        if let Ok(mut upd) = DOWNLOAD_UPDATES.lock() {
                                            upd.push(snap);
                                        }
                                        if done {
                                            let removed = if let Ok(mut ops) = DOWNLOAD_OPS.lock() {
                                                ops.iter()
                                                    .position(|(id, _)| *id == dl_id)
                                                    .map(|idx| ops.remove(idx).1)
                                            } else {
                                                None
                                            };
                                            if let Some(holder) = removed {
                                                if holder.token_bytes != 0 {
                                                    let _ = holder.op.remove_BytesReceivedChanged(
                                                        holder.token_bytes,
                                                    );
                                                }
                                                if holder.token_state != 0 {
                                                    let _ = holder
                                                        .op
                                                        .remove_StateChanged(holder.token_state);
                                                }
                                            }
                                        }
                                        p(EVENT_DOWNLOAD);
                                    }
                                    Ok(())
                                })),
                                &mut ts,
                            );
                            if let Ok(mut ops) = DOWNLOAD_OPS.lock() {
                                ops.push((
                                    dl_id,
                                    DownloadOpHolder {
                                        op: op.clone(),
                                        path,
                                        token_bytes: tb,
                                        token_state: ts,
                                    },
                                ));
                            }
                            p(EVENT_DOWNLOAD);
                        }
                        Ok(())
                    })),
                    &mut tok,
                )
            };
            if res.is_ok() {
                token_download = Some(tok);
            }
        }
    }

    let mut token_context_menu = None;
    {
        use windows::core::Interface;
        if let (Ok(wv11), Ok(env9)) = (
            webview.cast::<ICoreWebView2_11>(),
            env_for_ctx.cast::<ICoreWebView2Environment9>(),
        ) {
            let mut tok = 0i64;
            let p = post;
            let res = unsafe {
                wv11.add_ContextMenuRequested(
                    &ContextMenuRequestedEventHandler::create(Box::new(move |_, args| {
                        let Some(args) = args else {
                            return Ok(());
                        };
                        let Ok(target) = args.ContextMenuTarget() else {
                            return Ok(());
                        };
                        let mut has_sel = windows::core::BOOL(0);
                        if target.HasSelection(&mut has_sel).is_ok() && has_sel.as_bool() {
                            let mut sel_pw = PWSTR::null();
                            let sel_text = if target.SelectionText(&mut sel_pw).is_ok() {
                                CoTaskMemPWSTR::from(sel_pw).to_string()
                            } else {
                                String::new()
                            };
                            if !sel_text.trim().is_empty() {
                                let label =
                                    if CONTEXT_MENU_EN.load(std::sync::atomic::Ordering::Relaxed) {
                                        "Save to Evidence Capsule"
                                    } else {
                                        "Simpan ke Kapsul Bukti"
                                    };
                                let label_w = CoTaskMemPWSTR::from(label);
                                if let Ok(item) = env9.CreateContextMenuItem(
                                    *label_w.as_ref().as_pcwstr(),
                                    None,
                                    COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND,
                                ) {
                                    let mut click_tok = 0i64;
                                    let text_owned = sel_text;
                                    let _ = item.add_CustomItemSelected(
                                        &CustomItemSelectedEventHandler::create(Box::new(
                                            move |_, _| {
                                                if let Ok(mut q) = CONTEXT_KAPSULS.lock() {
                                                    q.push((tab_id, text_owned.clone()));
                                                }
                                                p(EVENT_CONTEXT_KAPSUL);
                                                Ok(())
                                            },
                                        )),
                                        &mut click_tok,
                                    );
                                    if let Ok(items) = args.MenuItems() {
                                        let _ = items.InsertValueAtIndex(0, &item);
                                    }
                                }
                            }
                        }
                        let mut has_link = windows::core::BOOL(0);
                        if target.HasLinkUri(&mut has_link).is_ok() && has_link.as_bool() {
                            let mut link_pw = PWSTR::null();
                            let link_uri = if target.LinkUri(&mut link_pw).is_ok() {
                                CoTaskMemPWSTR::from(link_pw).to_string()
                            } else {
                                String::new()
                            };
                            if is_peekable_url(&link_uri) {
                                let label =
                                    if CONTEXT_MENU_EN.load(std::sync::atomic::Ordering::Relaxed) {
                                        "Peek Link"
                                    } else {
                                        "Intip Tautan"
                                    };
                                let label_w = CoTaskMemPWSTR::from(label);
                                if let Ok(item) = env9.CreateContextMenuItem(
                                    *label_w.as_ref().as_pcwstr(),
                                    None,
                                    COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND,
                                ) {
                                    let mut click_tok = 0i64;
                                    let uri_owned = link_uri;
                                    let target_hwnd = parent;
                                    let _ = item.add_CustomItemSelected(
                                        &CustomItemSelectedEventHandler::create(Box::new(
                                            move |_, _| {
                                                if let Ok(mut q) = PANEL_MESSAGES.lock() {
                                                    q.push(format!("peek:ctx:{uri_owned}"));
                                                }
                                                let _ = PostMessageW(
                                                    Some(target_hwnd),
                                                    WM_PANEL_MSG,
                                                    WPARAM(0),
                                                    LPARAM(0),
                                                );
                                                Ok(())
                                            },
                                        )),
                                        &mut click_tok,
                                    );
                                    if let Ok(items) = args.MenuItems() {
                                        let _ = items.InsertValueAtIndex(0, &item);
                                    }
                                }
                            }
                        }
                        Ok(())
                    })),
                    &mut tok,
                )
            };
            if res.is_ok() {
                token_context_menu = Some(tok);
            }
        }
    }

    let mut token_process_failed = 0i64;
    let mut token_window_close = 0i64;
    let mut token_zoom_changed = 0i64;
    let mut token_history_changed = 0i64;
    let mut token_nav_starting = 0i64;
    let mut token_web_msg = 0i64;
    unsafe {
        let _ = webview.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(move |wv_opt, args| {
                let source = wv_opt
                    .and_then(|w| {
                        let mut p = PWSTR::null();
                        w.Source(&mut p).ok().map(|_| webview2_com::take_pwstr(p))
                    })
                    .unwrap_or_default();
                let is_cws_origin = source.starts_with("https://chromewebstore.google.com/")
                    || source.starts_with("https://chrome.google.com/webstore/");
                if let Some(args) = args {
                    let mut pw = PWSTR::null();
                    if args.TryGetWebMessageAsString(&mut pw).is_ok() {
                        let s = webview2_com::take_pwstr(pw);
                        // Pesan `ext:install_cws:` hanya dari origin resmi Chrome Web Store.
                        // Pesan `music:` hanya dari tab internal `launara://music` (`about:blank`).
                        if (is_cws_origin && s.starts_with("ext:install_cws:"))
                            || (s.starts_with("music:")
                                && source == "about:blank"
                                && is_music_tab(tab_id))
                        {
                            if let Ok(mut q) = PANEL_MESSAGES.lock() {
                                q.push(s);
                            }
                            let _ = PostMessageW(Some(parent), WM_PANEL_MSG, WPARAM(0), LPARAM(0));
                        } else if let Some(payload) =
                            s.strip_prefix(&format!("peek:{:016x}:", link_peek_nonce()))
                        {
                            let (url, lbl) = payload.split_once('\t').unwrap_or((payload, ""));
                            if is_peekable_url(url) && link_peek_delay_ms() > 0 {
                                let clean_lbl: String =
                                    lbl.chars().filter(|c| !c.is_control()).take(120).collect();
                                if let Ok(mut q) = PANEL_MESSAGES.lock() {
                                    q.push(format!("peek:hover:{url}\t{clean_lbl}"));
                                }
                                let _ =
                                    PostMessageW(Some(parent), WM_PANEL_MSG, WPARAM(0), LPARAM(0));
                            }
                        } else if s == format!("bgopen:{:016x}", link_peek_nonce()) {
                            LAST_BG_CLICK_MS
                                .store(bg_click_now_ms(), std::sync::atomic::Ordering::Relaxed);
                        } else if let Some(hex) =
                            s.strip_prefix(&format!("sitecolor:{:016x}:", link_peek_nonce()))
                        {
                            if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                                if let Ok(mut q) = PANEL_MESSAGES.lock() {
                                    q.push(format!("site:color:{tab_id}:{hex}"));
                                }
                                let _ =
                                    PostMessageW(Some(parent), WM_PANEL_MSG, WPARAM(0), LPARAM(0));
                            }
                        } else if s == "adblock:zap_cancel" {
                            if let Ok(mut target) = ZAP_PICKER_TARGET.lock() {
                                if target.as_ref().is_some_and(|(tid, _)| *tid == tab_id) {
                                    *target = None;
                                }
                            }
                        } else if let Some(sel) = s.strip_prefix("adblock:zap:") {
                            // Pesan `adblock:zap:` hanya diterima satu kali dari (tab_id, host) yang di-arm.
                            let armed_host =
                                ZAP_PICKER_TARGET.lock().ok().and_then(|mut target| {
                                    let matches = target.as_ref().is_some_and(|(tid, host)| {
                                        *tid == tab_id
                                            && crate::settings::host_of(&source).as_deref()
                                                == Some(host.as_str())
                                    });
                                    if matches {
                                        target.take().map(|(_, host)| host)
                                    } else {
                                        None
                                    }
                                });
                            if let Some(host) = armed_host {
                                if let Ok(mut q) = PANEL_MESSAGES.lock() {
                                    q.push(format!("adblock:zap:{host}\t{sel}"));
                                }
                                let _ =
                                    PostMessageW(Some(parent), WM_PANEL_MSG, WPARAM(0), LPARAM(0));
                            }
                        }
                    }
                }
                Ok(())
            })),
            &mut token_web_msg,
        );
    }
    unsafe {
        let _ = webview.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |sender, args| {
                let fh = PRIVACY_FORCE_HTTPS.load(std::sync::atomic::Ordering::Relaxed);
                let st = PRIVACY_STRIP_TRACKERS.load(std::sync::atomic::Ordering::Relaxed);
                if !fh && !st {
                    return Ok(());
                }
                let Some(args) = args else {
                    return Ok(());
                };
                let mut is_redir = windows::core::BOOL(0);
                if args.IsRedirected(&mut is_redir).is_ok() && is_redir.as_bool() {
                    return Ok(());
                }
                reset_tab_blocked_count(tab_id);
                if let Ok(mut target) = ZAP_PICKER_TARGET.lock() {
                    if target.as_ref().is_some_and(|(tid, _)| *tid == tab_id) {
                        *target = None;
                    }
                }
                let mut pwstr = PWSTR::null();
                let uri = if args.Uri(&mut pwstr).is_ok() {
                    CoTaskMemPWSTR::from(pwstr).to_string()
                } else {
                    return Ok(());
                };
                let clean = crate::settings::apply_url_privacy_flags(&uri, fh, st);
                if clean != uri {
                    let _ = args.SetCancel(true);
                    if let Some(wv) = sender {
                        let wide = CoTaskMemPWSTR::from(clean.as_str());
                        let _ = wv.Navigate(*wide.as_ref().as_pcwstr());
                    }
                }
                Ok(())
            })),
            &mut token_nav_starting,
        );
        let p = post;
        let _ = webview.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut fk = COREWEBVIEW2_PROCESS_FAILED_KIND(0);
                    if args.ProcessFailedKind(&mut fk).is_ok() {
                        if let Some(ev) = classify_process_failed_kind(fk.0) {
                            p(ev);
                        }
                    }
                }
                Ok(())
            })),
            &mut token_process_failed,
        );
        let p = post;
        let _ = webview.add_WindowCloseRequested(
            &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                p(EVENT_WINDOW_CLOSE);
                Ok(())
            })),
            &mut token_window_close,
        );
        let p = post;
        let _ = controller.add_ZoomFactorChanged(
            &ZoomFactorChangedEventHandler::create(Box::new(move |_, _| {
                p(EVENT_ZOOM_CHANGED);
                Ok(())
            })),
            &mut token_zoom_changed,
        );
        let p = post;
        let _ = webview.add_HistoryChanged(
            &HistoryChangedEventHandler::create(Box::new(move |_, _| {
                p(EVENT_HISTORY_CHANGED);
                Ok(())
            })),
            &mut token_history_changed,
        );
    }

    // Daftarkan skrip Link Peek (event-driven, 0 polling) untuk semua navigasi dokumen.
    let link_peek_script_id = std::sync::Arc::new(std::sync::Mutex::new(None));
    {
        let peek_js = build_link_peek_init_js(link_peek_delay_ms());
        let peek_wide = CoTaskMemPWSTR::from(peek_js.as_str());
        let id_slot = link_peek_script_id.clone();
        let peek_handler =
            AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |hr, id| {
                if hr.is_ok() {
                    if let Ok(mut g) = id_slot.lock() {
                        *g = Some(id.to_string());
                    }
                }
                Ok(())
            }));
        unsafe {
            let _ = webview.AddScriptToExecuteOnDocumentCreated(
                *peek_wide.as_ref().as_pcwstr(),
                &peek_handler,
            );
        }
    }

    // Daftarkan skrip deteksi warna situs (event-driven, 0 polling) untuk tema Adaptif.
    {
        let sc_js = build_site_color_init_js();
        let sc_wide = CoTaskMemPWSTR::from(sc_js.as_str());
        let sc_handler = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(
            move |_hr, _id| Ok(()),
        ));
        unsafe {
            let _ = webview
                .AddScriptToExecuteOnDocumentCreated(*sc_wide.as_ref().as_pcwstr(), &sc_handler);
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
        token_download,
        token_context_menu,
        token_process_failed,
        token_window_close,
        token_zoom_changed,
        token_history_changed,
        token_nav_starting,
        token_web_msg,
        yt_script: std::sync::Arc::new(std::sync::Mutex::new(YtDocScriptState::default())),
        link_peek_script_id,
    };
    let yt_allow = BLOCKER_ALLOW.lock().map(|l| l.clone()).unwrap_or_default();
    let yt_js = build_yt_doc_start_js(
        BLOCKER_ENABLED.load(std::sync::atomic::Ordering::Relaxed),
        &yt_allow,
    );
    if yt_js.is_some() {
        view.sync_yt_doc_script(yt_js);
    }
    view.apply_privacy_settings(
        BLOCKER_ENABLED.load(std::sync::atomic::Ordering::Relaxed),
        PRIVACY_PASSWORD_AUTOSAVE.load(std::sync::atomic::Ordering::Relaxed),
    );
    view.configure_defaults();
    view.navigate(url);
    Ok(view)
}

/// Nonaktifkan halaman error bawaan Edge dan hapus token `Edg/` dari User-Agent.
fn configure_webview_defaults(webview: &ICoreWebView2) {
    use windows::core::Interface;
    unsafe {
        if let Ok(settings) = webview.Settings() {
            let _ = settings.SetIsBuiltInErrorPageEnabled(false);
            if let Ok(s2) = settings.cast::<ICoreWebView2Settings2>() {
                let mut pwstr = PWSTR::null();
                if s2.UserAgent(&mut pwstr).is_ok() {
                    let ua = CoTaskMemPWSTR::from(pwstr).to_string();
                    let clean = clean_user_agent(&ua);
                    if clean != ua && !clean.is_empty() {
                        let wide = CoTaskMemPWSTR::from(clean.as_str());
                        let _ = s2.SetUserAgent(*wide.as_ref().as_pcwstr());
                    }
                }
            }
        }
    }
}

impl TabView {
    /// Daftarkan atau lepas skrip document-start pemangkas JSON iklan YouTube secara aman dari race condition.
    pub fn sync_yt_doc_script(&self, js: Option<String>) {
        if let Ok(mut g) = self.yt_script.lock() {
            g.desired = js;
        }
        reconcile_yt_doc_script(self.webview.clone(), self.yt_script.clone());
    }

    /// Nonaktifkan halaman error bawaan Edge dan hapus token `Edg/` dari User-Agent.
    fn configure_defaults(&self) {
        configure_webview_defaults(&self.webview);
    }

    /// Pindahkan fokus keyboard ke konten WebView2 tab ini.
    pub fn focus(&self) {
        unsafe {
            let _ = self
                .controller
                .MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
    }

    /// Sinkronkan warna latar bawaan WebView2 (anti white flash) serta
    /// `prefers-color-scheme` halaman web & tema DevTools dengan tema aktif.
    pub fn apply_theme_bg(&self, bg_rgb: u32, dark: bool) {
        use windows::core::Interface;
        unsafe {
            if let Ok(c2) = self.controller.cast::<ICoreWebView2Controller2>() {
                let color = COREWEBVIEW2_COLOR {
                    A: 255,
                    R: ((bg_rgb >> 16) & 0xff) as u8,
                    G: ((bg_rgb >> 8) & 0xff) as u8,
                    B: (bg_rgb & 0xff) as u8,
                };
                let _ = c2.SetDefaultBackgroundColor(color);
            }
            if let Ok(wv13) = self.webview.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = wv13.Profile() {
                    let scheme = if dark {
                        COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK
                    } else {
                        COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT
                    };
                    let _ = profile.SetPreferredColorScheme(scheme);
                }
            }
        }
    }

    /// Aktifkan/matikan Force Dark Mode lewat CDP `Emulation.setAutoDarkModeOverride`.
    pub fn set_force_dark(&self, enabled: bool) {
        let param = if enabled {
            w!("{\"enabled\":true}")
        } else {
            w!("{\"enabled\":false}")
        };
        let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));
        unsafe {
            let _ = self.webview.CallDevToolsProtocolMethod(
                w!("Emulation.setAutoDarkModeOverride"),
                param,
                &handler,
            );
        }
    }

    /// Minta V8/Blink melepas memori sampah setelah halaman selesai dimuat.
    pub fn collect_garbage(&self) {
        let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));
        unsafe {
            let _ = self.webview.CallDevToolsProtocolMethod(
                w!("HeapProfiler.collectGarbage"),
                w!("{}"),
                &handler,
            );
        }
    }

    /// Tampilkan HTML langsung (dipakai halaman error kustom sinkron tema).
    pub fn navigate_to_string(&self, html: &str) {
        let wide = CoTaskMemPWSTR::from(html);
        unsafe {
            let _ = self.webview.NavigateToString(*wide.as_ref().as_pcwstr());
        }
    }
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

    /// Hapus semua data browsing profil WebView2 tab ini (cookie, cache,
    /// localStorage, IndexedDB) lewat `ICoreWebView2Profile2::ClearBrowsingDataAll`,
    /// jatuh ke `CookieManager::DeleteAllCookies` di runtime lama.
    pub fn clear_browsing_data_all(&self) -> bool {
        use windows::core::Interface;
        if let Ok(wv13) = self.webview.cast::<ICoreWebView2_13>() {
            if let Ok(profile) = unsafe { wv13.Profile() } {
                if let Ok(profile2) = profile.cast::<ICoreWebView2Profile2>() {
                    let handler = ClearBrowsingDataCompletedHandler::create(Box::new(|_| Ok(())));
                    if unsafe { profile2.ClearBrowsingDataAll(&handler) }.is_ok() {
                        return true;
                    }
                }
            }
        }
        self.delete_all_cookies()
    }

    /// Hapus semua cookie profil WebView2 (fallback untuk runtime lama).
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

    /// Terapkan TrackingPreventionLevel (BALANCED/NONE) & Password Autosave/Autofill.
    pub fn apply_privacy_settings(&self, block_trackers: bool, password_autosave: bool) {
        use windows::core::Interface;
        unsafe {
            if let Ok(wv13) = self.webview.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = wv13.Profile() {
                    if let Ok(profile3) = profile.cast::<ICoreWebView2Profile3>() {
                        let lvl = if block_trackers {
                            COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BALANCED
                        } else {
                            COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_NONE
                        };
                        let _ = profile3.SetPreferredTrackingPreventionLevel(lvl);
                    }
                }
            }
            if let Ok(settings) = self.webview.Settings() {
                if let Ok(s4) = settings.cast::<ICoreWebView2Settings4>() {
                    let _ = s4.SetIsPasswordAutosaveEnabled(password_autosave);
                    let _ = s4.SetIsGeneralAutofillEnabled(password_autosave);
                }
            }
        }
    }

    /// Jalankan skrip tanpa mengambil hasil (mis. cosmetic ad hiding / anti-autoplay).
    pub fn run_script_fire_and_forget(&self, script: &str) {
        let js = CoTaskMemPWSTR::from(script);
        let handler = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
        unsafe {
            let _ = self
                .webview
                .ExecuteScript(*js.as_ref().as_pcwstr(), &handler);
        }
    }

    /// Perbarui jeda Link Peek untuk dokumen aktif sekaligus navigasi berikutnya pada tab ini.
    pub fn update_link_peek_delay(&self, delay_ms: u16) {
        if let Ok(mut g) = self.link_peek_script_id.lock() {
            if let Some(old_id) = g.take() {
                let id_w = CoTaskMemPWSTR::from(old_id.as_str());
                unsafe {
                    let _ = self
                        .webview
                        .RemoveScriptToExecuteOnDocumentCreated(*id_w.as_ref().as_pcwstr());
                }
            }
        }
        let peek_js = build_link_peek_init_js(delay_ms);
        let peek_wide = CoTaskMemPWSTR::from(peek_js.as_str());
        let id_slot = self.link_peek_script_id.clone();
        let handler =
            AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |hr, id| {
                if hr.is_ok() {
                    if let Ok(mut g) = id_slot.lock() {
                        *g = Some(id.to_string());
                    }
                }
                Ok(())
            }));
        unsafe {
            let _ = self
                .webview
                .AddScriptToExecuteOnDocumentCreated(*peek_wide.as_ref().as_pcwstr(), &handler);
        }
        self.run_script_fire_and_forget(&format!("window.__launaraPeekDelay={delay_ms};"));
    }

    /// Pasang ekstensi browser (folder berisi `manifest.json`) ke profil WebView2 tab ini
    /// melalui `ICoreWebView2Profile7::AddBrowserExtension`. Mengembalikan `(wv_id, name)`.
    pub fn add_browser_extension(
        &self,
        folder: &std::path::Path,
    ) -> Result<(String, String), String> {
        use windows::core::Interface;
        let wv13 = self.webview.cast::<ICoreWebView2_13>().map_err(|_| {
            "Runtime WebView2 terlalu lama (ICoreWebView2_13 tidak tersedia)".to_string()
        })?;
        let profile = unsafe { wv13.Profile() }
            .map_err(|e| format!("Gagal mengambil profil WebView2: {e}"))?;
        let profile7 = profile.cast::<ICoreWebView2Profile7>().map_err(|_| {
            "Runtime WebView2 belum mendukung Browser Extensions (ICoreWebView2Profile7)"
                .to_string()
        })?;
        let folder_str = folder.to_string_lossy().to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        ProfileAddBrowserExtensionCompletedHandler::wait_for_async_operation(
            Box::new(move |handler| unsafe {
                let wide = CoTaskMemPWSTR::from(folder_str.as_str());
                profile7
                    .AddBrowserExtension(*wide.as_ref().as_pcwstr(), &handler)
                    .map_err(webview2_com::Error::WindowsError)
            }),
            Box::new(move |error_code, ext_opt| {
                if let Err(e) = error_code {
                    let _ = tx.send(Err(format!("AddBrowserExtension gagal: {e}")));
                    return Ok(());
                }
                let Some(ext) = ext_opt else {
                    let _ = tx.send(Err("Objek ekstensi WebView2 kosong".to_string()));
                    return Ok(());
                };
                let mut id_p = PWSTR::null();
                let mut name_p = PWSTR::null();
                let id = unsafe {
                    if ext.Id(&mut id_p).is_ok() {
                        webview2_com::take_pwstr(id_p)
                    } else {
                        String::new()
                    }
                };
                let name = unsafe {
                    if ext.Name(&mut name_p).is_ok() {
                        webview2_com::take_pwstr(name_p)
                    } else {
                        String::new()
                    }
                };
                let _ = tx.send(Ok((id, name)));
                Ok(())
            }),
        )
        .map_err(|e| format!("{e:?}"))?;
        rx.recv()
            .unwrap_or_else(|_| Err("Respons AddBrowserExtension tidak diterima".to_string()))
    }

    /// Aktifkan atau nonaktifkan ekstensi di profil WebView2 berdasarkan `wv_id`.
    pub fn set_browser_extension_enabled(&self, wv_id: &str, enabled: bool) {
        use windows::core::Interface;
        let Ok(wv13) = self.webview.cast::<ICoreWebView2_13>() else {
            return;
        };
        let Ok(profile) = (unsafe { wv13.Profile() }) else {
            return;
        };
        let Ok(profile7) = profile.cast::<ICoreWebView2Profile7>() else {
            return;
        };
        let target = wv_id.to_string();
        let handler =
            ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |hr, list_opt| {
                if hr.is_err() {
                    return Ok(());
                }
                let Some(list) = list_opt else {
                    return Ok(());
                };
                unsafe {
                    let mut count = 0u32;
                    if list.Count(&mut count).is_err() {
                        return Ok(());
                    }
                    for i in 0..count {
                        if let Ok(ext) = list.GetValueAtIndex(i) {
                            let mut id_p = PWSTR::null();
                            if ext.Id(&mut id_p).is_ok() {
                                let id = webview2_com::take_pwstr(id_p);
                                if id.eq_ignore_ascii_case(&target) {
                                    let h = BrowserExtensionEnableCompletedHandler::create(
                                        Box::new(|_| Ok(())),
                                    );
                                    let _ = ext.Enable(enabled, &h);
                                    break;
                                }
                            }
                        }
                    }
                }
                Ok(())
            }));
        unsafe {
            let _ = profile7.GetBrowserExtensions(&handler);
        }
    }

    /// Lepas ekstensi dari profil WebView2 berdasarkan `wv_id`.
    pub fn remove_browser_extension(&self, wv_id: &str) {
        use windows::core::Interface;
        let Ok(wv13) = self.webview.cast::<ICoreWebView2_13>() else {
            return;
        };
        let Ok(profile) = (unsafe { wv13.Profile() }) else {
            return;
        };
        let Ok(profile7) = profile.cast::<ICoreWebView2Profile7>() else {
            return;
        };
        let target = wv_id.to_string();
        let handler =
            ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |hr, list_opt| {
                if hr.is_err() {
                    return Ok(());
                }
                let Some(list) = list_opt else {
                    return Ok(());
                };
                unsafe {
                    let mut count = 0u32;
                    if list.Count(&mut count).is_err() {
                        return Ok(());
                    }
                    for i in 0..count {
                        if let Ok(ext) = list.GetValueAtIndex(i) {
                            let mut id_p = PWSTR::null();
                            if ext.Id(&mut id_p).is_ok() {
                                let id = webview2_com::take_pwstr(id_p);
                                if id.eq_ignore_ascii_case(&target) {
                                    let h = BrowserExtensionRemoveCompletedHandler::create(
                                        Box::new(|_| Ok(())),
                                    );
                                    let _ = ext.Remove(&h);
                                    break;
                                }
                            }
                        }
                    }
                }
                Ok(())
            }));
        unsafe {
            let _ = profile7.GetBrowserExtensions(&handler);
        }
    }

    /// Buka dialog cetak bawaan browser (`Ctrl+P`).
    pub fn show_print_ui(&self) {
        use windows::core::Interface;
        if let Ok(wv16) = self.webview.cast::<ICoreWebView2_16>() {
            unsafe {
                let _ = wv16.ShowPrintUI(COREWEBVIEW2_PRINT_DIALOG_KIND_BROWSER);
            }
        }
    }

    /// Baca faktor zoom WebView2 saat ini (mis. setelah Ctrl+Scroll/pinch).
    pub fn zoom_factor(&self) -> f64 {
        let mut z = 1.0f64;
        unsafe {
            let _ = self.controller.ZoomFactor(&mut z);
        }
        if z.is_finite() && z > 0.1 {
            z
        } else {
            1.0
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
        unsafe { self.webview.ContainsFullScreenElement(&mut val).is_ok() && val.as_bool() }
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
            if let Some(tok) = self.token_download {
                use windows::core::Interface;
                if let Ok(wv4) = self.webview.cast::<ICoreWebView2_4>() {
                    let _ = wv4.remove_DownloadStarting(tok);
                }
            }
            if let Some(tok) = self.token_context_menu {
                use windows::core::Interface;
                if let Ok(wv11) = self.webview.cast::<ICoreWebView2_11>() {
                    let _ = wv11.remove_ContextMenuRequested(tok);
                }
            }
            let _ = self.webview.remove_ProcessFailed(self.token_process_failed);
            let _ = self
                .webview
                .remove_WindowCloseRequested(self.token_window_close);
            let _ = self
                .webview
                .remove_HistoryChanged(self.token_history_changed);
            let _ = self
                .webview
                .remove_NavigationStarting(self.token_nav_starting);
            let _ = self.webview.remove_WebMessageReceived(self.token_web_msg);
            let _ = self
                .controller
                .remove_ZoomFactorChanged(self.token_zoom_changed);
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
    create_panel_view_with_target(env, parent, parent)
}

pub fn create_panel_view_with_target(
    env: &ICoreWebView2Environment,
    host: HWND,
    msg_target: HWND,
) -> Result<PanelView, String> {
    let env = env.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            env.CreateCoreWebView2Controller(host, &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error_code, controller| {
            error_code?;
            let controller = controller.ok_or_else(|| WinError::from(E_POINTER))?;
            let _ = tx.send(controller);
            Ok(())
        }),
    )
    .map_err(|e| format!("{e:?}"))?;
    let controller = rx
        .recv()
        .map_err(|_| "panel controller tidak terkirim".to_string())?;
    let webview = match unsafe { controller.CoreWebView2() } {
        Ok(w) => w,
        Err(e) => {
            unsafe {
                let _ = controller.Close();
            }
            return Err(format!("{e:?}"));
        }
    };
    unsafe {
        if let Ok(settings) = webview.Settings() {
            let _ = settings.SetAreDefaultContextMenusEnabled(false);
            let _ = settings.SetAreDevToolsEnabled(false);
            let _ = settings.SetIsStatusBarEnabled(false);
            let _ = settings.SetIsZoomControlEnabled(false);
        }
    }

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
                                    Some(msg_target),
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
    let token_accel = attach_accelerator_handler(&controller, msg_target)?;
    Ok(PanelView {
        controller,
        webview,
        token_msg,
        token_accel,
    })
}

impl PanelView {
    pub fn set_default_bg(&self, rgb: u32) {
        use windows::core::Interface;
        if let Ok(c2) = self.controller.cast::<ICoreWebView2Controller2>() {
            let color = COREWEBVIEW2_COLOR {
                A: 255,
                R: ((rgb >> 16) & 0xFF) as u8,
                G: ((rgb >> 8) & 0xFF) as u8,
                B: (rgb & 0xFF) as u8,
            };
            unsafe {
                let _ = c2.SetDefaultBackgroundColor(color);
            }
        }
    }
    pub fn set_html(&self, html: &str) {
        let wide = CoTaskMemPWSTR::from(html);
        unsafe {
            let _ = self.webview.NavigateToString(*wide.as_ref().as_pcwstr());
        }
    }

    pub fn navigate(&self, url: &str) {
        let wide = CoTaskMemPWSTR::from(url);
        unsafe {
            let _ = self.webview.Navigate(*wide.as_ref().as_pcwstr());
        }
    }

    /// Daftarkan skrip `AddScriptToExecuteOnDocumentCreated` secara sinkron
    /// agar pasti aktif sebelum navigasi pertama pada `PanelView` ini.
    pub fn add_init_script_sync(&self, js: &str) {
        let wv = self.webview.clone();
        let js_owned = js.to_string();
        let _ = AddScriptToExecuteOnDocumentCreatedCompletedHandler::wait_for_async_operation(
            Box::new(move |handler| {
                let wide = CoTaskMemPWSTR::from(js_owned.as_str());
                unsafe {
                    wv.AddScriptToExecuteOnDocumentCreated(*wide.as_ref().as_pcwstr(), &handler)
                        .map_err(webview2_com::Error::WindowsError)
                }
            }),
            Box::new(|_hr, _id| Ok(())),
        );
    }

    pub fn run_script(&self, js: &str) {
        let wide = CoTaskMemPWSTR::from(js);
        unsafe {
            let _ = self.webview.ExecuteScript(*wide.as_ref().as_pcwstr(), None);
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
#[allow(dead_code)]
pub fn runtime_missing_message() -> &'static str {
    "WebView2 Runtime tidak ditemukan. Pasang Microsoft Edge WebView2 Runtime, lalu jalankan Launara lagi."
}

#[cfg(test)]
mod tests {
    use super::{is_browser_accelerator, is_oauth_or_popup};

    #[test]
    fn browser_accelerator_filter() {
        assert!(is_browser_accelerator(true, false, false, 0x54)); // Ctrl+T
        assert!(is_browser_accelerator(true, false, false, 0x57)); // Ctrl+W
        assert!(is_browser_accelerator(true, false, false, 0x4C)); // Ctrl+L
        assert!(is_browser_accelerator(true, false, false, 0x48)); // Ctrl+H
        assert!(!is_browser_accelerator(true, true, false, 0x48)); // Ctrl+Shift+H not intercepted
        assert!(is_browser_accelerator(true, false, false, 0x52)); // Ctrl+R
        assert!(is_browser_accelerator(true, false, false, 0x46)); // Ctrl+F
        assert!(is_browser_accelerator(true, true, false, 0x4B)); // Ctrl+Shift+K
        assert!(is_browser_accelerator(true, true, false, 0x41)); // Ctrl+Shift+A
        assert!(is_browser_accelerator(true, true, false, 0x4E)); // Ctrl+Shift+N (InPrivate)
        assert_eq!(super::profile_name_for_ruang(2, false), "ruang-2");
        assert_eq!(super::profile_name_for_ruang(2, true), "inprivate");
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
                                                                     // AltGr (Ctrl+Alt) dan pintasan milik web app / DevTools tidak boleh dicegat
        assert!(!is_browser_accelerator(true, false, true, 0xBB)); // AltGr++ ('~' di layout DE)
        assert!(!is_browser_accelerator(true, false, true, 0x30)); // AltGr+0 ('}' di layout DE)
        assert!(!is_browser_accelerator(true, true, false, 0x46)); // Ctrl+Shift+F (web app search)
        assert!(!is_browser_accelerator(true, true, false, 0x4A)); // Ctrl+Shift+J (DevTools Console)
        assert!(is_browser_accelerator(true, true, false, 0x50)); // Ctrl+Shift+P (Command Palette)
        assert!(is_browser_accelerator(true, true, false, 0x53)); // Ctrl+Shift+S (Split View)
    }

    #[test]
    fn oauth_popup_detection() {
        assert!(is_oauth_or_popup("https://example.com/x", false, true));
        assert!(is_oauth_or_popup("https://example.com/x", true, false));
        assert!(is_oauth_or_popup(
            "https://accounts.google.com/o/oauth2/v2/auth?client_id=1",
            false,
            false
        ));
        assert!(is_oauth_or_popup(
            "https://accounts.google.com/gsi/select",
            false,
            false
        ));
        assert!(!is_oauth_or_popup(
            "https://accounts.google.com/ServiceLogin?continue=https://myaccount.google.com/",
            false,
            false
        ));
        assert!(is_oauth_or_popup(
            "https://github.com/login/oauth/authorize?client_id=1",
            false,
            false
        ));
        assert!(!is_oauth_or_popup(
            "https://rust-lang.org/learn",
            false,
            false
        ));
    }

    #[test]
    fn chromium_args_dan_clean_ua() {
        let def = super::build_chromium_args(false, false);
        assert!(def.contains("--process-per-site"));
        assert!(def.contains("--disk-cache-size=104857600"));
        assert!(!def.contains("--disable-gpu"));

        let opt = super::build_chromium_args(true, true);
        assert!(opt.contains("--disk-cache-size=1"));
        assert!(opt.contains("--disable-gpu"));

        let ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0.0.0 Safari/537.36 Edg/131.0.2903.51";
        let cleaned = super::clean_user_agent(ua);
        assert!(!cleaned.contains("Edg/"));
        assert!(cleaned.contains("Chrome/131.0.0.0"));
    }

    #[test]
    fn nav_error_status_mapping_matches_webview2_enum() {
        assert!(super::is_ignorable_nav_error(0));
        assert!(super::is_ignorable_nav_error(9));
        assert!(super::is_ignorable_nav_error(14));
        assert!(!super::is_ignorable_nav_error(11));
        assert!(!super::is_ignorable_nav_error(13));

        let c = crate::theme::colors(0);
        let offline = super::render_error_page(
            super::COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED.0,
            "https://example.com/test",
            &c,
            true,
        );
        assert!(offline.contains("No internet connection"));
        // Retry button must navigate directly to the failed URL rather than reloading data: error page.
        assert!(offline.contains(r#"<a class="pri" href="https://example.com/test">Try again</a>"#));
        let dns = super::render_error_page(
            super::COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED.0,
            "https://example.com",
            &c,
            true,
        );
        assert!(dns.contains("Site cannot be reached"));
    }

    #[test]
    fn process_failed_classification_only_reloads_on_real_main_crashes() {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED,
            COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED,
            COREWEBVIEW2_PROCESS_FAILED_KIND_SANDBOX_HELPER_PROCESS_EXITED,
            COREWEBVIEW2_PROCESS_FAILED_KIND_UTILITY_PROCESS_EXITED,
        };
        assert_eq!(
            super::classify_process_failed_kind(
                super::COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED.0
            ),
            Some(super::EVENT_BROWSER_PROCESS_EXITED)
        );
        assert_eq!(
            super::classify_process_failed_kind(
                super::COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED.0
            ),
            Some(super::EVENT_PROCESS_FAILED)
        );
        assert_eq!(
            super::classify_process_failed_kind(
                super::COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE.0
            ),
            Some(super::EVENT_PROCESS_FAILED)
        );
        // Subframe, GPU, Utility, and Sandbox exits must not force-reload user tabs.
        assert_eq!(
            super::classify_process_failed_kind(
                COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED.0
            ),
            None
        );
        assert_eq!(
            super::classify_process_failed_kind(
                COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED.0
            ),
            None
        );
        assert_eq!(
            super::classify_process_failed_kind(
                COREWEBVIEW2_PROCESS_FAILED_KIND_UTILITY_PROCESS_EXITED.0
            ),
            None
        );
        assert_eq!(
            super::classify_process_failed_kind(
                COREWEBVIEW2_PROCESS_FAILED_KIND_SANDBOX_HELPER_PROCESS_EXITED.0
            ),
            None
        );
    }

    #[test]
    fn download_pause_is_not_classified_as_cancel() {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED,
            COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED,
            COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED, COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED,
            COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS,
        };
        assert_eq!(
            super::classify_download_state(
                COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS.0,
                0,
                false,
                false
            ),
            (0, false)
        );
        assert_eq!(
            super::classify_download_state(
                COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED.0,
                COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED.0,
                true,
                true,
            ),
            (0, true)
        );
        assert_eq!(
            super::classify_download_state(
                COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED.0,
                COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED.0,
                true,
                false,
            ),
            (0, true)
        );
        assert_eq!(
            super::classify_download_state(
                COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED.0,
                COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED.0,
                false,
                false,
            ),
            (1, false)
        );
        assert_eq!(
            super::classify_download_state(
                COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED.0,
                0,
                false,
                false
            ),
            (2, false)
        );
    }

    #[test]
    fn yt_doc_start_js_respects_root_and_subdomain_whitelist() {
        assert!(super::build_yt_doc_start_js(false, &[]).is_none());
        assert!(super::build_yt_doc_start_js(true, &["youtube.com".into()]).is_none());
        let js = super::build_yt_doc_start_js(true, &["music.youtube.com".into()])
            .expect("subdomain whitelist should still protect main youtube");
        assert!(js.contains("\"music.youtube.com\""));
        assert!(js.contains("hdr.delete('content-encoding')"));
        assert!(js.contains("hdr.delete('content-length')"));
    }

    #[test]
    fn link_peek_url_validation_and_js() {
        assert!(super::is_peekable_url("https://example.com/article"));
        assert!(super::is_peekable_url("HTTPS://DOCS.RS/windows"));
        assert!(!super::is_peekable_url("http://localhost:8080/test"));
        assert!(!super::is_peekable_url("http://127.0.0.1/admin"));
        assert!(!super::is_peekable_url("http://192.168.1.1/"));
        assert!(!super::is_peekable_url("javascript:alert(1)"));
        assert!(!super::is_peekable_url("file:///C:/Windows/win.ini"));
        assert!(!super::is_peekable_url("data:text/html,hi"));
        assert!(!super::is_peekable_url("https://example.com/\x00bad"));
        let js = super::build_link_peek_init_js(700);
        assert!(js.contains("window.__launaraPeekDelay=700;"));
        assert!(js.contains("pointerover"));
        assert!(!js.contains("setInterval"));
    }
}
