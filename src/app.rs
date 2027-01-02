//! State aplikasi dan wndproc jendela utama Launara.
//!
//! Satu jendela Win32: chrome digambar sendiri (ui.rs), address bar
//! adalah kontrol EDIT asli Windows yang disisipkan di dalam kapsul,
//! dan setiap tab punya controller WebView2 sendiri (webview.rs).
//! Tab tidak aktif disembunyikan (SetIsVisible false), bukan dihancurkan,
//! jadi riwayat back/forward per tab tetap hidup.
//!
//! v0.7 merombak UI tanpa mengubah perilaku Fase 1-3: chrome
//! empat baris frameless digambar Direct2D/DirectWrite
//! (render.rs), menu Ruang menjadi popover jendela popup sendiri,
//! dan tombol Tema membuka Pengaturan bagian Tampilan.
//!
//! Fase 3 menambah Panel AI + Kotak Prompt berversi (F10): panel
//! AI adalah controller WebView2 tersendiri yang hanya hidup
//! selama tab panel AI terbuka (tutup = controller ditutup penuh,
//! Mode Hemat jujur), dan isi halaman hanya berpindah ke AI lewat
//! clipboard atas klik eksplisit pengguna, tidak pernah diam-diam.
//!
//! Fase 1 menambah Ruang Launara (F7) dan Jejak Tab (F2): semua tab
//! dari semua ruang hidup di satu Vec, tab bar hanya menampilkan ruang
//! aktif, dan catatan persistennya (asal-usul, tujuan, riwayat) disimpan
//! store.rs ke %APPDATA%\Launara\data.txt. Tab yang dipulihkan dari
//! sesi lalu tidak punya controller sampai dibangunkan, demi Mode Hemat.

mod ext_ops;
mod io_ops;
mod music_ops;
mod palette;
mod panel_bridge;
mod panel_entries;
mod pet_ops;
mod shortcuts;

#[allow(unused_imports)]
pub use shortcuts::{address_suggestions, expand_ctrl_enter_url, next_zoom};
use shortcuts::{handle_accelerator, handle_shortcut, oauth_popup_proc};

use std::path::PathBuf;
use std::time::{Duration, Instant};

use windows::core::{s, w, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, GlobalFree, ERROR_ALREADY_EXISTS, HANDLE, HINSTANCE, HWND, LPARAM,
    LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND,
    DWMWCP_ROUNDSMALL,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, CreateCompatibleDC, CreateDIBSection, CreateSolidBrush, DeleteDC,
    DeleteObject, EndPaint, GetMonitorInfoW, InvalidateRect, MonitorFromWindow, ScreenToClient,
    SelectObject, SetBkColor, SetBkMode, SetTextColor, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, CLEARTYPE_QUALITY, DIB_RGB_COLORS, FONT_CHARSET,
    FONT_CLIP_PRECISION, FONT_OUTPUT_PRECISION, HDC, MONITORINFO, MONITOR_DEFAULTTONEAREST, OPAQUE,
    PAINTSTRUCT,
};
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard,
    RemoveClipboardFormatListener, SetClipboardData, COPYDATASTRUCT,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, GetKeyState, ReleaseCapture, SetCapture, SetFocus, TrackMouseEvent, TME_LEAVE,
    TME_NONCLIENT, TRACKMOUSEEVENT, VK_CONTROL, VK_ESCAPE, VK_LEFT, VK_MENU, VK_RETURN, VK_RIGHT,
    VK_SHIFT,
};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW, GetAncestor,
    GetClientRect, GetCursorPos, GetForegroundWindow, GetMessageW, GetParent, GetWindow,
    GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, IsIconic,
    IsWindowVisible, IsZoomed, KillTimer, LoadCursorW, LoadIconW, MessageBoxW, MoveWindow,
    PostMessageW, PostQuitMessage, RegisterClassW, SendMessageW, SetCursor, SetForegroundWindow,
    SetParent, SetTimer, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow,
    SystemParametersInfoW, TranslateMessage, UpdateLayeredWindow, CS_DBLCLKS, CW_USEDEFAULT,
    EN_KILLFOCUS, EN_SETFOCUS, GA_ROOTOWNER, GWLP_USERDATA, GW_OWNER, HTBOTTOM, HTBOTTOMLEFT,
    HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTMAXBUTTON, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT,
    HWND_TOP, IDC_ARROW, IDC_HAND, MB_ICONERROR, MB_OK, MINMAXINFO, MSG, NCCALCSIZE_PARAMS,
    SIZE_MAXIMIZED, SIZE_MINIMIZED, SIZE_RESTORED, SM_CXFRAME, SM_CXPADDEDBORDER, SM_CYFRAME,
    SPI_GETCLIENTAREAANIMATION, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER,
    SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE,
    SW_SHOW, SW_SHOWNOACTIVATE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, ULW_ALPHA, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_ACTIVATE, WM_APP, WM_CAPTURECHANGED, WM_CLOSE, WM_COMMAND, WM_COPYDATA,
    WM_CTLCOLOREDIT, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND, WM_GETMINMAXINFO, WM_KEYDOWN,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MOUSEMOVE, WM_MOVE,
    WM_NCCALCSIZE, WM_NCHITTEST, WM_NCLBUTTONDOWN, WM_NCLBUTTONUP, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE,
    WM_PAINT, WM_RBUTTONUP, WM_SETCURSOR, WM_SETTINGCHANGE, WM_SIZE, WM_TIMER, WNDCLASSW, WS_CHILD,
    WS_CLIPCHILDREN, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
    WS_OVERLAPPEDWINDOW, WS_POPUP, WS_VISIBLE,
};

/// Tag `COPYDATASTRUCT.dwData` untuk meneruskan URL `%1` antar-proses Launara.
use crate::ipc::{decode_copydata_urls, parse_startup_urls, COPYDATA_OPEN_URLS};

const EM_SETSEL: u32 = 0x00B1;
const EM_GETSEL: u32 = 0x00B0;
const EM_SETREADONLY: u32 = 0x00CF;
const WM_CHAR: u32 = 0x0102;
const WM_CUT: u32 = 0x0300;
const WM_COPY: u32 = 0x0301;
const WM_PASTE: u32 = 0x0302;
const WM_UNDO: u32 = 0x0304;
const ES_AUTOHSCROLL: u32 = 0x0080;
const ES_AUTOVSCROLL: u32 = 0x0040;
const ES_MULTILINE: u32 = 0x0004;
const ES_WANTRETURN: u32 = 0x1000;
const WS_VSCROLL: u32 = 0x0020_0000;
/// Format clipboard teks Unicode (CF_UNICODETEXT).
const CF_UNICODETEXT: u32 = 13;
/// Id sentinel controller Panel AI pada event WebView2; bukan tab.
/// (0 dipakai controller tersembunyi cek Pantau.)
pub const AI_VIEW_ID: usize = usize::MAX;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_MOUSEWHEEL: u32 = 0x020A;
/// EM_SETCUEBANNER: placeholder EDIT native ("Tujuan").
const EM_SETCUEBANNER: u32 = 0x1501;

use crate::bukti::{self, Izin, Kapsul, Klaim, Pantau};
use crate::hemat::{self, TabState};
use crate::panel_ui;
use crate::prompt::{self, Prompt};
use crate::render::Renderer;
use crate::settings::{self, AiService, Language, SearchEngine};
use crate::store::{self, Bookmark, HistEntry, Origin, Ruang, TabRecord};
use crate::theme;
use crate::ui::{self, Hit};
use crate::webview::{self, PanelView, TabView};

/// Halaman awal bawaan sebelum pengguna memilih mesin pencari di
/// Pengaturan/first-run (DuckDuckGo). Sesudah itu halaman awal
/// mengikuti mesin pencari pilihan pengguna.
#[cfg(test)]
pub const HOME_URL: &str = "https://duckduckgo.com/";

/// Pesan kustom: Enter ditekan di address bar.
const WM_ADDRESS_ENTER: u32 = WM_APP + 2;
/// Pesan kustom: Esc ditekan di kontrol EDIT (batal menulis).
const WM_EDIT_CANCEL: u32 = WM_APP + 3;
/// Pesan kustom: Panah atas/bawah di address bar saat dropdown autocomplete tampil.
const WM_ADDR_NAV: u32 = WM_APP + 12;
/// Pesan kustom: balasan HTTP BYOK AI dari background thread siap diambil.
const WM_BYOK_DONE: u32 = WM_APP + 13;
const WM_LAZY_INIT: u32 = WM_APP + 14;
const WM_UPDATE_DONE: u32 = WM_APP + 15;
const WM_EXT_DONE: u32 = WM_APP + 16;
const WM_HEARTBEAT_PING: u32 = WM_APP + 17;

static UPDATE_RESULT: std::sync::Mutex<Option<crate::updater::UpdateOutcome>> =
    std::sync::Mutex::new(None);
static EXT_INSTALL_RESULT: std::sync::Mutex<
    Option<Result<crate::extensions::ExtensionRecord, String>>,
> = std::sync::Mutex::new(None);
const EN_CHANGE: u32 = 0x0300;
const VK_UP_CODE: usize = 0x26;
const VK_DOWN_CODE: usize = 0x28;

static BYOK_RESULTS: std::sync::Mutex<Vec<Result<String, String>>> =
    std::sync::Mutex::new(Vec::new());

/// Satu saran autocomplete di address bar (bookmark atau riwayat global).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub title: String,
    pub url: String,
    pub is_bookmark: bool,
}

/// Timer Mode Hemat: meter RAM + cek idle tiap 2 detik.
/// Timer satu-tembak 60ms menunda pembacaan clipboard Pet agar tidak bentrok
/// dengan proses Ctrl+C Chromium/WebView2 atau aplikasi lain.
const CLIPBOARD_DEFER_TIMER_ID: usize = 9;
const WM_CLIPBOARDUPDATE: u32 = 0x031D;
const TIMER_ID: usize = 1;
/// Timer tunda tooltip hover (450 ms).
const TOOLTIP_TIMER_ID: usize = 2;
/// Timer pantau tepi kiri saat mode FullScreen / sidebar tersembunyi (100 ms).
const ZEN_TIMER_ID: usize = 3;
/// Timer animasi slide-in/out sidebar peek (16 ms ~60fps).
const PEEK_ANIM_TIMER_ID: usize = 4;
/// Timer animasi drag tab & settle folder (16ms, hanya hidup saat drag/settle aktif).
const DRAG_ANIM_TIMER_ID: usize = 5;
/// Timer pantau kursor keluar kartu Link Peek (80ms, mati otomatis begitu kartu tutup).
const LINK_PEEK_LEAVE_TIMER_ID: usize = 6;

static LINK_PEEK_META_RESULT: std::sync::Mutex<Option<(u64, ui::link_peek_view::LinkMeta)>> =
    std::sync::Mutex::new(None);

/// Status drag tab di sidebar dengan tracking 1:1 kursor + FLIP settle halus.
#[derive(Clone, Debug)]
pub struct SidebarDragState {
    pub tab_id: usize,
    pub tab_idx: usize,
    pub tab_h: i32,
    pub start_y: i32,
    pub grab_dy: i32,
    pub cur_y: f32,
    pub visual_y: f32,
    pub dragging: bool,
    pub hover_folder: Option<usize>,
}

pub struct Tab {
    pub id: usize,
    /// Ruang pemilik tab ini.
    pub ruang: usize,
    pub title: String,
    pub url: String,
    view: Option<TabView>,
    /// Keadaan Mode Hemat: hidup, beku (tidur), atau level memori LOW.
    /// Tab hasil pulihan sesi berstate Sleeping tanpa controller;
    /// controller baru dibuat saat tab dibangunkan.
    pub state: TabState,
    /// Terakhir tab ini aktif; dasar hitungan idle tidur otomatis.
    last_active: Instant,
    /// Kapan tab mulai tidur/hemat; dasar hitungan discard.
    slept_at: Option<Instant>,
    // --- Jejak Tab (F2) ---
    /// Id tab induk; 0 = akar.
    pub parent: usize,
    pub origin: Origin,
    pub created_unix: u64,
    pub purpose: String,
    pub parent_url: String,
    pub parent_title: String,
    pub history: Vec<HistEntry>,
    /// Faktor zoom halaman (1.0 = 100%).
    pub zoom: f64,
    /// Sedang memutar audio di halaman ini.
    pub playing_audio: bool,
    /// Tab di-mute oleh pengguna.
    pub muted: bool,
    /// Tab disematkan (pinned) di bagian atas daftar tab ruangnya.
    pub pinned: bool,
    /// Warna grup tab (0 = tanpa grup, 1..=5 = warna aksen grup).
    pub group_color: u8,
    /// Id folder tab (0 = di luar folder).
    pub folder_id: usize,
    /// Burn Tab sementara: tidak disimpan ke `data.txt`, hangus saat ditutup.
    pub burn: bool,
    /// Tab sedang menampilkan halaman error sintetis (`NavigateToString`).
    pub showing_error: bool,
    /// Warna latar/header situs aktif (0xRRGGBB) untuk tema `Adaptif` (seamless).
    pub site_color: Option<u32>,
}

impl Tab {
    /// True bila tab masih memiliki controller WebView2 hidup (belum di-discard).
    pub fn has_view(&self) -> bool {
        self.view.is_some()
    }

    /// Catatan persisten tab ini untuk store.rs.
    fn record(&self) -> TabRecord {
        TabRecord {
            id: self.id,
            ruang: self.ruang,
            parent: self.parent,
            origin: self.origin,
            created_unix: self.created_unix,
            url: self.url.clone(),
            title: self.title.clone(),
            purpose: self.purpose.clone(),
            parent_url: self.parent_url.clone(),
            parent_title: self.parent_title.clone(),
            history: self.history.clone(),
            pinned: self.pinned,
            group_color: self.group_color,
            folder_id: self.folder_id,
        }
    }
}

/// Mode kontrol EDIT yang sama dipakai bergantian: address bar,
/// menulis tujuan tab, atau nama ruang baru.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditMode {
    Address,
    Purpose,
    NewRuang,
    /// Mengganti nama ruang tertentu inline di sidebar kiri.
    RenameRuang(usize),
    /// Mengganti nama folder tab inline di sidebar kiri.
    RenameFolder(usize),
    /// Isian domain whitelist anti-tidur di panel Pengaturan.
    AwakeDomain,
    /// Isian klaim baru di panel Klaim.
    NewKlaim,
    /// Isian URL kustom layanan AI (panel AI / Pengaturan).
    AiCustomUrl,
    /// Isian judul prompt baru di panel Prompt.
    NewPromptTitle,
    /// Isian judul baru prompt terpilih.
    EditPromptTitle,
    /// Isi prompt di EDIT multiline (baru atau suntingan versi).
    PromptBody,
    /// Hasil AI tempelan pengguna di EDIT multiline.
    AiResult,
    /// Lihat isi versi lama prompt (EDIT multiline read-only).
    PromptVersionView,
    /// Isian Cari di Halaman (Ctrl+F).
    Find,
}

impl EditMode {
    /// Mode yang memakai EDIT multiline kedua, bukan EDIT baris
    /// tunggal address bar.
    pub fn is_multi(self) -> bool {
        matches!(
            self,
            EditMode::PromptBody | EditMode::AiResult | EditMode::PromptVersionView
        )
    }
}

/// Tab panel samping: AI + Prompt (Fase 3) lalu Fase 2/1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PanelTab {
    Ai,
    Prompt,
    Jejak,
    Kapsul,
    Klaim,
    Pantau,
    Izin,
    Hemat,
    Unduhan,
    Byok,
    Ekstensi,
    Musik,
}

impl PanelTab {
    pub const ALL: [PanelTab; 9] = [
        PanelTab::Ai,
        PanelTab::Prompt,
        PanelTab::Jejak,
        PanelTab::Kapsul,
        PanelTab::Klaim,
        PanelTab::Pantau,
        PanelTab::Izin,
        PanelTab::Unduhan,
        PanelTab::Musik,
    ];
    pub fn label(self, en: bool) -> &'static str {
        match (self, en) {
            (PanelTab::Ai, _) => "AI",
            (PanelTab::Prompt, _) => "Prompt",
            (PanelTab::Jejak, false) => "Riwayat",
            (PanelTab::Jejak, true) => "History",
            (PanelTab::Kapsul, false) => "Kapsul",
            (PanelTab::Kapsul, true) => "Capsules",
            (PanelTab::Klaim, false) => "Klaim",
            (PanelTab::Klaim, true) => "Claims",
            (PanelTab::Pantau, false) => "Pantau",
            (PanelTab::Pantau, true) => "Watch",
            (PanelTab::Izin, false) => "Izin",
            (PanelTab::Izin, true) => "Permissions",
            (PanelTab::Hemat, false) => "RAM",
            (PanelTab::Hemat, true) => "RAM",
            (PanelTab::Unduhan, false) => "Unduhan",
            (PanelTab::Unduhan, true) => "Downloads",
            (PanelTab::Byok, _) => "BYOK AI",
            (PanelTab::Ekstensi, false) => "Ekstensi",
            (PanelTab::Ekstensi, true) => "Extensions",
            (PanelTab::Musik, false) => "Musik",
            (PanelTab::Musik, true) => "Music",
        }
    }
}

/// Satu baris panel Jejak.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PanelKind {
    Header,
    Row,
    Current,
}

#[derive(Clone, Debug)]
pub enum PanelAction {
    None,
    Purpose,
    /// Lompat ke tab hidup (indeks runtime).
    SwitchTab(usize),
    /// Buka URL sebagai tab anak dari tab aktif.
    OpenChild {
        url: String,
    },
    /// Toggle whitelist anti-tidur untuk domain tab aktif.
    ToggleAwake,
    /// Buat kapsul dari teks terpilih tab aktif.
    BuatKapsul,
    /// Buka sumber kapsul (id kapsul) di tab baru.
    BukaKapsul(usize),
    /// Mulai menulis klaim baru.
    KlaimBaru,
    /// Pilih klaim (id) untuk menautkan kapsul.
    PilihKlaim(usize),
    /// Tautkan/lepas kapsul (id) pada klaim terpilih.
    TautKapsul(usize),
    /// Pantau/berhenti memantau halaman tab aktif.
    TogglePantau,
    /// Buka halaman pantauan (id) dan tandai dibaca.
    BukaPantau(usize),
    /// Cek semua pantauan sekarang.
    CekPantau,
    /// Izinkan permintaan izin yang menunggu.
    IzinIzinkan,
    /// Tolak permintaan izin yang menunggu.
    IzinTolak,
    /// Balik keputusan izin tersimpan (indeks tampil).
    IzinBalik(usize),
    // --- Fase 3: Panel AI + Kotak Prompt ---
    /// Salin halaman aktif ke clipboard lalu buka panel AI.
    KirimKeAi,
    /// Ganti layanan AI ke pilihan berikutnya (tersimpan config).
    AiGantiLayanan,
    /// Isi/ubah URL kustom layanan AI.
    AiUrlKustom,
    /// Mulai menulis judul prompt baru.
    PromptBaru,
    /// Pilih prompt (id) untuk dipakai/disunting.
    PilihPrompt(usize),
    /// Salin isi prompt terpilih ke clipboard.
    SalinPrompt,
    /// Salin prompt terpilih + konteks halaman aktif ke clipboard,
    /// lalu buka panel AI.
    SalinPromptKonteks,
    /// Sunting isi prompt terpilih (menjadi versi baru).
    SuntingPrompt,
    /// Ganti judul prompt terpilih.
    JudulPrompt,
    /// Lihat isi satu versi prompt (id, nomor versi).
    LihatVersi(usize, u32),
    /// Pulihkan versi yang sedang dilihat sebagai versi baru.
    PulihkanVersi,
    /// Simpan hasil AI tempelan pengguna sebagai kapsul AI.
    SimpanHasilKapsul,
    /// Simpan isian EDIT multiline yang sedang berjalan.
    SimpanEditMulti,
    /// Batalkan isian EDIT multiline / kembali dari lihat versi.
    BatalEditMulti,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct PanelEntry {
    pub label: String,
    pub sub: String,
    pub indent: i32,
    pub kind: PanelKind,
    pub action: PanelAction,
    /// Titik hijau sinyal (perubahan Pantau belum dibaca).
    pub dot: bool,
    /// Baris bisa dihapus/dicabut lewat x di ujung kanan.
    pub deletable: bool,
}

impl PanelEntry {
    fn row(label: String, sub: String, action: PanelAction) -> Self {
        PanelEntry {
            label,
            sub,
            indent: 0,
            kind: PanelKind::Row,
            action,
            dot: false,
            deletable: false,
        }
    }
    fn header(label: String) -> Self {
        PanelEntry {
            label,
            sub: String::new(),
            indent: 0,
            kind: PanelKind::Header,
            action: PanelAction::None,
            dot: false,
            deletable: false,
        }
    }
}

/// Konteks satu kapsul AI yang hasilnya sedang ditempel pengguna:
/// prompt yang dipakai + sumber halaman aktif saat tombol ditekan.
#[derive(Clone, Debug)]
pub struct AiResultCtx {
    ruang: usize,
    tab_id: usize,
    prompt_title: String,
    prompt_text: String,
    source_url: String,
    source_title: String,
}

/// Keadaan seret scrollbar panel/Pengaturan yang sedang berjalan.
pub struct ScrollDrag {
    pub settings: bool,
    /// Jarak titik genggam dari ujung atas thumb (fisik).
    pub grab_dy: i32,
    pub track_top: i32,
    pub track_h: i32,
    pub thumb_h: i32,
    /// Batas gulir dalam piksel logis.
    pub max_scroll: i32,
}

pub struct App {
    pub hwnd: HWND,
    /// Jendela popup popover menu Ruang (airspace WebView2).
    popup: HWND,
    /// Popover sedang tampil; transisi tampil/sembunyi diatur
    /// `sync_popup` dari `layout_children`.
    popup_shown: bool,
    /// True saat jendela utama aktif/fokus; dipakai untuk warna `frame_inactive`.
    pub window_active: bool,
    /// True saat OS mematikan animasi area klien (`SPI_GETCLIENTAREAANIMATION`).
    #[allow(dead_code)]
    pub reduced_motion: bool,
    /// Jendela overlay sidebar peek transparan + DWM Acrylic blur di mode FullScreen
    /// (melayang di atas halaman WebView2 tanpa menggeser halaman web).
    peek_hwnd: HWND,
    pub peek_shown: bool,
    edit_in_peek: bool,
    /// Kontainer anak untuk WebView2 tab.
    content_host: HWND,
    /// Masker sudut kiri-atas mikro anti-aliased (10px, layered click-through)
    /// agar lengkungan sudut benar-benar menembus DirectComposition WebView2.
    corner_hwnd: HWND,
    /// EDIT baris tunggal sedang menjadi anak popover (menulis
    /// nama ruang baru di dalam menu Ruang).
    edit_in_popup: bool,
    /// Waktu popover tertutup karena klik di luar; klik tombol
    /// Ruang sesaat sesudahnya tidak membuka lagi (toggle menu).
    last_popup_deactivate: Option<Instant>,
    /// Renderer Direct2D/DirectWrite; None bila factory gagal,
    /// jendela tetap hidup tanpa gambar chrome.
    renderer: Option<Renderer>,
    edit: HWND,
    /// EDIT multiline kedua untuk isi prompt / hasil AI; tersembunyi
    /// kecuali saat menyunting di panel Prompt/AI.
    edit_multi: HWND,
    env: Option<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Environment>,
    pub tabs: Vec<Tab>,
    /// Indeks runtime tab aktif; selalu milik ruang aktif.
    pub active: usize,
    next_id: usize,
    pub ruangs: Vec<Ruang>,
    pub active_ruang: usize,
    next_ruang_id: usize,
    /// Tab yang sudah ditutup; jejak anaknya tetap bisa ditelusuri.
    arsip: Vec<TabRecord>,
    /// Bookmark milik pengguna; kosong sampai pengguna menambah
    /// sendiri (bintang di address bar / Ctrl+D). Tidak ada bawaan.
    pub bookmarks: Vec<Bookmark>,
    /// Riwayat global lintas tab & ruang untuk autocomplete dan pencarian.
    pub global_history: Vec<HistEntry>,
    /// Daftar unduhan aktif & selesai pada sesi ini.
    pub downloads: Vec<webview::DownloadItem>,
    /// Bilah Cari di Halaman (Ctrl+F) terbuka.
    pub find_open: bool,
    pub find_query: String,
    pub find_status: String,
    /// Saran autocomplete address bar yang sedang tampil.
    pub suggestions: Vec<Suggestion>,
    pub suggestion_sel: Option<usize>,
    /// Abaikan EN_CHANGE saat teks EDIT diubah secara programatik.
    suppress_edit_change: std::cell::Cell<bool>,
    /// Jendela Privat (InPrivate): profil terisolasi, tidak menyimpan sesi/riwayat ke disk.
    pub is_private: bool,
    /// State Panel BYOK AI (kunci API disimpan di Windows Credential Manager).
    pub byok_provider: crate::ai_byok::ByokProvider,
    pub byok_model: String,
    pub byok_messages: Vec<(bool, String)>,
    pub byok_busy: bool,
    pending_byok_prompt: Option<String>,
    /// Tab aktif terakhir per ruang (id ruang -> id tab).
    last_tab_per_ruang: std::collections::HashMap<usize, usize>,
    pub panel_open: bool,
    pub panel_tab: PanelTab,
    pub panel_scroll: i32,
    // --- Fase 2: bukti ---
    pub kapsuls: Vec<Kapsul>,
    pub klaims: Vec<Klaim>,
    pub pantaus: Vec<Pantau>,
    pub izins: Vec<Izin>,
    next_kapsul_id: usize,
    next_klaim_id: usize,
    next_pantau_id: usize,
    pub selected_klaim: Option<usize>,
    /// Permintaan izin menunggu: (id permintaan, id tab, domain, jenis).
    pub pending_permission: Option<(usize, usize, String, i32)>,
    // --- Fase 3: Panel AI + Kotak Prompt ---
    /// Prompt pengguna per ruang; kosong secara bawaan.
    pub prompts: Vec<Prompt>,
    next_prompt_id: usize,
    pub selected_prompt: Option<usize>,
    /// Controller Panel AI; hanya hidup selama tab panel AI
    /// terbuka. Tutup panel/pindah tab panel = ditutup penuh.
    ai_view: Option<TabView>,
    /// Controller WebView2 lokal untuk isi panel samping modern
    /// (Catatan/Kapsul/Klaim, Jejak, Pantau, Prompt, Izin).
    /// Hanya hidup saat panel non-AI terbuka; tutup = ditutup penuh.
    panel_view: Option<PanelView>,
    /// Layanan AI pilihan pengguna + URL kustom (config).
    pub ai_service: AiService,
    pub ai_custom_url: String,
    /// Instruksi yang menunggu hasil skrip konteks halaman:
    /// Some(isi prompt) untuk salin prompt+konteks, Some("") untuk
    /// kirim halaman saja. None = tidak ada yang menunggu.
    pending_ai_send: Option<String>,
    /// Judul prompt baru yang sudah ditulis, menunggu isinya.
    prompt_draft_title: String,
    /// Prompt yang isinya/judulnya sedang disunting; None = baru.
    editing_prompt: Option<usize>,
    /// Versi yang sedang dilihat: (id prompt, nomor versi).
    viewing_version: Option<(usize, u32)>,
    /// Konteks kapsul AI yang sedang ditulis hasilnya.
    ai_result_ctx: Option<AiResultCtx>,
    /// Indeks baris panel tempat EDIT baris tunggal menempel.
    pub edit_entry: usize,
    /// Antrean id pantau yang akan dicek satu per satu.
    pantau_queue: Vec<usize>,
    /// Controller tersembunyi khusus cek pantau (tab_id 0).
    pantau_view: Option<TabView>,
    pantau_checking: Option<usize>,
    next_pantau_check: Instant,
    pub ruang_menu_open: bool,
    /// Ruang yang sedang menunggu klik kedua untuk benar-benar dihapus.
    pub confirm_delete_ruang: Option<usize>,
    /// Daftar id Ruang yang profil WebView2-nya harus dibersihkan saat tabnya bangun
    /// (karena sebelumnya sedang tidur/discard ketika pengguna menekan Hapus Data).
    pending_clear_ruangs: std::collections::HashSet<usize>,
    pub edit_mode: EditMode,
    /// Data berubah sejak simpan terakhir; timer menyimpannya.
    dirty: bool,
    pub theme: usize,
    /// Tidur otomatis tab idle (Mode Hemat) aktif atau tidak.
    pub hemat_enabled: bool,
    /// Ambang idle tidur otomatis dalam menit; 0 = mati.
    pub idle_minutes: u32,
    /// Total working set terukur terakhir (proses sendiri + anak
    /// WebView2); None sebelum pengukuran pertama berhasil.
    pub ram_bytes: Option<u64>,
    /// Rincian RAM per kategori proses (Induk / Halaman / GPU / Utilitas).
    pub ram_breakdown: Option<hemat::measure::RamBreakdown>,
    /// Teks laporan hemat sesaat di meter, beserta waktu hilangnya.
    pub savings: Option<(String, Instant)>,
    /// Pengukuran sebelum menidurkan tab + waktu ukur ulang, untuk
    /// laporan hemat yang jujur.
    pending_savings: Option<(u64, Instant)>,
    // --- Pengaturan (panel Pengaturan + first-run) ---
    pub discard_minutes: u32,
    pub mem_limit_mb: u32,
    pub ram_cache: bool,
    pub no_gpu: bool,
    pub force_dark: bool,
    pub download_ask_path: bool,
    pub download_dir: String,
    win_x: i32,
    win_y: i32,
    win_w: i32,
    win_h: i32,
    win_max: bool,
    env_failed: bool,
    pending_startup_urls: Vec<String>,
    update_checking: bool,
    update_available: Option<(String, String, Option<String>)>,
    update_note: Option<String>,
    pub extensions: Vec<crate::extensions::ExtensionRecord>,
    pub ext_busy: bool,
    pub ext_status: Option<String>,
    ext_synced_profiles: std::collections::HashSet<String>,
    removed_ext_wv_ids: Vec<String>,
    ext_popup_hwnd: Option<HWND>,
    ext_popover_hwnd: Option<HWND>,
    ext_popover_view: Option<webview::PanelView>,
    popover_mode: u8, // 0=none, 1=extensions, 2=quick_menu, 3=tab_menu, 4=command_palette, 5=music_island, 6=pet, 7=bug_report
    /// Kartu rincian melayang Link Peek (*Intip Tautan*), 0 WebView2 (~0 MB RAM).
    link_peek_hwnd: Option<HWND>,
    link_peek_url: String,
    link_peek_meta: ui::link_peek_view::LinkMeta,
    link_peek_loading: bool,
    link_peek_expanded: bool,
    link_peek_pinned: bool,
    link_peek_read_scroll: i32,
    link_peek_seq: u64,
    link_peek_hover: ui::link_peek_view::PeekBtn,
    link_peek_origin: POINT,
    link_peek_entered: bool,
    link_peek_fade_start: Option<Instant>,
    link_peek_grace_until: Option<Instant>,
    link_peek_copied_until: Option<Instant>,
    link_peek_closed_at: Option<Instant>,
    /// Cache LRU lokal 64 URL terakhir (maks 3 thumbnail gambar -> <1.2 MB RAM; nonaktif di InPrivate/Burn).
    link_peek_cache: Vec<(String, Instant, ui::link_peek_view::LinkMeta)>,
    /// Jeda hover (ms) Link Peek dari Pengaturan (500 / 700 / 1000 / 0 = mati).
    pub link_peek_delay_ms: u16,
    pending_bug_diag: Option<String>,
    pending_bug_incident: bool,
    d2d_recreate_burst: (u8, Option<Instant>),
    pub music: crate::music::MusicState,
    music_tx: std::sync::mpsc::Sender<crate::music::MusicJobResult>,
    music_rx: std::sync::mpsc::Receiver<crate::music::MusicJobResult>,
    music_audio_view: Option<webview::PanelView>,
    music_audio_ready: bool,
    music_quickplay_pending: bool,
    pub pet: crate::pet::PetState,
    pet_hwnd: Option<HWND>,
    pet_renderer: Option<crate::pet::render::PetRenderer>,
    pet_anim_active: bool,
    pet_ledges_cache: Vec<crate::pet::PetLedge>,
    pet_ai_tx: std::sync::mpsc::Sender<String>,
    pet_ai_rx: std::sync::mpsc::Receiver<String>,
    pet_last_music_id: String,
    pet_last_audio_tab_id: usize,
    pet_ram_nudge_unix: u64,
    pet_battery_warned: bool,
    pet_was_downloading: bool,
    clipboard_listener_ok: bool,
    pub search: SearchEngine,
    pub startup_restore: bool,
    pub show_bookmarks: bool,
    pub show_meter: bool,
    pub force_https: bool,
    pub strip_trackers: bool,
    pub block_trackers: bool,
    pub doh_enabled: bool,
    pub password_autosave: bool,
    pub clear_on_exit: bool,
    pub auto_update_check: bool,
    pub block_autoplay: bool,
    pub language: Language,
    /// Whitelist domain anti-tidur; kosong sampai pengguna menambah.
    pub awake: Vec<String>,
    /// Pengecualian pemblokir pelacak per domain (untuk situs anti-adblock).
    pub adblock_allow: Vec<String>,
    /// Aturan Element Picker (Zap Mode) per domain (`domain`, `selector`).
    pub adblock_rules: Vec<(String, String)>,
    pub settings_open: bool,
    /// Sidebar kiri gaya Linear terbuka (true) atau diringkas ke rel ikon.
    pub sidebar_open: bool,
    /// Mode FullScreen (Ctrl+Shift+B): sembunyikan rel ikon kiri 46px + sidebar + top strip.
    pub zen_mode: bool,
    /// Split View: ID tab kanan yang tampil berdampingan dengan tab aktif (None = mati).
    pub split_tab_id: Option<usize>,
    /// Rasio lebar panel kiri Split View (`0.25..=0.75`, bawaan `0.5`).
    pub split_ratio: f32,
    /// Sedang menyeret pembatas vertikal Split View.
    split_dragging: bool,
    /// Sidebar muncul sementara (transparan/peek) saat kursor diam di tepi kiri / rel ikon.
    pub zen_peek: bool,
    zen_edge_ticks: u8,
    zen_leave_ticks: u8,
    peek_require_leave: bool,
    /// Progres animasi slide sidebar peek (0.0 = tersembunyi, 1.0 = terbuka penuh).
    peek_anim: f32,
    peek_target: f32,
    peek_anim_running: bool,
    peek_cur_w: i32,
    rail_wheel_accum: i32,
    /// Persentase zoom halaman bawaan dari Pengaturan (50..=200, bawaan 100).
    pub default_zoom: u32,
    /// Tab kategori aktif di halaman Pengaturan (0..=6).
    pub settings_tab: usize,
    /// Gulir panel Pengaturan dalam piksel logis.
    pub settings_scroll: i32,
    /// Kartu first-run tampil (config.txt belum ada saat mulai).
    pub firstrun_open: bool,
    /// Hapus data browsing menunggu klik kedua.
    pub confirm_clear_data: bool,
    /// Data sesi lama yang tidak dipulihkan (perilaku awal halaman
    /// baru): dipertahankan saat menyimpan supaya tidak terhapus.
    preserved: Option<store::Data>,
    pub hover: Hit,
    /// Tooltip aktif saat hover berhenti sejenak: (teks, rect jangkar klien).
    pub tooltip: Option<(String, RECT)>,
    /// Elemen yang sedang ditekan (visual pressed sampai mouse up).
    pub pressed: Hit,
    /// Elemen fokus keyboard chrome (F6/Tab), cincin aksen.
    pub focus_hit: Hit,
    /// EDIT address bar sedang fokus (cincin aksen address pill).
    pub address_focused: bool,
    /// Jendela sedang maximized (ikon restore + padding frame).
    pub is_maximized: bool,
    /// Gulir horizontal strip tab panel (fisik).
    pub panel_tabs_scroll: i32,
    scroll_drag: Option<ScrollDrag>,
    pub client_w: i32,
    pub client_h: i32,
    dpi: u32,
    /// Sedang membuat controller (message loop dipompa di dalam);
    /// klik yang masuk selama itu diabaikan supaya tidak reentransi.
    creating: bool,
    /// Cache PNG favicon situs asli per host (lowercase tanpa `www.`).
    pub favicons: std::collections::HashMap<String, Vec<u8>>,
    /// Fullscreen dari elemen web (mis. video YouTube).
    pub html_fullscreen: bool,
    /// ID tab yang sedang memegang HTML fullscreen (mendukung panel kiri maupun kanan Split View).
    html_fullscreen_tab: Option<usize>,
    /// Fullscreen browser via F11.
    pub browser_fullscreen: bool,
    /// State jendela sebelum masuk fullscreen agar bisa dipulihkan utuh.
    pre_fs_state: Option<(bool, RECT)>,
    /// Offset gulir vertikal daftar Favorit + Tab di sidebar kiri (piksel).
    pub sidebar_scroll: i32,
    /// Drag & drop tab di sidebar dengan animasi halus 16ms.
    pub sidebar_drag: Option<SidebarDragState>,
    /// Folder tab collapsible per ruang.
    pub folders: Vec<store::TabFolder>,
    next_folder_id: usize,
    /// Offset vertikal sementara per `tab.id` saat transisi reorder/settle (0% CPU saat kosong).
    pub tab_anim_offsets: std::collections::HashMap<usize, f32>,
    /// Timestamp frame terakhir animasi FLIP agar kecepatan konsisten di berbagai refresh rate.
    drag_anim_last: Option<Instant>,
    edit_brush: windows::Win32::Graphics::Gdi::HBRUSH,
    edit_brush_color: u32,
    edit_font: windows::Win32::Graphics::Gdi::HFONT,
}

impl App {
    pub fn scale(&self, v: i32) -> i32 {
        (v as f32 * self.dpi as f32 / 96.0).round() as i32
    }

    /// Faktor skala DPI sebagai float untuk renderer.
    pub fn scale_f(&self) -> f32 {
        self.dpi as f32 / 96.0
    }

    /// Warna tema aktif saat ini; untuk tema `Adaptif` otomatis mengikuti
    /// warna situs pada tab aktif (kecuali InPrivate, Burn Tab, Pengaturan,
    /// atau halaman internal `launara://`).
    pub fn active_colors(&self) -> theme::Colors {
        if !theme::is_adaptive(self.theme) || self.is_private {
            return theme::colors(self.theme);
        }
        let site_bg = if self.settings_open || self.firstrun_open {
            None
        } else {
            self.tabs
                .get(self.active)
                .filter(|t| !t.burn && !t.showing_error && !t.url.starts_with("launara://"))
                .and_then(|t| t.site_color)
                .map(|rgb| {
                    if self.force_dark {
                        theme::apply_force_dark_bg(rgb)
                    } else {
                        rgb
                    }
                })
        };
        theme::colors_for_site(self.theme, site_bg)
    }

    /// Perbarui brush latar Win32 EDIT (address bar) mengikuti warna tema aktif.
    pub(super) fn refresh_edit_brush(&mut self) {
        let c = self.active_colors();
        if c.field == self.edit_brush_color && !self.edit_brush.is_invalid() {
            return;
        }
        unsafe {
            let brush = CreateSolidBrush(colorref(c.field));
            let _ = DeleteObject(self.edit_brush.into());
            self.edit_brush = brush;
            self.edit_brush_color = c.field;
            if !self.edit.is_invalid() {
                let _ = InvalidateRect(Some(self.edit), None, true);
            }
        }
    }

    /// Atribut DWM jendela frameless: mode gelap mengikuti
    /// luminansi bar tema, sudut membulat Windows 11, dan frame
    /// diperluas 1px supaya bayangan jendela tetap ada.
    pub(super) fn apply_dwm(&self) {
        let c = self.active_colors();
        let st = theme::style(self.theme);
        let dark: i32 = if !c.is_light { 1 } else { 0 };
        let corner: i32 = if st.dwm_square {
            DWMWCP_DONOTROUND.0
        } else {
            DWMWCP_ROUND.0
        };
        let corner_small: i32 = if st.dwm_square {
            DWMWCP_DONOTROUND.0
        } else {
            DWMWCP_ROUNDSMALL.0
        };
        unsafe {
            let _ = DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &dark as *const i32 as *const core::ffi::c_void,
                4,
            );
            let _ = DwmSetWindowAttribute(
                self.hwnd,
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
            let _ = DwmExtendFrameIntoClientArea(self.hwnd, &margins);
            if !self.popup.is_invalid() {
                let _ = DwmSetWindowAttribute(
                    self.popup,
                    DWMWA_USE_IMMERSIVE_DARK_MODE,
                    &dark as *const i32 as *const core::ffi::c_void,
                    4,
                );
                let _ = DwmSetWindowAttribute(
                    self.popup,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    &corner_small as *const i32 as *const core::ffi::c_void,
                    4,
                );
                let _ = DwmExtendFrameIntoClientArea(self.popup, &margins);
            }
            if !self.peek_hwnd.is_invalid() {
                let corner_none: i32 = DWMWCP_DONOTROUND.0;
                let no_border: u32 = DWMWA_COLOR_NONE;
                let sheet = MARGINS {
                    cxLeftWidth: -1,
                    cxRightWidth: -1,
                    cyTopHeight: -1,
                    cyBottomHeight: -1,
                };
                let _ = DwmSetWindowAttribute(
                    self.peek_hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE,
                    &dark as *const i32 as *const core::ffi::c_void,
                    4,
                );
                // Jangan bulatkan sudut peek overlay & matikan border DWM 1px agar
                // tidak ada piksel halaman web bocor di sudut tepi saat FullScreen.
                let _ = DwmSetWindowAttribute(
                    self.peek_hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    &corner_none as *const i32 as *const core::ffi::c_void,
                    4,
                );
                let _ = DwmSetWindowAttribute(
                    self.peek_hwnd,
                    DWMWA_BORDER_COLOR,
                    &no_border as *const u32 as *const core::ffi::c_void,
                    4,
                );
                // Wajib MARGINS(-1) agar DWM membaca channel alpha premultiplied dari Direct2D
                // dan merender Acrylic blur gelap transparan 40% di balik latar belakang.
                let _ = DwmExtendFrameIntoClientArea(self.peek_hwnd, &sheet);
                apply_acrylic_blur(self.peek_hwnd, self.peek_acrylic_abgr());
            }
        }
        self.sync_corner_mask();
    }

    /// Perbarui masker sudut kiri-atas 10px anti-aliased di atas WebView2 DirectComposition.
    fn sync_corner_mask(&self) {
        if self.corner_hwnd.is_invalid() {
            return;
        }
        let lay = ui::layout(self);
        let st = theme::style(self.theme);
        let show = !st.dwm_square
            && !st.seamless
            && !self.firstrun_open
            && !self.settings_open
            && !self.zen_mode
            && !self.is_fullscreen()
            && lay.find_bar.is_none()
            && lay.left_w > 0
            && unsafe { !IsIconic(self.hwnd).as_bool() };
        if !show {
            unsafe {
                let _ = ShowWindow(self.corner_hwnd, SW_HIDE);
            }
            return;
        }
        let rad = self.scale(10).max(8);
        let size = rad + 1;
        let content_top = lay.chrome_h;
        let local_x = (lay.left_w - 1).max(0);
        let local_y = if content_top > 0 { content_top - 1 } else { 0 };
        let mut pt = POINT {
            x: local_x,
            y: local_y,
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
            let c = self.active_colors();
            let chrome_bg = if self.is_private {
                if c.is_light {
                    if self.window_active {
                        0xDDD6EC
                    } else {
                        0xE7E1F2
                    }
                } else if self.window_active {
                    0x1b1726
                } else {
                    0x231f30
                }
            } else if self.window_active {
                c.bar
            } else {
                c.frame_inactive
            };
            let br = ((chrome_bg >> 16) & 0xff) as f32;
            let bg = ((chrome_bg >> 8) & 0xff) as f32;
            let bb = (chrome_bg & 0xff) as f32;
            let hr = ((c.border_subtle >> 16) & 0xff) as f32;
            let hg = ((c.border_subtle >> 8) & 0xff) as f32;
            let hb = (c.border_subtle & 0xff) as f32;

            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: size,
                    biHeight: -size,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let hdc_mem = CreateCompatibleDC(None);
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let hbm = CreateDIBSection(Some(hdc_mem), &bmi, DIB_RGB_COLORS, &mut bits, None, 0);
            if let Ok(hbm) = hbm {
                if !bits.is_null() {
                    let pixels =
                        std::slice::from_raw_parts_mut(bits as *mut u32, (size * size) as usize);
                    let r_inner = (rad as f32) - 0.5;
                    for py in 0..size {
                        for px in 0..size {
                            let dx = (rad - px) as f32;
                            let dy = (rad - py) as f32;
                            let d = (dx * dx + dy * dy).sqrt();
                            let fill_a = (d - (r_inner - 0.5)).clamp(0.0, 1.0);
                            let stroke_a = (1.0 - (d - r_inner).abs()).clamp(0.0, 1.0) * 0.45;
                            let out_a = (fill_a + stroke_a * (1.0 - fill_a)).clamp(0.0, 1.0);
                            if out_a <= 0.002 {
                                pixels[(py * size + px) as usize] = 0;
                            } else {
                                let r_col = (hr * stroke_a + br * fill_a * (1.0 - stroke_a))
                                    .clamp(0.0, 255.0)
                                    .round() as u32;
                                let g_col = (hg * stroke_a + bg * fill_a * (1.0 - stroke_a))
                                    .clamp(0.0, 255.0)
                                    .round() as u32;
                                let b_col = (hb * stroke_a + bb * fill_a * (1.0 - stroke_a))
                                    .clamp(0.0, 255.0)
                                    .round() as u32;
                                let a_u8 = (out_a * 255.0).round().clamp(0.0, 255.0) as u32;
                                pixels[(py * size + px) as usize] =
                                    (a_u8 << 24) | (r_col << 16) | (g_col << 8) | b_col;
                            }
                        }
                    }
                    let old = SelectObject(hdc_mem, hbm.into());
                    let sz = SIZE { cx: size, cy: size };
                    let src_pt = POINT { x: 0, y: 0 };
                    let blend = BLENDFUNCTION {
                        BlendOp: AC_SRC_OVER as u8,
                        BlendFlags: 0,
                        SourceConstantAlpha: 255,
                        AlphaFormat: AC_SRC_ALPHA as u8,
                    };
                    let _ = UpdateLayeredWindow(
                        self.corner_hwnd,
                        None,
                        Some(&pt),
                        Some(&sz),
                        Some(hdc_mem),
                        Some(&src_pt),
                        windows::Win32::Foundation::COLORREF(0),
                        Some(&blend),
                        ULW_ALPHA,
                    );
                    SelectObject(hdc_mem, old);
                }
                let _ = DeleteObject(hbm.into());
            }
            let _ = DeleteDC(hdc_mem);
            let _ = ShowWindow(self.corner_hwnd, SW_SHOWNOACTIVATE);
        }
    }

    fn peek_acrylic_abgr(&self) -> u32 {
        let c = self.active_colors();
        let r = (c.bar >> 16) & 0xff;
        let g = (c.bar >> 8) & 0xff;
        let b = c.bar & 0xff;
        // 0x99 (~60% solid) untuk gelap, 0xD8 (~85% frosted) untuk terang agar teks gelap tajam terbaca.
        let alpha: u32 = if c.is_light { 0xD8 } else { 0x99 };
        (alpha << 24) | (b << 16) | (g << 8) | r
    }

    /// Gambar chrome jendela utama satu frame Direct2D. Bila
    /// renderer tidak ada atau target gagal di kedua jalur,
    /// frame dilewati dan jendela tetap hidup.
    fn paint_main(&mut self) {
        let Some(mut renderer) = self.renderer.take() else {
            return;
        };
        let scale = self.scale_f();
        let mut recreate = false;
        if let Some(mut painter) =
            renderer.begin(self.hwnd, self.client_w, self.client_h, false, scale)
        {
            ui::draw(&mut painter, self);
            drop(painter);
            recreate = renderer.end(false);
        }
        self.renderer = Some(renderer);
        if recreate {
            let now = Instant::now();
            let (cnt, start) = self.d2d_recreate_burst;
            let next = match start {
                Some(t) if now.duration_since(t) <= Duration::from_secs(10) => {
                    (cnt.saturating_add(1), Some(t))
                }
                _ => (1, Some(now)),
            };
            self.d2d_recreate_burst = next;
            if next.0 >= 3 {
                self.d2d_recreate_burst = (0, None);
                if let Some(dir) = launara_data_dir() {
                    if let Some(summary) = crate::bug_report::record_runtime_error(
                        &dir,
                        "d2d_recreate",
                        "Repeated Direct2D render target loss",
                    ) {
                        self.show_bug_report_popover(Some(summary));
                    }
                }
            }
            self.invalidate();
        } else {
            // Direct2D HwndRenderTarget menimpa kontrol anak GDI (EDIT),
            // jadi minta EDIT menggambar ulang utuh di atas frame D2D.
            unsafe {
                if !self.edit_in_popup && !self.edit_mode.is_multi() {
                    let _ = InvalidateRect(Some(self.edit), None, true);
                }
                if self.edit_mode.is_multi() {
                    let _ = InvalidateRect(Some(self.edit_multi), None, true);
                }
            }
        }
    }

    fn peek_width_for(&self, lay: &ui::Layout, anim: f32) -> i32 {
        let clamped = anim.clamp(0.0, 1.0);
        let t = 1.0 - (1.0 - clamped).powi(3);
        let full_w = lay.left_w.max(self.scale(ui::RAIL_W));
        let base_w = if self.zen_mode {
            self.scale(8)
        } else {
            self.scale(ui::RAIL_W)
        };
        ((base_w as f32) + t * ((full_w - base_w) as f32))
            .round()
            .max(1.0) as i32
    }

    pub(super) fn sync_peek_timer(&mut self) {
        unsafe {
            if self.zen_mode || !self.sidebar_open {
                let _ = SetTimer(Some(self.hwnd), ZEN_TIMER_ID, 80, None);
            } else {
                let _ = KillTimer(Some(self.hwnd), ZEN_TIMER_ID);
                self.zen_peek = false;
                self.zen_edge_ticks = 0;
                self.zen_leave_ticks = 0;
                self.peek_require_leave = false;
            }
        }
    }

    fn cycle_visible_tab(&mut self, step: isize) {
        let vis = self.visible_tabs();
        if vis.len() <= 1 {
            return;
        }
        let pos = vis.iter().position(|&idx| idx == self.active).unwrap_or(0);
        let next_pos = ((pos as isize + step).rem_euclid(vis.len() as isize)) as usize;
        self.switch_tab(vis[next_pos]);
    }

    /// Gambar jendela overlay sidebar peek transparan + blur satu frame Direct2D.
    fn paint_peek(&mut self) {
        if !self.peek_shown || self.peek_hwnd.is_invalid() {
            return;
        }
        let lay = ui::layout_peek(self);
        let pw = if self.peek_cur_w > 0 {
            self.peek_cur_w
        } else {
            lay.left_w
        }
        .max(1);
        let ph = self.client_h.max(1);
        let Some(mut renderer) = self.renderer.take() else {
            return;
        };
        let scale = self.scale_f();
        let mut recreate = false;
        if let Some(mut painter) = renderer.begin_slot(self.peek_hwnd, pw, ph, 2, scale) {
            ui::draw_peek(&mut painter, self);
            drop(painter);
            recreate = renderer.end_slot(2);
        }
        self.renderer = Some(renderer);
        if recreate {
            unsafe {
                let _ = InvalidateRect(Some(self.peek_hwnd), None, false);
            }
        } else if self.edit_in_peek {
            unsafe {
                let _ = InvalidateRect(Some(self.edit), None, true);
            }
        }
    }

    /// Sinkronkan jendela overlay sidebar peek transparan + blur di atas WebView2
    /// tanpa menggeser lebar halaman web sedikit pun.
    fn sync_peek(&mut self) {
        if self.peek_hwnd.is_invalid() {
            return;
        }
        let want = (self.zen_mode || !self.sidebar_open)
            && self.zen_peek
            && !self.settings_open
            && !self.firstrun_open
            && !self.is_fullscreen();
        if want {
            self.peek_target = 1.0;
            let lay = ui::layout_peek(self);
            let ph = self.client_h.max(1);
            let mut origin = POINT { x: 0, y: 0 };
            unsafe {
                let _ = ClientToScreen(self.hwnd, &mut origin);
                let visible = IsWindowVisible(self.peek_hwnd).as_bool();
                if !self.peek_shown || !visible {
                    self.peek_anim = 0.0;
                    let cur_w = self.peek_width_for(&lay, 0.05);
                    self.peek_cur_w = cur_w;
                    let _ = SetWindowPos(
                        self.peek_hwnd,
                        Some(HWND_TOP),
                        origin.x,
                        origin.y,
                        cur_w,
                        ph,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                    let sheet = MARGINS {
                        cxLeftWidth: -1,
                        cxRightWidth: -1,
                        cyTopHeight: -1,
                        cyBottomHeight: -1,
                    };
                    let _ = DwmExtendFrameIntoClientArea(self.peek_hwnd, &sheet);
                    apply_acrylic_blur(self.peek_hwnd, self.peek_acrylic_abgr());
                    let _ = ShowWindow(self.peek_hwnd, SW_SHOWNOACTIVATE);
                    self.peek_shown = true;
                    self.sync_peek_top_bar();
                }
                if self.peek_anim < 1.0 {
                    if !self.peek_anim_running {
                        let _ = SetTimer(Some(self.hwnd), PEEK_ANIM_TIMER_ID, 16, None);
                        self.peek_anim_running = true;
                    }
                } else {
                    let full_w = lay.left_w.max(self.scale(ui::RAIL_W));
                    self.peek_cur_w = full_w;
                    let _ = SetWindowPos(
                        self.peek_hwnd,
                        Some(HWND_TOP),
                        origin.x,
                        origin.y,
                        full_w,
                        ph,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                }
                let _ = InvalidateRect(Some(self.peek_hwnd), None, false);
            }
        } else {
            self.peek_target = 0.0;
            let force_hide = (!self.zen_mode && self.sidebar_open)
                || self.settings_open
                || self.firstrun_open
                || self.is_fullscreen();
            if force_hide {
                self.hide_peek_immediate();
            } else if self.peek_shown && !self.peek_anim_running {
                unsafe {
                    let _ = SetTimer(Some(self.hwnd), PEEK_ANIM_TIMER_ID, 16, None);
                }
                self.peek_anim_running = true;
            }
        }
    }

    fn hide_peek_immediate(&mut self) {
        unsafe {
            let _ = KillTimer(Some(self.hwnd), PEEK_ANIM_TIMER_ID);
            if self.peek_shown {
                let _ = ShowWindow(self.peek_hwnd, SW_HIDE);
            }
        }
        self.peek_anim_running = false;
        self.peek_anim = 0.0;
        self.peek_target = 0.0;
        self.peek_cur_w = 0;
        self.peek_shown = false;
        self.zen_peek = false;
        self.zen_edge_ticks = 0;
        self.zen_leave_ticks = 0;
        self.sync_peek_top_bar();
    }

    /// Fokuskan address bar dengan aman (keluar FullScreen/tutup peek/Find/Rename & pastikan Win32 EDIT terlihat).
    pub(super) fn focus_address_bar(&mut self) {
        if self.edit_mode == EditMode::Find {
            self.close_find();
        } else if self.edit_mode != EditMode::Address {
            self.end_edit();
        }
        if self.zen_mode {
            self.set_zen_mode(false);
        }
        if self.peek_shown && !self.sidebar_open {
            self.hide_peek_immediate();
        }
        self.address_focused = true;
        unsafe {
            let _ = ShowWindow(self.edit, SW_SHOW);
            let _ = SetFocus(Some(self.edit));
            SendMessageW(self.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
        self.invalidate_chrome();
    }

    /// Sembunyikan/tampilkan Win32 EDIT di baris atas utama saat overlay peek aktif
    /// supaya tidak ada teks address bar terpotong di belakang sidebar peek.
    fn sync_peek_top_bar(&self) {
        if self.edit.is_invalid() || self.settings_open || self.firstrun_open {
            return;
        }
        if self.edit_mode == EditMode::Address {
            let hide =
                self.zen_mode || (self.peek_shown && !self.sidebar_open && !self.address_focused);
            unsafe {
                let _ = ShowWindow(self.edit, if hide { SW_HIDE } else { SW_SHOW });
                let _ = InvalidateRect(Some(self.hwnd), None, false);
            }
        }
    }

    fn on_peek_anim_timer(&mut self) {
        if self.reduced_motion {
            self.peek_anim = self.peek_target;
        } else if self.peek_target > self.peek_anim {
            self.peek_anim = (self.peek_anim + 0.12).min(1.0);
        } else {
            self.peek_anim = (self.peek_anim - 0.14).max(0.0);
        }
        if self.peek_anim <= 0.001 && self.peek_target <= 0.0 {
            unsafe {
                let _ = KillTimer(Some(self.hwnd), PEEK_ANIM_TIMER_ID);
                let _ = ShowWindow(self.peek_hwnd, SW_HIDE);
            }
            self.peek_anim_running = false;
            self.peek_anim = 0.0;
            self.peek_cur_w = 0;
            self.peek_shown = false;
            self.sync_peek_top_bar();
            return;
        }
        let lay = ui::layout_peek(self);
        let cur_w = self.peek_width_for(&lay, self.peek_anim);
        self.peek_cur_w = cur_w;
        let ph = self.client_h.max(1);
        let mut origin = POINT { x: 0, y: 0 };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut origin);
            let _ = SetWindowPos(
                self.peek_hwnd,
                None,
                origin.x,
                origin.y,
                cur_w,
                ph,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = InvalidateRect(Some(self.peek_hwnd), None, false);
        }
        if (self.peek_anim - self.peek_target).abs() < 0.001 {
            unsafe {
                let _ = KillTimer(Some(self.hwnd), PEEK_ANIM_TIMER_ID);
            }
            self.peek_anim_running = false;
            self.peek_anim = self.peek_target;
        }
    }

    /// Gambar popover (menu Ruang, dropdown autocomplete, atau tooltip) satu frame Direct2D.
    fn paint_popup(&mut self) {
        let lay = ui::layout(self);
        let menu = if self.ruang_menu_open {
            lay.ruang_menu
        } else if !self.suggestions.is_empty() {
            lay.suggest_menu
        } else if let Some((ref text, _)) = self.tooltip {
            let (tw, th) = ui::tooltip_size(self, text);
            Some(RECT {
                left: 0,
                top: 0,
                right: tw,
                bottom: th,
            })
        } else {
            None
        };
        let Some(menu) = menu else {
            return;
        };
        let Some(mut renderer) = self.renderer.take() else {
            return;
        };
        let scale = self.scale_f();
        let mut recreate = false;
        if let Some(mut painter) = renderer.begin(
            self.popup,
            menu.right - menu.left,
            menu.bottom - menu.top,
            true,
            scale,
        ) {
            ui::draw_popup(&mut painter, self);
            drop(painter);
            recreate = renderer.end(true);
        }
        self.renderer = Some(renderer);
        if recreate {
            unsafe {
                let _ = InvalidateRect(Some(self.popup), None, false);
            }
        }
    }

    /// Samakan jendela popover (menu Ruang atau dropdown autocomplete) dengan keadaan.
    fn sync_popup(&mut self) {
        if self.popup.is_invalid() {
            return;
        }
        if self.ruang_menu_open {
            let lay = ui::layout(self);
            let (Some(menu), chip) = (lay.ruang_menu, lay.ruang_button) else {
                return;
            };
            let mut origin = POINT {
                x: chip.left,
                y: chip.bottom + self.scale(6),
            };
            unsafe {
                let _ = ClientToScreen(self.hwnd, &mut origin);
                let _ = SetWindowPos(
                    self.popup,
                    None,
                    origin.x,
                    origin.y,
                    menu.right - menu.left,
                    menu.bottom - menu.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                if !self.popup_shown {
                    let _ = ShowWindow(self.popup, SW_SHOW);
                    self.popup_shown = true;
                    if self.edit_mode != EditMode::NewRuang {
                        let _ = SetFocus(Some(self.popup));
                    }
                }
                let _ = InvalidateRect(Some(self.popup), None, false);
            }
            if self.edit_mode == EditMode::NewRuang && !self.edit_in_popup {
                unsafe {
                    let _ = SetParent(self.edit, Some(self.popup));
                }
                self.edit_in_popup = true;
            } else if self.edit_mode != EditMode::NewRuang && self.edit_in_popup {
                unsafe {
                    let _ = SetParent(self.edit, Some(self.hwnd));
                }
                self.edit_in_popup = false;
            }
        } else if !self.suggestions.is_empty() && self.edit_mode == EditMode::Address {
            let lay = ui::layout(self);
            let Some(menu) = lay.suggest_menu else {
                return;
            };
            let mut origin = POINT {
                x: lay.address.left,
                y: lay.address.bottom + self.scale(4),
            };
            unsafe {
                let _ = ClientToScreen(self.hwnd, &mut origin);
                let _ = SetWindowPos(
                    self.popup,
                    None,
                    origin.x,
                    origin.y,
                    menu.right - menu.left,
                    menu.bottom - menu.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                if !self.popup_shown {
                    // SW_SHOWNOACTIVATE: tampilkan dropdown tanpa mencuri fokus ketik dari EDIT.
                    let _ = ShowWindow(self.popup, SW_SHOWNOACTIVATE);
                    self.popup_shown = true;
                }
                let _ = InvalidateRect(Some(self.popup), None, false);
            }
        } else if let Some((ref text, anchor)) = self.tooltip {
            let (tw, th) = ui::tooltip_size(self, text);
            let lay = ui::layout(self);
            // Tombol di rel kiri: tampil di sebelah kanan ikon; tombol lain: di bawah tombol.
            let mut origin = if anchor.right <= lay.rail_rect.right + self.scale(4) {
                POINT {
                    x: anchor.right + self.scale(8),
                    y: (anchor.top + anchor.bottom - th) / 2,
                }
            } else {
                let cx = (anchor.left + anchor.right - tw) / 2;
                let clamped_x = cx.clamp(
                    self.scale(8),
                    (self.client_w - tw - self.scale(8)).max(self.scale(8)),
                );
                let y = if anchor.bottom + th + self.scale(8) > self.client_h {
                    (anchor.top - th - self.scale(6)).max(self.scale(4))
                } else {
                    anchor.bottom + self.scale(6)
                };
                POINT { x: clamped_x, y }
            };
            unsafe {
                let _ = ClientToScreen(self.hwnd, &mut origin);
                let _ = SetWindowPos(
                    self.popup,
                    None,
                    origin.x,
                    origin.y,
                    tw,
                    th,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                if !self.popup_shown {
                    let _ = ShowWindow(self.popup, SW_SHOWNOACTIVATE);
                    self.popup_shown = true;
                }
                let _ = InvalidateRect(Some(self.popup), None, false);
            }
        } else if self.popup_shown {
            unsafe {
                let focus = GetFocus();
                let _ = ShowWindow(self.popup, SW_HIDE);
                if focus == self.popup {
                    let _ = SetFocus(Some(self.hwnd));
                }
            }
            self.popup_shown = false;
            self.pressed = Hit::None;
            if self.edit_in_popup {
                unsafe {
                    let _ = SetParent(self.edit, Some(self.hwnd));
                }
                self.edit_in_popup = false;
            }
        }
    }

    pub fn has_active_downloads(&self) -> bool {
        self.downloads.iter().any(|d| d.state == 0)
    }

    fn hide_tooltip(&mut self) {
        unsafe {
            let _ = KillTimer(Some(self.hwnd), TOOLTIP_TIMER_ID);
        }
        if self.tooltip.is_some() {
            self.tooltip = None;
            if !self.ruang_menu_open && self.suggestions.is_empty() {
                self.sync_popup();
            }
        }
    }

    fn close_suggestions(&mut self) {
        if !self.suggestions.is_empty() || self.suggestion_sel.is_some() {
            self.suggestions.clear();
            self.suggestion_sel = None;
            self.sync_popup();
        }
    }

    fn update_suggestions(&mut self) {
        if self.edit_mode != EditMode::Address || !self.address_focused || self.ruang_menu_open {
            self.close_suggestions();
            return;
        }
        let q = self.address_text();
        let next = address_suggestions(&q, &self.bookmarks, &self.global_history, 7);
        self.suggestions = next;
        self.suggestion_sel = None;
        self.sync_popup();
    }

    fn open_find(&mut self) {
        self.close_suggestions();
        self.ruang_menu_open = false;
        self.settings_open = false;
        self.find_open = true;
        self.edit_mode = EditMode::Find;
        self.sync_address_cue_banner();
        self.layout_children();
        let q = self.find_query.clone();
        self.set_address_text(&q);
        unsafe {
            let _ = SetFocus(Some(self.edit));
            SendMessageW(self.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
        if !self.find_query.is_empty() {
            self.run_find(0);
        }
        self.invalidate();
    }

    fn close_find(&mut self) {
        if !self.find_open {
            return;
        }
        self.find_open = false;
        self.find_status.clear();
        if self.edit_mode == EditMode::Find {
            self.edit_mode = EditMode::Address;
            self.sync_address_cue_banner();
            let url = self
                .tabs
                .get(self.active)
                .map(|t| t.url.clone())
                .unwrap_or_default();
            self.set_address_text(&url);
        }
        if let Some(view) = self.active_view() {
            let id = self.tabs[self.active].id;
            view.execute_script(
                self.hwnd,
                id,
                webview::SCRIPT_FIND,
                "try{window.getSelection().removeAllRanges();}catch(e){};''",
            );
        }
        self.layout_children();
        unsafe {
            let _ = SetFocus(Some(self.hwnd));
        }
        self.invalidate();
    }

    /// Cari teks di halaman tab aktif (`dir`: 1 = maju, -1 = mundur, 0 = cari awal).
    fn run_find(&mut self, dir: i32) {
        let q = self.find_query.clone();
        if q.trim().is_empty() {
            self.find_status.clear();
            self.invalidate_chrome();
            return;
        }
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let Some(view) = &tab.view else {
            return;
        };
        let escaped = q
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', " ")
            .replace('\r', "");
        let backwards = if dir < 0 { "true" } else { "false" };
        let reset = if dir == 0 {
            "try{window.getSelection().removeAllRanges();}catch(e){}"
        } else {
            ""
        };
        let script = format!(
            r#"(()=>{{
const q="{escaped}";
if(!q)return "";
{reset}
const found=window.find(q,false,{backwards},true,false,false,false);
const body=(document.body&&document.body.innerText)||"";
const low=body.toLowerCase(), ql=q.toLowerCase();
let count=0, pos=0;
while((pos=low.indexOf(ql,pos))!==-1){{count++;pos+=ql.length;}}
if(count===0)return "0/0";
window.__lnrFindIdx=(window.__lnrFindIdx&&window.__lnrFindQ===ql)?window.__lnrFindIdx:0;
window.__lnrFindQ=ql;
if({dir}>0)window.__lnrFindIdx=(window.__lnrFindIdx%count)+1;
else if({dir}<0)window.__lnrFindIdx=window.__lnrFindIdx<=1?count:window.__lnrFindIdx-1;
else window.__lnrFindIdx=found?1:0;
return window.__lnrFindIdx+"/"+count;
}})()"#
        );
        view.execute_script(self.hwnd, tab.id, webview::SCRIPT_FIND, &script);
    }

    fn on_download_events(&mut self) {
        let updates = webview::take_download_updates();
        if updates.is_empty() {
            return;
        }
        let mut started_new = false;
        for item in updates {
            if let Some(existing) = self.downloads.iter_mut().find(|d| d.id == item.id) {
                *existing = item;
            } else {
                started_new = true;
                self.downloads.push(item);
            }
        }
        if started_new {
            self.show_panel(PanelTab::Unduhan);
        } else if self.panel_open && self.panel_tab == PanelTab::Unduhan {
            self.refresh_panel_ui();
        }
        self.dirty = true;
        self.invalidate_chrome();
    }

    fn open_oauth_popups(&mut self) {
        let reqs = webview::take_popup_requests();
        if reqs.is_empty() {
            return;
        }
        let Some(env) = self.env.clone() else {
            return;
        };
        let dark: i32 = if self.theme_is_dark() { 1 } else { 0 };
        for req in reqs {
            let opener_ruang = self
                .tabs
                .iter()
                .find(|t| t.id == req.tab_id)
                .map(|t| t.ruang)
                .unwrap_or(self.active_ruang);
            let prof = webview::profile_name_for_ruang(opener_ruang, self.is_private);
            let (pw, ph) = (self.scale(req.width), self.scale(req.height));
            let mut wr = RECT::default();
            unsafe {
                let _ = GetWindowRect(self.hwnd, &mut wr);
            }
            let px = wr.left + ((wr.right - wr.left - pw) / 2).max(24);
            let py = wr.top + ((wr.bottom - wr.top - ph) / 2).max(24);
            unsafe {
                let instance = GetModuleHandleW(None)
                    .map(|h| HINSTANCE(h.0))
                    .unwrap_or_default();
                let title = w!("Masuk — Launara");
                let Ok(popup_hwnd) = CreateWindowExW(
                    WINDOW_EX_STYLE::default(),
                    w!("LaunaraOAuthPopup"),
                    title,
                    WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_VISIBLE,
                    px,
                    py,
                    pw,
                    ph,
                    Some(self.hwnd),
                    None,
                    Some(instance),
                    None,
                ) else {
                    continue;
                };
                let _ = DwmSetWindowAttribute(
                    popup_hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE,
                    &dark as *const i32 as *const core::ffi::c_void,
                    std::mem::size_of::<i32>() as u32,
                );
                let mut rc = RECT::default();
                let _ = GetClientRect(popup_hwnd, &mut rc);
                if let Ok(view) = webview::attach_popup_window(
                    &env,
                    popup_hwnd,
                    req,
                    Some(&prof),
                    self.is_private,
                ) {
                    view.set_default_bg(self.active_colors().bar);
                    view.set_bounds(rc);
                    let boxed = Box::into_raw(Box::new(view));
                    SetWindowLongPtrW(popup_hwnd, GWLP_USERDATA, boxed as isize);
                } else {
                    let _ = DestroyWindow(popup_hwnd);
                }
            }
        }
    }

    fn send_byok_chat(&mut self, prompt: String) {
        if prompt.trim().is_empty() || self.byok_busy {
            return;
        }
        let Some(api_key) = crate::ai_byok::load_api_key() else {
            self.toast(
                self.tr(
                    "Simpan kunci API BYOK terlebih dahulu",
                    "Save a BYOK API key first",
                )
                .to_string(),
            );
            return;
        };
        self.byok_messages.push((true, prompt.clone()));
        self.byok_busy = true;
        self.refresh_panel_ui();

        let provider = self.byok_provider;
        let model = self.byok_model.clone();
        let hwnd_raw = self.hwnd.0 as usize;
        std::thread::spawn(move || {
            let res = crate::ai_byok::send_chat(provider, &model, &api_key, &prompt);
            if let Ok(mut q) = BYOK_RESULTS.lock() {
                q.push(res);
            }
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(hwnd_raw as *mut core::ffi::c_void)),
                    WM_BYOK_DONE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        });
    }

    /// Tutup popover menu Ruang (Esc / klik luar / pilihan).
    fn close_ruang_menu(&mut self) {
        self.ruang_menu_open = false;
        self.confirm_delete_ruang = None;
        if self.edit_mode == EditMode::NewRuang {
            self.end_edit();
            return;
        }
        self.layout_children();
        self.invalidate();
    }

    /// Terapkan posisi seret scrollbar ke gulir panel/Pengaturan.
    fn drag_scrollbar(&mut self, y: i32) {
        let Some(drag) = &self.scroll_drag else {
            return;
        };
        let travel = (drag.track_h - drag.thumb_h).max(1);
        let pos = (y - drag.grab_dy - drag.track_top).clamp(0, travel);
        let scroll = (pos as f32 / travel as f32 * drag.max_scroll as f32).round() as i32;
        if drag.settings {
            self.settings_scroll = scroll;
        } else {
            self.panel_scroll = scroll;
        }
        self.layout_children();
        self.invalidate();
    }

    /// Maximize/restore jendela frameless lewat perintah sistem
    /// supaya animasi dan Aero Snap tetap milik Windows.
    fn toggle_maximize(&self) {
        unsafe {
            let _ = ShowWindow(
                self.hwnd,
                if self.is_maximized {
                    SW_RESTORE
                } else {
                    SW_MAXIMIZE
                },
            );
        }
    }

    pub fn can_back(&self) -> bool {
        self.active_view().map(|v| v.can_go_back()).unwrap_or(false)
    }

    pub fn can_forward(&self) -> bool {
        self.active_view()
            .map(|v| v.can_go_forward())
            .unwrap_or(false)
    }

    fn active_view(&self) -> Option<&TabView> {
        self.tabs.get(self.active).and_then(|t| t.view.as_ref())
    }

    /// Font EDIT native mengikuti keluarga renderer (Segoe UI
    /// Variable Text bila ada, selain itu Segoe UI) dan DPI.
    /// Caret, seleksi, dan IME tetap milik EDIT asli Windows.
    fn refresh_edit_font(&mut self) {
        let family = self
            .renderer
            .as_ref()
            .map(|r| r.family().to_string())
            .unwrap_or_else(|| "Segoe UI".to_string());
        let wide: Vec<u16> = family.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let font = windows::Win32::Graphics::Gdi::CreateFontW(
                -self.scale(14),
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                FONT_CHARSET(0),
                FONT_OUTPUT_PRECISION(0),
                FONT_CLIP_PRECISION(0),
                CLEARTYPE_QUALITY,
                0,
                PCWSTR(wide.as_ptr()),
            );
            SendMessageW(
                self.edit,
                windows::Win32::UI::WindowsAndMessaging::WM_SETFONT,
                Some(WPARAM(font.0 as usize)),
                Some(LPARAM(1)),
            );
            SendMessageW(
                self.edit_multi,
                windows::Win32::UI::WindowsAndMessaging::WM_SETFONT,
                Some(WPARAM(font.0 as usize)),
                Some(LPARAM(1)),
            );
            if !self.edit_font.is_invalid() {
                let _ = DeleteObject(self.edit_font.into());
            }
            self.edit_font = font;
        }
    }

    fn invalidate(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, false);
            if self.popup_shown {
                let _ = InvalidateRect(Some(self.popup), None, false);
            }
            if self.peek_shown {
                let _ = InvalidateRect(Some(self.peek_hwnd), None, false);
            }
        }
    }

    /// Gambar ulang chrome (baris atas + rel/sidebar kiri) tanpa
    /// menyentuh WebView2 (WS_CLIPCHILDREN menjaga area web).
    fn invalidate_chrome(&self) {
        let lay = ui::layout(self);
        let top = RECT {
            left: 0,
            top: 0,
            right: self.client_w,
            bottom: lay.chrome_h,
        };
        let left = RECT {
            left: 0,
            top: 0,
            right: lay.left_w,
            bottom: self.client_h,
        };
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), Some(&top), false);
            let _ = InvalidateRect(Some(self.hwnd), Some(&left), false);
            if let Some(fb) = lay.find_bar {
                let _ = InvalidateRect(Some(self.hwnd), Some(&fb), false);
            }
            if self.peek_shown {
                let _ = InvalidateRect(Some(self.peek_hwnd), None, false);
            }
        }
    }

    #[allow(dead_code)]
    pub fn sleeping_count(&self) -> usize {
        self.tabs
            .iter()
            .filter(|t| t.state == TabState::Sleeping || t.state == TabState::Discarded)
            .count()
    }

    /// Indeks runtime tab-tab ruang aktif, urutan tampil di tab bar
    /// (tab ter-pin selalu tampil di atas sebelum tab biasa).
    pub fn visible_tabs(&self) -> Vec<usize> {
        let mut pinned = Vec::new();
        let mut normal = Vec::new();
        for (i, t) in self.tabs.iter().enumerate() {
            if t.ruang == self.active_ruang {
                if t.pinned {
                    pinned.push(i);
                } else {
                    normal.push(i);
                }
            }
        }
        pinned.extend(normal);
        pinned
    }

    pub fn active_ruang_name(&self) -> &str {
        self.ruangs
            .iter()
            .find(|r| r.id == self.active_ruang)
            .map(|r| r.name.as_str())
            .unwrap_or("?")
    }

    /// Cuplikan catatan tab hidup/arsip: (judul, url, ruang, induk).
    fn record_snapshot(&self, id: usize) -> Option<(String, String, usize, usize)> {
        if let Some(t) = self.tabs.iter().find(|t| t.id == id) {
            return Some((t.title.clone(), t.url.clone(), t.ruang, t.parent));
        }
        self.arsip
            .iter()
            .find(|t| t.id == id)
            .map(|t| (t.title.clone(), t.url.clone(), t.ruang, t.parent))
    }

    fn tr<'a>(&self, id: &'a str, en: &'a str) -> &'a str {
        if self.language.is_en() {
            en
        } else {
            id
        }
    }

    fn toast(&mut self, teks: String) {
        self.savings = Some((teks, Instant::now() + Duration::from_secs(6)));
        self.invalidate();
    }

    /// Ada perubahan Pantau yang belum dibaca (titik hijau chrome).
    pub fn pantau_changed_unread(&self) -> bool {
        self.pantaus.iter().any(|p| p.changed)
    }

    fn sync_permission_decisions(&self) {
        webview::set_permission_decisions(
            self.izins
                .iter()
                .map(|i| (i.domain.clone(), i.kind, i.allow))
                .collect(),
        );
    }

    // --- Fase 3: Panel AI / Kotak Prompt / clipboard ---

    /// Tampilkan tab panel tertentu. Meninggalkan tab AI (pindah
    /// tab panel) menutup controller AI penuh; masuk tab AI
    /// membuatnya dan memuat layanan pilihan. Ini perilaku persis
    /// Mode Hemat panel AI, dinyatakan di panel dan README.
    fn show_panel(&mut self, tab: PanelTab) {
        if self.edit_mode != EditMode::Address {
            self.cancel_edit_state();
        }
        if tab != PanelTab::Ai {
            self.close_ai_view();
        }
        self.panel_open = true;
        self.panel_tab = tab;
        self.panel_scroll = 0;
        // Pastikan tab panel aktif terlihat di strip yang digulir.
        let widths = ui::panel_tab_widths(self);
        let idx = PanelTab::ALL.iter().position(|x| *x == tab).unwrap_or(0);
        let start: i32 = widths[..idx].iter().sum::<i32>() + self.scale(2) * idx as i32;
        let panel_w = self
            .scale(ui::PANEL_W)
            .min((self.client_w / 2).max(self.scale(220)));
        if start < self.panel_tabs_scroll {
            self.panel_tabs_scroll = start;
        } else if start + widths[idx] > self.panel_tabs_scroll + panel_w - self.scale(16) {
            self.panel_tabs_scroll = start + widths[idx] - (panel_w - self.scale(16));
        }
        self.panel_tabs_scroll = self
            .panel_tabs_scroll
            .clamp(0, ui::panel_tabs_scroll_max(self));
        if tab == PanelTab::Ai {
            self.close_panel_view();
            self.ensure_ai_view();
        } else {
            self.ensure_panel_view();
            self.refresh_panel_ui();
        }
        self.layout_children();
        self.invalidate();
    }

    /// Tutup panel samping; controller AI & panel HTML ikut ditutup penuh.
    fn hide_panel(&mut self) {
        if self.edit_mode != EditMode::Address {
            self.cancel_edit_state();
        }
        self.close_ai_view();
        self.close_panel_view();
        self.panel_open = false;
        self.layout_children();
        self.invalidate();
    }

    /// Tombol panel / Ctrl+J: buka panel pada tab terakhir atau
    /// tutup (controller AI ikut ditutup penuh saat menutup).
    fn toggle_panel(&mut self) {
        if self.panel_open {
            self.hide_panel();
        } else {
            let tab = self.panel_tab;
            self.show_panel(tab);
        }
    }

    /// Batalkan keadaan menyunting apa pun tanpa menyimpan.
    fn cancel_edit_state(&mut self) {
        self.edit_mode = EditMode::Address;
        self.sync_address_cue_banner();
        self.editing_prompt = None;
        self.viewing_version = None;
        self.ai_result_ctx = None;
        self.prompt_draft_title.clear();
        let url = self
            .tabs
            .get(self.active)
            .map(|t| t.url.clone())
            .unwrap_or_default();
        self.set_address_text(&url);
    }

    fn close_ai_view(&mut self) {
        if let Some(view) = self.ai_view.take() {
            view.close();
        }
    }

    fn close_panel_view(&mut self) {
        if let Some(view) = self.panel_view.take() {
            view.close();
        }
    }

    fn ensure_env(
        &mut self,
    ) -> Option<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Environment> {
        if let Some(env) = &self.env {
            return Some(env.clone());
        }
        if self.env_failed {
            return None;
        }
        let wv_dir = webview_data_dir();
        if let Some(dir) = wv_dir.as_deref() {
            settings::sync_doh_local_state(dir, self.doh_enabled);
        }
        match webview::create_environment(wv_dir.as_deref(), self.ram_cache, self.no_gpu) {
            Ok(env) => {
                self.env = Some(env.clone());
                Some(env)
            }
            Err(e) => {
                self.env_failed = true;
                eprintln!("WebView2 environment gagal: {e}");
                unsafe {
                    let _ = MessageBoxW(
                        Some(self.hwnd),
                        w!("WebView2 Runtime tidak ditemukan. Pasang Microsoft Edge WebView2 Runtime, lalu jalankan Launara lagi."),
                        w!("Launara"),
                        MB_OK | MB_ICONERROR,
                    );
                }
                None
            }
        }
    }

    fn theme_is_dark(&self) -> bool {
        !theme::colors(self.theme).is_light
    }

    fn sync_webview_themes(&self) {
        let c = theme::colors(self.theme);
        let dark = self.theme_is_dark();
        let home_html = self
            .tabs
            .iter()
            .any(|t| t.view.is_some() && t.url == crate::home_page::HOME_URL)
            .then(|| self.render_home_html());
        for tab in &self.tabs {
            if let Some(view) = &tab.view {
                view.apply_theme_bg(c.bar, dark);
                view.set_force_dark(self.force_dark);
                if tab.url == crate::home_page::HOME_URL {
                    if let Some(ref html) = home_html {
                        view.navigate_to_string(html);
                    }
                }
            }
        }
        if let Some(view) = &self.ai_view {
            view.apply_theme_bg(c.bar, dark);
        }
    }

    /// Lepaskan working set idle dari Launara & proses anak WebView2 (GPU/Renderer/Utility),
    /// jalankan GC ringan di tab aktif, lalu ukur ulang RAM secara langsung.
    pub(super) fn trim_ram_now(&mut self) -> (Option<u64>, Option<u64>) {
        let before = self.ram_bytes.or_else(|| self.measure_ram());
        for tab in &self.tabs {
            if tab.state == TabState::Awake {
                if let Some(view) = &tab.view {
                    view.collect_garbage();
                }
            }
        }
        let procs = self
            .env
            .as_ref()
            .map(webview::process_infos)
            .unwrap_or_default();
        let _ = hemat::measure::trim_working_sets(&procs);
        let after = self.measure_ram();
        if let Some(total) = after {
            self.ram_bytes = Some(total);
        }
        self.invalidate_chrome();
        self.sync_hemat_panel_ram();
        (before, after)
    }

    /// Sinkronkan angka & bar RAM di panel Memory Saver secara in-place (tanpa kedip/reset scroll).
    fn sync_hemat_panel_ram(&self) {
        if !self.panel_open || self.panel_tab != PanelTab::Hemat {
            return;
        }
        let Some(pv) = &self.panel_view else { return };
        let Some(bd) = self.ram_breakdown else {
            return;
        };
        let total_f = bd.total.max(1) as f64;
        let total_s = hemat::format_ram(bd.total);
        let main_s = hemat::format_ram(bd.main);
        let pages_s = hemat::format_ram(bd.pages);
        let gpu_s = hemat::format_ram(bd.gpu);
        let util_s = hemat::format_ram(bd.utility);
        let pct = |b: u64| ((b as f64 / total_f) * 100.0).round().clamp(3.0, 100.0) as u32;
        let js = format!(
            "(function(){{\
var t=document.getElementById('ram-total');if(t)t.textContent='\u{00B1}{total_s}';\
var u=function(k,v,p,z){{var r=document.getElementById('row-'+k),b=document.getElementById('bar-'+k),x=document.getElementById('ram-'+k);if(r)r.style.display=z?'none':'flex';if(b)b.style.width=p+'%';if(x)x.textContent=v;}};\
u('main','{main_s}',{mp},{mz});\
u('pages','{pages_s}',{pp},{pz});\
u('gpu','{gpu_s}',{gp},{gz});\
u('util','{util_s}',{up},{uz});\
}})();",
            mp = pct(bd.main),
            mz = bd.main == 0,
            pp = pct(bd.pages),
            pz = bd.pages == 0,
            gp = pct(bd.gpu),
            gz = bd.gpu == 0,
            up = pct(bd.utility),
            uz = bd.utility == 0,
        );
        pv.run_script(&js);
    }

    fn measure_ram(&mut self) -> Option<u64> {
        let procs = self
            .env
            .as_ref()
            .map(webview::process_infos)
            .unwrap_or_default();
        let bd = hemat::measure::measure_breakdown(&procs)?;
        self.ram_breakdown = Some(bd);
        Some(bd.total)
    }

    fn ensure_panel_view(&mut self) {
        if self.panel_view.is_some() || self.creating {
            return;
        }
        let Some(env) = self.ensure_env() else {
            return;
        };
        self.creating = true;
        let made = webview::create_panel_view(&env, self.hwnd);
        self.creating = false;
        if let Ok(view) = made {
            self.panel_view = Some(view);
        }
    }

    fn refresh_panel_ui(&self) {
        if let Some(view) = &self.panel_view {
            if self.panel_open && self.panel_tab != PanelTab::Ai {
                let html = panel_ui::render_html(self);
                view.set_html(&html);
            }
        }
    }

    fn ensure_ai_view(&mut self) {
        if self.ai_view.is_some() || self.creating {
            return;
        }
        let Some(url) = self.ai_service.resolve_url(&self.ai_custom_url) else {
            return;
        };
        let Some(env) = self.ensure_env() else {
            return;
        };
        self.creating = true;
        let prof = webview::profile_name_for_ruang(self.active_ruang, self.is_private);
        let result = webview::create_tab_view(
            &env,
            self.hwnd,
            AI_VIEW_ID,
            &url,
            Some(&prof),
            self.is_private,
        );
        self.creating = false;
        match result {
            Ok(view) => {
                // Pembuatan memompa message loop: pengguna bisa
                // menutup panel/pindah tab di tengahnya. Controller
                // tidak boleh tertinggal hidup di luar tab AI.
                if self.panel_open && self.panel_tab == PanelTab::Ai {
                    if let Some(current) = self.ai_service.resolve_url(&self.ai_custom_url) {
                        if current != url {
                            view.navigate(&current);
                        }
                    }
                    self.ai_view = Some(view);
                } else {
                    view.close();
                }
            }
            Err(e) => eprintln!("gagal membuat panel AI WebView2: {e}"),
        }
    }

    /// Ganti layanan AI (tersimpan config). Panel AI yang sedang
    /// terbuka langsung menavigasi ke layanan baru; memilih URL
    /// kustom yang belum diisi membuka isian URL-nya.
    fn set_ai_service(&mut self, service: AiService) {
        self.ai_service = service;
        self.save_config();
        if service == AiService::Custom
            && settings::normalize_custom_url(&self.ai_custom_url).is_none()
        {
            self.toast(
                self.tr(
                    "Isi URL kustom layanan AI dulu",
                    "Set the custom AI service URL first",
                )
                .to_string(),
            );
            if self.panel_open && self.panel_tab == PanelTab::Ai {
                let idx = self
                    .panel_entries()
                    .iter()
                    .position(|e| matches!(e.action, PanelAction::AiUrlKustom))
                    .unwrap_or(0);
                self.start_edit(EditMode::AiCustomUrl, &self.ai_custom_url.clone(), idx);
            }
            return;
        }
        if let Some(url) = service.resolve_url(&self.ai_custom_url) {
            if let Some(view) = &self.ai_view {
                view.navigate(&url);
            } else if self.panel_open && self.panel_tab == PanelTab::Ai {
                self.ensure_ai_view();
            }
        }
        self.layout_children();
        self.invalidate();
    }

    /// Salin teks ke clipboard Windows (CF_UNICODETEXT).
    fn clipboard_set(&self, text: &str) -> bool {
        unsafe {
            let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes = wide.len() * std::mem::size_of::<u16>();
            let Ok(hglobal) = GlobalAlloc(GMEM_MOVEABLE, bytes) else {
                return false;
            };
            let ptr = GlobalLock(hglobal);
            if ptr.is_null() {
                let _ = GlobalFree(Some(hglobal));
                return false;
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr as *mut u16, wide.len());
            let _ = GlobalUnlock(hglobal);
            if OpenClipboard(Some(self.hwnd)).is_err() {
                let _ = GlobalFree(Some(hglobal));
                return false;
            }
            let _ = EmptyClipboard();
            // Sukses: kepemilikan memori pindah ke sistem, jangan
            // dibebaskan. Gagal: bebaskan sendiri.
            let ok = SetClipboardData(CF_UNICODETEXT, Some(HANDLE(hglobal.0))).is_ok();
            if !ok {
                let _ = GlobalFree(Some(hglobal));
            }
            let _ = CloseClipboard();
            ok
        }
    }

    /// Baca teks clipboard Windows (CF_UNICODETEXT), bila ada.
    fn clipboard_get(&self) -> Option<String> {
        unsafe {
            if OpenClipboard(Some(self.hwnd)).is_err() {
                return None;
            }
            let mut out = None;
            if let Ok(handle) = GetClipboardData(CF_UNICODETEXT) {
                let hglobal = windows::Win32::Foundation::HGLOBAL(handle.0);
                let ptr = GlobalLock(hglobal) as *const u16;
                if !ptr.is_null() {
                    let mut len = 0usize;
                    // Batas aman baca clipboard: 200 ribu unit UTF-16.
                    while len < 200_000 && *ptr.add(len) != 0 {
                        len += 1;
                    }
                    out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(
                        ptr, len,
                    )));
                    let _ = GlobalUnlock(hglobal);
                }
            }
            let _ = CloseClipboard();
            out
        }
    }

    /// Mulai "kirim ke AI": ambil teks terpilih atau cuplikan teks
    /// halaman aktif lewat ExecuteScript. `instruction` kosong =
    /// halaman saja; terisi = prompt tersimpan + konteks. Hasilnya
    /// disalin ke clipboard, bukan dikirim otomatis.
    fn mulai_kirim_ke_ai(&mut self, instruction: String) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        if tab.url.is_empty() || tab.url == "about:blank" {
            self.toast(
                self.tr(
                    "Halaman ini tidak bisa dikirim ke AI",
                    "This page cannot be sent to AI",
                )
                .to_string(),
            );
            return;
        }
        if tab.view.is_none() {
            self.toast(
                self.tr("Tab belum dimuat", "Tab not loaded yet")
                    .to_string(),
            );
            return;
        }
        let id = tab.id;
        self.pending_ai_send = Some(instruction);
        if let Some(view) = self.active_view() {
            // Awalan S/P menandai teks terpilih vs cuplikan halaman.
            view.execute_script(
                self.hwnd,
                id,
                webview::SCRIPT_AI_KONTEKS,
                "(()=>{const s=window.getSelection?window.getSelection().toString():'';                 const sel=s.trim().length>0;                 const t=sel?s:(document.body?document.body.innerText:'');                 return (sel?'S':'P')+t.slice(0,12000);})()",
            );
        }
    }

    /// Hasil skrip konteks masuk: susun teks, salin ke clipboard,
    /// buka panel AI, dan nyatakan jelas bahwa pengguna menempel
    /// manual. Tidak ada pengiriman otomatis/diam-diam.
    fn selesai_kirim_ke_ai(&mut self, tab_id: usize, raw: String) {
        let Some(instruction) = self.pending_ai_send.take() else {
            return;
        };
        let (is_selection, text) = match raw.split_at_checked(1) {
            Some(("S", rest)) => (true, rest.to_string()),
            Some(("P", rest)) => (false, rest.to_string()),
            _ => (false, raw),
        };
        let Some(tab) = self.tabs.iter().find(|t| t.id == tab_id) else {
            return;
        };
        let composed = prompt::compose_context(
            &instruction,
            &tab.title.clone(),
            &tab.url.clone(),
            &text,
            is_selection,
            self.language.is_en(),
        );
        if self.clipboard_set(&composed) {
            self.show_panel(PanelTab::Ai);
            self.toast(
                self.tr(
                    "Tersalin — tempel (Ctrl+V) di panel AI. Belum terkirim otomatis.",
                    "Copied — paste (Ctrl+V) in the AI panel. Not sent automatically.",
                )
                .to_string(),
            );
        } else {
            self.toast(
                self.tr("Gagal menyalin ke clipboard", "Failed to copy to clipboard")
                    .to_string(),
            );
        }
    }

    /// Prompt terpilih ruang aktif, bila ada.
    fn selected_prompt_ref(&self) -> Option<&Prompt> {
        let sel = self.selected_prompt?;
        self.prompts
            .iter()
            .find(|pr| pr.id == sel && pr.ruang == self.active_ruang)
    }

    /// Mulai menyimpan hasil AI sebagai kapsul: konteks diambil
    /// sekarang (prompt terpilih bila ada + halaman aktif), hasil
    /// ditempel/ditulis pengguna di EDIT multiline yang terisi
    /// awal dari clipboard bila ada isinya.
    fn mulai_simpan_hasil_kapsul(&mut self) {
        let (prompt_title, prompt_text) = match self.selected_prompt_ref() {
            Some(pr) => (pr.title.clone(), pr.body().to_string()),
            None => (String::new(), String::new()),
        };
        let (tab_id, source_url, source_title) = match self.tabs.get(self.active) {
            Some(tab) if !tab.url.is_empty() && tab.url != "about:blank" => {
                (tab.id, tab.url.clone(), tab.title.clone())
            }
            _ => (0, String::new(), String::new()),
        };
        self.ai_result_ctx = Some(AiResultCtx {
            ruang: self.active_ruang,
            tab_id,
            prompt_title,
            prompt_text,
            source_url,
            source_title,
        });
        let awal = self.clipboard_get().unwrap_or_default();
        self.start_multi_edit(EditMode::AiResult, &awal, false, true);
    }

    /// Simpan isian EDIT multiline sesuai mode. Mengembalikan
    /// false bila isian belum layak simpan (tetap menyunting).
    fn simpan_edit_multi(&mut self) -> bool {
        let text = self.multi_text();
        match self.edit_mode {
            EditMode::PromptBody => {
                if text.trim().is_empty() {
                    self.toast(
                        self.tr("Isi prompt kosong", "Prompt body is empty")
                            .to_string(),
                    );
                    return false;
                }
                match self.editing_prompt {
                    Some(id) => {
                        let now = store::now_unix();
                        let hasil = self
                            .prompts
                            .iter_mut()
                            .find(|pr| pr.id == id)
                            .and_then(|pr| pr.edit(&text, now));
                        match hasil {
                            Some(no) => {
                                self.dirty = true;
                                self.toast(format!(
                                    "{} v{no}",
                                    self.tr("Prompt disimpan sebagai", "Prompt saved as")
                                ));
                            }
                            None => {
                                self.toast(
                                    self.tr("Tidak ada perubahan isi", "No change to the body")
                                        .to_string(),
                                );
                            }
                        }
                    }
                    None => {
                        let title = std::mem::take(&mut self.prompt_draft_title);
                        match prompt::new_prompt(
                            self.next_prompt_id,
                            self.active_ruang,
                            &title,
                            &text,
                            store::now_unix(),
                        ) {
                            Some(pr) => {
                                self.selected_prompt = Some(pr.id);
                                self.next_prompt_id += 1;
                                self.prompts.push(pr);
                                self.dirty = true;
                                self.toast(
                                    self.tr("Prompt disimpan (v1)", "Prompt saved (v1)")
                                        .to_string(),
                                );
                            }
                            None => {
                                self.prompt_draft_title = title;
                                self.toast(
                                    self.tr(
                                        "Judul/isi prompt kosong",
                                        "Prompt title/body is empty",
                                    )
                                    .to_string(),
                                );
                                return false;
                            }
                        }
                    }
                }
                self.editing_prompt = None;
                self.panel_scroll = 0;
                true
            }
            EditMode::AiResult => {
                if text.trim().is_empty() {
                    self.toast(
                        self.tr(
                            "Hasil AI kosong; tempel/tulis dulu",
                            "AI result is empty; paste/write it first",
                        )
                        .to_string(),
                    );
                    return false;
                }
                let Some(ctx) = self.ai_result_ctx.take() else {
                    return true;
                };
                let title = if !ctx.source_title.trim().is_empty() {
                    ctx.source_title.clone()
                } else if !ctx.prompt_title.trim().is_empty() {
                    ctx.prompt_title.clone()
                } else {
                    self.tr("Hasil AI", "AI result").to_string()
                };
                self.kapsuls.push(Kapsul {
                    id: self.next_kapsul_id,
                    ruang: ctx.ruang,
                    tab_id: ctx.tab_id,
                    quote: String::new(),
                    url: ctx.source_url,
                    title,
                    unix: store::now_unix(),
                    ai: true,
                    prompt_title: ctx.prompt_title,
                    prompt_text: prompt::truncate_chars(&ctx.prompt_text, prompt::PROMPT_MAKS),
                    result: prompt::truncate_chars(text.trim(), prompt::HASIL_MAKS),
                });
                self.next_kapsul_id += 1;
                self.dirty = true;
                self.toast(
                    self.tr("Kapsul AI disimpan", "AI capsule saved")
                        .to_string(),
                );
                // Tampilkan kapsulnya di panel Kapsul; meninggalkan
                // tab AI menutup controller-nya penuh.
                self.close_ai_view();
                self.panel_tab = PanelTab::Kapsul;
                self.panel_scroll = 0;
                true
            }
            _ => true,
        }
    }

    /// Pulihkan versi prompt yang sedang dilihat sebagai versi baru.
    fn pulihkan_versi_dilihat(&mut self) {
        let Some((id, no)) = self.viewing_version else {
            return;
        };
        let now = store::now_unix();
        let hasil = self
            .prompts
            .iter_mut()
            .find(|pr| pr.id == id)
            .and_then(|pr| pr.restore(no, now));
        match hasil {
            Some(baru) => {
                self.dirty = true;
                self.selected_prompt = Some(id);
                self.toast(format!(
                    "{} v{no} {} v{baru}",
                    self.tr("Versi", "Version"),
                    self.tr("dipulihkan sebagai", "restored as")
                ));
            }
            None => {
                self.toast(
                    self.tr(
                        "Versi itu sudah sama dengan terkini",
                        "That version already matches the current one",
                    )
                    .to_string(),
                );
            }
        }
    }

    /// Tombol Kapsul / Ctrl+Shift+K: ambil teks terpilih tab aktif.
    fn buat_kapsul(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        if tab.url.is_empty() || tab.url == "about:blank" {
            self.toast(
                self.tr(
                    "Halaman ini tidak bisa dibuat kapsul",
                    "This page cannot be capsuled",
                )
                .to_string(),
            );
            return;
        }
        let (id, view_ok) = (tab.id, tab.view.is_some());
        if !view_ok {
            self.toast(
                self.tr("Tab belum dimuat", "Tab not loaded yet")
                    .to_string(),
            );
            return;
        }
        if let Some(view) = self.active_view() {
            view.execute_script(
                self.hwnd,
                id,
                webview::SCRIPT_KAPSUL,
                "window.getSelection ? window.getSelection().toString() : ''",
            );
        }
    }

    fn simpan_kapsul(&mut self, tab_id: usize, quote: String) {
        let Some(tab) = self.tabs.iter().find(|t| t.id == tab_id) else {
            return;
        };
        let kapsul = Kapsul {
            id: self.next_kapsul_id,
            ruang: tab.ruang,
            tab_id,
            quote: quote.trim().chars().take(4000).collect(),
            url: tab.url.clone(),
            title: tab.title.clone(),
            unix: store::now_unix(),
            ai: false,
            prompt_title: String::new(),
            prompt_text: String::new(),
            result: String::new(),
        };
        self.next_kapsul_id += 1;
        let halaman = kapsul.quote.is_empty();
        self.kapsuls.push(kapsul);
        self.dirty = true;
        self.show_panel(PanelTab::Kapsul);
        self.toast(if halaman {
            self.tr("Kapsul halaman disimpan", "Page capsule saved")
                .to_string()
        } else {
            self.tr("Kapsul bukti disimpan", "Evidence capsule saved")
                .to_string()
        });
    }

    /// Pantau/berhenti memantau halaman tab aktif. Sidik awal diambil
    /// dari isi halaman saat ini lewat skrip.
    fn toggle_pantau_current(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let (url, ruang, id) = (tab.url.clone(), tab.ruang, tab.id);
        if url.is_empty() || url == "about:blank" {
            self.toast(
                self.tr(
                    "Halaman ini tidak bisa dipantau",
                    "This page cannot be watched",
                )
                .to_string(),
            );
            return;
        }
        if let Some(pos) = self
            .pantaus
            .iter()
            .position(|p| p.ruang == ruang && p.url == url)
        {
            self.pantaus.remove(pos);
            self.dirty = true;
            self.toast(self.tr("Pantauan dihentikan", "Watch stopped").to_string());
            return;
        }
        if tab.view.is_none() {
            self.toast(
                self.tr("Tab belum dimuat", "Tab not loaded yet")
                    .to_string(),
            );
            return;
        }
        if let Some(view) = self.active_view() {
            view.execute_script(
                self.hwnd,
                id,
                webview::SCRIPT_PANTAU_AWAL,
                "(document.body ? document.body.innerText : '').slice(0, 200000)",
            );
        }
    }

    fn simpan_pantau_awal(&mut self, tab_id: usize, raw: String) {
        let Some(tab) = self.tabs.iter().find(|t| t.id == tab_id) else {
            return;
        };
        if self
            .pantaus
            .iter()
            .any(|p| p.ruang == tab.ruang && p.url == tab.url)
        {
            return;
        }
        let norm = bukti::normalize_text(&raw, 200_000);
        let now = store::now_unix();
        self.pantaus.push(Pantau {
            id: self.next_pantau_id,
            ruang: tab.ruang,
            url: tab.url.clone(),
            title: tab.title.clone(),
            hash: bukti::hash_text(&norm),
            snippet: bukti::snippet_of(&norm, 160),
            created_unix: now,
            last_check_unix: now,
            changed: false,
            prev_snippet: String::new(),
            new_snippet: String::new(),
            changed_unix: 0,
        });
        self.next_pantau_id += 1;
        self.dirty = true;
        self.show_panel(PanelTab::Pantau);
        self.toast(
            self.tr("Halaman mulai dipantau", "Page is now watched")
                .to_string(),
        );
    }

    /// Antrekan semua pantauan untuk dicek satu per satu di latar.
    fn queue_pantau_checks(&mut self) {
        for p in &self.pantaus {
            if !self.pantau_queue.contains(&p.id) && self.pantau_checking != Some(p.id) {
                self.pantau_queue.push(p.id);
            }
        }
        self.pantau_next();
    }

    /// Cek pantauan berikutnya memakai controller tersembunyi
    /// terpisah (tab_id 0): tab pengguna tidak diganggu, satu per
    /// satu, controller ditutup sesudah cek demi Mode Hemat.
    fn pantau_next(&mut self) {
        if self.pantau_checking.is_some() || self.creating {
            return;
        }
        while let Some(id) = self.pantau_queue.first().copied() {
            self.pantau_queue.remove(0);
            let Some(p) = self.pantaus.iter().find(|p| p.id == id) else {
                continue;
            };
            let url = p.url.clone();
            let Some(env) = self.env.clone() else {
                return;
            };
            self.creating = true;
            let result = webview::create_tab_view(&env, self.hwnd, 0, &url, None, true);
            self.creating = false;
            match result {
                Ok(view) => {
                    view.set_visible(false);
                    view.set_bounds(RECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    });
                    self.pantau_view = Some(view);
                    self.pantau_checking = Some(id);
                    return;
                }
                Err(_) => continue,
            }
        }
    }

    fn pantau_selesai_cek(&mut self, raw: String) {
        let Some(id) = self.pantau_checking.take() else {
            return;
        };
        if let Some(view) = self.pantau_view.take() {
            view.close();
        }
        let now = store::now_unix();
        let mut berubah = false;
        let mut judul = String::new();
        if let Some(p) = self.pantaus.iter_mut().find(|p| p.id == id) {
            judul = p.title.clone();
            berubah = bukti::apply_check(p, &raw, now);
        }
        self.dirty = true;
        if berubah {
            self.toast(format!(
                "{}: {}",
                self.tr("Pantau berubah", "Watch changed"),
                judul
            ));
        } else {
            self.invalidate();
        }
        self.pantau_next();
    }

    /// Hasil ExecuteScript masuk (kapsul / pantau awal / pantau cek).
    fn on_script_result(&mut self, tab_id: usize, purpose: usize, json: String) {
        let text = bukti::decode_script_string(&json);
        match purpose {
            webview::SCRIPT_KAPSUL => self.simpan_kapsul(tab_id, text),
            webview::SCRIPT_PANTAU_AWAL => self.simpan_pantau_awal(tab_id, text),
            webview::SCRIPT_PANTAU_CEK => self.pantau_selesai_cek(text),
            webview::SCRIPT_AI_KONTEKS => {
                if let Some(byok_p) = self.pending_byok_prompt.take() {
                    let (title, url) = self
                        .tabs
                        .iter()
                        .find(|t| t.id == tab_id)
                        .map(|t| (t.title.clone(), t.url.clone()))
                        .unwrap_or_default();
                    let combined =
                        format!("{byok_p}\n\n---\nHalaman: {title}\nURL: {url}\n\n{text}");
                    self.send_byok_chat(combined);
                } else {
                    self.selesai_kirim_ke_ai(tab_id, text);
                }
            }
            webview::SCRIPT_FIND if self.find_open => {
                self.find_status = text;
                self.invalidate_chrome();
            }
            _ => {}
        }
    }

    /// Permintaan izin baru tanpa keputusan: tampilkan di panel
    /// Izin. Selama menunggu, izin belum diberikan.
    fn on_permission_requests(&mut self) {
        for (req_id, tab_id, uri, kind) in webview::take_permission_requests() {
            let domain = bukti::domain_of(&uri).unwrap_or(uri);
            if self.pending_permission.is_some() {
                // Satu prompt pada satu waktu; permintaan lain
                // ditolak aman dan bisa diminta lagi oleh situs.
                webview::resolve_permission(req_id, false);
                continue;
            }
            self.pending_permission = Some((req_id, tab_id, domain, kind));
            // Pindah ke panel Izin menutup controller AI bila
            // sedang terbuka (perilaku persis panel AI); keputusan
            // izin tersimpan, buka lagi tab AI memuat ulang layanan.
            self.show_panel(PanelTab::Izin);
        }
    }

    fn resolve_pending_permission(&mut self, allow: bool) {
        let Some((req_id, _, domain, kind)) = self.pending_permission.take() else {
            return;
        };
        bukti::set_permission(&mut self.izins, &domain, kind, allow);
        self.sync_permission_decisions();
        webview::resolve_permission(req_id, allow);
        self.dirty = true;
        self.toast(format!(
            "{} · {}: {}",
            domain,
            bukti::permission_label(kind, self.language.is_en()),
            if allow {
                self.tr("diizinkan", "allowed")
            } else {
                self.tr("ditolak", "denied")
            }
        ));
    }

    /// Hapus baris panel yang bisa dihapus (x di ujung kanan),
    /// sesuai tab panel aktif dan indeks entri tampil.
    fn panel_entry_delete(&mut self, index: usize) {
        let entries = self.panel_entries();
        let Some(entry) = entries.get(index) else {
            return;
        };
        if !entry.deletable {
            return;
        }
        match &entry.action {
            PanelAction::BukaKapsul(id) => {
                let id = *id;
                self.kapsuls.retain(|k| k.id != id);
                for klaim in &mut self.klaims {
                    klaim.kapsul_ids.retain(|k| *k != id);
                }
                self.dirty = true;
                self.toast(self.tr("Kapsul dihapus", "Capsule deleted").to_string());
            }
            PanelAction::PilihKlaim(id) => {
                let id = *id;
                self.klaims.retain(|k| k.id != id);
                if self.selected_klaim == Some(id) {
                    self.selected_klaim = None;
                }
                self.dirty = true;
                self.toast(self.tr("Klaim dihapus", "Claim deleted").to_string());
            }
            PanelAction::BukaPantau(id) => {
                let id = *id;
                self.pantaus.retain(|p| p.id != id);
                self.pantau_queue.retain(|q| *q != id);
                self.dirty = true;
                self.toast(self.tr("Pantauan dihapus", "Watch deleted").to_string());
            }
            PanelAction::PilihPrompt(id) => {
                let id = *id;
                if prompt::delete_prompt(&mut self.prompts, id) {
                    if self.selected_prompt == Some(id) {
                        self.selected_prompt = None;
                    }
                    self.dirty = true;
                    self.toast(self.tr("Prompt dihapus", "Prompt deleted").to_string());
                }
            }
            PanelAction::IzinBalik(i) => {
                let i = *i;
                if bukti::remove_permission(&mut self.izins, i) {
                    self.sync_permission_decisions();
                    self.dirty = true;
                    self.toast(
                        self.tr("Keputusan izin dicabut", "Permission decision revoked")
                            .to_string(),
                    );
                }
            }
            _ => {}
        }
    }

    /// Samakan posisi EDIT address bar, EDIT multiline, batas
    /// WebView tab aktif, dan batas WebView Panel AI dengan tata
    /// letak chrome saat ini.
    fn layout_children(&mut self) {
        if theme::is_adaptive(self.theme) {
            let prev = self.edit_brush_color;
            self.refresh_edit_brush();
            if self.edit_brush_color != prev {
                self.apply_dwm();
            }
        }
        if self.is_fullscreen() {
            self.hide_peek_immediate();
            unsafe {
                let _ = ShowWindow(self.edit, SW_HIDE);
                let _ = ShowWindow(self.edit_multi, SW_HIDE);
                let _ = ShowWindow(self.popup, SW_HIDE);
            }
            if let Some(view) = &self.ai_view {
                view.set_visible(false);
            }
            if let Some(view) = &self.panel_view {
                view.set_visible(false);
            }
            let full = RECT {
                left: 0,
                top: 0,
                right: self.client_w.max(1),
                bottom: self.client_h.max(1),
            };
            unsafe {
                let _ = MoveWindow(self.content_host, 0, 0, full.right, full.bottom, true);
                let _ = ShowWindow(self.content_host, SW_SHOW);
            }
            self.sync_corner_mask();
            let mut html_fs_idx = if self.html_fullscreen {
                self.html_fullscreen_tab
                    .and_then(|id| self.tabs.iter().position(|t| t.id == id))
            } else {
                None
            };
            if self.html_fullscreen
                && !html_fs_idx.is_some_and(|i| self.tabs.get(i).is_some_and(|t| t.view.is_some()))
            {
                self.html_fullscreen = false;
                self.html_fullscreen_tab = None;
                webview::set_fullscreen_active(self.browser_fullscreen);
                html_fs_idx = None;
            }
            if let Some(fs_idx) = html_fs_idx {
                for (i, tab) in self.tabs.iter().enumerate() {
                    if let Some(view) = &tab.view {
                        view.set_bounds(full);
                        view.set_visible(i == fs_idx);
                    }
                }
            } else if let Some(sidx) = self.split_index() {
                let div_w = self.scale(6).max(4);
                let (left_r, _div_r, right_r) =
                    compute_split_rects(full.right, full.bottom, self.split_ratio, div_w);
                for (i, tab) in self.tabs.iter().enumerate() {
                    if let Some(view) = &tab.view {
                        if i == self.active {
                            view.set_bounds(left_r);
                            view.set_visible(true);
                        } else if i == sidx {
                            view.set_bounds(right_r);
                            view.set_visible(true);
                        } else {
                            view.set_visible(false);
                        }
                    }
                }
                unsafe {
                    let _ = InvalidateRect(Some(self.content_host), None, false);
                }
            } else {
                for (i, tab) in self.tabs.iter().enumerate() {
                    if let Some(view) = &tab.view {
                        view.set_bounds(full);
                        view.set_visible(i == self.active);
                    }
                }
            }
            return;
        }
        self.sync_popup();
        self.sync_peek();
        let lay = ui::layout(self);
        self.sidebar_scroll = self.sidebar_scroll.clamp(0, lay.sidebar_scroll_max);
        let s = |v: i32| self.scale(v);
        // Kontrol EDIT baris tunggal berpindah mengikuti mode:
        // kapsul address, baris panel, isian nama ruang baru, atau
        // isian Pengaturan. Selama EDIT multiline berjalan, EDIT
        // baris tunggal disembunyikan.
        let edit_rect = match self.edit_mode {
            EditMode::Purpose
            | EditMode::NewKlaim
            | EditMode::NewPromptTitle
            | EditMode::EditPromptTitle => lay.purpose_rect.unwrap_or(lay.address),
            EditMode::NewRuang => lay
                .sidebar_ruang_input
                .or(lay.ruang_new)
                .unwrap_or(lay.address),
            EditMode::RenameRuang(id) => lay
                .ruang_pills
                .iter()
                .find(|(rid, _)| *rid == id)
                .map(|(_, r)| *r)
                .unwrap_or(lay.address),
            EditMode::RenameFolder(id) => lay
                .folder_headers
                .iter()
                .find(|(fid, _)| *fid == id)
                .map(|(_, r)| *r)
                .unwrap_or(lay.address),
            EditMode::AwakeDomain => lay.awake_input.unwrap_or(lay.address),
            EditMode::AiCustomUrl => lay.ai_input.or(lay.purpose_rect).unwrap_or(lay.address),
            EditMode::Find => lay.find_input.unwrap_or(lay.address),
            EditMode::Address => lay.address,
            EditMode::PromptBody | EditMode::AiResult | EditMode::PromptVersionView => lay.address,
        };
        let inset = match self.edit_mode {
            EditMode::Address => s(34),
            EditMode::RenameFolder(_) => s(34),
            _ => s(10),
        };
        // Sisi kanan address pill menyisakan tempat chip Tujuan
        // dan bintang bookmark supaya teks tidak menimpanya.
        let chip_w = lay
            .purpose_chip
            .map(|r| r.right - r.left + s(4))
            .unwrap_or(0);
        let right_inset = if self.edit_mode == EditMode::Address {
            s(38) + chip_w
        } else {
            s(12)
        };
        if !self.edit_in_peek {
            let edit_h = s(20);
            let edit_y =
                edit_rect.top + ((edit_rect.bottom - edit_rect.top - edit_h) / 2).max(s(2));
            unsafe {
                let _ = MoveWindow(
                    self.edit,
                    edit_rect.left + inset,
                    edit_y,
                    (edit_rect.right - edit_rect.left - inset - right_inset).max(s(40)),
                    edit_h,
                    true,
                );
                if GetFocus() != self.edit {
                    SendMessageW(self.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(0)));
                }
                let hide_single_edit = self.edit_mode.is_multi()
                    || ((self.zen_mode
                        || (self.peek_shown && !self.sidebar_open && !self.address_focused))
                        && !self.settings_open
                        && !self.firstrun_open
                        && self.edit_mode == EditMode::Address);
                let _ = ShowWindow(
                    self.edit,
                    if hide_single_edit {
                        windows::Win32::UI::WindowsAndMessaging::SW_HIDE
                    } else {
                        windows::Win32::UI::WindowsAndMessaging::SW_SHOW
                    },
                );
            }
        }
        unsafe {
            // EDIT multiline hanya tampil di area panel saat
            // menyunting isi prompt / hasil AI / lihat versi.
            match lay.multi_rect {
                Some(r) if self.edit_mode.is_multi() => {
                    let _ = MoveWindow(
                        self.edit_multi,
                        r.left,
                        r.top,
                        (r.right - r.left).max(s(40)),
                        (r.bottom - r.top).max(s(40)),
                        true,
                    );
                    let _ = ShowWindow(
                        self.edit_multi,
                        windows::Win32::UI::WindowsAndMessaging::SW_SHOW,
                    );
                }
                _ => {
                    let _ = ShowWindow(
                        self.edit_multi,
                        windows::Win32::UI::WindowsAndMessaging::SW_HIDE,
                    );
                }
            }
        }
        let content_top = lay.find_bar.map(|r| r.bottom).unwrap_or(lay.chrome_h);
        let cw = (lay.content_w - lay.left_w).max(1);
        let ch = (self.client_h - content_top).max(1);
        let show_web = !self.firstrun_open && !self.settings_open;
        unsafe {
            let _ = MoveWindow(self.content_host, lay.left_w, content_top, cw, ch, true);
            let _ = ShowWindow(self.content_host, if show_web { SW_SHOW } else { SW_HIDE });
        }
        self.sync_corner_mask();
        let local_bounds = RECT {
            left: 0,
            top: 0,
            right: cw,
            bottom: ch,
        };
        let split_idx = self.split_index();
        if let Some(sidx) = split_idx {
            let div_w = s(6).max(4);
            let (left_r, _div_r, right_r) = compute_split_rects(cw, ch, self.split_ratio, div_w);
            for (i, tab) in self.tabs.iter().enumerate() {
                if let Some(view) = &tab.view {
                    if i == self.active {
                        view.set_bounds(left_r);
                        view.set_visible(show_web);
                    } else if i == sidx {
                        view.set_bounds(right_r);
                        view.set_visible(show_web);
                    } else {
                        view.set_visible(false);
                    }
                }
            }
            unsafe {
                let _ = InvalidateRect(Some(self.content_host), None, false);
            }
        } else {
            for (i, tab) in self.tabs.iter().enumerate() {
                if let Some(view) = &tab.view {
                    view.set_bounds(local_bounds);
                    view.set_visible(i == self.active && show_web);
                }
            }
        }
        // Panel AI: controller tersendiri di area panel di bawah
        // baris kontrol; tersembunyi selama EDIT multiline hasil
        // AI menempati area itu (controller tetap hidup karena tab
        // AI tidak ditutup), dan tidak ada sama sekali bila tab
        // panel lain yang terbuka.
        if let Some(view) = &self.ai_view {
            match lay.ai_rect {
                Some(r)
                    if !self.edit_mode.is_multi() && !self.firstrun_open && !self.settings_open =>
                {
                    view.set_bounds(r);
                    view.set_visible(true);
                }
                _ => view.set_visible(false),
            }
        }
        if let Some(view) = &self.panel_view {
            match lay.panel_web_rect {
                Some(r) if !self.firstrun_open && !self.settings_open => {
                    view.set_bounds(r);
                    view.set_visible(true);
                }
                _ => view.set_visible(false),
            }
        }
    }

    fn set_address_text(&self, text: &str) {
        self.suppress_edit_change.set(true);
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let _ = SetWindowTextW(self.edit, PCWSTR(wide.as_ptr()));
            // Reset gulir horizontal EDIT ke awal agar URL tidak terpotong di kiri.
            SendMessageW(self.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(0)));
        }
        self.suppress_edit_change.set(false);
    }

    fn address_text(&self) -> String {
        unsafe {
            let len = GetWindowTextLengthW(self.edit);
            if len <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; len as usize + 1];
            let copied = GetWindowTextW(self.edit, &mut buf);
            String::from_utf16_lossy(&buf[..copied.max(0) as usize])
        }
    }

    /// Buat controller WebView2 untuk tab yang belum punya (tab baru
    /// atau tab pulihan yang dibangunkan), navigasi ke URL tab itu.
    fn create_view(&mut self, index: usize) {
        if self.creating || index >= self.tabs.len() || self.tabs[index].view.is_some() {
            return;
        }
        let (id, ruang, url) = (
            self.tabs[index].id,
            self.tabs[index].ruang,
            self.tabs[index].url.clone(),
        );
        if let Some(env) = self.ensure_env() {
            self.creating = true;
            let prof = webview::profile_name_for_ruang(ruang, self.is_private);
            let is_home = url == crate::home_page::HOME_URL;
            let is_music = url == crate::music::MUSIC_URL;
            let initial_url = if is_home || is_music {
                "about:blank"
            } else {
                url.as_str()
            };
            let result = webview::create_tab_view(
                &env,
                self.content_host,
                id,
                initial_url,
                Some(&prof),
                self.is_private,
            );
            self.creating = false;
            match result {
                Ok(view) => {
                    let c = theme::colors(self.theme);
                    view.apply_theme_bg(c.bar, self.theme_is_dark());
                    if self.force_dark {
                        view.set_force_dark(true);
                    }
                    if is_home {
                        let html = self.render_home_html();
                        view.navigate_to_string(&html);
                    } else if is_music {
                        webview::set_music_tab(id, true);
                        let html = crate::music::ui_html::render_music_html(self, true);
                        view.navigate_to_string(&html);
                    }
                    if self.pending_clear_ruangs.remove(&ruang) {
                        let _ = view.clear_browsing_data_all();
                    }
                    if !self.ext_synced_profiles.contains(&prof)
                        && (!self.extensions.is_empty() || !self.removed_ext_wv_ids.is_empty())
                    {
                        self.ext_synced_profiles.insert(prof.clone());
                        let data_dir = launara_data_dir();
                        for rm_id in &self.removed_ext_wv_ids {
                            if !rm_id.is_empty() {
                                view.remove_browser_extension(rm_id);
                            }
                        }
                        let mut changed = false;
                        for ext in &mut self.extensions {
                            let ext_path = ext.resolved_path(data_dir.as_deref());
                            if ext.enabled && ext_path.exists() {
                                if let Ok((wv_id, _)) = view.add_browser_extension(&ext_path) {
                                    if !wv_id.is_empty() && ext.wv_id != wv_id {
                                        ext.wv_id = wv_id;
                                        changed = true;
                                    }
                                }
                            } else if !ext.enabled && !ext.wv_id.is_empty() {
                                view.set_browser_extension_enabled(&ext.wv_id, false);
                            }
                        }
                        if changed {
                            if let Some(dir) = data_dir {
                                crate::extensions::save_registry(&dir, &self.extensions);
                            }
                        }
                    }
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                        if (tab.zoom - 1.0).abs() > 0.001 {
                            view.set_zoom(tab.zoom);
                        }
                        if tab.muted {
                            view.set_muted(true);
                        }
                        tab.view = Some(view);
                        tab.state = TabState::Awake;
                        tab.slept_at = None;
                    }
                }
                Err(e) => eprintln!("gagal membuat tab WebView2: {e}"),
            }
        }
    }

    /// Buka tab baru di ruang aktif dan jadikan aktif, mencatat
    /// asal-usulnya untuk Jejak Tab. `parent` = id tab induk bila ada.
    fn new_tab(&mut self, url: &str, origin: Origin, parent: usize) {
        self.new_tab_in_folder(url, origin, parent, 0, true);
    }

    /// Buka tab baru di ruang aktif, opsional langsung masuk `folder_id` dan
    /// opsional tetap di latar belakang (`switch_to = false`, mis. klik tengah mouse).
    pub fn new_tab_in_folder(
        &mut self,
        url: &str,
        origin: Origin,
        parent: usize,
        folder_id: usize,
        switch_to: bool,
    ) {
        if self.creating {
            return;
        }
        if switch_to {
            self.disarm_and_cleanup_zap_silent();
            if self.edit_mode == EditMode::Purpose {
                self.end_edit();
            }
        }
        let url_owned = self.apply_privacy(url);
        let url = &url_owned;
        let id = self.next_id;
        self.next_id += 1;
        if switch_to {
            if let Some(prev) = self.tabs.get_mut(self.active) {
                prev.last_active = Instant::now();
            }
        }
        let (parent_url, parent_title) = if parent != 0 {
            match self.record_snapshot(parent) {
                Some((title, url, _, _)) => (url, title),
                None => (String::new(), String::new()),
            }
        } else {
            (String::new(), String::new())
        };
        let valid_folder = if folder_id != 0
            && self
                .folders
                .iter()
                .any(|f| f.id == folder_id && f.ruang == self.active_ruang)
        {
            if switch_to {
                if let Some(f) = self.folders.iter_mut().find(|f| f.id == folder_id) {
                    f.collapsed = false;
                }
            }
            folder_id
        } else {
            0
        };
        let default_zoom_f = self.default_zoom_factor();
        self.tabs.push(Tab {
            id,
            ruang: self.active_ruang,
            title: "Tab baru".to_string(),
            url: url.to_string(),
            view: None,
            state: TabState::Awake,
            last_active: Instant::now(),
            slept_at: None,
            parent,
            origin,
            created_unix: store::now_unix(),
            purpose: String::new(),
            parent_url,
            parent_title,
            history: Vec::new(),
            zoom: default_zoom_f,
            playing_audio: false,
            muted: false,
            pinned: false,
            group_color: 0,
            folder_id: valid_folder,
            burn: false,
            showing_error: false,
            site_color: None,
        });
        let new_idx = self.tabs.len() - 1;
        if switch_to {
            self.active = new_idx;
            self.last_tab_per_ruang.insert(self.active_ruang, id);
        }
        self.create_view(new_idx);
        self.dirty = true;
        if switch_to {
            self.set_address_text(if url == crate::home_page::HOME_URL {
                ""
            } else {
                url
            });
        }
        self.layout_children();
        self.invalidate();
    }

    /// Buka Burn Tab sementara (tidak disimpan ke `data.txt`, hangus otomatis saat ditutup).
    fn new_burn_tab(&mut self) {
        let home = self.home_url();
        self.new_tab(&home, Origin::Manual, 0);
        if let Some(t) = self.tabs.get_mut(self.active) {
            t.burn = true;
            t.title = if self.language.is_en() {
                "Burn Tab".to_string()
            } else {
                "Tab Hangus".to_string()
            };
        }
        self.toast(
            self.tr(
                "Burn Tab dibuka — tidak disimpan ke riwayat sesi",
                "Burn Tab opened — never saved to session",
            )
            .to_string(),
        );
        self.invalidate();
    }

    fn render_home_html(&self) -> String {
        let c = theme::colors(self.theme);
        let st = theme::style(self.theme);
        let dir = launara_data_dir();
        crate::home_page::render_home_html(
            &c,
            st,
            self.language.is_en(),
            self.search,
            self.active_ruang_name(),
            &self.bookmarks,
            webview::blocked_tracker_count(),
            dir.as_deref(),
        )
    }

    pub fn is_fullscreen(&self) -> bool {
        self.html_fullscreen || self.browser_fullscreen
    }

    /// Keluar dari semua mode fullscreen (HTML maupun browser/F11).
    pub(super) fn exit_all_fullscreen(&mut self) {
        if self.html_fullscreen {
            let fs_idx = self
                .html_fullscreen_tab
                .and_then(|id| self.tabs.iter().position(|t| t.id == id))
                .or(Some(self.active));
            if let Some(idx) = fs_idx {
                if let Some(tab) = self.tabs.get(idx) {
                    if let Some(view) = &tab.view {
                        view.run_script_fire_and_forget(
                            "try{if(document.fullscreenElement)document.exitFullscreen().catch(()=>{});}catch(e){}",
                        );
                    }
                }
            }
        }
        self.html_fullscreen = false;
        self.html_fullscreen_tab = None;
        self.browser_fullscreen = false;
        self.apply_fullscreen_window();
    }

    /// Terapkan ukuran jendela monitor penuh saat masuk fullscreen, atau
    /// pulihkan posisi/maximized sebelumnya saat keluar fullscreen.
    fn apply_fullscreen_window(&mut self) {
        let want = self.is_fullscreen();
        crate::bug_report::record_breadcrumb(if want { "enter_fs" } else { "exit_fs" });
        webview::set_fullscreen_active(want);
        unsafe {
            if want && self.pre_fs_state.is_none() {
                let was_max = IsZoomed(self.hwnd).as_bool() || self.is_maximized;
                let mut rc = RECT::default();
                let _ = GetWindowRect(self.hwnd, &mut rc);
                self.pre_fs_state = Some((was_max, rc));
                if was_max {
                    let _ = ShowWindow(self.hwnd, SW_RESTORE);
                }
                let mon = MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST);
                let mut mi = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if GetMonitorInfoW(mon, &mut mi).as_bool() {
                    let r = mi.rcMonitor;
                    let _ = SetWindowPos(
                        self.hwnd,
                        Some(HWND_TOP),
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        SWP_FRAMECHANGED | SWP_NOOWNERZORDER,
                    );
                }
            } else if !want {
                if let Some((was_max, rc)) = self.pre_fs_state.take() {
                    if was_max {
                        let _ = ShowWindow(self.hwnd, SW_MAXIMIZE);
                        let _ = SetWindowPos(
                            self.hwnd,
                            None,
                            0,
                            0,
                            0,
                            0,
                            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
                        );
                    } else {
                        let _ = SetWindowPos(
                            self.hwnd,
                            None,
                            rc.left,
                            rc.top,
                            rc.right - rc.left,
                            rc.bottom - rc.top,
                            SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOOWNERZORDER,
                        );
                    }
                }
            }
            let mut client = RECT::default();
            let _ = GetClientRect(self.hwnd, &mut client);
            self.client_w = client.right - client.left;
            self.client_h = client.bottom - client.top;
        }
        self.layout_children();
        self.sync_peek();
        self.pet_invalidate_ledges();
        self.pet_sync_and_paint();
        self.invalidate();
        unsafe {
            let _ = InvalidateRect(Some(self.content_host), None, false);
        }
    }

    /// Faktor zoom bawaan dari Pengaturan (mis. 125 -> 1.25).
    fn default_zoom_factor(&self) -> f64 {
        self.default_zoom as f64 / 100.0
    }

    /// Kembalikan zoom satu tab ke nilai bawaan Pengaturan.
    fn reset_tab_zoom_to_default(&mut self, index: usize) {
        let factor = self.default_zoom_factor();
        if let Some(tab) = self.tabs.get_mut(index) {
            tab.zoom = factor;
            if let Some(view) = &tab.view {
                view.set_zoom(factor);
            }
        }
    }

    /// Aktif/nonaktifkan mode FullScreen (sembunyikan rel kiri + sidebar + auto-peek tepi kiri).
    fn set_zen_mode(&mut self, on: bool) {
        self.zen_mode = on;
        self.zen_peek = false;
        self.zen_edge_ticks = 0;
        self.zen_leave_ticks = 0;
        self.ruang_menu_open = false;
        self.close_suggestions();
        self.hide_tooltip();
        self.sync_peek_timer();
        self.layout_children();
        self.pet_invalidate_ledges();
        self.pet_sync_and_paint();
        self.invalidate();
    }

    /// Pantau posisi kursor saat mode FullScreen atau sidebar tersembunyi:
    /// diam di tepi kiri / rel ikon -> peek sidebar; keluar -> sembunyikan otomatis.
    fn on_zen_timer(&mut self) {
        if (!self.zen_mode && self.sidebar_open)
            || self.settings_open
            || self.firstrun_open
            || self.is_fullscreen()
        {
            return;
        }
        let mut pt = POINT::default();
        unsafe {
            let fg = GetForegroundWindow();
            let own_fg = fg == self.hwnd
                || fg == self.peek_hwnd
                || fg == self.popup
                || GetAncestor(fg, GA_ROOTOWNER) == self.hwnd
                || GetWindow(fg, GW_OWNER).ok() == Some(self.hwnd);
            if IsIconic(self.hwnd).as_bool() || !own_fg {
                if self.zen_peek || self.peek_shown {
                    self.hide_peek_immediate();
                } else {
                    self.zen_edge_ticks = 0;
                }
                return;
            }
            if GetCursorPos(&mut pt).is_err() {
                return;
            }
            let _ = ScreenToClient(self.hwnd, &mut pt);
        }
        if pt.y < 0 || pt.y > self.client_h {
            self.zen_edge_ticks = 0;
            return;
        }
        let sidebar_edit_busy = matches!(
            self.edit_mode,
            EditMode::NewRuang | EditMode::RenameRuang(_) | EditMode::RenameFolder(_)
        );
        if !self.zen_peek {
            if !self.zen_mode && (self.ruang_menu_open || sidebar_edit_busy) {
                self.zen_edge_ticks = 0;
                return;
            }
            let edge_w = if self.zen_mode {
                self.scale(14)
            } else {
                self.scale(ui::RAIL_W)
            };
            let min_x = -self.scale(6);
            let need_ticks = 2;
            if self.peek_require_leave {
                if pt.x > edge_w {
                    self.peek_require_leave = false;
                } else {
                    self.zen_edge_ticks = 0;
                    return;
                }
            }
            if pt.x >= min_x && pt.x <= edge_w {
                self.zen_edge_ticks = self.zen_edge_ticks.saturating_add(1);
                if self.zen_edge_ticks >= need_ticks {
                    self.zen_peek = true;
                    self.zen_edge_ticks = 0;
                    self.zen_leave_ticks = 0;
                    self.sync_peek();
                }
            } else {
                self.zen_edge_ticks = 0;
            }
        } else {
            let busy = self.address_focused
                || self.ruang_menu_open
                || !self.suggestions.is_empty()
                || sidebar_edit_busy;
            let lay = ui::layout_peek(self);
            let leave_ticks = if self.zen_mode { 4 } else { 3 };
            if !busy && pt.x > lay.left_w + self.scale(16) {
                self.zen_leave_ticks = self.zen_leave_ticks.saturating_add(1);
                if self.zen_leave_ticks >= leave_ticks {
                    self.zen_peek = false;
                    self.zen_leave_ticks = 0;
                    self.hide_tooltip();
                    self.sync_peek();
                }
            } else {
                self.zen_leave_ticks = 0;
            }
        }
    }

    /// Ubah zoom tab aktif sementara: `dir > 0` perbesar, `dir < 0` perkecil,
    /// `0` reset ke zoom bawaan Pengaturan.
    fn adjust_zoom(&mut self, dir: i32) {
        let base = self.default_zoom_factor();
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let next = if dir == 0 {
            base
        } else {
            next_zoom(tab.zoom, dir)
        };
        tab.zoom = next;
        if let Some(view) = &tab.view {
            view.set_zoom(next);
        }
        let pct = (next * 100.0).round() as i32;
        self.toast(format!("Zoom {pct}%"));
    }

    /// Buka kembali tab terakhir yang baru ditutup (Ctrl+Shift+T).
    fn reopen_closed_tab(&mut self) {
        let Some(rec) = self.arsip.pop() else {
            self.toast(
                self.tr("Tidak ada tab tertutup", "No closed tabs")
                    .to_string(),
            );
            return;
        };
        if rec.ruang != self.active_ruang && self.ruangs.iter().any(|r| r.id == rec.ruang) {
            self.switch_ruang(rec.ruang);
        }
        self.new_tab(&rec.url, rec.origin, rec.parent);
        if let Some(tab) = self.tabs.get_mut(self.active) {
            if !rec.title.is_empty() {
                tab.title = rec.title;
            }
            tab.purpose = rec.purpose;
        }
        self.dirty = true;
        self.invalidate_chrome();
    }

    /// Mute atau unmute audio tab tertentu.
    fn toggle_mute_tab(&mut self, index: usize) {
        let Some(tab) = self.tabs.get_mut(index) else {
            return;
        };
        let next = !tab.muted;
        tab.muted = next;
        if let Some(view) = &tab.view {
            view.set_muted(next);
        }
        self.invalidate_chrome();
    }

    /// Sematkan / lepas pin tab (tab ter-pin tampil di atas & persisten).
    fn toggle_pin_tab(&mut self, index: usize) {
        let Some(tab) = self.tabs.get_mut(index) else {
            return;
        };
        tab.pinned = !tab.pinned;
        if tab.pinned {
            tab.folder_id = 0;
        }
        self.dirty = true;
        self.invalidate_chrome();
    }

    /// Duplikat tab tertentu di ruang aktif.
    fn duplicate_tab(&mut self, index: usize) {
        let Some(tab) = self.tabs.get(index) else {
            return;
        };
        let (url, id) = (tab.url.clone(), tab.id);
        self.new_tab(&url, Origin::Tautan, id);
    }

    /// Tidurkan satu tab non-aktif secara eksplisit.
    fn sleep_single_tab(&mut self, index: usize) {
        if index == self.active || self.split_index() == Some(index) || index >= self.tabs.len() {
            return;
        }
        let tab = &mut self.tabs[index];
        if let Some(view) = &tab.view {
            view.set_visible(false);
            if view.try_suspend(self.hwnd, tab.id) {
                tab.state = TabState::Sleeping;
            } else {
                view.set_low_memory(true);
                tab.state = TabState::LowMemory;
            }
        } else {
            tab.state = TabState::Sleeping;
        }
        tab.slept_at = Some(Instant::now());
        self.invalidate_chrome();
    }

    /// Pindahkan tab ke ruang lain.
    fn move_tab_to_ruang(&mut self, index: usize, target_ruang: usize) {
        if index >= self.tabs.len() || !self.ruangs.iter().any(|r| r.id == target_ruang) {
            return;
        }
        if self.tabs[index].ruang == target_ruang {
            return;
        }
        let was_active = index == self.active;
        let moved_id = self.tabs[index].id;
        if self.split_tab_id == Some(moved_id) {
            self.split_tab_id = None;
            self.split_dragging = false;
        }
        self.tabs[index].ruang = target_ruang;
        self.tabs[index].folder_id = 0;
        if let Some(view) = &self.tabs[index].view {
            view.set_visible(false);
            let _ = view.try_suspend(self.hwnd, self.tabs[index].id);
        }
        self.dirty = true;
        if was_active {
            let visible = self.visible_tabs();
            if visible.is_empty() {
                let home = self.home_url();
                self.new_tab(&home, Origin::Manual, 0);
            } else {
                self.active = visible[0];
                if self.split_tab_id == Some(self.tabs[self.active].id) {
                    self.split_tab_id = None;
                    self.split_dragging = false;
                }
                self.sync_active();
            }
        } else {
            self.layout_children();
            self.invalidate();
        }
    }

    /// Tutup semua tab lain di ruang aktif (kecuali tab `keep` dan tab ter-pin).
    fn close_other_tabs(&mut self, keep: usize) {
        if keep >= self.tabs.len() {
            return;
        }
        let keep_id = self.tabs[keep].id;
        let ruang = self.tabs[keep].ruang;
        let mut i = 0;
        while i < self.tabs.len() {
            if self.tabs[i].ruang == ruang && self.tabs[i].id != keep_id && !self.tabs[i].pinned {
                let mut tab = self.tabs.remove(i);
                if self.split_tab_id == Some(tab.id) {
                    self.split_tab_id = None;
                    self.split_dragging = false;
                }
                if self.html_fullscreen_tab == Some(tab.id) {
                    self.html_fullscreen_tab = None;
                    self.html_fullscreen = false;
                }
                let mut rec = tab.record();
                if let Some(view) = tab.view.take() {
                    view.close();
                }
                if should_archive_closed_tab(tab.burn) {
                    rec.history.clear();
                    self.arsip.push(rec);
                }
            } else {
                i += 1;
            }
        }
        if self.split_tab_id == Some(keep_id) {
            self.split_tab_id = None;
            self.split_dragging = false;
        }
        if self.arsip.len() > store::ARSIP_MAKS {
            let excess = self.arsip.len() - store::ARSIP_MAKS;
            self.arsip.drain(..excess);
        }
        if let Some(pos) = self.tabs.iter().position(|t| t.id == keep_id) {
            self.active = pos;
        }
        self.dirty = true;
        self.sync_active();
    }

    /// Mulai timer animasi FLIP/settle (~10ms agar mulus di VSync 60Hz+, mati otomatis saat selesai).
    fn start_drag_anim_timer(&mut self) {
        if !self.reduced_motion {
            self.drag_anim_last = Some(Instant::now());
            unsafe {
                let _ = SetTimer(Some(self.hwnd), DRAG_ANIM_TIMER_ID, 10, None);
            }
        }
    }

    fn snapshot_tab_tops(&self, is_peek: bool) -> std::collections::HashMap<usize, f32> {
        let lay = if is_peek {
            ui::layout_peek(self)
        } else {
            ui::layout(self)
        };
        let mut map = std::collections::HashMap::with_capacity(lay.tabs.len());
        for &(idx, r) in &lay.tabs {
            if let Some(t) = self.tabs.get(idx) {
                let cur_off = self.tab_anim_offsets.get(&t.id).copied().unwrap_or(0.0);
                map.insert(t.id, r.top as f32 + cur_off);
            }
        }
        map
    }

    fn apply_tab_flip(
        &mut self,
        before: &std::collections::HashMap<usize, f32>,
        is_peek: bool,
        skip_tab_id: Option<usize>,
    ) {
        if self.reduced_motion {
            self.tab_anim_offsets.clear();
            return;
        }
        let lay = if is_peek {
            ui::layout_peek(self)
        } else {
            ui::layout(self)
        };
        let mut any = false;
        for &(idx, r) in &lay.tabs {
            if let Some(t) = self.tabs.get(idx) {
                if skip_tab_id == Some(t.id) {
                    continue;
                }
                if let Some(&old_y) = before.get(&t.id) {
                    let delta = old_y - r.top as f32;
                    if delta.abs() >= 0.5 {
                        self.tab_anim_offsets.insert(t.id, delta);
                        any = true;
                    }
                }
            }
        }
        if any {
            self.start_drag_anim_timer();
        }
    }

    fn begin_sidebar_drag(&mut self, tab_idx: usize, y: i32, is_peek: bool, capture_hwnd: HWND) {
        let Some(tab) = self.tabs.get(tab_idx) else {
            return;
        };
        let lay = if is_peek {
            ui::layout_peek(self)
        } else {
            ui::layout(self)
        };
        let (top, h) = lay
            .tabs
            .iter()
            .find(|(ti, _)| *ti == tab_idx)
            .map(|(_, r)| (r.top, (r.bottom - r.top).max(self.scale(24))))
            .unwrap_or((y, self.scale(30)));
        unsafe {
            let _ = SetCapture(capture_hwnd);
        }
        self.sidebar_drag = Some(SidebarDragState {
            tab_id: tab.id,
            tab_idx,
            tab_h: h,
            start_y: y,
            grab_dy: y - top,
            cur_y: top as f32,
            visual_y: top as f32,
            dragging: false,
            hover_folder: None,
        });
    }

    fn update_sidebar_drag(&mut self, y: i32, is_peek: bool) -> bool {
        let Some(mut drag) = self.sidebar_drag.clone() else {
            return false;
        };
        let Some(cur_idx) = self.tabs.iter().position(|t| t.id == drag.tab_id) else {
            self.cancel_sidebar_drag();
            return true;
        };
        drag.tab_idx = cur_idx;
        if !drag.dragging && (y - drag.start_y).abs() >= self.scale(4) {
            drag.dragging = true;
        }
        if !drag.dragging {
            self.sidebar_drag = Some(drag);
            return false;
        }
        let lay = if is_peek {
            ui::layout_peek(self)
        } else {
            ui::layout(self)
        };
        let mut target_y = (y - drag.grab_dy) as f32;
        if let Some(sr) = lay.sidebar_scroll_rect {
            let min_y = sr.top as f32;
            let max_y = (sr.bottom - drag.tab_h).max(sr.top) as f32;
            target_y = target_y.clamp(min_y, max_y);
        }
        // Kartu tab yang diseret mengikuti kursor 1:1 tanpa lag timer.
        drag.cur_y = target_y;
        drag.visual_y = target_y;

        let drag_mid_y = drag.visual_y + drag.tab_h as f32 * 0.5;
        let in_scroll = lay
            .sidebar_scroll_rect
            .map(|sr| y >= sr.top && y < sr.bottom)
            .unwrap_or(true);
        let is_pinned = self.tabs[cur_idx].pinned;
        drag.hover_folder = if in_scroll && !is_pinned {
            lay.folder_headers
                .iter()
                .find(|(_, r)| drag_mid_y >= r.top as f32 && drag_mid_y < r.bottom as f32)
                .map(|(fid, _)| *fid)
        } else {
            None
        };
        if in_scroll && drag.hover_folder.is_none() {
            if let Some(from_r) = lay
                .tabs
                .iter()
                .find(|(ti, _)| *ti == cur_idx)
                .map(|(_, r)| *r)
            {
                let from_mid = (from_r.top + from_r.bottom) as f32 * 0.5;
                // Hanya tukar ketika titik tengah kartu yang diseret melewati titik tengah tab target
                // (mencegah osilasi/ping-pong di batas tab).
                let candidate = if drag_mid_y > from_mid {
                    lay.tabs
                        .iter()
                        .filter(|(ti, r)| *ti != cur_idx && r.top > from_r.top)
                        .filter(|(_, r)| drag_mid_y >= (r.top + r.bottom) as f32 * 0.5)
                        .max_by_key(|(_, r)| r.top)
                        .copied()
                } else {
                    lay.tabs
                        .iter()
                        .filter(|(ti, r)| *ti != cur_idx && r.top < from_r.top)
                        .filter(|(_, r)| drag_mid_y <= (r.top + r.bottom) as f32 * 0.5)
                        .min_by_key(|(_, r)| r.top)
                        .copied()
                };
                if let Some((target_idx, _)) = candidate {
                    let before = self.snapshot_tab_tops(is_peek);
                    if self.reorder_tab(cur_idx, target_idx) {
                        drag.tab_idx = target_idx;
                        drag.start_y = y;
                        self.apply_tab_flip(&before, is_peek, Some(drag.tab_id));
                    }
                }
            }
        }
        self.sidebar_drag = Some(drag);
        self.invalidate_chrome();
        true
    }

    fn finish_sidebar_drag(&mut self, is_peek: bool) -> bool {
        let Some(d) = self.sidebar_drag.take() else {
            return false;
        };
        unsafe {
            let _ = ReleaseCapture();
        }
        if !d.dragging {
            return false;
        }
        let before = self.snapshot_tab_tops(is_peek);
        if let Some(fid) = d.hover_folder {
            if let Some(idx) = self.tabs.iter().position(|t| t.id == d.tab_id) {
                if !self.tabs[idx].pinned {
                    self.assign_tab_to_folder(idx, fid);
                }
            }
        }
        self.apply_tab_flip(&before, is_peek, Some(d.tab_id));
        // Animasi drop-settle halus dari posisi mengambang `d.visual_y` ke slot akhir.
        if !self.reduced_motion {
            let lay = if is_peek {
                ui::layout_peek(self)
            } else {
                ui::layout(self)
            };
            if let Some((_, final_r)) = lay
                .tabs
                .iter()
                .find(|(idx, _)| self.tabs.get(*idx).map(|t| t.id) == Some(d.tab_id))
            {
                let delta = d.visual_y - final_r.top as f32;
                if delta.abs() >= 0.5 {
                    self.tab_anim_offsets.insert(d.tab_id, delta);
                    self.start_drag_anim_timer();
                }
            }
        }
        self.invalidate_chrome();
        true
    }

    fn cancel_sidebar_drag(&mut self) {
        if self.sidebar_drag.take().is_some() {
            unsafe {
                let _ = ReleaseCapture();
            }
            if self.tab_anim_offsets.is_empty() {
                self.drag_anim_last = None;
                unsafe {
                    let _ = KillTimer(Some(self.hwnd), DRAG_ANIM_TIMER_ID);
                }
            }
            self.invalidate_chrome();
            if self.peek_shown && !self.peek_hwnd.is_invalid() {
                unsafe {
                    let _ = InvalidateRect(Some(self.peek_hwnd), None, false);
                }
            }
        }
    }

    fn on_drag_anim_timer(&mut self) {
        let now = Instant::now();
        let dt = self
            .drag_anim_last
            .replace(now)
            .map(|prev| now.duration_since(prev).as_secs_f32())
            .unwrap_or(1.0 / 60.0)
            .clamp(0.001, 0.05);
        // Peluruhan eksponensial bebas-framerate (~180ms ease-out mulus).
        let decay = (-22.0_f32 * dt).exp();
        let mut changed = false;
        if !self.tab_anim_offsets.is_empty() {
            self.tab_anim_offsets.retain(|_, off| {
                *off *= decay;
                changed = true;
                off.abs() >= 0.35
            });
        }
        if changed {
            self.invalidate_chrome();
            if self.peek_shown && !self.peek_hwnd.is_invalid() {
                unsafe {
                    let _ = InvalidateRect(Some(self.peek_hwnd), None, false);
                }
            }
        }
        if self.tab_anim_offsets.is_empty() {
            self.drag_anim_last = None;
            unsafe {
                let _ = KillTimer(Some(self.hwnd), DRAG_ANIM_TIMER_ID);
            }
        }
    }

    pub fn visible_folders(&self) -> Vec<&store::TabFolder> {
        self.folders
            .iter()
            .filter(|f| f.ruang == self.active_ruang)
            .collect()
    }

    pub fn toggle_folder(&mut self, folder_id: usize) {
        let is_peek = self.peek_shown && !self.sidebar_open;
        let before = self.snapshot_tab_tops(is_peek);
        if let Some(f) = self.folders.iter_mut().find(|f| f.id == folder_id) {
            f.collapsed = !f.collapsed;
            self.dirty = true;
            self.apply_tab_flip(&before, is_peek, None);
            self.invalidate_chrome();
        }
    }

    pub fn create_empty_folder(&mut self) {
        if self.zen_mode {
            self.sidebar_open = true;
            self.set_zen_mode(false);
        } else if !self.sidebar_open {
            self.sidebar_open = true;
            self.zen_peek = false;
            self.sync_peek();
        }
        let id = self.next_folder_id;
        self.next_folder_id += 1;
        let name = format!("Folder {}", self.visible_folders().len() + 1);
        self.folders.push(store::TabFolder {
            id,
            ruang: self.active_ruang,
            name: name.clone(),
            color: 0,
            collapsed: false,
            icon: 0,
        });
        self.dirty = true;
        self.start_edit(EditMode::RenameFolder(id), &name, 0);
        self.invalidate_chrome();
    }

    pub fn create_folder_for_tab(&mut self, tab_idx: usize) {
        let Some(ruang) = self.tabs.get(tab_idx).map(|t| t.ruang) else {
            return;
        };
        if self.zen_mode {
            self.sidebar_open = true;
            self.set_zen_mode(false);
        } else if !self.sidebar_open {
            self.sidebar_open = true;
            self.zen_peek = false;
            self.sync_peek();
        }
        let id = self.next_folder_id;
        self.next_folder_id += 1;
        let count = self.folders.iter().filter(|f| f.ruang == ruang).count();
        let name = format!("Folder {}", count + 1);
        self.folders.push(store::TabFolder {
            id,
            ruang,
            name: name.clone(),
            color: 0,
            collapsed: false,
            icon: 0,
        });
        if let Some(t) = self.tabs.get_mut(tab_idx) {
            t.pinned = false;
            t.folder_id = id;
        }
        self.dirty = true;
        self.start_edit(EditMode::RenameFolder(id), &name, 0);
        self.invalidate_chrome();
    }

    pub fn assign_tab_to_folder(&mut self, tab_idx: usize, folder_id: usize) {
        let Some(t) = self.tabs.get_mut(tab_idx) else {
            return;
        };
        if folder_id != 0 {
            t.pinned = false;
        }
        t.folder_id = folder_id;
        if folder_id != 0 {
            if let Some(f) = self.folders.iter_mut().find(|f| f.id == folder_id) {
                f.collapsed = false;
            }
        }
        self.dirty = true;
        self.invalidate_chrome();
    }

    pub fn rename_folder(&mut self, folder_id: usize, name: &str) {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return;
        }
        if let Some(f) = self.folders.iter_mut().find(|f| f.id == folder_id) {
            f.name = trimmed.to_string();
            self.dirty = true;
            self.invalidate_chrome();
        }
    }

    pub fn set_folder_color(&mut self, folder_id: usize, color: u8) {
        if let Some(f) = self.folders.iter_mut().find(|f| f.id == folder_id) {
            f.color = color.min(5);
            self.dirty = true;
            self.invalidate_chrome();
        }
    }

    pub fn set_folder_icon(&mut self, folder_id: usize, icon: u8) {
        if let Some(f) = self.folders.iter_mut().find(|f| f.id == folder_id) {
            f.icon = icon.min(19);
            self.dirty = true;
            self.invalidate_chrome();
        }
    }

    pub fn start_rename_folder(&mut self, folder_id: usize) {
        if self.zen_mode {
            self.sidebar_open = true;
            self.set_zen_mode(false);
        } else if !self.sidebar_open {
            self.sidebar_open = true;
            self.zen_peek = false;
            self.sync_peek();
        }
        if let Some(name) = self
            .folders
            .iter()
            .find(|f| f.id == folder_id)
            .map(|f| f.name.clone())
        {
            self.start_edit(EditMode::RenameFolder(folder_id), &name, 0);
        }
    }

    pub fn new_tab_in_folder_home(&mut self, folder_id: usize) {
        let home = self.home_url();
        self.new_tab_in_folder(&home, Origin::Manual, 0, folder_id, true);
    }

    pub fn sleep_folder_tabs(&mut self, folder_id: usize) {
        let targets: Vec<usize> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                *i != self.active
                    && t.folder_id == folder_id
                    && t.state == TabState::Awake
                    && t.view.is_some()
            })
            .map(|(i, _)| i)
            .collect();
        let count = targets.len();
        for idx in targets {
            self.sleep_tab(idx);
        }
        if count > 0 {
            let msg = if self.language.is_en() {
                format!("Slept {count} tab(s) in folder")
            } else {
                format!("{count} tab folder ditidurkan (Hemat RAM)")
            };
            self.toast(msg);
        } else {
            self.toast(
                self.tr(
                    "Tidak ada tab lain yang aktif di folder ini",
                    "No other active tabs in this folder",
                )
                .to_string(),
            );
        }
        self.invalidate_chrome();
    }

    pub fn toggle_mute_folder(&mut self, folder_id: usize) {
        let indices: Vec<usize> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, t)| t.folder_id == folder_id && !t.pinned)
            .map(|(i, _)| i)
            .collect();
        if indices.is_empty() {
            return;
        }
        let audio_indices: Vec<usize> = indices
            .iter()
            .copied()
            .filter(|&i| self.tabs[i].playing_audio || self.tabs[i].muted)
            .collect();
        let check = if audio_indices.is_empty() {
            &indices
        } else {
            &audio_indices
        };
        let all_muted = check.iter().all(|&i| self.tabs[i].muted);
        let new_muted = !all_muted;
        for i in indices {
            if let Some(t) = self.tabs.get_mut(i) {
                t.muted = new_muted;
                if let Some(view) = &t.view {
                    view.set_muted(new_muted);
                }
            }
        }
        self.dirty = true;
        self.invalidate_chrome();
    }

    pub fn close_folder_tabs(&mut self, folder_id: usize) {
        // Tutup dari indeks terbesar agar indeks lebih kecil tidak bergeser.
        let mut indices: Vec<usize> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, t)| t.folder_id == folder_id && !t.pinned)
            .map(|(i, _)| i)
            .collect();
        indices.sort_unstable_by(|a, b| b.cmp(a));
        for idx in indices {
            self.close_tab(idx);
        }
        self.folders.retain(|f| f.id != folder_id);
        self.dirty = true;
        self.invalidate_chrome();
    }

    pub fn move_folder_to_ruang(&mut self, folder_id: usize, target_ruang: usize) {
        if !self.ruangs.iter().any(|r| r.id == target_ruang) {
            return;
        }
        let Some(old_ruang) = self
            .folders
            .iter()
            .find(|f| f.id == folder_id)
            .map(|f| f.ruang)
        else {
            return;
        };
        if old_ruang == target_ruang {
            return;
        }
        if let Some(f) = self.folders.iter_mut().find(|f| f.id == folder_id) {
            f.ruang = target_ruang;
        }
        let mut active_moved = false;
        let mut split_cleared = false;
        for (i, t) in self.tabs.iter_mut().enumerate() {
            if t.folder_id == folder_id && t.ruang == old_ruang {
                if self.split_tab_id == Some(t.id) {
                    self.split_tab_id = None;
                    self.split_dragging = false;
                    split_cleared = true;
                }
                if let Some(view) = t.view.take() {
                    view.close();
                }
                t.state = TabState::Discarded;
                t.ruang = target_ruang;
                if i == self.active {
                    active_moved = true;
                }
            }
        }
        if active_moved {
            self.switch_ruang(target_ruang);
        } else if split_cleared {
            self.layout_children();
        }
        self.dirty = true;
        self.invalidate_chrome();
    }

    /// Kelompokkan tab tidak terkelompok di ruang aktif yang berbagi domain sama (>= 2 tab)
    /// ke dalam folder masing-masing bernama domainnya.
    pub fn auto_group_tabs_by_domain(&mut self) {
        use std::collections::BTreeMap;
        let is_peek = self.peek_shown && !self.sidebar_open;
        let before = self.snapshot_tab_tops(is_peek);

        let mut by_host: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, t) in self.tabs.iter().enumerate() {
            if t.ruang != self.active_ruang || t.pinned || t.burn || t.folder_id != 0 {
                continue;
            }
            if let Some(h) = settings::host_of(&t.url) {
                let clean = h.strip_prefix("www.").unwrap_or(&h).to_string();
                if !clean.is_empty() {
                    by_host.entry(clean).or_default().push(i);
                }
            }
        }

        let mut created = 0usize;
        let mut moved = 0usize;
        let mut next_col = (self.visible_folders().len() % 5) as u8 + 1;

        for (host, idxs) in by_host {
            let existing_fid = self
                .folders
                .iter()
                .find(|f| f.ruang == self.active_ruang && f.name.eq_ignore_ascii_case(&host))
                .map(|f| f.id);
            let fid = if let Some(eid) = existing_fid {
                eid
            } else if idxs.len() >= 2 {
                let id = self.next_folder_id;
                self.next_folder_id += 1;
                self.folders.push(store::TabFolder {
                    id,
                    ruang: self.active_ruang,
                    name: host,
                    color: next_col,
                    collapsed: false,
                    icon: 0,
                });
                next_col = if next_col >= 5 { 1 } else { next_col + 1 };
                created += 1;
                id
            } else {
                continue;
            };
            for idx in idxs {
                if let Some(t) = self.tabs.get_mut(idx) {
                    t.folder_id = fid;
                    moved += 1;
                }
            }
        }

        if moved > 0 {
            self.dirty = true;
            self.apply_tab_flip(&before, is_peek, None);
            let msg = if self.language.is_en() {
                if created > 0 {
                    format!("Grouped {moved} tabs into {created} folder(s)")
                } else {
                    format!("Added {moved} tab(s) to matching domain folders")
                }
            } else if created > 0 {
                format!("{moved} tab dirapikan ke {created} folder domain")
            } else {
                format!("{moved} tab dimasukkan ke folder domain yang cocok")
            };
            self.toast(msg);
            self.invalidate_chrome();
        } else {
            self.toast(
                self.tr(
                    "Belum ada ≥2 tab berdomain sama untuk dikelompokkan",
                    "Need ≥2 ungrouped tabs from the same domain",
                )
                .to_string(),
            );
        }
    }

    pub fn delete_folder(&mut self, folder_id: usize) {
        // Jangan pernah tutup tab anggota; cukup keluarkan ke luar folder.
        for t in &mut self.tabs {
            if t.folder_id == folder_id {
                t.folder_id = 0;
            }
        }
        self.folders.retain(|f| f.id != folder_id);
        self.dirty = true;
        self.invalidate_chrome();
    }

    fn show_folder_context_menu(&mut self, folder_id: usize, client_x: i32, client_y: i32) {
        let Some(folder_ruang) = self
            .folders
            .iter()
            .find(|f| f.id == folder_id)
            .map(|f| f.ruang)
        else {
            return;
        };
        let has_audio = self.tabs.iter().any(|t| {
            t.ruang == folder_ruang
                && !t.pinned
                && t.folder_id == folder_id
                && (t.playing_audio || t.muted)
        });
        let other_ruangs = self
            .ruangs
            .iter()
            .filter(|r| r.id != folder_ruang)
            .count()
            .min(4);
        let mut h_log = 446i32;
        if has_audio {
            h_log += 30;
        }
        if other_ruangs > 0 {
            h_log += 28 + (other_ruangs as i32 * 30);
        }
        let pop_w = self.scale(242);
        let pop_h = self.scale(h_log.min(580));
        let mut pt = POINT {
            x: client_x,
            y: client_y,
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        let html = crate::panel_ui::render_folder_menu_html(self, folder_id);
        self.popover_mode = 3;
        self.show_themed_popover(pt, pop_w, pop_h, &html);
    }

    /// Geser posisi tab `from` ke indeks `to` (drag-and-drop sidebar)
    /// tanpa merusak `self.active`. Hanya mengizinkan geser dalam grup pin yang sama.
    fn reorder_tab(&mut self, from: usize, to: usize) -> bool {
        if from == to || from >= self.tabs.len() || to >= self.tabs.len() {
            return false;
        }
        if self.tabs[from].ruang != self.tabs[to].ruang
            || self.tabs[from].pinned != self.tabs[to].pinned
        {
            return false;
        }
        let active_id = self.tabs.get(self.active).map(|t| t.id);
        let target_folder = self.tabs[to].folder_id;
        let mut tab = self.tabs.remove(from);
        if !tab.pinned {
            tab.folder_id = target_folder;
        }
        self.tabs.insert(to, tab);
        if let Some(aid) = active_id {
            if let Some(pos) = self.tabs.iter().position(|t| t.id == aid) {
                self.active = pos;
            }
        }
        self.dirty = true;
        true
    }

    /// Menu klik kanan pada satu tab — memakai kartu popover modern sinkron tema.
    fn show_tab_context_menu(&mut self, index: usize, client_x: i32, client_y: i32) {
        if index >= self.tabs.len() {
            return;
        }
        let cur_ruang = self.tabs[index].ruang;
        let extra_ruangs = self.ruangs.iter().filter(|r| r.id != cur_ruang).count() as i32;
        let extra_folders = self
            .folders
            .iter()
            .filter(|f| f.ruang == cur_ruang && f.id != self.tabs[index].folder_id)
            .count() as i32
            + if self.tabs[index].folder_id != 0 {
                1
            } else {
                0
            }
            + 1;
        let pop_w = self.scale(236);
        let pop_h = self
            .scale(
                352 + extra_folders * 30
                    + if extra_ruangs > 0 {
                        11 + extra_ruangs * 32
                    } else {
                        0
                    },
            )
            .min(self.scale(560));
        let mut pt = POINT {
            x: client_x,
            y: client_y,
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        let html = crate::panel_ui::render_tab_menu_html(self, index);
        self.popover_mode = 3;
        self.show_themed_popover(pt, pop_w, pop_h, &html);
    }

    pub(super) fn show_bug_report_popover(&mut self, incident: Option<String>) {
        let is_auto = incident.is_some();
        let ram_mb = self.ram_bytes.map(|b| b / (1024 * 1024)).unwrap_or(0);
        let ctx = crate::bug_report::DiagContext {
            version: env!("CARGO_PKG_VERSION"),
            dpi: self.dpi,
            theme: theme::THEMES[self.theme.min(theme::THEMES.len() - 1)].name,
            tab_count: self.tabs.len(),
            ram_mb,
            incident,
        };
        let diag = crate::bug_report::build_diagnostic_text(&ctx);
        let url = crate::bug_report::build_github_issue_url(&ctx);
        self.pending_bug_diag = Some(format!("{diag}\n__URL__\n{url}"));
        self.pending_bug_incident = is_auto;
        let pop_w = self.scale(348);
        let pop_h = self.scale(292);
        let mut pt = POINT {
            x: (self.client_w - pop_w - self.scale(16)).max(self.scale(8)),
            y: (self.client_h - pop_h - self.scale(16)).max(self.scale(8)),
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        let html = crate::panel_ui::render_bug_report_popover_html(self, is_auto, &diag);
        self.popover_mode = 7;
        self.show_themed_popover(pt, pop_w, pop_h, &html);
    }

    pub(super) fn open_bug_report_github(&mut self) {
        let url = self
            .pending_bug_diag
            .as_deref()
            .and_then(|s| s.split_once("\n__URL__\n").map(|(_, u)| u.to_string()));
        if let Some(u) = url {
            self.new_tab(&u, Origin::Manual, 0);
        } else {
            let ctx = crate::bug_report::DiagContext {
                version: env!("CARGO_PKG_VERSION"),
                dpi: self.dpi,
                theme: theme::THEMES[self.theme.min(theme::THEMES.len() - 1)].name,
                tab_count: self.tabs.len(),
                ram_mb: self.ram_bytes.map(|b| b / (1024 * 1024)).unwrap_or(0),
                incident: None,
            };
            let u = crate::bug_report::build_github_issue_url(&ctx);
            self.new_tab(&u, Origin::Manual, 0);
        }
        self.pending_bug_diag = None;
        self.pending_bug_incident = false;
    }

    pub(super) fn copy_bug_report_diag(&mut self) {
        if let Some(diag) = self
            .pending_bug_diag
            .as_deref()
            .map(|s| s.split_once("\n__URL__\n").map(|(d, _)| d).unwrap_or(s))
        {
            self.clipboard_set(diag);
            self.toast(
                self.tr("Diagnostik disalin", "Diagnostics copied")
                    .to_string(),
            );
        }
    }

    /// Menu cepat dari tombol titik tiga (`...`) di header sidebar — kartu popover modern sinkron tema.
    fn show_quick_menu(&mut self) {
        let lay = ui::layout(self);
        let anchor = lay.ruang_button;
        let pop_w = self.scale(244);
        let pop_h = self.scale(588);
        let mut pt = POINT {
            x: anchor.left,
            y: anchor.bottom + self.scale(4),
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        let html = crate::panel_ui::render_quick_menu_html(self);
        self.popover_mode = 2;
        self.show_themed_popover(pt, pop_w, pop_h, &html);
    }

    /// Popover kartu Ekstensi modern sinkron tema Launara.
    fn show_extensions_menu(&mut self) {
        if self.popover_mode == 1 {
            if let Some(h) = self.ext_popover_hwnd {
                if unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(h).as_bool() }
                {
                    self.hide_extensions_popover();
                    return;
                }
            }
        }
        let lay = ui::layout(self);
        let anchor = lay.ext_button;
        if anchor.right <= anchor.left {
            self.show_panel(PanelTab::Ekstensi);
            return;
        }
        let pop_w = self.scale(320);
        let item_count = self.extensions.len().clamp(1, 7) as i32;
        let pop_h = self.scale(164 + item_count * 48).min(self.scale(480));
        let mut pt = if self.sidebar_open {
            POINT {
                x: anchor.right + self.scale(6),
                y: anchor.top,
            }
        } else {
            POINT {
                x: anchor.right - pop_w,
                y: anchor.bottom + self.scale(6),
            }
        };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
        }
        let html = crate::panel_ui::render_ext_popover_html(self);
        self.popover_mode = 1;
        self.show_themed_popover(pt, pop_w, pop_h, &html);
    }

    /// Tampilkan kartu popover WebView2 borderless rounded sinkron tema di koordinat layar `pt`.
    fn show_themed_popover(&mut self, pt: POINT, pop_w: i32, pop_h: i32, html: &str) {
        self.close_suggestions();
        self.hide_tooltip();
        if self.ruang_menu_open {
            self.ruang_menu_open = false;
            self.sync_popup();
        }
        let Some(env) = self.ensure_env() else {
            return;
        };
        let mut wr = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.hwnd, &mut wr);
        }
        let px =
            pt.x.clamp(wr.left + 8, (wr.right - pop_w - 8).max(wr.left + 8));
        let py =
            pt.y.clamp(wr.top + 8, (wr.bottom - pop_h - 8).max(wr.top + 8));

        let pop_hwnd = match self.ext_popover_hwnd {
            Some(h) => h,
            None => {
                let instance = unsafe {
                    GetModuleHandleW(None)
                        .map(|h| HINSTANCE(h.0))
                        .unwrap_or_default()
                };
                let Ok(h) = (unsafe {
                    CreateWindowExW(
                        windows::Win32::UI::WindowsAndMessaging::WS_EX_TOOLWINDOW
                            | windows::Win32::UI::WindowsAndMessaging::WS_EX_TOPMOST,
                        w!("LaunaraExtPopover"),
                        w!(""),
                        WS_POPUP | WS_CLIPCHILDREN,
                        px,
                        py,
                        pop_w,
                        pop_h,
                        Some(self.hwnd),
                        None,
                        Some(instance),
                        None,
                    )
                }) else {
                    return;
                };
                unsafe {
                    let corner: i32 = DWMWCP_ROUND.0;
                    let _ = DwmSetWindowAttribute(
                        h,
                        DWMWA_WINDOW_CORNER_PREFERENCE,
                        &corner as *const i32 as *const core::ffi::c_void,
                        std::mem::size_of::<i32>() as u32,
                    );
                }
                self.ext_popover_hwnd = Some(h);
                h
            }
        };

        if self.ext_popover_view.is_none() {
            if let Ok(pv) = webview::create_panel_view_with_target(&env, pop_hwnd, self.hwnd) {
                self.ext_popover_view = Some(pv);
            } else {
                return;
            }
        }

        let c = self.active_colors();
        if let Some(ref pv) = self.ext_popover_view {
            pv.set_default_bg(c.bar);
            pv.set_html(html);
            pv.set_bounds(RECT {
                left: 0,
                top: 0,
                right: pop_w,
                bottom: pop_h,
            });
            pv.set_visible(true);
        }
        unsafe {
            let _ = SetWindowPos(
                pop_hwnd,
                Some(windows::Win32::UI::WindowsAndMessaging::HWND_TOPMOST),
                px,
                py,
                pop_w,
                pop_h,
                windows::Win32::UI::WindowsAndMessaging::SWP_SHOWWINDOW,
            );
            let _ = SetForegroundWindow(pop_hwnd);
        }
    }

    fn hide_extensions_popover(&mut self) {
        self.popover_mode = 0;
        if let Some(h) = self.ext_popover_hwnd {
            unsafe {
                let _ = ShowWindow(h, SW_HIDE);
            }
        }
    }

    pub(super) fn is_link_peek_in_cooldown(&self) -> bool {
        self.link_peek_closed_at
            .map(|t| t.elapsed() < Duration::from_millis(500))
            .unwrap_or(false)
    }

    pub(super) fn invalidate_link_peek(&self) {
        if let Some(h) = self.link_peek_hwnd {
            unsafe {
                let _ = InvalidateRect(Some(h), None, false);
            }
        }
    }

    pub(super) fn link_peek_effective_url(&self) -> String {
        if !self.link_peek_meta.final_url.is_empty()
            && webview::is_peekable_url(&self.link_peek_meta.final_url)
        {
            self.link_peek_meta.final_url.clone()
        } else {
            self.link_peek_url.clone()
        }
    }

    pub(super) fn link_peek_copy_url(&self) -> String {
        if !self.link_peek_meta.canonical_url.is_empty()
            && webview::is_peekable_url(&self.link_peek_meta.canonical_url)
        {
            self.link_peek_meta.canonical_url.clone()
        } else {
            self.link_peek_effective_url()
        }
    }

    pub(super) fn link_peek_context(&self) -> ui::link_peek_view::PeekContext {
        let eff = self.link_peek_effective_url();
        let norm = |u: &str| u.trim_end_matches('/').to_ascii_lowercase();
        let eff_n = norm(&eff);
        let orig_n = norm(&self.link_peek_url);
        let dup_tab_idx = self.tabs.iter().position(|t| {
            let tn = norm(&t.url);
            !tn.is_empty() && (tn == eff_n || tn == orig_n)
        });
        let is_bookmarked = self.bookmarks.iter().any(|b| {
            let bn = norm(&b.url);
            bn == eff_n || bn == orig_n
        });
        let copied_feedback = self
            .link_peek_copied_until
            .map(|until| Instant::now() < until)
            .unwrap_or(false);
        ui::link_peek_view::PeekContext {
            dup_tab_idx,
            is_bookmarked,
            pinned: self.link_peek_pinned,
            copied_feedback,
            read_scroll: self.link_peek_read_scroll,
        }
    }

    fn monitor_work_rect_for(&self, pt: POINT) -> RECT {
        let mut wr = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.hwnd, &mut wr);
            let hmon = windows::Win32::Graphics::Gdi::MonitorFromPoint(
                pt,
                windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST,
            );
            let mut mi = windows::Win32::Graphics::Gdi::MONITORINFO {
                cbSize: std::mem::size_of::<windows::Win32::Graphics::Gdi::MONITORINFO>() as u32,
                ..Default::default()
            };
            if windows::Win32::Graphics::Gdi::GetMonitorInfoW(hmon, &mut mi).as_bool() {
                return mi.rcWork;
            }
        }
        wr
    }

    fn resize_link_peek_card(&self) {
        let Some(h) = self.link_peek_hwnd else {
            return;
        };
        let (peek_w, peek_h) = ui::link_peek_view::card_size(
            self.dpi,
            self.link_peek_meta.preview_img.is_some(),
            self.link_peek_expanded,
        );
        let mut pr = RECT::default();
        unsafe {
            if GetWindowRect(h, &mut pr).is_ok() {
                let work = self.monitor_work_rect_for(POINT {
                    x: pr.left,
                    y: pr.top,
                });
                let pad = self.scale(10);
                let max_x = (work.right - peek_w - pad).max(work.left + pad);
                let max_y = (work.bottom - peek_h - pad).max(work.top + pad);
                let px = pr.left.clamp(work.left + pad, max_x);
                let py = pr.top.clamp(work.top + pad, max_y);
                let _ = SetWindowPos(
                    h,
                    Some(windows::Win32::UI::WindowsAndMessaging::HWND_TOPMOST),
                    px,
                    py,
                    peek_w,
                    peek_h,
                    windows::Win32::UI::WindowsAndMessaging::SWP_NOACTIVATE,
                );
            }
        }
    }

    pub(super) fn toggle_link_peek_reader(&mut self) {
        if self.link_peek_hwnd.is_none() || self.link_peek_meta.reader_text.trim().is_empty() {
            return;
        }
        self.link_peek_expanded = !self.link_peek_expanded;
        self.link_peek_read_scroll = 0;
        // Cegah kartu langsung tertutup ketika ukuran menyusut menjauh dari kursor.
        self.link_peek_entered = false;
        self.link_peek_grace_until = Some(Instant::now() + Duration::from_millis(450));
        self.resize_link_peek_card();
        self.invalidate_link_peek();
    }

    pub(super) fn open_link_peek(&mut self, url: &str, initial_title: &str) {
        if !webview::is_peekable_url(url) {
            return;
        }
        let clean = self.apply_privacy(url);
        if !webview::is_peekable_url(&clean) {
            return;
        }
        self.close_link_peek();

        let active_is_burn = self.tabs.get(self.active).map(|t| t.burn).unwrap_or(false);
        let allow_cache = !self.is_private && !active_is_burn;
        // Cek cache LRU 64 URL (TTL 10 menit; nonaktif di InPrivate & Burn Tab).
        let cached = if allow_cache {
            let ttl = Duration::from_secs(600);
            self.link_peek_cache.retain(|(_, ts, _)| ts.elapsed() < ttl);
            if let Some(pos) = self
                .link_peek_cache
                .iter()
                .position(|(u, _, _)| u == &clean)
            {
                let entry = self.link_peek_cache.remove(pos);
                let meta = entry.2.clone();
                self.link_peek_cache
                    .push((entry.0, Instant::now(), entry.2));
                Some(meta)
            } else {
                None
            }
        } else {
            None
        };

        let has_img = cached
            .as_ref()
            .and_then(|m| m.preview_img.as_ref())
            .is_some();
        let (peek_w, peek_h) = ui::link_peek_view::card_size(self.dpi, has_img, false);
        let mut cur = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut cur);
        }
        let work = self.monitor_work_rect_for(cur);
        let pad = self.scale(10);
        let off_x = self.scale(10);
        let off_y = self.scale(14);
        let max_x = (work.right - peek_w - pad).max(work.left + pad);
        let max_y = (work.bottom - peek_h - pad).max(work.top + pad);
        // Cek flip kiri SEBELUM clamp agar tepi kanan benar-benar melipat ke kiri kursor.
        let px = if cur.x + off_x + peek_w > work.right - pad {
            (cur.x - peek_w - off_x).clamp(work.left + pad, max_x)
        } else {
            (cur.x + off_x).clamp(work.left + pad, max_x)
        };
        let py = if cur.y + off_y + peek_h > work.bottom - pad {
            (cur.y - peek_h - self.scale(10)).clamp(work.top + pad, max_y)
        } else {
            (cur.y + off_y).clamp(work.top + pad, max_y)
        };

        let instance = unsafe {
            GetModuleHandleW(None)
                .map(|h| HINSTANCE(h.0))
                .unwrap_or_default()
        };
        let Ok(h) = (unsafe {
            CreateWindowExW(
                windows::Win32::UI::WindowsAndMessaging::WS_EX_TOOLWINDOW
                    | windows::Win32::UI::WindowsAndMessaging::WS_EX_TOPMOST
                    | windows::Win32::UI::WindowsAndMessaging::WS_EX_NOACTIVATE
                    | windows::Win32::UI::WindowsAndMessaging::WS_EX_LAYERED,
                w!("LaunaraLinkPeek"),
                w!(""),
                WS_POPUP | WS_CLIPCHILDREN,
                px,
                py,
                peek_w,
                peek_h,
                Some(self.hwnd),
                None,
                Some(instance),
                None,
            )
        }) else {
            return;
        };
        unsafe {
            SetWindowLongPtrW(h, GWLP_USERDATA, self as *mut App as isize);
            let corner: i32 = if theme::style(self.theme).dwm_square {
                DWMWCP_DONOTROUND.0
            } else {
                DWMWCP_ROUND.0
            };
            let _ = DwmSetWindowAttribute(
                h,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner as *const i32 as *const core::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
            let init_alpha = if self.reduced_motion { 255u8 } else { 28u8 };
            let _ = windows::Win32::UI::WindowsAndMessaging::SetLayeredWindowAttributes(
                h,
                colorref(0),
                init_alpha,
                windows::Win32::UI::WindowsAndMessaging::LWA_ALPHA,
            );
        }

        self.link_peek_seq = self.link_peek_seq.wrapping_add(1);
        let seq = self.link_peek_seq;
        ui::link_peek_view::set_active_peek_seq(seq);
        self.link_peek_url = clean.clone();
        self.link_peek_expanded = false;
        self.link_peek_pinned = false;
        self.link_peek_read_scroll = 0;
        self.link_peek_grace_until = None;
        self.link_peek_copied_until = None;
        self.link_peek_hover = ui::link_peek_view::PeekBtn::None;
        self.link_peek_origin = cur;
        self.link_peek_entered = false;
        self.link_peek_fade_start = if self.reduced_motion {
            None
        } else {
            Some(Instant::now())
        };
        self.link_peek_hwnd = Some(h);

        let need_fetch = if let Some(meta) = cached {
            self.link_peek_meta = meta;
            self.link_peek_loading = false;
            false
        } else {
            self.link_peek_meta = ui::link_peek_view::LinkMeta {
                final_url: clean.clone(),
                title: initial_title.trim().to_string(),
                security: ui::link_peek_view::classify_url_security(&clean),
                ..Default::default()
            };
            self.link_peek_loading = true;
            true
        };

        let tick_ms = if self.link_peek_fade_start.is_some() {
            16
        } else {
            80
        };
        unsafe {
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            let _ = InvalidateRect(Some(h), None, false);
            let _ = SetTimer(Some(self.hwnd), LINK_PEEK_LEAVE_TIMER_ID, tick_ms, None);
        }

        if need_fetch {
            if ui::link_peek_view::try_acquire_fetch_slot() {
                let target_hwnd_val = self.hwnd.0 as usize;
                let is_en = self.language.is_en();
                let block_trackers = self.block_trackers;
                std::thread::spawn(move || {
                    let _guard = ui::link_peek_view::FetchSlotGuard;
                    let meta =
                        ui::link_peek_view::fetch_link_meta(&clean, is_en, seq, block_trackers);
                    if let Ok(mut slot) = LINK_PEEK_META_RESULT.lock() {
                        if slot.as_ref().is_none_or(|(prev, _)| seq >= *prev) {
                            *slot = Some((seq, meta));
                        }
                    }
                    let hwnd = HWND(target_hwnd_val as *mut core::ffi::c_void);
                    webview::post_panel_message(hwnd, "peek:meta_ready".to_string());
                });
            } else {
                self.link_peek_loading = false;
                self.link_peek_meta.desc = self
                    .tr(
                        "Pratinjau sibuk — arahkan ulang sebentar lagi atau klik Buka Tab.",
                        "Preview busy — hover again shortly or click Open Tab.",
                    )
                    .to_string();
                unsafe {
                    let _ = InvalidateRect(Some(h), None, false);
                }
            }
        }
    }

    pub(super) fn apply_link_peek_meta(&mut self) {
        let Some((seq, mut meta)) = LINK_PEEK_META_RESULT.lock().ok().and_then(|mut s| s.take())
        else {
            return;
        };
        if seq != self.link_peek_seq {
            return;
        }
        if self.link_peek_hwnd.is_none() {
            return;
        }
        if meta.title.trim().is_empty() && !self.link_peek_meta.title.trim().is_empty() {
            meta.title = self.link_peek_meta.title.clone();
        }
        let had_img = self.link_peek_meta.preview_img.is_some();
        let has_img = meta.preview_img.is_some();
        self.link_peek_meta = meta.clone();
        self.link_peek_loading = false;

        let active_is_burn = self.tabs.get(self.active).map(|t| t.burn).unwrap_or(false);
        if !self.is_private && !active_is_burn && !self.link_peek_url.is_empty() {
            self.link_peek_cache
                .retain(|(u, _, _)| u != &self.link_peek_url);
            if self.link_peek_cache.len() >= 64 {
                self.link_peek_cache.remove(0);
            }
            self.link_peek_cache
                .push((self.link_peek_url.clone(), Instant::now(), meta));
            // Anggaran RAM ketat (<1.2 MB): hanya simpan `preview_img` pada 3 entri terbaru.
            let len = self.link_peek_cache.len();
            if len > 3 {
                for (_, _, m) in &mut self.link_peek_cache[..len - 3] {
                    m.preview_img = None;
                }
            }
        }

        if has_img != had_img {
            self.resize_link_peek_card();
        }
        self.invalidate_link_peek();
    }

    pub(super) fn close_link_peek(&mut self) {
        let had = self.link_peek_hwnd.is_some();
        self.link_peek_seq = self.link_peek_seq.wrapping_add(1);
        ui::link_peek_view::set_active_peek_seq(self.link_peek_seq);
        self.link_peek_loading = false;
        self.link_peek_expanded = false;
        self.link_peek_pinned = false;
        self.link_peek_read_scroll = 0;
        self.link_peek_entered = false;
        self.link_peek_fade_start = None;
        self.link_peek_grace_until = None;
        self.link_peek_copied_until = None;
        self.link_peek_meta.favicon = None;
        self.link_peek_meta.preview_img = None;
        unsafe {
            let _ = KillTimer(Some(self.hwnd), LINK_PEEK_LEAVE_TIMER_ID);
        }
        if let Some(h) = self.link_peek_hwnd.take() {
            unsafe {
                SetWindowLongPtrW(h, GWLP_USERDATA, 0);
                if windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(h)).as_bool() {
                    let _ = DestroyWindow(h);
                }
            }
        }
        self.link_peek_hover = ui::link_peek_view::PeekBtn::None;
        if had {
            self.link_peek_closed_at = Some(Instant::now());
        }
    }

    fn on_link_peek_leave_timer(&mut self) {
        let Some(h) = self.link_peek_hwnd else {
            unsafe {
                let _ = KillTimer(Some(self.hwnd), LINK_PEEK_LEAVE_TIMER_ID);
            }
            return;
        };
        if let Some(until) = self.link_peek_copied_until {
            if Instant::now() >= until {
                self.link_peek_copied_until = None;
                self.invalidate_link_peek();
            }
        }
        // Animasi fade-in halus (~120ms cubic ease-out), lalu turun ke 80ms hemat CPU.
        if let Some(start) = self.link_peek_fade_start {
            let t = (start.elapsed().as_secs_f32() / 0.12).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - t).powi(3);
            let alpha = (28.0 + 227.0 * ease).round() as u8;
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::SetLayeredWindowAttributes(
                    h,
                    colorref(0),
                    alpha,
                    windows::Win32::UI::WindowsAndMessaging::LWA_ALPHA,
                );
            }
            if t >= 1.0 {
                self.link_peek_fade_start = None;
                unsafe {
                    let _ = SetTimer(Some(self.hwnd), LINK_PEEK_LEAVE_TIMER_ID, 80, None);
                }
            }
        }
        if self.link_peek_pinned {
            return;
        }
        if self
            .link_peek_grace_until
            .is_some_and(|until| Instant::now() < until)
        {
            return;
        }
        let mut cur = POINT::default();
        let mut pr = RECT::default();
        unsafe {
            let fg = GetForegroundWindow();
            if fg != self.hwnd && fg != h {
                self.close_link_peek();
                return;
            }
            if GetCursorPos(&mut cur).is_err() || GetWindowRect(h, &mut pr).is_err() {
                self.close_link_peek();
                return;
            }
        }
        let in_popup = cur.x >= pr.left && cur.x < pr.right && cur.y >= pr.top && cur.y < pr.bottom;
        if in_popup {
            self.link_peek_entered = true;
            return;
        }
        if self.link_peek_entered {
            self.close_link_peek();
            return;
        }
        let grace = self.scale(26);
        let near_origin = (cur.x - self.link_peek_origin.x).abs() <= grace
            && (cur.y - self.link_peek_origin.y).abs() <= grace;
        let pad = self.scale(10);
        let bridge_l = pr.left.min(self.link_peek_origin.x) - pad;
        let bridge_r = pr.right.max(self.link_peek_origin.x) + pad;
        let bridge_t = pr.top.min(self.link_peek_origin.y) - pad;
        let bridge_b = pr.bottom.max(self.link_peek_origin.y) + pad;
        let in_bridge =
            cur.x >= bridge_l && cur.x <= bridge_r && cur.y >= bridge_t && cur.y <= bridge_b;
        if !near_origin && !in_bridge {
            self.close_link_peek();
        }
    }

    fn sync_link_peek_delay(&self) {
        webview::set_link_peek_delay_ms(self.link_peek_delay_ms);
        for tab in &self.tabs {
            if let Some(view) = &tab.view {
                view.update_link_peek_delay(self.link_peek_delay_ms);
            }
        }
    }

    fn refresh_ext_popover(&self) {
        if self.popover_mode != 1 {
            return;
        }
        let Some(h) = self.ext_popover_hwnd else {
            return;
        };
        if !unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(h).as_bool() } {
            return;
        }
        if let Some(ref pv) = self.ext_popover_view {
            let c = self.active_colors();
            pv.set_default_bg(c.bar);
            pv.set_html(&crate::panel_ui::render_ext_popover_html(self));
        }
    }

    fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.close_link_peek();
        self.cancel_sidebar_drag();
        let was_active = index == self.active;
        let mut tab = self.tabs.remove(index);
        let closed_id = tab.id;
        webview::reset_tab_blocked_count(closed_id);
        self.disarm_and_cleanup_zap_silent();
        let is_burn = tab.burn;
        if self.split_tab_id == Some(closed_id) {
            self.split_tab_id = None;
            self.split_dragging = false;
        }
        if self.html_fullscreen_tab == Some(closed_id) {
            self.html_fullscreen_tab = None;
            if self.html_fullscreen {
                self.html_fullscreen = false;
                self.apply_fullscreen_window();
            }
        }
        // Jejak anak tidak putus: catatan tab tertutup masuk arsip (kecuali Burn Tab).
        let mut rec = tab.record();
        if let Some(view) = tab.view.take() {
            view.close();
        }
        if should_archive_closed_tab(is_burn) {
            rec.history.clear();
            self.arsip.push(rec);
        }
        if self.arsip.len() > store::ARSIP_MAKS {
            let excess = self.arsip.len() - store::ARSIP_MAKS;
            self.arsip.drain(..excess);
        }
        self.dirty = true;
        let visible = self.visible_tabs();
        if visible.is_empty() {
            // Tab terakhir ruang ini ditutup: buka tab awal baru.
            self.split_tab_id = None;
            self.split_dragging = false;
            self.new_tab(&self.home_url(), Origin::Manual, 0);
            return;
        }
        if was_active || self.active >= self.tabs.len() {
            // Bila panel kiri Split View ditutup sementara panel kanan masih ada,
            // promosikan panel kanan menjadi tab tunggal penuh tanpa menyisakan split basi.
            if let Some(sidx) = self
                .split_tab_id
                .and_then(|sid| self.tabs.iter().position(|t| t.id == sid))
                .filter(|i| visible.contains(i))
            {
                self.active = sidx;
                self.split_tab_id = None;
                self.split_dragging = false;
            } else {
                // Pilih tab terlihat terdekat dari posisi lama.
                self.active = visible
                    .iter()
                    .min_by_key(|&&i| (i as i32 - index as i32).abs())
                    .copied()
                    .unwrap_or(visible[0]);
            }
        } else if index < self.active {
            self.active -= 1;
        }
        if let Some(t) = self.tabs.get(self.active) {
            let (ruang, id) = (t.ruang, t.id);
            self.last_tab_per_ruang.insert(ruang, id);
        }
        self.sync_active();
    }

    fn switch_tab(&mut self, index: usize) {
        if index < self.tabs.len() && index != self.active {
            self.close_link_peek();
            if self.html_fullscreen && self.html_fullscreen_tab != Some(self.tabs[index].id) {
                self.exit_all_fullscreen();
            }
            self.disarm_and_cleanup_zap_silent();
            if self.edit_mode == EditMode::Purpose {
                self.end_edit();
            }
            // Zoom sementara (keyboard/mouse) kembali ke bawaan Pengaturan saat pindah tab.
            let prev_idx = self.active;
            self.reset_tab_zoom_to_default(prev_idx);
            if let Some(prev) = self.tabs.get_mut(prev_idx) {
                prev.last_active = Instant::now();
            }
            // Lompat ke tab ruang lain (dari panel Jejak) sekalian
            // memindahkan ruang aktif, tab ruang lama ditidurkan.
            if self.tabs[index].ruang != self.active_ruang {
                self.sleep_ruang(self.active_ruang);
                self.active_ruang = self.tabs[index].ruang;
                self.dirty = true;
            }
            if self.split_index() == Some(index) {
                self.split_tab_id = Some(self.tabs[prev_idx].id);
            }
            self.active = index;
            self.reset_tab_zoom_to_default(index);
            let (ruang, id) = (self.tabs[index].ruang, self.tabs[index].id);
            self.last_tab_per_ruang.insert(ruang, id);
            self.sync_active();
        }
    }

    /// Tidurkan semua tab hidup di satu ruang (pindah ruang).
    fn sleep_ruang(&mut self, ruang: usize) {
        for i in 0..self.tabs.len() {
            // Tab whitelist tidak ditidurkan walau pindah ruang;
            // view-nya hanya disembunyikan layout.
            if self.tabs[i].ruang == ruang
                && self.tabs[i].state == TabState::Awake
                && !settings::is_whitelisted(&self.awake, &self.tabs[i].url)
            {
                // sleep_tab menolak tab aktif; saat pindah ruang tab
                // aktif lama memang harus ikut tidur, jadi tangani
                // langsung di sini.
                let tab = &mut self.tabs[i];
                if let Some(view) = &tab.view {
                    view.set_visible(false);
                    if view.try_suspend(self.hwnd, tab.id) {
                        tab.state = TabState::Sleeping;
                    } else {
                        view.set_low_memory(true);
                        tab.state = TabState::LowMemory;
                    }
                } else {
                    tab.state = TabState::Sleeping;
                }
                tab.slept_at = Some(Instant::now());
                tab.last_active = Instant::now();
            }
        }
    }

    /// Pindah ke ruang lain: tab ruang lama tidur, tab ruang tujuan
    /// ditampilkan (dibuatkan tab awal bila ruang masih kosong).
    fn switch_ruang(&mut self, ruang: usize) {
        if ruang == self.active_ruang || !self.ruangs.iter().any(|r| r.id == ruang) {
            return;
        }
        self.cancel_sidebar_drag();
        self.disarm_and_cleanup_zap_silent();
        if self.edit_mode != EditMode::Address {
            self.end_edit();
        }
        if let Some(prev) = self.tabs.get_mut(self.active) {
            prev.last_active = Instant::now();
        }
        self.sleep_ruang(self.active_ruang);
        self.active_ruang = ruang;
        self.ruang_menu_open = false;
        self.confirm_delete_ruang = None;
        self.dirty = true;
        let visible = self.visible_tabs();
        if visible.is_empty() {
            self.new_tab(&self.home_url(), Origin::Manual, 0);
            return;
        }
        let remembered = self.last_tab_per_ruang.get(&ruang).copied();
        self.active = remembered
            .and_then(|id| self.tabs.iter().position(|t| t.id == id))
            .filter(|i| visible.contains(i))
            .unwrap_or(visible[0]);
        self.sync_active();
    }

    fn rename_ruang(&mut self, id: usize, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        if let Some(r) = self.ruangs.iter_mut().find(|r| r.id == id) {
            r.name = name.to_string();
            self.dirty = true;
        }
    }

    fn add_ruang(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let id = self.next_ruang_id;
        self.next_ruang_id += 1;
        self.ruangs.push(Ruang {
            id,
            name: name.to_string(),
        });
        self.dirty = true;
        self.switch_ruang(id);
    }

    /// Hapus ruang beserta tabnya. Ruang terakhir tidak bisa dihapus.
    /// Catatan tab ruang itu ikut dihapus (maksud pengguna menghapus
    /// ruang); anak di ruang lain tetap memegang cuplikan induknya.
    fn delete_ruang(&mut self, ruang: usize) {
        if self.ruangs.len() <= 1 {
            return;
        }
        if self.edit_mode != EditMode::Address {
            self.end_edit();
        }
        let was_active = ruang == self.active_ruang;
        let mut i = 0;
        while i < self.tabs.len() {
            if self.tabs[i].ruang == ruang {
                let tab = self.tabs.remove(i);
                if self.split_tab_id == Some(tab.id) {
                    self.split_tab_id = None;
                    self.split_dragging = false;
                }
                if self.html_fullscreen_tab == Some(tab.id) {
                    self.html_fullscreen_tab = None;
                    self.html_fullscreen = false;
                }
                if let Some(view) = tab.view {
                    view.close();
                }
            } else {
                i += 1;
            }
        }
        self.ruangs.retain(|r| r.id != ruang);
        self.folders.retain(|f| f.ruang != ruang);
        self.kapsuls.retain(|k| k.ruang != ruang);
        self.klaims.retain(|k| k.ruang != ruang);
        self.pantaus.retain(|p| p.ruang != ruang);
        // Prompt ruang itu ikut terhapus, konsisten kapsul AI
        // ruang itu yang sudah ikut lewat kapsuls di atas.
        self.prompts.retain(|pr| pr.ruang != ruang);
        if let Some(sel) = self.selected_prompt {
            if !self.prompts.iter().any(|pr| pr.id == sel) {
                self.selected_prompt = None;
            }
        }
        self.last_tab_per_ruang.remove(&ruang);
        self.confirm_delete_ruang = None;
        self.dirty = true;
        if was_active {
            self.active_ruang = self.ruangs[0].id;
            let visible = self.visible_tabs();
            if visible.is_empty() {
                self.new_tab(&self.home_url(), Origin::Manual, 0);
                return;
            }
            self.active = visible[0];
        } else {
            // Indeks aktif bisa bergeser; pastikan menunjuk tab ruang aktif.
            let visible = self.visible_tabs();
            if !visible.contains(&self.active) {
                self.active = visible.first().copied().unwrap_or(0);
            }
        }
        self.sync_active();
    }

    /// Bangunkan tab bila beku/hemat, tanpa reload paksa: Resume
    /// WebView2 mengembalikan halaman persis seperti ditinggalkan.
    /// Tab pulihan sesi belum punya controller; buat sekarang.
    fn wake_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        if self.tabs[index].view.is_none() {
            self.create_view(index);
        } else if self.tabs[index].state != TabState::Awake {
            if let Some(view) = &self.tabs[index].view {
                view.resume();
            }
            self.tabs[index].state = TabState::Awake;
            self.tabs[index].slept_at = None;
        }
        self.tabs[index].last_active = Instant::now();
    }

    /// True bila tab tidak boleh ditidurkan atau di-discard (aktif, split,
    /// sedang memutar audio/musik, pinned, masuk whitelist, atau sedang unduh).
    pub(super) fn is_tab_sleep_protected(&self, index: usize) -> bool {
        let Some(tab) = self.tabs.get(index) else {
            return true;
        };
        let is_visible_pane = index == self.active || self.split_index() == Some(index);
        let playing_audio = tab.playing_audio
            || tab
                .view
                .as_ref()
                .map(|v| v.is_playing_audio())
                .unwrap_or(false);
        let whitelisted = settings::is_whitelisted(&self.awake, &tab.url);
        let downloading = webview::has_unpaused_downloads();
        hemat::is_sleep_protected(
            is_visible_pane,
            playing_audio,
            tab.pinned,
            whitelisted,
            downloading,
        )
    }

    /// Tidurkan satu tab nonaktif. TrySuspend adalah mekanisme
    /// sleeping tabs WebView2; bila ditolak (callback
    /// EVENT_SLEEP_FAIL, mis. audio berjalan) tab jatuh ke level
    /// memori LOW, bukan dipaksa beku.
    fn sleep_tab(&mut self, index: usize) {
        if self.is_tab_sleep_protected(index) {
            return;
        }
        let tab = &mut self.tabs[index];
        if tab.state != TabState::Awake {
            return;
        }
        tab.slept_at = Some(Instant::now());
        let Some(view) = &tab.view else { return };
        // Syarat TrySuspend: controller tidak terlihat. Tab nonaktif
        // memang sudah disembunyikan layout_children; tegaskan lagi.
        view.set_visible(false);
        if view.try_suspend(self.hwnd, tab.id) {
            // Optimistis: callback kegagalan akan mengoreksi ke
            // LowMemory. Tanpa ini UI terasa tidak merespons klik.
            tab.state = TabState::Sleeping;
        } else {
            view.set_low_memory(true);
            tab.state = TabState::LowMemory;
            tab.slept_at = None;
        }
    }

    /// Tombol "Tidurkan tab lain": bekukan semua tab nonaktif yang
    /// masih hidup, lalu ukur ulang RAM beberapa detik kemudian
    /// untuk laporan hemat yang terukur, bukan klaim.
    fn sleep_others(&mut self) {
        let before = hemat::measure::total_working_set();
        let mut slept = 0;
        for i in self.visible_tabs() {
            if self.tabs[i].state == TabState::Awake && !self.is_tab_sleep_protected(i) {
                self.sleep_tab(i);
                slept += 1;
            }
        }
        if slept == 0 {
            self.savings = Some((
                "Tidak ada tab lain untuk ditidurkan".to_string(),
                Instant::now() + Duration::from_secs(6),
            ));
        } else if let Some(before) = before {
            self.pending_savings = Some((before, Instant::now() + Duration::from_secs(4)));
        }
        self.invalidate_chrome();
    }

    /// Denyut berkala 2 detik: perbarui meter RAM, tidurkan tab idle
    /// bila Mode Hemat aktif, dan selesaikan laporan hemat tertunda.
    fn on_timer(&mut self) {
        let data_dir = launara_data_dir();
        if let Some(freeze) = crate::bug_report::take_freeze_recovered(data_dir.as_deref()) {
            crate::bug_report::record_breadcrumb("ui_freeze_recovered");
            self.show_bug_report_popover(Some(freeze));
        }
        if webview::has_active_downloads() {
            webview::poll_active_downloads();
            self.on_download_events();
        }
        let mut changed = false;
        let mut ram_changed = false;
        let mut tab_state_changed = false;
        let prev_bd = self.ram_breakdown;
        if let Some(total) = self.measure_ram() {
            if self.ram_bytes != Some(total) || self.ram_breakdown != prev_bd {
                self.ram_bytes = Some(total);
                changed = true;
                ram_changed = true;
            }
            // Batas RAM otomatis: tidurkan 1 tab bangun terlama saat RAM melewati ambang.
            if hemat::exceeds_mem_limit(self.hemat_enabled, self.mem_limit_mb, total) {
                let oldest = (0..self.tabs.len())
                    .filter(|&i| {
                        self.tabs[i].state == TabState::Awake && !self.is_tab_sleep_protected(i)
                    })
                    .min_by_key(|&i| self.tabs[i].last_active);
                if let Some(idx) = oldest {
                    if let Some(view) = self.tabs.get(idx).and_then(|t| t.view.as_ref()) {
                        view.collect_garbage();
                    }
                    self.sleep_tab(idx);
                    changed = true;
                    tab_state_changed = true;
                }
            }
        }
        let now = Instant::now();
        self.music_check_smart_auto_pause();
        self.music_check_sleep_timer();
        self.music_check_idle_sleep();
        self.on_pet_tick_1s();
        for i in 0..self.tabs.len() {
            let protected = self.is_tab_sleep_protected(i);
            let idle_secs = now.duration_since(self.tabs[i].last_active).as_secs();
            if hemat::should_sleep(
                self.hemat_enabled,
                self.idle_minutes,
                protected,
                false,
                self.tabs[i].state,
                idle_secs,
            ) {
                self.sleep_tab(i);
                changed = true;
                tab_state_changed = true;
            }
            // Discard: hanya tab yang sudah benar-benar Sleeping (bukan Awake/LowMemory)
            // dan tidak dilindungi melewati ambang ditutup controller-nya penuh.
            let slept_secs = self.tabs[i]
                .slept_at
                .map(|t| now.duration_since(t).as_secs());
            if self.tabs[i].state == TabState::Sleeping
                && self.tabs[i].view.is_some()
                && settings::should_discard(self.discard_minutes, protected, false, slept_secs)
            {
                self.discard_tab(i);
                changed = true;
                tab_state_changed = true;
            }
        }
        if let Some((before, due)) = self.pending_savings {
            if now >= due {
                self.pending_savings = None;
                let procs = self
                    .env
                    .as_ref()
                    .map(webview::process_infos)
                    .unwrap_or_default();
                let _ = hemat::measure::trim_working_sets(&procs);
                if let Some(after) = self.measure_ram() {
                    self.ram_bytes = Some(after);
                    ram_changed = true;
                    self.savings = Some((
                        hemat::savings_text(before, after),
                        now + Duration::from_secs(15),
                    ));
                    changed = true;
                }
            }
        }
        if let Some((_, until)) = &self.savings {
            if now >= *until {
                self.savings = None;
                changed = true;
            }
        }
        if now >= self.next_pantau_check {
            self.next_pantau_check = now + Duration::from_secs(30 * 60);
            if !self.pantaus.is_empty() {
                self.queue_pantau_checks();
            }
        }
        if self.dirty {
            self.dirty = false;
            self.save_data();
        }
        if changed {
            self.invalidate_chrome();
        }
        if self.panel_open && self.panel_tab == PanelTab::Hemat {
            if tab_state_changed {
                self.refresh_panel_ui();
            } else if ram_changed {
                self.sync_hemat_panel_ram();
            }
        }
    }

    /// Setelah tab aktif berubah: bangunkan bila tidur, tampilkan
    /// view-nya, samakan address bar.
    /// Indeks tab kanan Split View bila aktif di Ruang saat ini.
    pub fn split_index(&self) -> Option<usize> {
        let sid = self.split_tab_id?;
        let idx = self.tabs.iter().position(|t| t.id == sid)?;
        if idx != self.active && self.tabs[idx].ruang == self.active_ruang {
            Some(idx)
        } else {
            None
        }
    }

    /// Buka atau tutup Split View (2 tab berdampingan kiri-kanan).
    pub fn toggle_split_view(&mut self) {
        if self.split_index().is_some() {
            self.close_split_view();
            return;
        }
        let vis = self.visible_tabs();
        let candidate = vis
            .iter()
            .copied()
            .find(|&i| i > self.active)
            .or_else(|| vis.iter().copied().find(|&i| i != self.active));
        let target = match candidate {
            Some(i) => i,
            None => {
                // Hanya ada 1 tab: buat tab baru untuk panel kanan, pertahankan tab aktif di kiri.
                let old_active = self.active;
                let home = self.home_url();
                self.new_tab(&home, Origin::Manual, 0);
                let new_idx = self.active;
                self.active = old_active;
                if let Some(t) = self.tabs.get(self.active) {
                    let (ruang, id, left_url) = (t.ruang, t.id, t.url.clone());
                    self.last_tab_per_ruang.insert(ruang, id);
                    self.set_address_text(if left_url == crate::home_page::HOME_URL {
                        ""
                    } else {
                        &left_url
                    });
                }
                new_idx
            }
        };
        self.open_tab_in_split(target);
    }

    /// Pasangkan tab `index` sebagai panel kanan Split View (atau tutup bila sudah menjadi panel kanan).
    pub fn open_tab_in_split(&mut self, index: usize) {
        if index >= self.tabs.len() || index == self.active {
            return;
        }
        if self.split_index() == Some(index) {
            self.close_split_view();
            return;
        }
        if self.tabs[index].ruang != self.active_ruang {
            self.switch_ruang(self.tabs[index].ruang);
        }
        self.wake_tab(index);
        self.split_tab_id = Some(self.tabs[index].id);
        self.layout_children();
        self.invalidate();
    }

    /// Tukar posisi panel kiri & kanan Split View.
    pub fn swap_split_panes(&mut self) {
        if let Some(sidx) = self.split_index() {
            let old_active_id = self.tabs[self.active].id;
            self.active = sidx;
            self.split_tab_id = Some(old_active_id);
            self.sync_active();
        }
    }

    /// Tutup Split View dan kembalikan tampilan tab tunggal penuh.
    pub fn close_split_view(&mut self) {
        if self.split_tab_id.is_some() {
            self.split_tab_id = None;
            self.split_dragging = false;
            self.layout_children();
            self.invalidate();
        }
    }

    fn sync_active(&mut self) {
        self.wake_tab(self.active);
        if let Some(sidx) = self.split_index() {
            self.wake_tab(sidx);
        }
        let url = self
            .tabs
            .get(self.active)
            .map(|t| t.url.clone())
            .unwrap_or_default();
        self.set_address_text(if url == crate::home_page::HOME_URL {
            ""
        } else {
            &url
        });
        self.layout_children();
        if theme::is_adaptive(self.theme) {
            self.refresh_edit_brush();
            self.apply_dwm();
            self.pet_sync_and_paint();
        }
        self.invalidate();
    }

    fn navigate_active(&mut self, url: &str) {
        let is_home = url == crate::home_page::HOME_URL;
        let is_music = url == crate::music::MUSIC_URL;
        let url_owned = if is_home || is_music {
            url.to_string()
        } else {
            self.apply_privacy(url)
        };
        let url = &url_owned;
        let home_html = if is_home {
            Some(self.render_home_html())
        } else if is_music {
            self.music_ensure_home_loaded();
            Some(crate::music::ui_html::render_music_html(self, true))
        } else {
            None
        };
        if let Some(tab) = self.tabs.get_mut(self.active) {
            let prev_host = crate::settings::host_of(&tab.url);
            let next_host = crate::settings::host_of(url);
            if is_home || is_music || prev_host != next_host {
                tab.site_color = None;
            }
            tab.url = url.to_string();
            tab.showing_error = false;
            webview::set_music_tab(tab.id, is_music);
            if is_home {
                tab.title = "Launara".to_string();
            } else if is_music {
                tab.title = "Launara Music".to_string();
            }
            if let Some(view) = &tab.view {
                if let Some(html) = home_html {
                    view.navigate_to_string(&html);
                } else {
                    view.navigate(url);
                }
            }
        }
        self.dirty = true;
        self.set_address_text(if is_home { "" } else { url });
        self.invalidate();
    }

    /// Muat ulang tab aktif:
    /// - Untuk `launara://home`, render ulang HTML beranda sinkron tema/statistik terkini.
    /// - Bila WebView2 sedang menampilkan halaman error sintetis (`data:`/`about:blank`)
    ///   sementara `tab.url` adalah URL asli yang gagal, navigasi ulang ke `tab.url`.
    /// - Selain itu panggil `view.reload()`.
    pub(super) fn reload_active(&mut self) {
        let Some((url, was_error)) = self
            .tabs
            .get(self.active)
            .map(|t| (t.url.clone(), t.showing_error))
        else {
            return;
        };
        if let Some(tab) = self.tabs.get_mut(self.active) {
            tab.showing_error = false;
        }
        if url == crate::home_page::HOME_URL {
            let html = self.render_home_html();
            if let Some(view) = self.active_view() {
                view.navigate_to_string(&html);
            }
            return;
        }
        if url == crate::music::MUSIC_URL {
            let html = crate::music::ui_html::render_music_html(self, true);
            if let Some(view) = self.active_view() {
                view.navigate_to_string(&html);
            }
            return;
        }
        if let Some(view) = self.active_view() {
            let src = view.source().unwrap_or_default();
            if should_preserve_tab_url_on_source_change(&url, &src, was_error) && !url.is_empty() {
                view.navigate(&url);
            } else {
                view.reload();
            }
        }
    }

    /// Enter di address bar: tab yang masih segar (belum ada riwayat)
    /// mencatat asal lahirnya dari pencarian/alamat yang diketik.
    /// Bila `ctrl_enter` true, kata tunggal otomatis dibungkus `https://www.<kata>.com`.
    fn address_enter(&mut self, ctrl_enter: bool) {
        if !ctrl_enter {
            if let Some(sel) = self.suggestion_sel {
                if let Some(item) = self.suggestions.get(sel).cloned() {
                    self.close_suggestions();
                    self.navigate_active(&item.url);
                    return;
                }
            }
        }
        self.close_suggestions();
        let text = self.address_text();
        let (url, is_search) = if ctrl_enter {
            if let Some(com) = expand_ctrl_enter_url(&text) {
                (com, false)
            } else {
                settings::resolve_address(&text, self.search)
            }
        } else {
            settings::resolve_address(&text, self.search)
        };
        if let Some(tab) = self.tabs.get_mut(self.active) {
            if tab.history.is_empty() && tab.origin == Origin::Manual {
                tab.origin = if is_search {
                    Origin::Pencarian
                } else {
                    Origin::Alamat
                };
            }
        }
        self.navigate_active(&url);
    }

    /// Apakah URL tab aktif sudah ada di bookmark pengguna.
    pub fn active_bookmarked(&self) -> bool {
        match self.tabs.get(self.active) {
            Some(tab) => self.bookmarks.iter().any(|b| b.url == tab.url),
            None => false,
        }
    }

    /// Tombol bintang / Ctrl+D: tambah halaman tab aktif ke bookmark.
    /// Umpan balik singkat tampil menggantikan meter RAM sesaat.
    fn add_current_bookmark(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let (title, url) = (tab.title.clone(), tab.url.clone());
        let en = self.language.is_en();
        let teks = if url.is_empty() || url == "about:blank" {
            if en {
                "This page cannot be bookmarked"
            } else {
                "Halaman ini tidak bisa di-bookmark"
            }
        } else if store::add_bookmark(&mut self.bookmarks, &title, &url) {
            self.dirty = true;
            if en {
                "Bookmark added"
            } else {
                "Bookmark ditambahkan"
            }
        } else if en {
            "Already bookmarked"
        } else {
            "Sudah ada di bookmark"
        };
        self.savings = Some((teks.to_string(), Instant::now() + Duration::from_secs(6)));
        self.invalidate_chrome();
    }

    /// Hapus bookmark pengguna (klik kanan / × saat hover).
    fn delete_bookmark(&mut self, index: usize) {
        if store::remove_bookmark(&mut self.bookmarks, index) {
            self.dirty = true;
            self.hover = Hit::None;
            self.savings = Some((
                if self.language.is_en() {
                    "Bookmark removed".to_string()
                } else {
                    "Bookmark dihapus".to_string()
                },
                Instant::now() + Duration::from_secs(6),
            ));
            self.invalidate_chrome();
        }
    }

    /// Halaman Beranda Speed Dial internal (`launara://home`).
    pub fn home_url(&self) -> String {
        crate::home_page::HOME_URL.to_string()
    }

    /// Terapkan opsi privasi URL (tracker/HTTPS) pada navigasi yang
    /// dimulai pengguna.
    fn apply_privacy(&self, url: &str) -> String {
        let cfg = self.current_config();
        settings::apply_url_privacy(&cfg, url)
    }

    fn current_config(&self) -> settings::Config {
        settings::Config {
            theme: self.theme,
            default_zoom: self.default_zoom,
            hemat: self.hemat_enabled,
            idle_minutes: self.idle_minutes,
            discard_minutes: self.discard_minutes,
            mem_limit_mb: self.mem_limit_mb,
            ram_cache: self.ram_cache,
            no_gpu: self.no_gpu,
            force_dark: self.force_dark,
            download_ask_path: self.download_ask_path,
            download_dir: self.download_dir.clone(),
            win_x: self.win_x,
            win_y: self.win_y,
            win_w: self.win_w,
            win_h: self.win_h,
            win_max: self.win_max,
            search: self.search,
            startup_restore: self.startup_restore,
            show_bookmarks: self.show_bookmarks,
            show_meter: self.show_meter,
            force_https: self.force_https,
            strip_trackers: self.strip_trackers,
            block_trackers: self.block_trackers,
            doh_enabled: self.doh_enabled,
            password_autosave: self.password_autosave,
            clear_on_exit: self.clear_on_exit,
            auto_update_check: self.auto_update_check,
            block_autoplay: self.block_autoplay,
            language: self.language,
            ai_service: self.ai_service,
            ai_custom_url: self.ai_custom_url.clone(),
            link_peek_delay_ms: self.link_peek_delay_ms,
            pet_enabled: self.pet.enabled,
            pet_calm_mode: self.pet.calm_mode,
        }
    }

    pub(super) fn save_adblock_rules(&self) {
        if self.is_private {
            return;
        }
        let Some(dir) = launara_data_dir() else {
            return;
        };
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("adblock_rules.txt");
        let tmp = path.with_extension("txt.tmp");
        let data = settings::render_adblock_rules(&self.adblock_rules);
        if std::fs::write(&tmp, data).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }

    pub(super) fn start_element_picker(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        if !self.block_trackers {
            self.toast(
                self.tr(
                    "Aktifkan pemblokir iklan dulu untuk Zap Mode",
                    "Enable ad blocker first to use Zap Mode",
                )
                .to_string(),
            );
            return;
        }
        if !tab.url.starts_with("http") || settings::is_whitelisted(&self.adblock_allow, &tab.url) {
            self.toast(
                self.tr(
                    "Zap Mode hanya aktif pada situs http(s) yang diblokir",
                    "Zap Mode only works on non-whitelisted http(s) sites",
                )
                .to_string(),
            );
            return;
        }
        let Some(host) = settings::host_of(&tab.url) else {
            return;
        };
        let Some(view) = tab.view.as_ref() else {
            return;
        };
        webview::arm_zap_picker(tab.id, host);
        view.run_script_fire_and_forget(webview::ELEMENT_PICKER_JS);
        view.focus();
        self.toast(
            self.tr(
                "Mode Zap aktif — klik elemen untuk sembunyikan (Esc batal)",
                "Zap Mode active — click an element to hide (Esc to cancel)",
            )
            .to_string(),
        );
    }

    fn disarm_and_cleanup_zap_silent(&self) {
        let Some(tid) = webview::disarm_zap_picker() else {
            return;
        };
        if let Some(view) = self
            .tabs
            .iter()
            .find(|t| t.id == tid)
            .and_then(|t| t.view.as_ref())
        {
            view.run_script_fire_and_forget(
                "if(window.__launaraZapCleanup){window.__launaraZapCleanup();}",
            );
        }
    }

    pub(super) fn cancel_element_picker(&mut self) {
        self.disarm_and_cleanup_zap_silent();
        self.toast(
            self.tr("Mode Zap dibatalkan", "Zap Mode canceled")
                .to_string(),
        );
    }

    fn sync_tracker_blocker(&self) {
        webview::set_tracker_blocker(self.block_trackers, self.adblock_allow.clone());
        if !self.block_trackers {
            self.disarm_and_cleanup_zap_silent();
        }
        let yt_js = webview::build_yt_doc_start_js(self.block_trackers, &self.adblock_allow);
        for tab in &self.tabs {
            if let Some(view) = &tab.view {
                view.sync_yt_doc_script(yt_js.clone());
            }
        }
    }

    fn sync_privacy_settings(&self) {
        webview::set_privacy_flags(
            self.force_https,
            self.strip_trackers,
            self.password_autosave,
        );
        for tab in &self.tabs {
            if let Some(view) = &tab.view {
                view.apply_privacy_settings(self.block_trackers, self.password_autosave);
            }
        }
        if let Some(view) = &self.ai_view {
            view.apply_privacy_settings(self.block_trackers, self.password_autosave);
        }
    }

    /// 1-klik pengecualian blokir pelacak untuk domain tab aktif (atasi popup anti-adblock) + reload.
    fn toggle_adblock_allow_current(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let Some(domain) = settings::host_of(&tab.url) else {
            return;
        };
        let paused = store::toggle_awake(&mut self.adblock_allow, &domain);
        self.sync_tracker_blocker();
        self.dirty = true;
        if let Some(view) = &self.tabs[self.active].view {
            view.reload();
        }
        self.toast(if paused {
            format!(
                "{} {domain}",
                self.tr("Blokir pelacak nonaktif di", "Tracker blocker paused on")
            )
        } else {
            format!(
                "{} {domain}",
                self.tr(
                    "Blokir pelacak aktif lagi di",
                    "Tracker blocker re-enabled on"
                )
            )
        });
        self.invalidate_chrome();
    }

    /// Domain tab aktif dilindungi whitelist anti-tidur?
    pub fn active_whitelisted(&self) -> bool {
        match self.tabs.get(self.active) {
            Some(tab) => settings::is_whitelisted(&self.awake, &tab.url),
            None => false,
        }
    }

    /// Toggle cepat whitelist untuk domain tab aktif (panel Jejak).
    fn toggle_awake_current(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let Some(domain) = settings::host_of(&tab.url) else {
            self.savings = Some((
                "Halaman ini tidak punya domain".to_string(),
                Instant::now() + Duration::from_secs(6),
            ));
            self.invalidate_chrome();
            return;
        };
        let aktif = store::toggle_awake(&mut self.awake, &domain);
        self.dirty = true;
        self.savings = Some((
            if aktif {
                format!("{domain} tidak akan ditidurkan")
            } else {
                format!("{domain} boleh ditidurkan lagi")
            },
            Instant::now() + Duration::from_secs(6),
        ));
        self.invalidate();
    }

    /// Tambah domain dari isian Pengaturan ke whitelist.
    fn add_awake_domain(&mut self, input: &str) {
        match settings::normalize_domain(input) {
            Some(domain) => {
                if store::add_awake(&mut self.awake, &domain) {
                    self.dirty = true;
                    self.savings = Some((
                        format!("{domain} tidak akan ditidurkan"),
                        Instant::now() + Duration::from_secs(6),
                    ));
                } else {
                    self.savings = Some((
                        format!("{domain} sudah di daftar"),
                        Instant::now() + Duration::from_secs(6),
                    ));
                }
            }
            None => {
                self.savings = Some((
                    "Domain tidak dikenali".to_string(),
                    Instant::now() + Duration::from_secs(6),
                ));
            }
        }
        self.invalidate();
    }

    /// Discard satu tab tidur: tutup controller penuh, view menjadi
    /// None seperti tab pulihan sesi. Klik tab memuat ulang URL
    /// terakhir lewat jalur wake_tab/create_view yang sama.
    fn discard_tab(&mut self, index: usize) {
        if self.is_tab_sleep_protected(index) {
            return;
        }
        let tab = &mut self.tabs[index];
        if let Some(view) = tab.view.take() {
            view.close();
        }
        tab.state = TabState::Discarded;
        tab.slept_at = None;
    }

    /// Hapus data browsing tersimpan (Pengaturan > Privasi, klik
    /// kedua): bookmark, whitelist, arsip jejak, riwayat dan tujuan
    /// semua tab, data sesi lama yang dipertahankan, serta cookie
    /// profil WebView2. Tab dan ruang yang sedang terbuka tetap
    /// terbuka; yang dihapus catatan tersimpannya.
    fn clear_browsing_data(&mut self) {
        self.close_link_peek();
        self.link_peek_cache.clear();
        self.pet.clear_all_clipboard();
        self.pet.ai_reply.clear();
        self.pet_save_if_dirty();
        self.refresh_pet_popover_if_open();
        if self.edit_mode != EditMode::Address {
            self.cancel_edit_state();
        }
        self.bookmarks.clear();
        self.global_history.clear();
        self.awake.clear();
        self.adblock_allow.clear();
        self.adblock_rules.clear();
        if !self.is_private {
            if let Some(dir) = launara_data_dir() {
                let _ = std::fs::remove_file(dir.join("adblock_rules.txt"));
            }
        }
        self.kapsuls.clear();
        self.klaims.clear();
        self.pantaus.clear();
        self.izins.clear();
        // Prompt dan kapsul AI ikut terhapus (kapsul AI ada di
        // kapsuls); panel AI ditutup karena sesinya ikut dihapus.
        self.prompts.clear();
        self.selected_prompt = None;
        self.selected_klaim = None;
        self.pending_permission = None;
        webview::deny_all_pending_permissions();
        self.sync_permission_decisions();
        self.sync_tracker_blocker();
        self.arsip.clear();
        self.preserved = None;
        for tab in &mut self.tabs {
            tab.history.clear();
            tab.purpose.clear();
            tab.parent = 0;
            tab.parent_url.clear();
            tab.parent_title.clear();
        }
        // Bersihkan seluruh data browsing (cookie, cache, localStorage) untuk
        // setiap Ruang yang punya tab hidup; Ruang yang sedang tidur/discard
        // ditandai di `pending_clear_ruangs` agar langsung dibersihkan saat bangun.
        let mut cleared_ruangs = std::collections::HashSet::new();
        let mut cleared_any = false;
        for tab in &self.tabs {
            if cleared_ruangs.contains(&tab.ruang) {
                continue;
            }
            if let Some(view) = &tab.view {
                if view.clear_browsing_data_all() {
                    cleared_ruangs.insert(tab.ruang);
                    cleared_any = true;
                }
            }
        }
        if let Some(view) = &self.ai_view {
            if view.clear_browsing_data_all() {
                cleared_any = true;
            }
        }
        self.pending_clear_ruangs.clear();
        for r in &self.ruangs {
            if !cleared_ruangs.contains(&r.id) {
                self.pending_clear_ruangs.insert(r.id);
            }
        }
        self.close_ai_view();
        self.dirty = true;
        self.save_data();
        let en = self.language.is_en();
        self.savings = Some((
            if cleared_any {
                if en {
                    "Browsing data, cache & cookies cleared across all Spaces".to_string()
                } else {
                    "Data browsing, cache & cookie semua Ruang dihapus".to_string()
                }
            } else if en {
                "Browsing data cleared; WebView2 profiles will clear on open".to_string()
            } else {
                "Data browsing dihapus; profil WebView2 dibersihkan saat dibuka".to_string()
            },
            Instant::now() + Duration::from_secs(8),
        ));
        self.invalidate();
    }

    /// Buka folder data Launara di Explorer (Pengaturan > Data).
    fn open_data_folder(&self) {
        if let Some(path) = config_path() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
                let _ = std::process::Command::new("explorer").arg(dir).spawn();
            }
        }
    }

    /// Path folder data untuk ditampilkan di Pengaturan.
    pub fn data_dir_text(&self) -> String {
        match config_path().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
            Some(dir) => dir.display().to_string(),
            None => "%APPDATA%\\Launara".to_string(),
        }
    }

    /// Perbarui placeholder (`EM_SETCUEBANNER`) kontrol EDIT mengikuti bahasa & mode aktif.
    fn sync_address_cue_banner(&self) {
        let en = self.language.is_en();
        let text = match self.edit_mode {
            EditMode::Address => {
                if en {
                    "Search or enter URL..."
                } else {
                    "Cari atau ketik alamat..."
                }
            }
            EditMode::Purpose => {
                if en {
                    "Tab purpose..."
                } else {
                    "Tujuan tab..."
                }
            }
            EditMode::NewRuang | EditMode::RenameRuang(_) => {
                if en {
                    "Space name..."
                } else {
                    "Nama ruang..."
                }
            }
            EditMode::RenameFolder(_) => {
                if en {
                    "Folder name..."
                } else {
                    "Nama folder..."
                }
            }
            EditMode::AwakeDomain => {
                if en {
                    "Domain (e.g. web.whatsapp.com)"
                } else {
                    "Domain (mis. web.whatsapp.com)"
                }
            }
            EditMode::NewKlaim => {
                if en {
                    "Claim text..."
                } else {
                    "Tulis klaim..."
                }
            }
            EditMode::AiCustomUrl => "https://...",
            EditMode::Find => {
                if en {
                    "Find in page..."
                } else {
                    "Cari di halaman..."
                }
            }
            _ => {
                if en {
                    "Type here..."
                } else {
                    "Ketik di sini..."
                }
            }
        };
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            SendMessageW(
                self.edit,
                EM_SETCUEBANNER,
                Some(WPARAM(1)),
                Some(LPARAM(wide.as_ptr() as isize)),
            );
        }
    }

    pub(super) fn toggle_force_dark(&mut self) {
        self.force_dark = !self.force_dark;
        self.sync_webview_themes();
        self.save_config();
        if theme::is_adaptive(self.theme) {
            self.apply_dwm();
            self.refresh_edit_brush();
            if self.panel_open {
                self.refresh_panel_ui();
            }
            self.music_refresh_views();
            self.pet_sync_and_paint();
            unsafe {
                let _ = InvalidateRect(Some(self.content_host), None, false);
            }
        }
        self.invalidate();
    }

    fn set_theme(&mut self, index: usize) {
        self.theme = index.min(theme::THEMES.len() - 1);
        // Selama first-run pilihan belum disimpan; tombol Mulai
        // yang menulis config.txt pertama kali.
        if !self.firstrun_open {
            self.save_config();
        }
        // Warna latar EDIT mengikuti tema; brush lama dibuang.
        // Mode gelap DWM mengikuti luminansi bar tema baru.
        self.apply_dwm();
        self.refresh_edit_brush();
        if theme::is_adaptive(self.theme) {
            if let Some(view) = self.tabs.get(self.active).and_then(|t| t.view.as_ref()) {
                view.run_script_fire_and_forget(
                    "window.__launaraDetectSiteColor&&window.__launaraDetectSiteColor();",
                );
            }
        }
        self.sync_webview_themes();
        self.refresh_panel_ui();
        self.music_refresh_views();
        self.pet_sync_and_paint();
        self.invalidate();
    }

    /// Mulai menulis di kontrol EDIT baris tunggal untuk mode
    /// tertentu: pindahkan EDIT ke baris panel `entry` (atau
    /// isian Pengaturan), isi teks awal, fokuskan, pilih semua.
    fn start_edit(&mut self, mode: EditMode, initial: &str, entry: usize) {
        self.edit_mode = mode;
        self.sync_address_cue_banner();
        self.edit_entry = entry;
        self.layout_children();
        self.set_address_text(initial);
        unsafe {
            let _ = SetFocus(Some(self.edit));
            SendMessageW(self.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
        self.invalidate();
    }

    /// Mulai menulis di EDIT multiline (isi prompt / hasil AI /
    /// lihat versi read-only) di area panel.
    fn start_multi_edit(
        &mut self,
        mode: EditMode,
        initial: &str,
        readonly: bool,
        select_all: bool,
    ) {
        self.edit_mode = mode;
        self.layout_children();
        let wide: Vec<u16> = initial
            .replace("\r\n", "\n")
            .replace('\n', "\r\n")
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            let _ = SetWindowTextW(self.edit_multi, PCWSTR(wide.as_ptr()));
            SendMessageW(
                self.edit_multi,
                EM_SETREADONLY,
                Some(WPARAM(if readonly { 1 } else { 0 })),
                Some(LPARAM(0)),
            );
            let _ = SetFocus(Some(self.edit_multi));
            SendMessageW(
                self.edit_multi,
                EM_SETSEL,
                Some(WPARAM(0)),
                Some(LPARAM(if select_all { -1 } else { 0 })),
            );
        }
        self.invalidate();
    }

    /// Teks EDIT multiline saat ini, akhir baris dinormalisasi.
    fn multi_text(&self) -> String {
        unsafe {
            let len = GetWindowTextLengthW(self.edit_multi);
            if len <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; len as usize + 1];
            let copied = GetWindowTextW(self.edit_multi, &mut buf);
            String::from_utf16_lossy(&buf[..copied.max(0) as usize]).replace("\r\n", "\n")
        }
    }

    /// Selesai menulis (Enter/Esc/batal): kembali ke mode address
    /// bar tanpa menyimpan isian yang sedang berjalan.
    fn end_edit(&mut self) {
        self.cancel_edit_state();
        self.layout_children();
        unsafe {
            let _ = SetFocus(Some(self.hwnd));
        }
        self.invalidate();
    }

    fn on_click(&mut self, hit: Hit) {
        match hit {
            Hit::Tab(i) => self.switch_tab(i),
            Hit::CloseTab(i) => self.close_tab(i),
            Hit::MuteTab(i) => self.toggle_mute_tab(i),
            Hit::FolderHeader(fid) => self.toggle_folder(fid),
            Hit::FolderNewTab(fid) => self.new_tab_in_folder_home(fid),
            Hit::NewFolder => self.create_empty_folder(),
            Hit::AutoGroupDomain => self.auto_group_tabs_by_domain(),
            Hit::FindPrev => self.run_find(-1),
            Hit::FindNext => self.run_find(1),
            Hit::FindClose => self.close_find(),
            Hit::Suggestion(i) => {
                if let Some(item) = self.suggestions.get(i).cloned() {
                    self.close_suggestions();
                    self.navigate_active(&item.url);
                    unsafe {
                        let _ = SetFocus(Some(self.hwnd));
                    }
                }
            }
            Hit::NewTab => {
                let home = self.home_url();
                self.new_tab(&home, Origin::Manual, 0);
            }
            Hit::Back => {
                if let Some(tab) = self.tabs.get_mut(self.active) {
                    tab.showing_error = false;
                }
                if let Some(v) = self.active_view() {
                    v.go_back();
                }
            }
            Hit::Forward => {
                if let Some(tab) = self.tabs.get_mut(self.active) {
                    tab.showing_error = false;
                }
                if let Some(v) = self.active_view() {
                    v.go_forward();
                }
            }
            Hit::Reload => self.reload_active(),
            Hit::Home => {
                let home = self.home_url();
                self.navigate_active(&home);
            }
            // Bookmark membuka tab baru supaya asal-usulnya tercatat
            // di Jejak Tab, bukan menimpa tab yang sedang dibaca.
            Hit::Bookmark(i) => {
                if let Some(b) = self.bookmarks.get(i) {
                    let url = b.url.clone();
                    self.new_tab(&url, Origin::Bookmark, 0);
                }
            }
            Hit::BookmarkDelete(i) => self.delete_bookmark(i),
            Hit::BookmarkStar => self.add_current_bookmark(),
            Hit::ToggleSidebar => {
                crate::bug_report::record_breadcrumb("toggle_sidebar");
                self.sidebar_open = !self.sidebar_open;
                self.peek_require_leave = !self.sidebar_open;
                self.ruang_menu_open = false;
                self.sync_peek_timer();
                self.sync_peek();
                self.layout_children();
                self.pet_invalidate_ledges();
                self.pet_sync_and_paint();
                self.invalidate();
            }
            Hit::RailPanel(idx) => {
                let tab = PanelTab::ALL[idx.min(PanelTab::ALL.len() - 1)];
                self.settings_open = false;
                self.ruang_menu_open = false;
                let same = self.panel_open
                    && (self.panel_tab == tab
                        || (tab == PanelTab::Kapsul && self.panel_tab == PanelTab::Klaim)
                        || (tab == PanelTab::Ai && self.panel_tab == PanelTab::Prompt));
                if same {
                    self.hide_panel();
                } else {
                    self.show_panel(tab);
                    if tab == PanelTab::Musik {
                        self.music_ensure_home_loaded();
                    }
                }
            }
            Hit::MusicIsland => self.show_music_island_popover(),
            Hit::MusicIslandToggle => {
                self.music_toggle_play();
                let playing = self.pet_is_music_playing();
                self.pet
                    .sync_base_mood(playing, crate::pet::current_local_hour());
                self.pet_sync_and_paint();
            }
            Hit::PanelClose => self.hide_panel(),
            Hit::PanelAiSend => self.mulai_kirim_ke_ai(String::new()),
            Hit::PanelAiPrompt => self.show_panel(PanelTab::Prompt),
            Hit::PanelAiService => {
                let next = AiService::ALL[(self.ai_service.index() + 1) % AiService::ALL.len()];
                self.set_ai_service(next);
            }
            Hit::ThemeButton => {
                // Tombol Tema membuka/menutup Pengaturan langsung di tab Tampilan.
                self.ruang_menu_open = false;
                if self.settings_open && self.settings_tab == 0 {
                    self.settings_open = false;
                } else {
                    self.settings_open = true;
                    self.settings_tab = 0;
                    self.settings_scroll = 0;
                }
                self.layout_children();
                self.invalidate();
            }
            Hit::PantauButton => {
                if self.panel_open && self.panel_tab == PanelTab::Pantau {
                    self.hide_panel();
                } else {
                    self.show_panel(PanelTab::Pantau);
                }
            }
            Hit::Minimize => unsafe {
                let _ = ShowWindow(self.hwnd, SW_MINIMIZE);
            },
            Hit::Maximize => self.toggle_maximize(),
            Hit::CloseWindow => unsafe {
                let _ = PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            },
            Hit::PanelScrollbar | Hit::SettingsScrollbar => {}
            Hit::ThemeCard(i) => self.set_theme(i),
            Hit::SleepOthers => self.sleep_others(),
            Hit::Meter => {
                self.settings_open = false;
                self.ruang_menu_open = false;
                if self.panel_open && self.panel_tab == PanelTab::Hemat {
                    self.hide_panel();
                } else {
                    self.show_panel(PanelTab::Hemat);
                }
            }
            Hit::HematToggle => {
                self.hemat_enabled = !self.hemat_enabled;
                if !self.firstrun_open {
                    self.save_config();
                }
                self.invalidate();
            }
            Hit::IdleChoice(i) => {
                self.idle_minutes = hemat::IDLE_CHOICES[i];
                self.save_config();
                self.invalidate();
            }
            Hit::SettingsButton => {
                self.settings_open = !self.settings_open;
                self.ruang_menu_open = false;
                self.confirm_clear_data = false;
                if !self.settings_open
                    && matches!(
                        self.edit_mode,
                        EditMode::AwakeDomain | EditMode::AiCustomUrl
                    )
                {
                    self.end_edit();
                    return;
                }
                self.layout_children();
                self.invalidate();
            }
            Hit::SettingsPanel => {}
            Hit::SettingsTab(i) => {
                self.settings_tab = i.min(6);
                self.settings_scroll = 0;
                self.confirm_clear_data = false;
                if matches!(
                    self.edit_mode,
                    EditMode::AwakeDomain | EditMode::AiCustomUrl
                ) {
                    self.end_edit();
                }
                self.layout_children();
                self.invalidate();
            }
            Hit::SettingsClose => {
                self.settings_open = false;
                self.confirm_clear_data = false;
                if matches!(
                    self.edit_mode,
                    EditMode::AwakeDomain | EditMode::AiCustomUrl
                ) {
                    self.end_edit();
                    return;
                }
                self.layout_children();
                self.invalidate();
            }
            Hit::ToggleBookmarks => {
                self.show_bookmarks = !self.show_bookmarks;
                self.save_config();
                self.layout_children();
                self.invalidate();
            }
            Hit::ToggleMeter => {
                self.show_meter = !self.show_meter;
                self.save_config();
                self.invalidate_chrome();
            }
            Hit::ToggleFullScreen => {
                let next = !self.zen_mode;
                if next {
                    self.settings_open = false;
                }
                self.set_zen_mode(next);
            }
            Hit::ForceDarkToggle => {
                self.toggle_force_dark();
            }
            Hit::PetToggle => {
                self.pet.enabled = !self.pet.enabled;
                if !self.pet.enabled {
                    self.pet.menu_open = false;
                }
                if !self.is_private {
                    self.save_config();
                }
                self.pet_sync_and_paint();
                self.invalidate();
            }
            Hit::PetCalmToggle => {
                self.pet.calm_mode = !self.pet.calm_mode;
                self.pet.sync_base_mood(
                    self.pet_is_music_playing(),
                    crate::pet::current_local_hour(),
                );
                if !self.is_private {
                    self.save_config();
                }
                self.pet_sync_and_paint();
                self.invalidate();
            }
            Hit::PetSkinChoice(i) => {
                self.pet.data.skin = (i as u8).min(4);
                self.pet.dirty = true;
                self.pet.squash = -0.15;
                self.pet.spawn_particle('✦', 0.0, -34.0);
                self.pet_save_if_dirty();
                self.pet_sync_and_paint();
                self.invalidate();
            }
            Hit::ZoomChoice(i) => {
                let pct = settings::ZOOM_CHOICES[i.min(settings::ZOOM_CHOICES.len() - 1)];
                self.default_zoom = pct;
                self.save_config();
                let factor = self.default_zoom_factor();
                for tab in &mut self.tabs {
                    tab.zoom = factor;
                    if let Some(view) = &tab.view {
                        view.set_zoom(factor);
                    }
                }
                self.toast(format!("{} {pct}%", self.tr("Zoom bawaan", "Default zoom")));
                self.invalidate();
            }
            Hit::LinkPeekChoice(i) => {
                let ms = settings::LINK_PEEK_DELAY_CHOICES
                    [i.min(settings::LINK_PEEK_DELAY_CHOICES.len() - 1)];
                self.link_peek_delay_ms = ms;
                self.sync_link_peek_delay();
                self.save_config();
                let lbl = if ms == 0 {
                    self.tr("Intip Tautan dimatikan", "Link Peek disabled")
                        .to_string()
                } else {
                    format!("{} {ms} ms", self.tr("Intip Tautan:", "Link Peek:"))
                };
                self.toast(lbl);
                self.invalidate();
            }
            Hit::ShortcutRow(_) => {}
            Hit::SearchEngine(i) => {
                self.search = SearchEngine::ALL[i.min(SearchEngine::ALL.len() - 1)];
                if !self.firstrun_open {
                    self.save_config();
                }
                self.invalidate();
            }
            Hit::StartupRestore(restore) => {
                self.startup_restore = restore;
                self.save_config();
                self.invalidate();
            }
            Hit::DiscardChoice(i) => {
                self.discard_minutes = settings::DISCARD_CHOICES[i];
                self.save_config();
                self.invalidate();
            }
            Hit::MemLimitChoice(i) => {
                self.mem_limit_mb = settings::MEM_LIMIT_CHOICES[i];
                self.save_config();
                self.invalidate();
            }
            Hit::RamCacheToggle => {
                self.ram_cache = !self.ram_cache;
                self.save_config();
                self.toast(
                    self.tr(
                        "Berlaku setelah Launara dibuka ulang",
                        "Takes effect after restarting Launara",
                    )
                    .to_string(),
                );
                self.invalidate();
            }
            Hit::NoGpuToggle => {
                self.no_gpu = !self.no_gpu;
                self.save_config();
                self.toast(
                    self.tr(
                        "Berlaku setelah Launara dibuka ulang",
                        "Takes effect after restarting Launara",
                    )
                    .to_string(),
                );
                self.invalidate();
            }
            Hit::AwakeAdd => {
                if self.edit_mode != EditMode::AwakeDomain {
                    self.start_edit(EditMode::AwakeDomain, "", 0);
                }
            }
            Hit::AwakeDelete(i) => {
                if store::remove_awake(&mut self.awake, i) {
                    self.dirty = true;
                    self.hover = Hit::None;
                    self.invalidate();
                }
            }
            Hit::BlockTrackersToggle => {
                self.block_trackers = !self.block_trackers;
                self.sync_tracker_blocker();
                self.sync_privacy_settings();
                self.save_config();
                self.invalidate();
            }
            Hit::AdblockAllowDelete(i) => {
                if store::remove_awake(&mut self.adblock_allow, i) {
                    self.sync_tracker_blocker();
                    self.dirty = true;
                    self.hover = Hit::None;
                    self.refresh_panel_ui();
                    self.layout_children();
                    self.invalidate();
                }
            }
            Hit::AdblockStatsInfo | Hit::AdblockAllowEmpty | Hit::AdblockRulesEmpty => {}
            Hit::OpenExtensionsFromAdblock => {
                self.settings_open = false;
                self.show_panel(PanelTab::Ekstensi);
            }
            Hit::AdblockRuleDelete(i) => {
                if i < self.adblock_rules.len() {
                    self.adblock_rules.remove(i);
                    self.save_adblock_rules();
                    self.refresh_panel_ui();
                    self.hover = Hit::None;
                    self.toast(
                        self.tr(
                            "Aturan Zap dihapus (muat ulang tab untuk efek)",
                            "Zap rule removed (reload tab to apply)",
                        )
                        .to_string(),
                    );
                    self.layout_children();
                    self.invalidate();
                }
            }
            Hit::AdblockRulesClearAll => {
                if !self.adblock_rules.is_empty() {
                    self.adblock_rules.clear();
                    self.save_adblock_rules();
                    self.refresh_panel_ui();
                    self.hover = Hit::None;
                    self.toast(
                        self.tr(
                            "Semua aturan Zap dihapus (muat ulang tab untuk efek)",
                            "All Zap rules cleared (reload tab to apply)",
                        )
                        .to_string(),
                    );
                    self.layout_children();
                    self.invalidate();
                }
            }
            Hit::ForceHttpsToggle => {
                self.force_https = !self.force_https;
                self.sync_privacy_settings();
                self.save_config();
                self.invalidate();
            }
            Hit::StripTrackersToggle => {
                self.strip_trackers = !self.strip_trackers;
                self.sync_privacy_settings();
                self.save_config();
                self.invalidate();
            }
            Hit::DohToggle => {
                self.doh_enabled = !self.doh_enabled;
                if let Some(dir) = webview_data_dir() {
                    settings::sync_doh_local_state(&dir, self.doh_enabled);
                }
                self.save_config();
                self.invalidate();
            }
            Hit::PasswordAutosaveToggle => {
                self.password_autosave = !self.password_autosave;
                self.sync_privacy_settings();
                self.save_config();
                self.invalidate();
            }
            Hit::BlockAutoplayToggle => {
                self.block_autoplay = !self.block_autoplay;
                self.save_config();
                self.invalidate();
            }
            Hit::ClearOnExitToggle => {
                self.clear_on_exit = !self.clear_on_exit;
                self.save_config();
                self.invalidate();
            }
            Hit::ClearData => {
                if self.confirm_clear_data {
                    self.confirm_clear_data = false;
                    self.clear_browsing_data();
                } else {
                    self.confirm_clear_data = true;
                    self.invalidate();
                }
            }
            Hit::OpenDataFolder => self.open_data_folder(),
            Hit::ImportBookmarksEdgeChrome => self.import_bookmarks_edge_chrome(),
            Hit::ImportBookmarksHtml => self.import_bookmarks_html(),
            Hit::ExportBookmarksHtml => self.export_bookmarks_html(),
            Hit::ImportPasswordsCsv => self.import_passwords_csv(),
            Hit::DownloadAskToggle => {
                self.download_ask_path = !self.download_ask_path;
                webview::set_download_config(self.download_ask_path, self.download_dir.clone());
                self.save_config();
                self.invalidate();
            }
            Hit::DownloadDirChoose => self.choose_download_dir(),
            Hit::ExportMarkdown => self.export_notes_markdown(),
            Hit::OpenPrivateWindow => self.launch_private_window(),
            Hit::CheckUpdates => self.trigger_update_check(),
            Hit::AutoUpdateCheck => {
                self.auto_update_check = !self.auto_update_check;
                self.save_config();
                self.invalidate();
            }
            Hit::AiServiceChoice(i) => {
                let service = AiService::ALL[i.min(AiService::ALL.len() - 1)];
                self.set_ai_service(service);
            }
            Hit::AiCustomUrl => {
                if self.edit_mode != EditMode::AiCustomUrl {
                    let awal = self.ai_custom_url.clone();
                    self.start_edit(EditMode::AiCustomUrl, &awal, 0);
                }
            }
            Hit::OpenAiPanel => {
                self.settings_open = false;
                self.show_panel(PanelTab::Ai);
            }
            Hit::AiByokNote => {
                self.settings_open = false;
                self.show_panel(PanelTab::Byok);
            }
            Hit::LanguageChoice(en) => {
                self.language = if en {
                    Language::English
                } else {
                    Language::Indonesia
                };
                self.sync_address_cue_banner();
                webview::set_context_menu_en(en);
                self.sync_webview_themes();
                if !self.firstrun_open {
                    self.save_config();
                }
                self.invalidate();
            }
            Hit::FirstrunHemat => {
                self.hemat_enabled = !self.hemat_enabled;
                self.invalidate();
            }
            Hit::FirstrunStart => {
                self.firstrun_open = false;
                self.save_config();
                self.layout_children();
                self.pet_invalidate_ledges();
                self.pet_sync_and_paint();
                if self.visible_tabs().is_empty() {
                    let home = self.home_url();
                    self.new_tab(&home, Origin::Manual, 0);
                } else {
                    self.sync_active();
                }
            }
            Hit::Firstrun => {}
            Hit::RuangButton => {
                self.ruang_menu_open = false;
                self.show_quick_menu();
            }
            Hit::RuangItem(id) => {
                self.switch_ruang(id);
                self.pet_on_space_changed();
            }
            Hit::RuangNew => {
                if self.edit_mode != EditMode::NewRuang {
                    self.start_edit(EditMode::NewRuang, "", 0);
                }
            }
            Hit::RuangRename(id) => {
                let cur = self
                    .ruangs
                    .iter()
                    .find(|r| r.id == id)
                    .map(|r| r.name.clone())
                    .unwrap_or_default();
                self.confirm_delete_ruang = None;
                self.start_edit(EditMode::RenameRuang(id), &cur, 0);
            }
            Hit::RuangDelete(id) => {
                if self.confirm_delete_ruang == Some(id) {
                    self.delete_ruang(id);
                } else {
                    self.confirm_delete_ruang = Some(id);
                    self.toast(
                        self.tr(
                            "Klik × lagi untuk hapus ruang",
                            "Click × again to delete space",
                        )
                        .to_string(),
                    );
                    self.invalidate();
                }
            }
            Hit::RuangMenu => {}
            Hit::PanelButton => self.toggle_panel(),
            Hit::ExtButton => self.show_extensions_menu(),
            Hit::PinnedExt(i) => {
                if let Some((ext_id, _, _)) = ui::layout(self).pinned_exts.get(i).cloned() {
                    self.open_extension_page(&ext_id, false);
                }
            }
            Hit::PanelEntry(i) => {
                let entries = self.panel_entries();
                if let Some(entry) = entries.get(i) {
                    match &entry.action {
                        PanelAction::Purpose => {
                            let purpose = self
                                .tabs
                                .get(self.active)
                                .map(|t| t.purpose.clone())
                                .unwrap_or_default();
                            self.start_edit(EditMode::Purpose, &purpose, i);
                        }
                        PanelAction::SwitchTab(idx) => {
                            let idx = *idx;
                            self.switch_tab(idx);
                        }
                        PanelAction::OpenChild { url } => {
                            let url = url.clone();
                            let parent = self.tabs.get(self.active).map(|t| t.id).unwrap_or(0);
                            self.new_tab(&url, Origin::Jejak, parent);
                        }
                        PanelAction::ToggleAwake => self.toggle_awake_current(),
                        PanelAction::BuatKapsul => self.buat_kapsul(),
                        PanelAction::BukaKapsul(id) => {
                            let id = *id;
                            if let Some(k) = self.kapsuls.iter().find(|k| k.id == id) {
                                let (url, parent) = (k.url.clone(), k.tab_id);
                                if url.is_empty() || url == "about:blank" {
                                    self.toast(
                                        self.tr(
                                            "Kapsul AI ini tanpa sumber halaman",
                                            "This AI capsule has no page source",
                                        )
                                        .to_string(),
                                    );
                                } else {
                                    self.new_tab(&url, Origin::Kapsul, parent);
                                }
                            }
                        }
                        PanelAction::KlaimBaru => {
                            self.start_edit(EditMode::NewKlaim, "", i);
                        }
                        PanelAction::PilihKlaim(id) => {
                            let id = *id;
                            self.selected_klaim = if self.selected_klaim == Some(id) {
                                None
                            } else {
                                Some(id)
                            };
                            self.invalidate();
                        }
                        PanelAction::TautKapsul(kapsul_id) => {
                            let kapsul_id = *kapsul_id;
                            if let Some(sel) = self.selected_klaim {
                                if let Some(klaim) = self.klaims.iter_mut().find(|k| k.id == sel) {
                                    bukti::toggle_link(klaim, kapsul_id);
                                    self.dirty = true;
                                }
                            }
                            self.invalidate();
                        }
                        PanelAction::TogglePantau => self.toggle_pantau_current(),
                        PanelAction::BukaPantau(id) => {
                            let id = *id;
                            let target = self.pantaus.iter_mut().find(|p| p.id == id).map(|p| {
                                p.changed = false;
                                p.url.clone()
                            });
                            if let Some(url) = target {
                                self.dirty = true;
                                self.new_tab(&url, Origin::Pantau, 0);
                            }
                        }
                        PanelAction::CekPantau => {
                            self.queue_pantau_checks();
                            self.toast(
                                self.tr("Memeriksa pantauan...", "Checking watches...")
                                    .to_string(),
                            );
                        }
                        PanelAction::IzinIzinkan => self.resolve_pending_permission(true),
                        PanelAction::IzinTolak => self.resolve_pending_permission(false),
                        PanelAction::IzinBalik(i) => {
                            let i = *i;
                            if let Some(izin) = self.izins.get_mut(i) {
                                izin.allow = !izin.allow;
                                self.sync_permission_decisions();
                                self.dirty = true;
                            }
                            self.invalidate();
                        }
                        PanelAction::KirimKeAi => self.mulai_kirim_ke_ai(String::new()),
                        PanelAction::AiGantiLayanan => {
                            let next = AiService::ALL
                                [(self.ai_service.index() + 1) % AiService::ALL.len()];
                            self.set_ai_service(next);
                        }
                        PanelAction::AiUrlKustom => {
                            let awal = self.ai_custom_url.clone();
                            self.start_edit(EditMode::AiCustomUrl, &awal, i);
                        }
                        PanelAction::PromptBaru => {
                            self.editing_prompt = None;
                            self.start_edit(EditMode::NewPromptTitle, "", i);
                        }
                        PanelAction::PilihPrompt(id) => {
                            let id = *id;
                            self.selected_prompt = if self.selected_prompt == Some(id) {
                                None
                            } else {
                                Some(id)
                            };
                            self.invalidate();
                        }
                        PanelAction::SalinPrompt => {
                            if let Some(pr) = self.selected_prompt_ref() {
                                let body = pr.body().to_string();
                                if self.clipboard_set(&body) {
                                    self.toast(
                                        self.tr(
                                            "Prompt tersalin ke clipboard",
                                            "Prompt copied to clipboard",
                                        )
                                        .to_string(),
                                    );
                                } else {
                                    self.toast(
                                        self.tr(
                                            "Gagal menyalin ke clipboard",
                                            "Failed to copy to clipboard",
                                        )
                                        .to_string(),
                                    );
                                }
                            }
                        }
                        PanelAction::SalinPromptKonteks => {
                            if let Some(pr) = self.selected_prompt_ref() {
                                let body = pr.body().to_string();
                                self.mulai_kirim_ke_ai(body);
                            }
                        }
                        PanelAction::SuntingPrompt => {
                            if let Some(pr) = self.selected_prompt_ref() {
                                let (id, body) = (pr.id, pr.body().to_string());
                                self.editing_prompt = Some(id);
                                self.start_multi_edit(EditMode::PromptBody, &body, false, false);
                            }
                        }
                        PanelAction::JudulPrompt => {
                            if let Some(pr) = self.selected_prompt_ref() {
                                let (id, title) = (pr.id, pr.title.clone());
                                self.editing_prompt = Some(id);
                                self.start_edit(EditMode::EditPromptTitle, &title, i);
                            }
                        }
                        PanelAction::LihatVersi(id, no) => {
                            let (id, no) = (*id, *no);
                            let body = self
                                .prompts
                                .iter()
                                .find(|pr| pr.id == id)
                                .and_then(|pr| pr.versions.iter().find(|v| v.version == no))
                                .map(|v| v.body.clone());
                            if let Some(body) = body {
                                self.viewing_version = Some((id, no));
                                self.start_multi_edit(
                                    EditMode::PromptVersionView,
                                    &body,
                                    true,
                                    false,
                                );
                            }
                        }
                        PanelAction::PulihkanVersi => {
                            self.pulihkan_versi_dilihat();
                            self.end_edit();
                        }
                        PanelAction::SimpanHasilKapsul => self.mulai_simpan_hasil_kapsul(),
                        PanelAction::SimpanEditMulti => {
                            if self.simpan_edit_multi() {
                                self.end_edit();
                            }
                        }
                        PanelAction::BatalEditMulti => self.end_edit(),
                        PanelAction::None => {}
                    }
                }
            }
            Hit::PanelTab(i) => {
                let tab = PanelTab::ALL[i.min(PanelTab::ALL.len() - 1)];
                if !(self.panel_open && self.panel_tab == tab) {
                    self.show_panel(tab);
                }
            }
            Hit::PanelEntryDelete(i) => self.panel_entry_delete(i),
            Hit::KapsulButton => self.buat_kapsul(),
            Hit::OpenIzinPanel => {
                self.settings_open = false;
                self.show_panel(PanelTab::Izin);
            }
            Hit::Panel => {}
            Hit::None => {
                if self.ruang_menu_open || self.settings_open {
                    self.ruang_menu_open = false;
                    self.settings_open = false;
                    self.confirm_clear_data = false;
                    if matches!(
                        self.edit_mode,
                        EditMode::AwakeDomain | EditMode::AiCustomUrl
                    ) {
                        self.end_edit();
                        return;
                    }
                    self.confirm_delete_ruang = None;
                    if self.edit_mode == EditMode::NewRuang {
                        self.end_edit();
                        return;
                    }
                    self.layout_children();
                    self.invalidate();
                }
            }
        }
    }

    /// Event dari WebView2 tab tertentu: perbarui URL/judul tab itu,
    /// dan address bar bila tab itu yang aktif.
    fn on_tab_event(&mut self, tab_id: usize, kind: isize) {
        if kind == webview::EVENT_SCRIPT {
            for (from, purpose, json) in webview::take_script_results() {
                if from == tab_id {
                    self.on_script_result(from, purpose, json);
                }
            }
            return;
        }
        if kind == webview::EVENT_PERMISSION {
            self.on_permission_requests();
            return;
        }
        if kind == webview::EVENT_DOWNLOAD {
            self.on_download_events();
            return;
        }
        if kind == webview::EVENT_POPUP_WINDOW {
            self.open_oauth_popups();
            return;
        }
        if tab_id == AI_VIEW_ID {
            // Event Panel AI: tidak ada state tab yang diubah.
            // Permintaan jendela baru dari layanan AI (mis. login)
            // dibuka sebagai tab biasa; sesi berbagi profil yang
            // sama, jadi login di tab itu berlaku juga di panel.
            if kind == webview::EVENT_NEW_WINDOW {
                for (from, url, in_bg) in webview::take_new_windows() {
                    if from == AI_VIEW_ID {
                        self.new_tab_in_folder(&url, Origin::Tautan, 0, 0, !in_bg);
                    }
                }
            }
            return;
        }
        if tab_id == 0 {
            // Controller tersembunyi cek Pantau: sesudah navigasi
            // selesai, ambil teks terlihat halaman.
            if kind == webview::EVENT_NAV_DONE {
                if let Some(view) = &self.pantau_view {
                    view.execute_script(
                        self.hwnd,
                        0,
                        webview::SCRIPT_PANTAU_CEK,
                        "(document.body ? document.body.innerText : '').slice(0, 200000)",
                    );
                }
            }
            return;
        }
        let Some(index) = self.tabs.iter().position(|t| t.id == tab_id) else {
            return;
        };
        if (kind == webview::EVENT_SLEEP_OK || kind == webview::EVENT_SLEEP_FAIL)
            && (index == self.active || self.split_index() == Some(index))
        {
            // Callback tiba setelah pengguna membangunkan tab ini (atau memasangnya di Split View):
            // panel terlihat tidak boleh tertinggal beku/hemat.
            if let Some(view) = &self.tabs[index].view {
                view.resume();
            }
            self.tabs[index].state = TabState::Awake;
            self.tabs[index].slept_at = None;
            self.invalidate_chrome();
            return;
        }
        if kind == webview::EVENT_SLEEP_OK {
            self.tabs[index].state = TabState::Sleeping;
            self.invalidate_chrome();
            return;
        }
        if kind == webview::EVENT_SLEEP_FAIL {
            // Bila tab sedang memutar audio, jangan turunkan ke LowMemory agar musik tetap lancar.
            let playing = self.tabs[index].playing_audio
                || self.tabs[index]
                    .view
                    .as_ref()
                    .map(|v| v.is_playing_audio())
                    .unwrap_or(false);
            if playing {
                self.tabs[index].state = TabState::Awake;
                self.tabs[index].last_active = Instant::now();
                self.tabs[index].slept_at = None;
            } else {
                // WebView2 menolak membekukan tab ini; turunkan level
                // memorinya saja dan jangan biarkan discard otomatis menyentuhnya.
                if let Some(view) = &self.tabs[index].view {
                    view.set_low_memory(true);
                }
                self.tabs[index].state = TabState::LowMemory;
                self.tabs[index].slept_at = None;
            }
            self.invalidate_chrome();
            return;
        }
        if kind == webview::EVENT_BROWSER_PROCESS_EXITED {
            // Proses browser induk WebView2 keluar: buang environment & semua controller mati,
            // lalu buat ulang environment dan hidupkan kembali tab yang sedang terlihat.
            self.close_link_peek();
            self.env = None;
            self.ext_synced_profiles.clear();
            self.ai_view = None;
            self.panel_view = None;
            self.pantau_view = None;
            self.pantau_checking = None;
            self.ext_popover_view = None;
            self.music_audio_view = None;
            self.music_audio_ready = false;
            if matches!(
                self.music.state,
                crate::music::PlaybackState::Playing | crate::music::PlaybackState::Loading
            ) {
                self.music.state = crate::music::PlaybackState::Paused;
            }
            for t in &mut self.tabs {
                t.view = None;
                t.state = TabState::Discarded;
                t.slept_at = None;
            }
            self.sync_active();
            if let Some(sidx) = self.split_index() {
                self.wake_tab(sidx);
                self.layout_children();
            }
            self.toast(
                self.tr(
                    "Mesin browser dipulihkan otomatis",
                    "Browser engine recovered automatically",
                )
                .to_string(),
            );
            return;
        }
        if kind == webview::EVENT_PROCESS_FAILED {
            crate::bug_report::record_breadcrumb("webview_process_failed");
            // Pemulihan otomatis saat proses renderer halaman utama crash.
            if let Some(view) = &self.tabs[index].view {
                view.reload();
            }
            if index == self.active || self.split_index() == Some(index) {
                self.savings = Some((
                    if self.language.is_en() {
                        "Tab recovered from crash".to_string()
                    } else {
                        "Tab pulih otomatis dari crash".to_string()
                    },
                    Instant::now() + Duration::from_secs(5),
                ));
            }
            if let Some(dir) = launara_data_dir() {
                if let Some(summary) = crate::bug_report::record_runtime_error(
                    &dir,
                    "webview_crash",
                    "WebView2 renderer process failed",
                ) {
                    self.show_bug_report_popover(Some(summary));
                }
            }
            self.invalidate_chrome();
            return;
        }
        if kind == webview::EVENT_WINDOW_CLOSE {
            self.close_tab(index);
            return;
        }
        if kind == webview::EVENT_ZOOM_CHANGED {
            if let Some(view) = &self.tabs[index].view {
                self.tabs[index].zoom = view.zoom_factor();
                self.invalidate_chrome();
            }
            return;
        }
        if kind == webview::EVENT_HISTORY_CHANGED {
            if index == self.active {
                self.invalidate_chrome();
            }
            return;
        }
        if kind == webview::EVENT_NEW_WINDOW {
            // Tautan target baru / klik tengah / Ctrl+klik / window.open dari tab induk:
            // klik tengah & Ctrl+klik membuka di latar belakang tanpa berpindah tab.
            let parent_id = self.tabs[index].id;
            let parent_ruang = self.tabs[index].ruang;
            let parent_folder = self.tabs[index].folder_id;
            for (from, url, in_bg) in webview::take_new_windows() {
                if from == parent_id {
                    if !in_bg && parent_ruang != self.active_ruang {
                        self.switch_ruang(parent_ruang);
                    }
                    self.new_tab_in_folder(&url, Origin::Tautan, parent_id, parent_folder, !in_bg);
                }
            }
            return;
        }
        if kind == webview::EVENT_FULLSCREEN {
            let tab_id_cur = self.tabs[index].id;
            let fs = self.tabs[index]
                .view
                .as_ref()
                .map(|v| v.contains_fullscreen())
                .unwrap_or(false);
            if !fs
                && self.html_fullscreen
                && (self.html_fullscreen_tab == Some(tab_id_cur)
                    || self.html_fullscreen_tab.is_none())
            {
                self.html_fullscreen = false;
                self.html_fullscreen_tab = None;
                self.apply_fullscreen_window();
            } else if fs && (index == self.active || self.split_index() == Some(index)) {
                self.html_fullscreen_tab = Some(tab_id_cur);
                if !self.html_fullscreen {
                    self.html_fullscreen = true;
                    self.apply_fullscreen_window();
                } else {
                    self.layout_children();
                }
            }
            return;
        }
        if kind == webview::EVENT_AUDIO {
            if let Some((playing, muted)) = self.tabs[index]
                .view
                .as_ref()
                .map(|v| (v.is_playing_audio(), v.is_muted()))
            {
                let was_playing = self.tabs[index].playing_audio;
                self.tabs[index].playing_audio = playing;
                self.tabs[index].muted = muted;
                if playing {
                    self.tabs[index].last_active = Instant::now();
                    self.tabs[index].slept_at = None;
                    if self.tabs[index].state == TabState::LowMemory {
                        if let Some(view) = &self.tabs[index].view {
                            view.set_low_memory(false);
                        }
                        self.tabs[index].state = TabState::Awake;
                    }
                } else if was_playing {
                    self.tabs[index].last_active = Instant::now();
                }
                self.invalidate_chrome();
            }
            return;
        }
        if kind == webview::EVENT_FAVICON {
            let mut changed = false;
            for (fid, png) in webview::take_favicons() {
                if let Some(t) = self.tabs.iter().find(|t| t.id == fid) {
                    let host = favicon_host_key(&t.url);
                    if !host.is_empty()
                        && (self.favicons.len() < 256 || self.favicons.contains_key(&host))
                    {
                        self.favicons.insert(host.clone(), png);
                        if let Some(r) = self.renderer.as_mut() {
                            r.invalidate_favicon(&host);
                        }
                        changed = true;
                    }
                }
            }
            if changed {
                self.invalidate_chrome();
            }
            return;
        }
        let (source, title) = match &self.tabs[index].view {
            Some(view) => (view.source(), view.title()),
            None => (None, None),
        };
        if kind == webview::EVENT_SOURCE
            || kind == webview::EVENT_TITLE
            || kind == webview::EVENT_NAV_DONE
        {
            if let Some(url) = source {
                if let Some(resolved) = resolve_tab_url_on_source_change(
                    &self.tabs[index].url,
                    &url,
                    self.tabs[index].showing_error,
                ) {
                    if resolved == crate::home_page::HOME_URL {
                        let prev_url = std::mem::replace(&mut self.tabs[index].url, resolved);
                        self.tabs[index].title = "Launara".to_string();
                        self.tabs[index].showing_error = false;
                        if self.tabs[index].site_color.take().is_some()
                            && index == self.active
                            && theme::is_adaptive(self.theme)
                        {
                            self.refresh_edit_brush();
                            self.apply_dwm();
                            self.invalidate();
                        }
                        if url == "about:blank"
                            && prev_url != crate::home_page::HOME_URL
                            && title.as_deref().map(str::trim) != Some("Launara")
                        {
                            let html = self.render_home_html();
                            if let Some(view) = &self.tabs[index].view {
                                view.navigate_to_string(&html);
                            }
                        }
                    } else {
                        let prev_host = settings::host_of(&self.tabs[index].url);
                        let next_host = settings::host_of(&resolved);
                        if prev_host != next_host
                            && self.tabs[index].site_color.take().is_some()
                            && index == self.active
                            && theme::is_adaptive(self.theme)
                        {
                            self.refresh_edit_brush();
                            self.apply_dwm();
                            self.invalidate();
                        }
                        self.tabs[index].url = resolved;
                        self.tabs[index].showing_error = false;
                    }
                }
            }
        }
        if kind == webview::EVENT_CONTEXT_KAPSUL {
            for (from, sel_text) in webview::take_context_kapsuls() {
                if let Some(ti) = self.tabs.iter().position(|t| t.id == from) {
                    let ruang = self.tabs[ti].ruang;
                    let url = self.tabs[ti].url.clone();
                    let title = self.tabs[ti].title.clone();
                    let id = self.next_kapsul_id;
                    self.next_kapsul_id += 1;
                    self.kapsuls.push(bukti::Kapsul {
                        id,
                        ruang,
                        tab_id: from,
                        url,
                        title,
                        quote: sel_text,
                        unix: store::now_unix(),
                        ai: false,
                        prompt_title: String::new(),
                        prompt_text: String::new(),
                        result: String::new(),
                    });
                    self.dirty = true;
                    self.toast(
                        self.tr("Disimpan ke Kapsul Bukti", "Saved to Evidence Capsule")
                            .to_string(),
                    );
                    if self.panel_open && self.panel_tab == PanelTab::Kapsul {
                        self.refresh_panel_ui();
                    }
                }
            }
            return;
        }
        if kind == webview::EVENT_NAV_ERROR {
            let errs = webview::take_nav_errors();
            let c = theme::colors(self.theme);
            let en = self.language.is_en();
            for (from, status) in errs {
                if let Some(ti) = self.tabs.iter().position(|t| t.id == from) {
                    self.tabs[ti].showing_error = true;
                    let failed_url = self.tabs[ti].url.clone();
                    if let Some(view) = &self.tabs[ti].view {
                        let html = webview::render_error_page(status, &failed_url, &c, en);
                        view.navigate_to_string(&html);
                    }
                }
            }
            return;
        }
        if kind == webview::EVENT_NAV_DONE {
            let url_now = self.tabs[index].url.clone();
            let host = favicon_host_key(&url_now);
            let whitelisted = settings::is_whitelisted(&self.adblock_allow, &url_now);
            if let Some(view) = &self.tabs[index].view {
                if !host.is_empty() && !self.favicons.contains_key(&host) {
                    view.fetch_favicon(self.hwnd, tab_id);
                }
                if self.force_dark {
                    view.set_force_dark(true);
                }
                if !whitelisted && url_now.starts_with("http") {
                    if self.block_trackers {
                        view.run_script_fire_and_forget(webview::COSMETIC_AD_HIDE_JS);
                        if settings::is_youtube_host(&url_now) {
                            view.run_script_fire_and_forget(webview::YOUTUBE_AD_MITIGATION_JS);
                        }
                        if let Some(dom) = settings::host_of(&url_now) {
                            let sels: Vec<String> = self
                                .adblock_rules
                                .iter()
                                .filter(|(d, _)| d == &dom)
                                .map(|(_, s)| s.clone())
                                .collect();
                            if let Some(js) = settings::build_custom_hide_js(&sels) {
                                view.run_script_fire_and_forget(&js);
                            }
                        }
                    }
                    if self.block_autoplay {
                        view.run_script_fire_and_forget(webview::AUTOPLAY_BLOCK_JS);
                    }
                }
                if url_now.starts_with("https://chromewebstore.google.com/")
                    || url_now.starts_with("https://chrome.google.com/webstore/")
                {
                    view.run_script_fire_and_forget(webview::CWS_HELPER_JS);
                }
                if self.hemat_enabled {
                    view.collect_garbage();
                }
            }
        }
        if kind == webview::EVENT_TITLE || kind == webview::EVENT_NAV_DONE {
            if let Some(title) = title {
                let trimmed = title.trim();
                let ignore_blank_home = self.tabs[index].url == crate::home_page::HOME_URL
                    && (trimmed.is_empty() || trimmed == "about:blank");
                if !trimmed.is_empty() && !ignore_blank_home {
                    self.tabs[index].title = title;
                }
            }
        }
        // Catat riwayat navigasi tab ini + riwayat global (ringkas, tanpa duplikat).
        {
            let now = store::now_unix();
            let (url, title) = {
                let tab = &mut self.tabs[index];
                let (url, title) = (tab.url.clone(), tab.title.clone());
                if store::push_history(&mut tab.history, now, &url, &title) {
                    self.dirty = true;
                }
                (url, title)
            };
            if store::push_global_history(&mut self.global_history, now, &url, &title) {
                self.dirty = true;
            }
        }
        if index == self.active {
            let url = self.tabs[index].url.clone();
            // Jangan timpa teks yang sedang diketik pengguna.
            let focused =
                unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetFocus() == self.edit };
            if !focused {
                self.set_address_text(if url == crate::home_page::HOME_URL {
                    ""
                } else {
                    &url
                });
            }
        }
        self.invalidate();
    }
}

fn query_reduced_motion() -> bool {
    let mut anim: i32 = 1;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut anim as *mut i32 as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    ok.is_ok() && anim == 0
}

fn colorref(c: u32) -> windows::Win32::Foundation::COLORREF {
    windows::Win32::Foundation::COLORREF(((c & 0xff) << 16) | (c & 0xff00) | ((c >> 16) & 0xff))
}

/// Ubah teks address bar menjadi URL memakai mesin pencari
/// bawaan (DuckDuckGo). Runtime memakai settings::resolve_address
/// dengan mesin pilihan pengguna; pembungkus ini untuk unit test.
#[cfg(test)]
pub fn resolve_address(input: &str) -> String {
    settings::resolve_address(input, SearchEngine::DuckDuckGo).0
}

// ---------------------------------------------------------------------------
// Konfigurasi sederhana: %APPDATA%\Launara\config.txt berisi kunci=nilai
// (theme, hemat, idle_menit). Logika baca/tulis murni di hemat.rs;
// file lama v0.1 yang hanya berisi theme=N tetap terbaca.
// ---------------------------------------------------------------------------

/// Kunci host ternormalisasi untuk cache favicon (lowercase tanpa `www.`).
pub fn favicon_host_key(url: &str) -> String {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let host_port = rest.split('/').next().unwrap_or("");
    let host = host_port.split(':').next().unwrap_or("");
    host.trim_start_matches("www.").to_ascii_lowercase()
}

/// True bila catatan tab yang ditutup boleh disimpan ke arsip `data.txt`
/// (Burn Tab sementara tidak boleh pernah masuk arsip).
pub fn should_archive_closed_tab(is_burn: bool) -> bool {
    !is_burn
}

/// Tentukan URL tab efektif saat WebView2 melaporkan `Source`:
/// - Mengembalikan `Some("launara://home")` bila `reported_source` adalah `NavigateToString`
///   beranda internal (`<!--launara-home-->`), termasuk saat pengguna menekan tombol **Back**
///   kembali ke beranda dari situs eksternal.
/// - Mengembalikan `None` (pertahankan `current_tab_url`) bila `reported_source` adalah
///   `about:blank` atau halaman error sintetis (`<!--launara-error-->` / `data:`), sehingga
///   URL gagal tetap di address bar dan bisa di-retry lewat `F5` / `Ctrl+R`.
/// - Mengembalikan `Some(reported_source)` untuk navigasi & redirect nyata.
pub fn resolve_tab_url_on_source_change(
    current_tab_url: &str,
    reported_source: &str,
    showing_error: bool,
) -> Option<String> {
    if reported_source.is_empty() {
        return None;
    }
    if reported_source == "about:blank" {
        if current_tab_url == crate::music::MUSIC_URL {
            return Some(crate::music::MUSIC_URL.to_string());
        }
        return if showing_error {
            None
        } else {
            Some(crate::home_page::HOME_URL.to_string())
        };
    }
    if reported_source.starts_with("data:") {
        if reported_source.contains("launara-home") {
            return Some(crate::home_page::HOME_URL.to_string());
        }
        if showing_error
            || reported_source.contains("launara-error")
            || !current_tab_url.starts_with("data:")
        {
            return None;
        }
    }
    Some(reported_source.to_string())
}

pub fn should_preserve_tab_url_on_source_change(
    current_tab_url: &str,
    reported_source: &str,
    showing_error: bool,
) -> bool {
    resolve_tab_url_on_source_change(current_tab_url, reported_source, showing_error).is_none()
}

static CUSTOM_DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

pub(super) fn custom_data_dir() -> Option<PathBuf> {
    CUSTOM_DATA_DIR.get().cloned()
}

fn launara_data_dir() -> Option<PathBuf> {
    if let Some(custom) = CUSTOM_DATA_DIR.get() {
        return Some(custom.clone());
    }
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
    crate::migrate::resolve_data_dir(exe_dir.as_deref(), appdata.as_deref())
}

fn webview_data_dir() -> Option<PathBuf> {
    Some(launara_data_dir()?.join("WebView2"))
}

fn config_path() -> Option<PathBuf> {
    Some(launara_data_dir()?.join("config.txt"))
}

fn load_config() -> settings::Config {
    let mut cfg = match config_path().and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(content) => settings::parse_config(&content),
        None => settings::Config::default(),
    };
    cfg.theme = cfg.theme.min(theme::THEMES.len() - 1);
    cfg
}

impl App {
    fn save_config(&self) {
        let Some(path) = config_path() else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let rendered = settings::render_config(&self.current_config());
        let tmp = path.with_extension("txt.tmp");
        if std::fs::write(&tmp, &rendered).is_ok() {
            if std::fs::rename(&tmp, &path).is_err() {
                let _ = std::fs::remove_file(&tmp);
                let _ = std::fs::write(&path, rendered);
            }
        } else {
            let _ = std::fs::write(&path, rendered);
        }
    }
}

fn data_path() -> Option<PathBuf> {
    Some(launara_data_dir()?.join("data.txt"))
}

impl App {
    /// Simpan ruang/tab/jejak secara atomik (store.rs).
    /// Jendela Privat (InPrivate) tidak pernah menulis ke `data.txt`.
    /// Burn Tabs juga tidak disimpan.
    fn save_data(&self) {
        if self.is_private {
            return;
        }
        let Some(path) = data_path() else { return };
        let mut data = store::Data {
            ruangs: self.ruangs.clone(),
            active_ruang: self.active_ruang,
            tabs: self
                .tabs
                .iter()
                .filter(|t| !t.burn)
                .map(|t| t.record())
                .collect(),
            arsip: self.arsip.clone(),
            bookmarks: self.bookmarks.clone(),
            global_history: self.global_history.clone(),
            awake: self.awake.clone(),
            adblock_allow: self.adblock_allow.clone(),
            kapsuls: self.kapsuls.clone(),
            klaims: self.klaims.clone(),
            pantaus: self.pantaus.clone(),
            izins: self.izins.clone(),
            prompts: self.prompts.clone(),
            downloads: self
                .downloads
                .iter()
                .filter(|d| d.state != 0)
                .map(|d| store::DownloadRecord {
                    uri: d.uri.clone(),
                    path: d.path.clone(),
                    filename: d.filename.clone(),
                    total: d.total,
                    state: d.state,
                })
                .collect(),
            folders: self.folders.clone(),
            next_tab_id: self.next_id,
            next_ruang_id: self.next_ruang_id,
            next_kapsul_id: self.next_kapsul_id,
            next_klaim_id: self.next_klaim_id,
            next_pantau_id: self.next_pantau_id,
            next_prompt_id: self.next_prompt_id,
            next_folder_id: self.next_folder_id,
        };
        // Perilaku awal halaman baru: data sesi lama yang tidak
        // dipulihkan dipertahankan apa adanya, tidak terhapus oleh
        // penyimpanan sesi baru.
        if let Some(old) = &self.preserved {
            for r in &old.ruangs {
                if !data.ruangs.iter().any(|x| x.id == r.id) {
                    data.ruangs.push(r.clone());
                }
            }
            for t in &old.tabs {
                if !data.tabs.iter().any(|x| x.id == t.id) {
                    data.tabs.push(t.clone());
                }
            }
            for t in &old.arsip {
                if !data.arsip.iter().any(|x| x.id == t.id) {
                    data.arsip.push(t.clone());
                }
            }
            // Kapsul/klaim/pantau/izin/prompt sesi lama sudah
            // dimuat utuh di sesi baru (lihat run), jadi tidak
            // digabung lagi di sini: penggabungan akan
            // membangkitkan yang baru saja dihapus pengguna.
            data.next_tab_id = data.next_tab_id.max(old.next_tab_id);
            data.next_ruang_id = data.next_ruang_id.max(old.next_ruang_id);
            data.next_kapsul_id = data.next_kapsul_id.max(old.next_kapsul_id);
            data.next_klaim_id = data.next_klaim_id.max(old.next_klaim_id);
            data.next_pantau_id = data.next_pantau_id.max(old.next_pantau_id);
            data.next_prompt_id = data.next_prompt_id.max(old.next_prompt_id);
        }
        if let Err(e) = store::save_atomic(&path, &data) {
            eprintln!("gagal menyimpan data Launara: {e}");
        }
    }
}

// ---------------------------------------------------------------------------
// Jendela utama dan message loop.
// ---------------------------------------------------------------------------

unsafe fn app_from_hwnd(hwnd: HWND) -> Option<*mut App> {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
    if ptr == 0 {
        None
    } else {
        Some(ptr as *mut App)
    }
}

extern "system" fn edit_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    refdata: usize,
) -> LRESULT {
    unsafe {
        if msg == WM_KEYDOWN {
            let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
            let shift = GetKeyState(VK_SHIFT.0 as i32) < 0;
            let alt = GetKeyState(VK_MENU.0 as i32) < 0;
            if ctrl && !alt && !shift {
                match wparam.0 {
                    // Ctrl+A: blok semua teks (EDIT Win32 bawaan tidak mendukung Ctrl+A).
                    0x41 => {
                        SendMessageW(hwnd, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
                        return LRESULT(0);
                    }
                    // Ctrl+C / Ctrl+V / Ctrl+X / Ctrl+Z: tangani eksplisit ke clipboard/undo EDIT.
                    0x43 => {
                        SendMessageW(hwnd, WM_COPY, None, None);
                        return LRESULT(0);
                    }
                    0x56 => {
                        SendMessageW(hwnd, WM_PASTE, None, None);
                        return LRESULT(0);
                    }
                    0x58 => {
                        SendMessageW(hwnd, WM_CUT, None, None);
                        return LRESULT(0);
                    }
                    0x5A => {
                        SendMessageW(hwnd, WM_UNDO, None, None);
                        return LRESULT(0);
                    }
                    // Ctrl+Backspace: hapus satu kata ke belakang (cegah karakter kotak 0x7F).
                    0x08 => {
                        let mut start: u32 = 0;
                        let mut end: u32 = 0;
                        SendMessageW(
                            hwnd,
                            EM_GETSEL,
                            Some(WPARAM(&mut start as *mut u32 as usize)),
                            Some(LPARAM(&mut end as *mut u32 as isize)),
                        );
                        if start == end && start > 0 {
                            let len = GetWindowTextLengthW(hwnd).max(0) as usize;
                            let mut buf = vec![0u16; len + 1];
                            let copied = GetWindowTextW(hwnd, &mut buf).max(0) as usize;
                            let chars = &buf[..copied];
                            let mut pos = (start as usize).min(chars.len());
                            while pos > 0
                                && (chars[pos - 1] == b' ' as u16 || chars[pos - 1] == b'/' as u16)
                            {
                                pos -= 1;
                            }
                            while pos > 0
                                && chars[pos - 1] != b' ' as u16
                                && chars[pos - 1] != b'/' as u16
                            {
                                pos -= 1;
                            }
                            SendMessageW(
                                hwnd,
                                EM_SETSEL,
                                Some(WPARAM(pos)),
                                Some(LPARAM(end as isize)),
                            );
                        }
                        SendMessageW(hwnd, WM_CUT, None, None);
                        return LRESULT(0);
                    }
                    _ => {}
                }
            }
            if wparam.0 == VK_RETURN.0 as usize {
                let parent = HWND(refdata as *mut core::ffi::c_void);
                let shift = if GetKeyState(VK_SHIFT.0 as i32) < 0 {
                    1
                } else {
                    0
                };
                let ctrl = if GetKeyState(VK_CONTROL.0 as i32) < 0 {
                    2
                } else {
                    0
                };
                let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                    Some(parent),
                    WM_ADDRESS_ENTER,
                    WPARAM(0),
                    LPARAM(shift | ctrl),
                );
                return LRESULT(0);
            }
            if wparam.0 == VK_DOWN_CODE || wparam.0 == VK_UP_CODE {
                let parent = HWND(refdata as *mut core::ffi::c_void);
                if let Some(app_ptr) = app_from_hwnd(parent) {
                    let app = &*app_ptr;
                    if app.edit_mode == EditMode::Address && !app.suggestions.is_empty() {
                        let down = if wparam.0 == VK_DOWN_CODE { 1 } else { 0 };
                        let _ = PostMessageW(Some(parent), WM_ADDR_NAV, WPARAM(down), LPARAM(0));
                        return LRESULT(0);
                    }
                }
            }
            if wparam.0 == VK_ESCAPE.0 as usize {
                let parent = HWND(refdata as *mut core::ffi::c_void);
                let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                    Some(parent),
                    WM_EDIT_CANCEL,
                    WPARAM(0),
                    LPARAM(0),
                );
                return LRESULT(0);
            }
        }
        // Cegah bunyi "ding" Windows dan karakter kontrol (Ctrl+A/C/V/X/Z/Backspace/Enter/Esc).
        if msg == WM_CHAR {
            match wparam.0 {
                0x01 | 0x03 | 0x0D | 0x16 | 0x18 | 0x1A | 0x1B | 0x7F => return LRESULT(0),
                _ => {}
            }
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }
}

/// Subclass EDIT multiline: Esc batal, Ctrl+Enter simpan, Ctrl+A/C/V/X/Z; Enter
/// biasa membuat baris baru (ES_WANTRETURN).
extern "system" fn multi_edit_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    refdata: usize,
) -> LRESULT {
    unsafe {
        if msg == WM_KEYDOWN {
            let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
            let shift = GetKeyState(VK_SHIFT.0 as i32) < 0;
            let alt = GetKeyState(VK_MENU.0 as i32) < 0;
            if ctrl && !alt && !shift {
                match wparam.0 {
                    0x41 => {
                        SendMessageW(hwnd, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
                        return LRESULT(0);
                    }
                    0x43 => {
                        SendMessageW(hwnd, WM_COPY, None, None);
                        return LRESULT(0);
                    }
                    0x56 => {
                        SendMessageW(hwnd, WM_PASTE, None, None);
                        return LRESULT(0);
                    }
                    0x58 => {
                        SendMessageW(hwnd, WM_CUT, None, None);
                        return LRESULT(0);
                    }
                    0x5A => {
                        SendMessageW(hwnd, WM_UNDO, None, None);
                        return LRESULT(0);
                    }
                    0x08 => {
                        // Ctrl+Backspace: hapus satu kata ke belakang di editor multiline.
                        let mut start: u32 = 0;
                        let mut end: u32 = 0;
                        SendMessageW(
                            hwnd,
                            EM_GETSEL,
                            Some(WPARAM(&mut start as *mut u32 as usize)),
                            Some(LPARAM(&mut end as *mut u32 as isize)),
                        );
                        if start == end && start > 0 {
                            let len = GetWindowTextLengthW(hwnd).max(0) as usize;
                            let mut buf = vec![0u16; len + 1];
                            let copied = GetWindowTextW(hwnd, &mut buf).max(0) as usize;
                            let chars = &buf[..copied];
                            let mut pos = (start as usize).min(chars.len());
                            while pos > 0 && matches!(chars[pos - 1], 0x20 | 0x09 | 0x0A | 0x0D) {
                                pos -= 1;
                            }
                            while pos > 0 && !matches!(chars[pos - 1], 0x20 | 0x09 | 0x0A | 0x0D) {
                                pos -= 1;
                            }
                            SendMessageW(
                                hwnd,
                                EM_SETSEL,
                                Some(WPARAM(pos)),
                                Some(LPARAM(end as isize)),
                            );
                        }
                        SendMessageW(hwnd, WM_CUT, None, None);
                        return LRESULT(0);
                    }
                    _ => {}
                }
            }
        }
        if msg == WM_CHAR && matches!(wparam.0, 0x01 | 0x03 | 0x16 | 0x18 | 0x1A | 0x1B | 0x7F) {
            return LRESULT(0);
        }
        if msg == WM_KEYDOWN && wparam.0 == VK_ESCAPE.0 as usize {
            let parent = HWND(refdata as *mut core::ffi::c_void);
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                Some(parent),
                WM_EDIT_CANCEL,
                WPARAM(0),
                LPARAM(0),
            );
            return LRESULT(0);
        }
        if msg == WM_KEYDOWN
            && wparam.0 == VK_RETURN.0 as usize
            && GetKeyState(VK_CONTROL.0 as i32) < 0
        {
            let parent = HWND(refdata as *mut core::ffi::c_void);
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                Some(parent),
                WM_ADDRESS_ENTER,
                WPARAM(0),
                LPARAM(0),
            );
            return LRESULT(0);
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }
}

/// Aktifkan efek Acrylic Blur kaca gelap transparan dengan warna tint ABGR kustom
/// via `SetWindowCompositionAttribute` (user32.dll) pada Windows 10 & Windows 11.
unsafe fn apply_acrylic_blur(hwnd: HWND, abgr: u32) {
    #[repr(C)]
    struct AccentPolicy {
        accent_state: u32,
        accent_flags: u32,
        gradient_color: u32,
        animation_id: u32,
    }
    #[repr(C)]
    struct WindowCompositionAttribData {
        attrib: u32,
        pv_data: *mut core::ffi::c_void,
        cb_data: usize,
    }
    type SetWcaFn = unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> i32;
    let Ok(u32_mod) = GetModuleHandleW(w!("user32.dll")) else {
        return;
    };
    let Some(proc) = GetProcAddress(u32_mod, s!("SetWindowCompositionAttribute")) else {
        return;
    };
    let set_wca: SetWcaFn = std::mem::transmute(proc);
    let mut policy = AccentPolicy {
        accent_state: 4, // ACCENT_ENABLE_ACRYLICBLURBEHIND
        accent_flags: 2, // ACCENT_FLAG_USE_GRADIENT_COLOR
        gradient_color: abgr,
        animation_id: 0,
    };
    let mut data = WindowCompositionAttribData {
        attrib: 19, // WCA_ACCENT_POLICY
        pv_data: &mut policy as *mut AccentPolicy as *mut core::ffi::c_void,
        cb_data: std::mem::size_of::<AccentPolicy>(),
    };
    let _ = set_wca(hwnd, &mut data);
}

/// Wndproc kontainer WebView2 (`content_host`): meneruskan pesan event WebView2
/// ke jendela utama serta menggambar & menyeret pembatas vertikal Split View.
extern "system" fn content_host_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        if msg == webview::WM_TAB_EVENT
            || msg == webview::WM_ACCELERATOR
            || msg == webview::WM_PANEL_MSG
        {
            if let Ok(parent) = GetParent(hwnd) {
                let _ = PostMessageW(Some(parent), msg, wparam, lparam);
            }
            return LRESULT(0);
        }
        let parent_app = GetParent(hwnd).ok().and_then(|p| app_from_hwnd(p));
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                if let Some(app_ptr) = parent_app {
                    let app = &*app_ptr;
                    let mut cr = RECT::default();
                    let _ = GetClientRect(hwnd, &mut cr);
                    let c = app.active_colors();
                    let surface_br = CreateSolidBrush(colorref(c.bar));
                    let _ = windows::Win32::Graphics::Gdi::FillRect(hdc, &cr, surface_br);
                    let _ = DeleteObject(surface_br.into());
                    if app.split_index().is_some() {
                        let div_w = app.scale(6).max(4);
                        let (_, div_r, _) =
                            compute_split_rects(cr.right, cr.bottom, app.split_ratio, div_w);
                        let bg_br = CreateSolidBrush(colorref(c.bar));
                        let _ = windows::Win32::Graphics::Gdi::FillRect(hdc, &div_r, bg_br);
                        let _ = DeleteObject(bg_br.into());
                        let grip_col = if app.split_dragging {
                            c.accent
                        } else {
                            c.hover
                        };
                        let mid = (div_r.left + div_r.right) / 2;
                        let grip_h = app.scale(48).min((cr.bottom / 3).max(20));
                        let grip_r = RECT {
                            left: mid - 1,
                            top: (cr.bottom - grip_h) / 2,
                            right: mid + 1,
                            bottom: (cr.bottom + grip_h) / 2,
                        };
                        let grip_br = CreateSolidBrush(colorref(grip_col));
                        let _ = windows::Win32::Graphics::Gdi::FillRect(hdc, &grip_r, grip_br);
                        let _ = DeleteObject(grip_br.into());
                    }
                }
                let _ = EndPaint(hwnd, &ps);
                return LRESULT(0);
            }
            WM_SETCURSOR => {
                if let Some(app_ptr) = parent_app {
                    if (*app_ptr).split_index().is_some() {
                        if let Ok(cur) =
                            LoadCursorW(None, windows::Win32::UI::WindowsAndMessaging::IDC_SIZEWE)
                        {
                            SetCursor(Some(cur));
                            return LRESULT(1);
                        }
                    }
                }
            }
            WM_LBUTTONDOWN => {
                if let Some(app_ptr) = parent_app {
                    let app = &mut *app_ptr;
                    if app.split_index().is_some() {
                        app.split_dragging = true;
                        let _ = SetCapture(hwnd);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                        return LRESULT(0);
                    }
                }
            }
            WM_MOUSEMOVE => {
                if let Some(app_ptr) = parent_app {
                    let app = &mut *app_ptr;
                    if app.split_dragging && app.split_index().is_some() {
                        let x = (lparam.0 & 0xffff) as i16 as i32;
                        let mut cr = RECT::default();
                        let _ = GetClientRect(hwnd, &mut cr);
                        if cr.right > 0 {
                            app.split_ratio = (x as f32 / cr.right as f32).clamp(0.25, 0.75);
                            app.layout_children();
                        }
                        return LRESULT(0);
                    }
                }
            }
            WM_LBUTTONUP => {
                if let Some(app_ptr) = parent_app {
                    let app = &mut *app_ptr;
                    if app.split_dragging {
                        app.split_dragging = false;
                        let _ = ReleaseCapture();
                        let _ = InvalidateRect(Some(hwnd), None, false);
                        return LRESULT(0);
                    }
                }
            }
            WM_LBUTTONDBLCLK => {
                // Reset rasio Split View ke 50/50.
                if let Some(app_ptr) = parent_app {
                    let app = &mut *app_ptr;
                    if app.split_index().is_some() {
                        app.split_ratio = 0.5;
                        app.layout_children();
                        return LRESULT(0);
                    }
                }
            }
            WM_ERASEBKGND => return LRESULT(1),
            _ => {}
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

/// Hitung tiga persegi panjang Split View `(kiri, pembatas, kanan)` dalam koordinat lokal `content_host`.
pub fn compute_split_rects(cw: i32, ch: i32, ratio: f32, div_w: i32) -> (RECT, RECT, RECT) {
    let cw = cw.max(1);
    let ch = ch.max(1);
    let div_w = div_w.clamp(2, (cw / 4).max(2));
    let avail = (cw - div_w).max(2);
    let min_pane = (avail / 4).min(180);
    let left_w = ((avail as f32) * ratio.clamp(0.25, 0.75)).round() as i32;
    let left_w = left_w.clamp(min_pane, (avail - min_pane).max(min_pane));
    let left_r = RECT {
        left: 0,
        top: 0,
        right: left_w,
        bottom: ch,
    };
    let div_r = RECT {
        left: left_w,
        top: 0,
        right: left_w + div_w,
        bottom: ch,
    };
    let right_r = RECT {
        left: left_w + div_w,
        top: 0,
        right: cw,
        bottom: ch,
    };
    (left_r, div_r, right_r)
}

/// Wndproc jendela popover Ekstensi modern (borderless, sinkron tema,
/// otomatis bersembunyi saat kehilangan fokus).
extern "system" fn ext_popover_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        if msg == WM_ACTIVATE && (wparam.0 & 0xFFFF) == 0 {
            let _ = ShowWindow(hwnd, SW_HIDE);
            return LRESULT(0);
        }
        if msg == WM_ERASEBKGND {
            return LRESULT(1);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

/// Wndproc jendela pratinjau melayang Link Peek (*Intip Tautan*).
/// Tutup otomatis saat klik luar (`WM_ACTIVATE` non-aktif) atau tombol `Esc`.
extern "system" fn link_peek_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let Some(app_ptr) = app_from_hwnd(hwnd) else {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        };
        let app = &mut *app_ptr;
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let ctx = app.link_peek_context();
                ui::link_peek_view::paint_card(
                    hdc,
                    rc.right - rc.left,
                    rc.bottom - rc.top,
                    app.dpi,
                    app.theme,
                    app.active_colors(),
                    app.language.is_en(),
                    &app.link_peek_url,
                    &app.link_peek_meta,
                    &ctx,
                    app.link_peek_loading,
                    app.link_peek_expanded,
                    app.link_peek_hover,
                );
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            windows::Win32::UI::WindowsAndMessaging::WM_MOUSEACTIVATE => LRESULT(3), // MA_NOACTIVATE
            windows::Win32::UI::WindowsAndMessaging::WM_SETCURSOR => {
                let cursor_id = if app.link_peek_hover != ui::link_peek_view::PeekBtn::None {
                    IDC_HAND
                } else {
                    IDC_ARROW
                };
                if let Ok(cur) = LoadCursorW(None, cursor_id) {
                    SetCursor(Some(cur));
                }
                LRESULT(1)
            }
            WM_MOUSEWHEEL => {
                if app.link_peek_expanded {
                    let delta = ((wparam.0 >> 16) as i16) as i32;
                    let step = app.scale(32);
                    app.link_peek_read_scroll =
                        (app.link_peek_read_scroll - (delta / 120) * step).clamp(0, app.scale(600));
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            windows::Win32::UI::WindowsAndMessaging::WM_MBUTTONUP => {
                webview::post_panel_message(app.hwnd, "peek:open_bg".to_string());
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                app.link_peek_entered = true;
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let ctx = app.link_peek_context();
                let sec = if app.link_peek_loading {
                    ui::link_peek_view::classify_url_security(&app.link_peek_effective_url())
                } else {
                    app.link_peek_meta.security
                };
                let has_chips = !ui::link_peek_view::build_meta_chips(
                    &app.link_peek_meta,
                    &ctx,
                    sec,
                    app.language.is_en(),
                )
                .is_empty();
                let lay = ui::link_peek_view::layout_card(
                    rc.right - rc.left,
                    rc.bottom - rc.top,
                    app.dpi,
                    app.language.is_en(),
                    app.link_peek_meta.preview_img.is_some(),
                    has_chips,
                    !app.link_peek_meta.reader_text.trim().is_empty(),
                    app.link_peek_expanded,
                );
                let hit = ui::link_peek_view::hit_test_card(&lay, x, y);
                if hit != app.link_peek_hover {
                    app.link_peek_hover = hit;
                    let _ = InvalidateRect(Some(hwnd), None, false);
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
                if app.link_peek_hover != ui::link_peek_view::PeekBtn::None {
                    app.link_peek_hover = ui::link_peek_view::PeekBtn::None;
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                let in_grace = app
                    .link_peek_grace_until
                    .is_some_and(|until| Instant::now() < until);
                if app.link_peek_entered && !app.link_peek_pinned && !in_grace {
                    webview::post_panel_message(app.hwnd, "peek:close".to_string());
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let ctx = app.link_peek_context();
                let sec = if app.link_peek_loading {
                    ui::link_peek_view::classify_url_security(&app.link_peek_effective_url())
                } else {
                    app.link_peek_meta.security
                };
                let has_chips = !ui::link_peek_view::build_meta_chips(
                    &app.link_peek_meta,
                    &ctx,
                    sec,
                    app.language.is_en(),
                )
                .is_empty();
                let lay = ui::link_peek_view::layout_card(
                    rc.right - rc.left,
                    rc.bottom - rc.top,
                    app.dpi,
                    app.language.is_en(),
                    app.link_peek_meta.preview_img.is_some(),
                    has_chips,
                    !app.link_peek_meta.reader_text.trim().is_empty(),
                    app.link_peek_expanded,
                );
                match ui::link_peek_view::hit_test_card(&lay, x, y) {
                    ui::link_peek_view::PeekBtn::OpenTab => {
                        webview::post_panel_message(app.hwnd, "peek:open_tab".to_string());
                    }
                    ui::link_peek_view::PeekBtn::SplitView => {
                        webview::post_panel_message(app.hwnd, "peek:split".to_string());
                    }
                    ui::link_peek_view::PeekBtn::BurnTab => {
                        webview::post_panel_message(app.hwnd, "peek:burn".to_string());
                    }
                    ui::link_peek_view::PeekBtn::CopyUrl => {
                        webview::post_panel_message(app.hwnd, "peek:copy".to_string());
                    }
                    ui::link_peek_view::PeekBtn::ToggleRead => {
                        webview::post_panel_message(app.hwnd, "peek:toggle_read".to_string());
                    }
                    ui::link_peek_view::PeekBtn::Pin => {
                        webview::post_panel_message(app.hwnd, "peek:pin".to_string());
                    }
                    ui::link_peek_view::PeekBtn::Close => {
                        webview::post_panel_message(app.hwnd, "peek:close".to_string());
                    }
                    ui::link_peek_view::PeekBtn::None => {}
                }
                LRESULT(0)
            }
            WM_KEYDOWN => {
                if wparam.0 == 0x1B {
                    webview::post_panel_message(app.hwnd, "peek:close".to_string());
                }
                LRESULT(0)
            }
            WM_ACTIVATE => {
                if (wparam.0 & 0xFFFF) == 0 && !app.link_peek_pinned {
                    webview::post_panel_message(app.hwnd, "peek:close".to_string());
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// Wndproc jendela overlay sidebar peek transparan + DWM Acrylic blur (mode FullScreen).
/// Melayang di atas halaman WebView2 tanpa menggeser lebar halaman web.
extern "system" fn peek_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let Some(app_ptr) = app_from_hwnd(hwnd) else {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        };
        let app = &mut *app_ptr;
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let _hdc = BeginPaint(hwnd, &mut ps);
                app.paint_peek();
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_CTLCOLOREDIT => {
                let c = app.active_colors();
                let hdc = HDC(wparam.0 as *mut core::ffi::c_void);
                SetTextColor(hdc, colorref(c.text));
                SetBkColor(hdc, colorref(c.field));
                SetBkMode(hdc, OPAQUE);
                LRESULT(app.edit_brush.0 as isize)
            }
            WM_COMMAND => {
                let notify = ((wparam.0 >> 16) & 0xffff) as u32;
                if lparam.0 == app.edit.0 as isize {
                    if notify == EN_SETFOCUS {
                        app.address_focused = true;
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    } else if notify == EN_KILLFOCUS {
                        app.address_focused = false;
                        let fg = GetFocus();
                        if fg != app.popup {
                            app.close_suggestions();
                        }
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    } else if notify == EN_CHANGE
                        && !app.suppress_edit_change.get()
                        && app.edit_mode == EditMode::Address
                    {
                        app.update_suggestions();
                    }
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                app.hide_tooltip();
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                let hit = ui::peek_hit_test(app, x, y);
                // Klik di kapsul address bar pada overlay peek: keluar FullScreen & fokus EDIT.
                if hit == Hit::None {
                    let lay = ui::layout_peek(app);
                    if x >= lay.address.left
                        && x < lay.bookmark_star.left
                        && y >= lay.address.top
                        && y < lay.address.bottom
                    {
                        app.sidebar_open = true;
                        app.set_zen_mode(false);
                        let _ = SetFocus(Some(app.edit));
                        SendMessageW(app.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
                        return LRESULT(0);
                    }
                }
                app.pressed = hit;
                if let Hit::Tab(i) = hit {
                    app.begin_sidebar_drag(i, y, true, hwnd);
                }
                app.on_click(hit);
                app.invalidate();
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                app.cancel_sidebar_drag();
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let dragged = app.finish_sidebar_drag(true);
                if matches!(app.pressed, Hit::Tab(_))
                    && !dragged
                    && !app.sidebar_open
                    && !app.zen_mode
                    && app.zen_peek
                {
                    app.zen_peek = false;
                    app.sync_peek();
                }
                app.pressed = Hit::None;
                app.invalidate();
                LRESULT(0)
            }
            WM_LBUTTONDBLCLK => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                if let Hit::FolderHeader(fid) = ui::peek_hit_test(app, x, y) {
                    app.toggle_folder(fid);
                    app.start_rename_folder(fid);
                }
                LRESULT(0)
            }
            WM_MBUTTONDOWN => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                match ui::peek_hit_test(app, x, y) {
                    Hit::Tab(i) | Hit::CloseTab(i) | Hit::MuteTab(i) => app.close_tab(i),
                    Hit::Bookmark(i) => {
                        if let Some(url) = app.bookmarks.get(i).map(|b| b.url.clone()) {
                            app.new_tab_in_folder(&url, Origin::Bookmark, 0, 0, false);
                        }
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                match ui::peek_hit_test(app, x, y) {
                    Hit::Tab(i) | Hit::CloseTab(i) | Hit::MuteTab(i) => {
                        app.show_tab_context_menu(i, x, y);
                    }
                    Hit::FolderHeader(fid) | Hit::FolderNewTab(fid) => {
                        app.show_folder_context_menu(fid, x, y);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                if app.update_sidebar_drag(y, true) {
                    return LRESULT(0);
                }
                let hit = ui::peek_hit_test(app, x, y);
                if hit != app.hover {
                    app.hover = hit;
                    app.hide_tooltip();
                    if ui::tooltip_text(app, hit).is_some() {
                        let _ = SetTimer(Some(app.hwnd), TOOLTIP_TIMER_ID, 450, None);
                    }
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let mut pt = POINT {
                    x: (lparam.0 & 0xffff) as i16 as i32,
                    y: ((lparam.0 >> 16) & 0xffff) as i16 as i32,
                };
                let _ = ScreenToClient(hwnd, &mut pt);
                let delta = ((wparam.0 >> 16) & 0xffff) as i16 as i32;
                if pt.x >= 0 && pt.x < app.scale(ui::RAIL_W) && delta != 0 {
                    app.rail_wheel_accum += delta;
                    while app.rail_wheel_accum >= 120 {
                        app.rail_wheel_accum -= 120;
                        app.cycle_visible_tab(-1);
                    }
                    while app.rail_wheel_accum <= -120 {
                        app.rail_wheel_accum += 120;
                        app.cycle_visible_tab(1);
                    }
                    return LRESULT(0);
                }
                let lay = ui::layout_peek(app);
                if lay.sidebar_scroll_max > 0 {
                    if matches!(app.edit_mode, EditMode::RenameFolder(_)) {
                        app.end_edit();
                    }
                    app.sidebar_scroll =
                        (app.sidebar_scroll - delta / 2).clamp(0, lay.sidebar_scroll_max);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_SETCURSOR => {
                let cur = if app.hover == Hit::None {
                    IDC_ARROW
                } else {
                    IDC_HAND
                };
                if let Ok(c) = LoadCursorW(None, cur) {
                    SetCursor(Some(c));
                    return LRESULT(1);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// Wndproc popover menu Ruang: jendela popup sendiri supaya
/// tidak tertutup HWND WebView2 (airspace). Tutup saat klik di
/// luar (kehilangan aktivasi) atau Esc.
extern "system" fn popup_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let Some(app_ptr) = app_from_hwnd(hwnd) else {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        };
        let app = &mut *app_ptr;
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let _hdc = BeginPaint(hwnd, &mut ps);
                app.paint_popup();
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_LBUTTONDOWN => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                let hit = ui::popup_hit_test(app, x, y);
                app.pressed = hit;
                let _ = SetCapture(hwnd);
                app.on_click(hit);
                app.invalidate();
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                app.pressed = Hit::None;
                let _ = ReleaseCapture();
                app.invalidate();
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                let hit = ui::popup_hit_test(app, x, y);
                if hit != app.hover {
                    app.hover = hit;
                    app.invalidate();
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
                app.hover = Hit::None;
                app.invalidate();
                LRESULT(0)
            }
            WM_KEYDOWN if wparam.0 == VK_ESCAPE.0 as usize => {
                if app.link_peek_hwnd.is_some() {
                    app.close_link_peek();
                } else if webview::is_zap_picker_armed() {
                    app.cancel_element_picker();
                } else {
                    app.close_ruang_menu();
                    let _ = SetFocus(Some(app.hwnd));
                }
                LRESULT(0)
            }
            WM_ACTIVATE => {
                // WA_INACTIVE = 0: klik di luar popover menutupnya,
                // kecuali saat fokus pindah ke EDIT nama ruang baru di dalam popover.
                if (wparam.0 & 0xffff) == 0
                    && app.ruang_menu_open
                    && app.edit_mode != EditMode::NewRuang
                {
                    app.last_popup_deactivate = Some(Instant::now());
                    app.close_ruang_menu();
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                app.close_ruang_menu();
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let Some(app_ptr) = app_from_hwnd(hwnd) else {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        };
        let app = &mut *app_ptr;

        match msg {
            WM_ACTIVATE => {
                app.window_active = (wparam.0 & 0xFFFF) != 0;
                app.sync_corner_mask();
                app.invalidate();
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CAPTURECHANGED => {
                app.cancel_sidebar_drag();
                LRESULT(0)
            }
            WM_SETTINGCHANGE => {
                app.reduced_motion = query_reduced_motion();
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            // Frameless: client mengisi seluruh jendela. Saat
            // maximized, client di-inset setebal frame sistem
            // supaya chrome tidak terpotong tepi layar/taskbar.
            WM_NCCALCSIZE => {
                if wparam.0 != 0 {
                    let params = &mut *(lparam.0 as *mut NCCALCSIZE_PARAMS);
                    if IsZoomed(hwnd).as_bool() {
                        let fx = GetSystemMetricsForDpi(SM_CXFRAME, app.dpi)
                            + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, app.dpi);
                        let fy = GetSystemMetricsForDpi(SM_CYFRAME, app.dpi)
                            + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, app.dpi);
                        params.rgrc[0].left += fx;
                        params.rgrc[0].right -= fx;
                        params.rgrc[0].top += fy;
                        params.rgrc[0].bottom -= fy;
                    }
                }
                LRESULT(0)
            }
            // Frameless hit test: tepi resize 8 arah, tombol
            // maximize HTMAXBUTTON (Snap Layout Windows 11),
            // kontrol/tab HTCLIENT, ruang kosong baris 1+2
            // HTCAPTION untuk drag dan klik dua kali maximize.
            WM_NCHITTEST => {
                let mut pt = POINT {
                    x: (lparam.0 & 0xffff) as i16 as i32,
                    y: ((lparam.0 >> 16) & 0xffff) as i16 as i32,
                };
                let _ = ScreenToClient(hwnd, &mut pt);
                let (x, y) = (pt.x, pt.y);
                let lay = ui::layout(app);
                let inside = |r: &RECT| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
                if inside(&lay.maximize) {
                    return LRESULT(HTMAXBUTTON as isize);
                }
                if inside(&lay.minimize) || inside(&lay.close_window) {
                    return LRESULT(HTCLIENT as isize);
                }
                if !IsZoomed(hwnd).as_bool() {
                    let b = app.scale(8);
                    let left = x < b;
                    let right = x >= app.client_w - b;
                    let top = y < b;
                    let bottom = y >= app.client_h - b;
                    let ht = match (left, right, top, bottom) {
                        (true, _, true, _) => HTTOPLEFT,
                        (_, true, true, _) => HTTOPRIGHT,
                        (true, _, _, true) => HTBOTTOMLEFT,
                        (_, true, _, true) => HTBOTTOMRIGHT,
                        (true, _, _, _) => HTLEFT,
                        (_, true, _, _) => HTRIGHT,
                        (_, _, true, _) => HTTOP,
                        (_, _, _, true) => HTBOTTOM,
                        _ => 0,
                    };
                    if ht != 0 {
                        return LRESULT(ht as isize);
                    }
                }
                if ui::hit_test(app, x, y) != Hit::None {
                    return LRESULT(HTCLIENT as isize);
                }
                if y < app.scale(ui::TOPBAR_H) {
                    return LRESULT(HTCAPTION as isize);
                }
                LRESULT(HTCLIENT as isize)
            }
            WM_NCLBUTTONDOWN => {
                if wparam.0 == HTMAXBUTTON as usize {
                    app.pressed = Hit::Maximize;
                    app.invalidate_chrome();
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_NCLBUTTONUP => {
                if wparam.0 == HTMAXBUTTON as usize {
                    app.pressed = Hit::None;
                    app.toggle_maximize();
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_NCMOUSEMOVE => {
                let hit = if wparam.0 == HTMAXBUTTON as usize {
                    Hit::Maximize
                } else {
                    Hit::None
                };
                if hit != app.hover {
                    app.hover = hit;
                    app.invalidate_chrome();
                }
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE | TME_NONCLIENT,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_NCMOUSELEAVE => {
                if app.hover == Hit::Maximize || app.pressed == Hit::Maximize {
                    app.hover = Hit::None;
                    app.pressed = Hit::None;
                    app.invalidate_chrome();
                }
                LRESULT(0)
            }
            WM_GETMINMAXINFO => {
                let info = &mut *(lparam.0 as *mut MINMAXINFO);
                info.ptMinTrackSize.x = app.scale(760);
                info.ptMinTrackSize.y = app.scale(480);
                LRESULT(0)
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let _hdc = BeginPaint(hwnd, &mut ps);
                app.paint_main();
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_MOVE => {
                app.sync_corner_mask();
                app.pet_sync_and_paint();
                LRESULT(0)
            }
            WM_SIZE => {
                if wparam.0 == SIZE_MINIMIZED as usize {
                    app.pet_sync_and_paint();
                    return LRESULT(0);
                }
                app.client_w = (lparam.0 & 0xffff) as i32;
                app.client_h = ((lparam.0 >> 16) & 0xffff) as i32;
                if wparam.0 == SIZE_MAXIMIZED as usize {
                    app.is_maximized = true;
                } else if wparam.0 == SIZE_RESTORED as usize {
                    app.is_maximized = false;
                }
                app.layout_children();
                app.pet_invalidate_ledges();
                app.pet_sync_and_paint();
                app.invalidate();
                LRESULT(0)
            }
            WM_DPICHANGED => {
                app.close_link_peek();
                app.dpi = ((wparam.0 & 0xffff) as u32).max(96);
                // Rect saran sistem untuk DPI monitor baru.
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
                app.refresh_edit_font();
                app.layout_children();
                app.pet_invalidate_ledges();
                app.pet_sync_and_paint();
                app.invalidate();
                LRESULT(0)
            }
            WM_CLIPBOARDUPDATE => {
                // Tunda 60ms agar Chromium/WebView2 selesai menulis seluruh format
                // clipboard & melepas kunci clipboard sebelum Pet membacanya.
                if app.pet.enabled {
                    let _ = SetTimer(Some(hwnd), CLIPBOARD_DEFER_TIMER_ID, 60, None);
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                // Notifikasi fokus EDIT address bar untuk cincin
                // aksen address pill.
                let notify = ((wparam.0 >> 16) & 0xffff) as u32;
                if lparam.0 == app.edit.0 as isize {
                    if notify == EN_SETFOCUS {
                        app.address_focused = true;
                        app.invalidate_chrome();
                    } else if notify == EN_KILLFOCUS {
                        app.address_focused = false;
                        // Jangan tutup dropdown jika klik diarahkan ke jendela popup itu sendiri.
                        let fg = GetFocus();
                        if fg != app.popup {
                            app.close_suggestions();
                        }
                        app.invalidate_chrome();
                    } else if notify == EN_CHANGE && !app.suppress_edit_change.get() {
                        app.pet_on_key_tap();
                        if app.edit_mode == EditMode::Find {
                            app.find_query = app.address_text();
                            app.run_find(0);
                        } else if app.edit_mode == EditMode::Address {
                            app.update_suggestions();
                        }
                    }
                }
                LRESULT(0)
            }
            WM_ADDR_NAV => {
                let len = app.suggestions.len();
                if len > 0 {
                    let down = wparam.0 != 0;
                    app.suggestion_sel = Some(match app.suggestion_sel {
                        None => {
                            if down {
                                0
                            } else {
                                len - 1
                            }
                        }
                        Some(i) if down => (i + 1) % len,
                        Some(i) => (i + len - 1) % len,
                    });
                    let _ = InvalidateRect(Some(app.popup), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                app.hide_tooltip();
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                let hit = ui::hit_test(app, x, y);
                app.pressed = hit;
                app.focus_hit = Hit::None;
                let _ = SetCapture(hwnd);
                if hit == Hit::PanelScrollbar || hit == Hit::SettingsScrollbar {
                    let lay = ui::layout(app);
                    let bar = if hit == Hit::PanelScrollbar {
                        lay.panel_scrollbar
                    } else {
                        lay.settings_scrollbar
                    };
                    if let Some((track, thumb)) = bar {
                        let max_scroll = if hit == Hit::PanelScrollbar {
                            lay.panel_scroll_max
                        } else {
                            lay.settings_scroll_max
                        };
                        app.scroll_drag = Some(ScrollDrag {
                            settings: hit == Hit::SettingsScrollbar,
                            grab_dy: if y >= thumb.top && y < thumb.bottom {
                                y - thumb.top
                            } else {
                                (thumb.bottom - thumb.top) / 2
                            },
                            track_top: track.top,
                            track_h: track.bottom - track.top,
                            thumb_h: thumb.bottom - thumb.top,
                            max_scroll,
                        });
                        let _ = SetCapture(hwnd);
                        app.drag_scrollbar(y);
                    }
                } else {
                    if let Hit::Tab(i) = hit {
                        app.begin_sidebar_drag(i, y, false, hwnd);
                    }
                    app.on_click(hit);
                }
                app.invalidate();
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                app.pressed = Hit::None;
                app.scroll_drag = None;
                let _ = app.finish_sidebar_drag(false);
                let _ = ReleaseCapture();
                app.invalidate();
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                // Klik kanan bookmark menghapusnya; klik kanan tab/folder membuka menu konteks.
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                match ui::hit_test(app, x, y) {
                    Hit::Bookmark(i) | Hit::BookmarkDelete(i) => app.delete_bookmark(i),
                    Hit::Tab(i) | Hit::CloseTab(i) | Hit::MuteTab(i) => {
                        app.show_tab_context_menu(i, x, y);
                    }
                    Hit::FolderHeader(fid) | Hit::FolderNewTab(fid) => {
                        app.show_folder_context_menu(fid, x, y);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_LBUTTONDBLCLK => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                if let Hit::FolderHeader(fid) = ui::hit_test(app, x, y) {
                    app.toggle_folder(fid);
                    app.start_rename_folder(fid);
                }
                LRESULT(0)
            }
            WM_MBUTTONDOWN => {
                // Klik tengah pada tab menutupnya; klik tengah pada bookmark membukanya di latar belakang.
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                match ui::hit_test(app, x, y) {
                    Hit::Tab(i) | Hit::CloseTab(i) | Hit::MuteTab(i) => app.close_tab(i),
                    Hit::Bookmark(i) => {
                        if let Some(url) = app.bookmarks.get(i).map(|b| b.url.clone()) {
                            app.new_tab_in_folder(&url, Origin::Bookmark, 0, 0, false);
                        }
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                if app.scroll_drag.is_some() {
                    app.drag_scrollbar(y);
                    return LRESULT(0);
                }
                if app.update_sidebar_drag(y, false) {
                    return LRESULT(0);
                }
                let hit = ui::hit_test(app, x, y);
                if hit != app.hover {
                    app.hover = hit;
                    app.hide_tooltip();
                    if ui::tooltip_text(app, hit).is_some() {
                        let _ = SetTimer(Some(hwnd), TOOLTIP_TIMER_ID, 450, None);
                    }
                    app.invalidate();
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
                app.hover = Hit::None;
                app.hide_tooltip();
                app.invalidate();
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                // lParam roda mouse adalah koordinat layar.
                let mut pt = POINT {
                    x: (lparam.0 & 0xffff) as i16 as i32,
                    y: ((lparam.0 >> 16) & 0xffff) as i16 as i32,
                };
                let _ = ScreenToClient(hwnd, &mut pt);
                let delta = ((wparam.0 >> 16) & 0xffff) as i16 as i32;
                let lay = ui::layout(app);
                let in_rail = !app.settings_open
                    && !app.firstrun_open
                    && pt.x >= 0
                    && pt.x < lay.rail_rect.right
                    && pt.y >= 0
                    && pt.y < app.client_h;
                if in_rail && delta != 0 {
                    app.rail_wheel_accum += delta;
                    while app.rail_wheel_accum >= 120 {
                        app.rail_wheel_accum -= 120;
                        app.cycle_visible_tab(-1);
                    }
                    while app.rail_wheel_accum <= -120 {
                        app.rail_wheel_accum += 120;
                        app.cycle_visible_tab(1);
                    }
                    return LRESULT(0);
                }
                let in_sidebar = lay
                    .sidebar_rect
                    .map(|r| pt.x >= r.left && pt.x < r.right && pt.y >= r.top && pt.y < r.bottom)
                    .unwrap_or(false);
                if in_sidebar && lay.sidebar_scroll_max > 0 {
                    if matches!(app.edit_mode, EditMode::RenameFolder(_)) {
                        app.end_edit();
                    }
                    app.sidebar_scroll =
                        (app.sidebar_scroll - delta / 2).clamp(0, lay.sidebar_scroll_max);
                    app.invalidate_chrome();
                    return LRESULT(0);
                }
                let in_panel = lay
                    .panel
                    .map(|r| pt.x >= r.left && pt.x < r.right && pt.y >= r.top && pt.y < r.bottom)
                    .unwrap_or(false);
                if in_panel && pt.y < lay.panel.map(|r| r.top).unwrap_or(0) + app.scale(44) {
                    // Strip tab panel digulir horizontal.
                    app.panel_tabs_scroll = (app.panel_tabs_scroll - delta / 2)
                        .clamp(0, ui::panel_tabs_scroll_max(app));
                    app.invalidate();
                } else if in_panel && app.panel_tab != PanelTab::Ai && !app.edit_mode.is_multi() {
                    app.panel_scroll =
                        (app.panel_scroll - delta / 2).clamp(0, lay.panel_scroll_max.max(0));
                    app.layout_children();
                    app.invalidate();
                } else if app.settings_open {
                    app.settings_scroll = (app.settings_scroll - delta / 2).clamp(
                        0,
                        lay.settings_scroll_max.clamp(0, ui::SETTINGS_SCROLL_MAKS),
                    );
                    app.layout_children();
                    app.invalidate();
                } else if app.panel_open
                    && app.panel_tab != PanelTab::Ai
                    && !app.edit_mode.is_multi()
                {
                    app.panel_scroll =
                        (app.panel_scroll - delta / 2).clamp(0, lay.panel_scroll_max.max(0));
                    app.layout_children();
                    app.invalidate();
                }
                LRESULT(0)
            }
            WM_SETCURSOR => {
                // Kursor resize tepi frameless milik sistem; hanya
                // area klien yang memakai tangan/panah chrome.
                if (lparam.0 & 0xffff) as u32 != HTCLIENT {
                    return DefWindowProcW(hwnd, msg, wparam, lparam);
                }
                let cursor = if app.hover == Hit::None {
                    IDC_ARROW
                } else {
                    IDC_HAND
                };
                if let Ok(c) = LoadCursorW(None, cursor) {
                    SetCursor(Some(c));
                    return LRESULT(1);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CTLCOLOREDIT => {
                let c = app.active_colors();
                let hdc = HDC(wparam.0 as *mut core::ffi::c_void);
                SetTextColor(hdc, colorref(c.text));
                SetBkColor(hdc, colorref(c.field));
                SetBkMode(hdc, OPAQUE);
                LRESULT(app.edit_brush.0 as isize)
            }
            WM_ADDRESS_ENTER => {
                match app.edit_mode {
                    EditMode::Address => {
                        app.address_enter((lparam.0 & 2) != 0);
                        let _ = SetFocus(Some(hwnd));
                    }
                    EditMode::Find => {
                        app.find_query = app.address_text();
                        let dir = if (lparam.0 & 1) != 0 { -1 } else { 1 };
                        app.run_find(dir);
                    }
                    EditMode::Purpose => {
                        let purpose = app.address_text().trim().to_string();
                        if let Some(tab) = app.tabs.get_mut(app.active) {
                            tab.purpose = purpose;
                        }
                        app.dirty = true;
                        app.end_edit();
                    }
                    EditMode::NewKlaim => {
                        let text = app.address_text().trim().to_string();
                        if !text.is_empty() {
                            let id = app.next_klaim_id;
                            app.next_klaim_id += 1;
                            app.klaims.push(Klaim {
                                id,
                                ruang: app.active_ruang,
                                text,
                                kapsul_ids: Vec::new(),
                            });
                            app.selected_klaim = Some(id);
                            app.dirty = true;
                        }
                        app.end_edit();
                    }
                    EditMode::AwakeDomain => {
                        let domain = app.address_text();
                        app.add_awake_domain(&domain);
                        app.end_edit();
                    }
                    EditMode::AiCustomUrl => {
                        let input = app.address_text();
                        match settings::normalize_custom_url(&input) {
                            Some(url) => {
                                app.ai_custom_url = url;
                                app.end_edit();
                                app.set_ai_service(AiService::Custom);
                                app.toast(
                                    app.tr(
                                        "URL kustom layanan AI disimpan",
                                        "Custom AI service URL saved",
                                    )
                                    .to_string(),
                                );
                            }
                            None => {
                                app.toast(
                                    app.tr(
                                        "URL kustom tidak dikenali",
                                        "Custom URL not recognized",
                                    )
                                    .to_string(),
                                );
                                app.end_edit();
                            }
                        }
                    }
                    EditMode::NewPromptTitle => {
                        let title = app.address_text().trim().to_string();
                        if title.is_empty() {
                            app.toast(
                                app.tr("Judul prompt kosong", "Prompt title is empty")
                                    .to_string(),
                            );
                            app.end_edit();
                        } else {
                            app.prompt_draft_title = title;
                            app.editing_prompt = None;
                            app.start_multi_edit(EditMode::PromptBody, "", false, false);
                        }
                    }
                    EditMode::EditPromptTitle => {
                        let title = app.address_text().trim().to_string();
                        if !title.is_empty() {
                            if let Some(id) = app.editing_prompt {
                                if let Some(pr) = app.prompts.iter_mut().find(|pr| pr.id == id) {
                                    pr.title = prompt::truncate_chars(&title, 120);
                                    app.dirty = true;
                                }
                            }
                        }
                        app.end_edit();
                    }
                    EditMode::PromptBody | EditMode::AiResult => {
                        // Ctrl+Enter di EDIT multiline.
                        if app.simpan_edit_multi() {
                            app.end_edit();
                        }
                    }
                    EditMode::PromptVersionView => {
                        app.end_edit();
                    }
                    EditMode::NewRuang => {
                        let name = app.address_text();
                        app.edit_mode = EditMode::Address;
                        app.sync_address_cue_banner();
                        app.ruang_menu_open = false;
                        app.add_ruang(&name);
                        let url = app
                            .tabs
                            .get(app.active)
                            .map(|t| t.url.clone())
                            .unwrap_or_default();
                        app.layout_children();
                        app.set_address_text(&url);
                        let _ = SetFocus(Some(hwnd));
                    }
                    EditMode::RenameRuang(id) => {
                        let name = app.address_text();
                        app.edit_mode = EditMode::Address;
                        app.sync_address_cue_banner();
                        app.rename_ruang(id, &name);
                        let url = app
                            .tabs
                            .get(app.active)
                            .map(|t| t.url.clone())
                            .unwrap_or_default();
                        app.layout_children();
                        app.set_address_text(&url);
                        app.invalidate();
                        let _ = SetFocus(Some(hwnd));
                    }
                    EditMode::RenameFolder(id) => {
                        let name = app.address_text();
                        app.edit_mode = EditMode::Address;
                        app.sync_address_cue_banner();
                        app.rename_folder(id, &name);
                        let url = app
                            .tabs
                            .get(app.active)
                            .map(|t| t.url.clone())
                            .unwrap_or_default();
                        app.layout_children();
                        app.set_address_text(&url);
                        app.invalidate();
                        let _ = SetFocus(Some(hwnd));
                    }
                }
                LRESULT(0)
            }
            WM_EDIT_CANCEL => {
                if app.edit_mode == EditMode::Find {
                    app.close_find();
                } else if app.edit_mode != EditMode::Address {
                    app.end_edit();
                } else {
                    app.close_suggestions();
                    let _ = SetFocus(Some(hwnd));
                }
                LRESULT(0)
            }
            webview::WM_TAB_EVENT => {
                app.on_tab_event(wparam.0, lparam.0);
                if app.panel_tab != PanelTab::Musik {
                    app.refresh_panel_ui();
                }
                LRESULT(0)
            }
            webview::WM_PANEL_MSG => {
                for msg in webview::take_panel_messages() {
                    app.on_panel_msg(&msg);
                }
                LRESULT(0)
            }
            webview::WM_ACCELERATOR => {
                handle_accelerator(app, wparam.0, lparam.0);
                LRESULT(0)
            }
            WM_BYOK_DONE => {
                let results = match BYOK_RESULTS.lock() {
                    Ok(mut q) => std::mem::take(&mut *q),
                    Err(_) => Vec::new(),
                };
                app.byok_busy = false;
                for res in results {
                    match res {
                        Ok(reply) => app.byok_messages.push((false, reply)),
                        Err(err) => app.byok_messages.push((false, format!("Error: {err}"))),
                    }
                }
                if app.panel_open && app.panel_tab == PanelTab::Byok {
                    app.refresh_panel_ui();
                }
                LRESULT(0)
            }
            WM_UPDATE_DONE => {
                app.update_checking = false;
                let silent = wparam.0 == 1;
                let res = UPDATE_RESULT.lock().ok().and_then(|mut s| s.take());
                if let Some(outcome) = res {
                    match outcome {
                        crate::updater::UpdateOutcome::UpToDate(v) => {
                            if !silent {
                                let msg = format!(
                                    "{} ({v})",
                                    app.tr("Sudah versi terbaru", "Up to date")
                                );
                                app.update_note = Some(msg.clone());
                                app.toast(msg);
                            }
                        }
                        crate::updater::UpdateOutcome::Available {
                            tag,
                            setup_url,
                            sha256_url,
                        } => {
                            let msg = if silent {
                                format!(
                                    "{} {tag} — {}",
                                    app.tr("Pembaruan tersedia:", "Update available:"),
                                    app.tr(
                                        "buka Pengaturan → Data & Tentang",
                                        "open Settings → Data & About"
                                    )
                                )
                            } else {
                                format!(
                                    "{} {tag}",
                                    app.tr("Pembaruan tersedia:", "Update available:")
                                )
                            };
                            app.update_available = Some((tag, setup_url, sha256_url));
                            app.update_note = Some(msg.clone());
                            app.toast(msg);
                        }
                        crate::updater::UpdateOutcome::Error(e) => {
                            if !silent {
                                app.update_note = Some(e.clone());
                                app.toast(e);
                            }
                        }
                    }
                }
                app.invalidate();
                LRESULT(0)
            }
            music_ops::WM_MUSIC_READY => {
                app.on_music_ready();
                LRESULT(0)
            }
            WM_EXT_DONE => {
                app.ext_busy = false;
                let res = EXT_INSTALL_RESULT.lock().ok().and_then(|mut s| s.take());
                if let Some(outcome) = res {
                    match outcome {
                        Ok(rec) => app.finish_install_extension(rec),
                        Err(err) => {
                            app.ext_status = Some(err.clone());
                            app.toast(err);
                        }
                    }
                }
                if app.panel_open && app.panel_tab == PanelTab::Ekstensi {
                    app.refresh_panel_ui();
                }
                LRESULT(0)
            }
            WM_HEARTBEAT_PING => {
                crate::bug_report::pong();
                LRESULT(0)
            }
            WM_LAZY_INIT => {
                let urls = std::mem::take(&mut app.pending_startup_urls);
                if !app.firstrun_open || !urls.is_empty() {
                    let visible = app.visible_tabs();
                    if visible.is_empty() && urls.is_empty() {
                        let home = app.home_url();
                        app.new_tab(&home, Origin::Manual, 0);
                    } else if !visible.is_empty() {
                        app.active = visible[0];
                        let (ruang, id) = (app.tabs[app.active].ruang, app.tabs[app.active].id);
                        app.last_tab_per_ruang.insert(ruang, id);
                        app.sync_active();
                    }
                    if !urls.is_empty() {
                        app.settings_open = false;
                        app.firstrun_open = false;
                        for url in &urls {
                            app.new_tab(url, Origin::Tautan, 0);
                        }
                    }
                    app.ram_bytes = app.measure_ram();
                    if app.auto_update_check && !app.is_private {
                        app.trigger_update_check_silent();
                    }
                    if !app.is_private {
                        if let Some(dir) = launara_data_dir() {
                            if let Some(crash) = crate::bug_report::take_pending_crash(&dir) {
                                app.show_bug_report_popover(Some(crash));
                            }
                        }
                    }
                    app.invalidate();
                }
                LRESULT(0)
            }
            WM_TIMER => {
                if wparam.0 == TOOLTIP_TIMER_ID {
                    let _ = KillTimer(Some(hwnd), TOOLTIP_TIMER_ID);
                    if !app.ruang_menu_open && app.suggestions.is_empty() {
                        if let (Some(text), Some(anchor)) = (
                            ui::tooltip_text(app, app.hover),
                            ui::hit_rect(app, app.hover),
                        ) {
                            app.tooltip = Some((text, anchor));
                            app.sync_popup();
                        }
                    }
                } else if wparam.0 == ZEN_TIMER_ID {
                    app.on_zen_timer();
                } else if wparam.0 == PEEK_ANIM_TIMER_ID {
                    app.on_peek_anim_timer();
                } else if wparam.0 == DRAG_ANIM_TIMER_ID {
                    app.on_drag_anim_timer();
                } else if wparam.0 == LINK_PEEK_LEAVE_TIMER_ID {
                    app.on_link_peek_leave_timer();
                } else if wparam.0 == pet_ops::PET_ANIM_TIMER_ID {
                    app.on_pet_anim_timer();
                } else if wparam.0 == CLIPBOARD_DEFER_TIMER_ID {
                    let _ = KillTimer(Some(hwnd), CLIPBOARD_DEFER_TIMER_ID);
                    app.on_clipboard_update();
                } else {
                    app.on_timer();
                }
                LRESULT(0)
            }
            WM_COPYDATA => {
                if lparam.0 == 0 {
                    return LRESULT(0);
                }
                let cds = &*(lparam.0 as *const COPYDATASTRUCT);
                if cds.dwData == COPYDATA_OPEN_URLS {
                    if IsIconic(hwnd).as_bool() {
                        let _ = ShowWindow(hwnd, SW_RESTORE);
                    }
                    let _ = SetForegroundWindow(hwnd);
                    if !cds.lpData.is_null() && cds.cbData > 0 {
                        let slice = std::slice::from_raw_parts(
                            cds.lpData as *const u8,
                            cds.cbData as usize,
                        );
                        let urls = decode_copydata_urls(slice);
                        if !urls.is_empty() {
                            app.settings_open = false;
                            app.firstrun_open = false;
                            for u in &urls {
                                app.new_tab(u, Origin::Tautan, 0);
                            }
                        }
                    }
                    return LRESULT(1);
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                if webview::has_active_downloads() {
                    let msg = if app.language.is_en() {
                        w!("A download is still in progress. Close Launara and cancel active downloads?")
                    } else {
                        w!("Masih ada unduhan berjalan. Tutup Launara dan batalkan unduhan aktif?")
                    };
                    let ans = MessageBoxW(
                        Some(hwnd),
                        msg,
                        w!("Launara"),
                        windows::Win32::UI::WindowsAndMessaging::MB_YESNO
                            | windows::Win32::UI::WindowsAndMessaging::MB_ICONWARNING,
                    );
                    if ans != windows::Win32::UI::WindowsAndMessaging::IDYES {
                        return LRESULT(0);
                    }
                }
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                crate::bug_report::stop_freeze_watchdog();
                let _ = KillTimer(Some(hwnd), TIMER_ID);
                let _ = KillTimer(Some(hwnd), TOOLTIP_TIMER_ID);
                let _ = KillTimer(Some(hwnd), ZEN_TIMER_ID);
                let _ = KillTimer(Some(hwnd), PEEK_ANIM_TIMER_ID);
                let _ = KillTimer(Some(hwnd), CLIPBOARD_DEFER_TIMER_ID);
                if app.clipboard_listener_ok {
                    let _ = RemoveClipboardFormatListener(hwnd);
                    app.clipboard_listener_ok = false;
                }
                app.close_pet_window();
                // Simpan posisi & ukuran jendela terakhir (multi-monitor aman).
                let mut wp = windows::Win32::UI::WindowsAndMessaging::WINDOWPLACEMENT {
                    length: std::mem::size_of::<
                        windows::Win32::UI::WindowsAndMessaging::WINDOWPLACEMENT,
                    >() as u32,
                    ..Default::default()
                };
                if windows::Win32::UI::WindowsAndMessaging::GetWindowPlacement(hwnd, &mut wp)
                    .is_ok()
                {
                    let rc = wp.rcNormalPosition;
                    app.win_x = rc.left;
                    app.win_y = rc.top;
                    app.win_w = (rc.right - rc.left).max(480);
                    app.win_h = (rc.bottom - rc.top).max(360);
                    app.win_max = wp.showCmd
                        == windows::Win32::UI::WindowsAndMessaging::SW_SHOWMAXIMIZED.0 as u32;
                    if !app.is_private && !app.firstrun_open {
                        app.save_config();
                    }
                }
                if app.clear_on_exit && !app.is_private {
                    app.clear_browsing_data();
                } else {
                    app.save_data();
                }
                if app.music.current.is_some() {
                    app.music.dirty = true;
                }
                app.music_save_if_dirty();
                webview::deny_all_pending_permissions();
                webview::complete_all_pending_popups();
                webview::cancel_all_downloads();
                if let Some(view) = app.music_audio_view.take() {
                    view.close();
                }
                if let Some(view) = app.pantau_view.take() {
                    view.close();
                }
                app.close_link_peek();
                if let Some(pv) = app.ext_popover_view.take() {
                    pv.close();
                }
                if let Some(h) = app.ext_popover_hwnd.take() {
                    if windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(h)).as_bool() {
                        let _ = DestroyWindow(h);
                    }
                }
                if let Some(h) = app.ext_popup_hwnd.take() {
                    if windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(h)).as_bool() {
                        let _ = DestroyWindow(h);
                    }
                }
                app.close_ai_view();
                app.close_panel_view();
                // Tutup semua controller sebelum jendela hilang.
                for tab in app.tabs.drain(..) {
                    if let Some(view) = tab.view {
                        view.close();
                    }
                }
                if !app.edit_brush.is_invalid() {
                    let _ = DeleteObject(app.edit_brush.into());
                    app.edit_brush = Default::default();
                }
                if !app.edit_font.is_invalid() {
                    let _ = DeleteObject(app.edit_font.into());
                    app.edit_font = Default::default();
                }
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// Buat jendela, environment WebView2, tab pertama, lalu message loop.
pub fn run() -> Result<(), String> {
    unsafe {
        let raw_args: Vec<String> = std::env::args().collect();
        let custom_dir = crate::ipc::parse_data_dir_arg(&raw_args)
            .or_else(|| {
                std::env::var_os("LAUNARA_DATA_DIR")
                    .map(PathBuf::from)
                    .filter(|p| !p.as_os_str().is_empty())
            })
            .map(|dir| {
                if dir.is_absolute() {
                    dir
                } else {
                    std::env::current_dir()
                        .map(|cwd| cwd.join(&dir))
                        .unwrap_or(dir)
                }
            });
        if let Some(ref dir) = custom_dir {
            let _ = std::fs::create_dir_all(dir);
            let _ = CUSTOM_DATA_DIR.set(dir.clone());
        }
        let resolved_data_dir = launara_data_dir();
        if let Some(ref dir) = resolved_data_dir {
            crate::bug_report::install_panic_hook(dir.clone());
        }
        crate::bug_report::record_breadcrumb("startup");
        let default_appdata_dir =
            std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("Launara"));
        let is_isolated = custom_dir.is_some()
            || match (&resolved_data_dir, &default_appdata_dir) {
                (Some(cur), Some(def)) => cur != def,
                _ => false,
            };
        let (mutex_name, class_name) =
            crate::ipc::single_instance_names(resolved_data_dir.as_deref(), is_isolated);
        let mutex_w: Vec<u16> = mutex_name.encode_utf16().chain(Some(0)).collect();
        let class_w: Vec<u16> = class_name.encode_utf16().chain(Some(0)).collect();

        let instance = GetModuleHandleW(None)
            .map(|h| HINSTANCE(h.0))
            .map_err(|e| format!("{e:?}"))?;

        let app_icon =
            LoadIconW(Some(instance), PCWSTR(std::ptr::without_provenance(1))).unwrap_or_default();
        let class = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(wndproc),
            hInstance: instance,
            hIcon: app_icon,
            lpszClassName: PCWSTR(class_w.as_ptr()),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&class);
        // Kelas popover menu Ruang (jendela popup sendiri).
        let popup_class = WNDCLASSW {
            lpfnWndProc: Some(popup_proc),
            hInstance: instance,
            lpszClassName: w!("LaunaraPopupWindow"),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&popup_class);
        // Kelas jendela popup OAuth (mempertahankan window.opener).
        let oauth_class = WNDCLASSW {
            lpfnWndProc: Some(oauth_popup_proc),
            hInstance: instance,
            hIcon: app_icon,
            lpszClassName: w!("LaunaraOAuthPopup"),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&oauth_class);
        // Kelas jendela popover Ekstensi modern sinkron tema (tutup otomatis saat klik luar).
        let ext_pop_class = WNDCLASSW {
            lpfnWndProc: Some(ext_popover_proc),
            hInstance: instance,
            lpszClassName: w!("LaunaraExtPopover"),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&ext_pop_class);
        // Kelas jendela pratinjau melayang Link Peek (*Intip Tautan*).
        let link_peek_class = WNDCLASSW {
            lpfnWndProc: Some(link_peek_proc),
            hInstance: instance,
            lpszClassName: w!("LaunaraLinkPeek"),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&link_peek_class);
        // Kelas jendela transparan Launara Pet + Radial Frosted-Glass Arc Menu.
        let pet_class = WNDCLASSW {
            style: windows::Win32::UI::WindowsAndMessaging::CS_DBLCLKS,
            lpfnWndProc: Some(pet_ops::pet_wnd_proc),
            hInstance: instance,
            lpszClassName: w!("LaunaraPetWindow"),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&pet_class);
        // Kelas jendela overlay sidebar peek transparan + blur (mode FullScreen).
        let peek_class = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(peek_proc),
            hInstance: instance,
            lpszClassName: w!("LaunaraPeekWindow"),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&peek_class);
        let host_class = WNDCLASSW {
            lpfnWndProc: Some(content_host_proc),
            hInstance: instance,
            lpszClassName: w!("LaunaraContentHost"),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&host_class);
        extern "system" fn corner_mask_proc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        let corner_class = WNDCLASSW {
            lpfnWndProc: Some(corner_mask_proc),
            hInstance: instance,
            lpszClassName: w!("LaunaraCornerMask"),
            ..Default::default()
        };
        RegisterClassW(&corner_class);

        let is_private = raw_args.iter().any(|a| a == "--private");
        let startup_urls = parse_startup_urls(&raw_args);
        let mut instance_mutex: Option<HANDLE> = None;
        if !is_private {
            if let Ok(mtx) = CreateMutexW(None, false, PCWSTR(mutex_w.as_ptr())) {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    if let Ok(existing) = FindWindowW(PCWSTR(class_w.as_ptr()), PCWSTR::null()) {
                        if !existing.is_invalid() {
                            let payload = startup_urls.join("\n");
                            let bytes = payload.as_bytes();
                            let cds = COPYDATASTRUCT {
                                dwData: COPYDATA_OPEN_URLS,
                                cbData: bytes.len() as u32,
                                lpData: if bytes.is_empty() {
                                    std::ptr::null_mut()
                                } else {
                                    bytes.as_ptr() as *mut core::ffi::c_void
                                },
                            };
                            SendMessageW(
                                existing,
                                WM_COPYDATA,
                                None,
                                Some(LPARAM(&cds as *const COPYDATASTRUCT as isize)),
                            );
                            if IsIconic(existing).as_bool() {
                                let _ = ShowWindow(existing, SW_RESTORE);
                            }
                            let _ = SetForegroundWindow(existing);
                        }
                    }
                    let _ = CloseHandle(mtx);
                    return Ok(());
                }
                instance_mutex = Some(mtx);
            }
        }
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            PCWSTR(class_w.as_ptr()),
            if is_private {
                w!("Launara (Privat)")
            } else {
                w!("Launara")
            },
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1280,
            800,
            None,
            None,
            Some(instance),
            None,
        )
        .map_err(|e| format!("{e:?}"))?;

        // Popover menu Ruang: popup dimiliki jendela utama,
        // tersembunyi sampai chip Ruang diklik.
        let popup = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("LaunaraPopupWindow"),
            PCWSTR::null(),
            WS_POPUP,
            0,
            0,
            340,
            120,
            Some(hwnd),
            None,
            Some(instance),
            None,
        )
        .map_err(|e| format!("{e:?}"))?;

        let peek_hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("LaunaraPeekWindow"),
            PCWSTR::null(),
            WS_POPUP | WS_CLIPCHILDREN,
            0,
            0,
            294,
            600,
            Some(hwnd),
            None,
            Some(instance),
            None,
        )
        .map_err(|e| format!("{e:?}"))?;

        let content_host = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("LaunaraContentHost"),
            PCWSTR::null(),
            WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN,
            0,
            0,
            800,
            600,
            Some(hwnd),
            None,
            Some(instance),
            None,
        )
        .map_err(|e| format!("{e:?}"))?;

        let corner_hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
            w!("LaunaraCornerMask"),
            PCWSTR::null(),
            WS_POPUP,
            0,
            0,
            12,
            12,
            Some(hwnd),
            None,
            Some(instance),
            None,
        )
        .map_err(|e| format!("{e:?}"))?;

        let edit = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("EDIT"),
            PCWSTR::null(),
            WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL),
            0,
            0,
            10,
            10,
            Some(hwnd),
            None,
            Some(instance),
            None,
        )
        .map_err(|e| format!("{e:?}"))?;
        let _ = SetWindowSubclass(edit, Some(edit_proc), 1, hwnd.0 as usize);
        // EDIT multiline kedua (isi prompt / hasil AI), tersembunyi
        // sampai panel Prompt/AI memakainya.
        let edit_multi = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("EDIT"),
            PCWSTR::null(),
            WS_CHILD | WINDOW_STYLE(ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN | WS_VSCROLL),
            0,
            0,
            10,
            10,
            Some(hwnd),
            None,
            Some(instance),
            None,
        )
        .map_err(|e| format!("{e:?}"))?;
        let _ = SetWindowSubclass(edit_multi, Some(multi_edit_proc), 2, hwnd.0 as usize);

        let cfg = load_config();
        // Placeholder address pill bilingual awal (ComCtl32 v6 RT_MANIFEST).
        let init_cue = if cfg.language.is_en() {
            w!("Search or enter URL...")
        } else {
            w!("Cari atau ketik alamat...")
        };
        SendMessageW(
            edit,
            EM_SETCUEBANNER,
            Some(WPARAM(1)),
            Some(LPARAM(init_cue.0 as isize)),
        );
        let theme_index = cfg.theme;
        // First-run hanya bila config.txt belum ada sama sekali (tidak di mode Privat).
        let firstrun = !is_private
            && settings::is_first_run(config_path().map(|p| p.exists()).unwrap_or(true));
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);

        let data_full = if is_private {
            store::Data {
                ruangs: vec![store::Ruang {
                    id: 1,
                    name: "Privat".to_string(),
                }],
                active_ruang: 1,
                ..Default::default()
            }
        } else {
            match data_path() {
                Some(path) => store::load(&path),
                None => store::Data::default(),
            }
        };
        // Perilaku awal: pulihkan sesi terakhir, atau halaman awal
        // baru di ruang Pribadi tanpa menghapus data lama (data lama
        // dipertahankan di `preserved` dan digabung saat menyimpan).
        let (data, preserved) = if is_private || cfg.startup_restore || firstrun {
            (data_full, None)
        } else {
            let pribadi = data_full
                .ruangs
                .iter()
                .find(|r| r.name == "Pribadi")
                .cloned()
                .unwrap_or(store::Ruang {
                    id: data_full.next_ruang_id,
                    name: "Pribadi".to_string(),
                });
            let fresh = store::Data {
                ruangs: vec![pribadi.clone()],
                active_ruang: pribadi.id,
                tabs: Vec::new(),
                arsip: Vec::new(),
                bookmarks: data_full.bookmarks.clone(),
                global_history: data_full.global_history.clone(),
                awake: data_full.awake.clone(),
                adblock_allow: data_full.adblock_allow.clone(),
                kapsuls: data_full.kapsuls.clone(),
                klaims: data_full.klaims.clone(),
                pantaus: data_full.pantaus.clone(),
                izins: data_full.izins.clone(),
                prompts: data_full.prompts.clone(),
                downloads: data_full.downloads.clone(),
                folders: data_full.folders.clone(),
                next_tab_id: data_full.next_tab_id,
                next_ruang_id: data_full.next_ruang_id.max(pribadi.id + 1),
                next_kapsul_id: data_full.next_kapsul_id,
                next_klaim_id: data_full.next_klaim_id,
                next_pantau_id: data_full.next_pantau_id,
                next_prompt_id: data_full.next_prompt_id,
                next_folder_id: data_full.next_folder_id,
            };
            (fresh, Some(data_full))
        };
        let (music_tx, music_rx) = std::sync::mpsc::channel();
        let (pet_ai_tx, pet_ai_rx) = std::sync::mpsc::channel();
        let app = Box::new(App {
            hwnd,
            popup,
            popup_shown: false,
            window_active: true,
            reduced_motion: query_reduced_motion(),
            peek_hwnd,
            peek_shown: false,
            edit_in_peek: false,
            content_host,
            corner_hwnd,
            edit_in_popup: false,
            last_popup_deactivate: None,
            renderer: Renderer::new(),
            edit,
            edit_multi,
            env: None,
            tabs: Vec::new(),
            active: 0,
            next_id: data.next_tab_id,
            ruangs: data.ruangs.clone(),
            active_ruang: data.active_ruang,
            next_ruang_id: data.next_ruang_id,
            arsip: data.arsip.clone(),
            bookmarks: data.bookmarks.clone(),
            global_history: data.global_history.clone(),
            downloads: data
                .downloads
                .iter()
                .enumerate()
                .map(|(idx, d)| webview::DownloadItem {
                    id: 100_000 + idx,
                    uri: d.uri.clone(),
                    path: d.path.clone(),
                    filename: d.filename.clone(),
                    received: d.total,
                    total: d.total,
                    state: d.state,
                    paused: false,
                    speed_bps: 0,
                    eta_secs: 0,
                })
                .collect(),
            find_open: false,
            find_query: String::new(),
            find_status: String::new(),
            suggestions: Vec::new(),
            suggestion_sel: None,
            suppress_edit_change: std::cell::Cell::new(false),
            is_private,
            byok_provider: crate::ai_byok::ByokProvider::OpenAi,
            byok_model: String::new(),
            byok_messages: Vec::new(),
            byok_busy: false,
            pending_byok_prompt: None,
            awake: data.awake.clone(),
            adblock_allow: data.adblock_allow.clone(),
            adblock_rules: launara_data_dir()
                .and_then(|dir| std::fs::read_to_string(dir.join("adblock_rules.txt")).ok())
                .map(|c| settings::parse_adblock_rules(&c))
                .unwrap_or_default(),
            last_tab_per_ruang: std::collections::HashMap::new(),
            panel_open: false,
            panel_tab: PanelTab::Jejak,
            panel_scroll: 0,
            kapsuls: data.kapsuls.clone(),
            klaims: data.klaims.clone(),
            pantaus: data.pantaus.clone(),
            izins: data.izins.clone(),
            next_kapsul_id: data.next_kapsul_id,
            next_klaim_id: data.next_klaim_id,
            next_pantau_id: data.next_pantau_id,
            selected_klaim: None,
            pending_permission: None,
            prompts: data.prompts.clone(),
            next_prompt_id: data.next_prompt_id,
            selected_prompt: None,
            // Panel AI tidak dibuat saat aplikasi mulai; hanya saat
            // pengguna membuka tab panel AI (Mode Hemat).
            ai_view: None,
            panel_view: None,
            ai_service: cfg.ai_service,
            ai_custom_url: cfg.ai_custom_url.clone(),
            pending_ai_send: None,
            prompt_draft_title: String::new(),
            editing_prompt: None,
            viewing_version: None,
            ai_result_ctx: None,
            edit_entry: 0,
            pantau_queue: Vec::new(),
            pantau_view: None,
            pantau_checking: None,
            // Cek pantau pertama sesaat setelah aplikasi mulai,
            // lalu tiap 30 menit selama aplikasi jalan.
            next_pantau_check: Instant::now() + Duration::from_secs(10),
            ruang_menu_open: false,
            confirm_delete_ruang: None,
            pending_clear_ruangs: std::collections::HashSet::new(),
            edit_mode: EditMode::Address,
            dirty: false,
            theme: theme_index,
            hemat_enabled: cfg.hemat,
            idle_minutes: cfg.idle_minutes,
            ram_bytes: None,
            ram_breakdown: None,
            savings: None,
            pending_savings: None,
            pressed: Hit::None,
            focus_hit: Hit::None,
            address_focused: false,
            is_maximized: false,
            panel_tabs_scroll: 0,
            scroll_drag: None,
            discard_minutes: cfg.discard_minutes,
            mem_limit_mb: cfg.mem_limit_mb,
            ram_cache: cfg.ram_cache,
            no_gpu: cfg.no_gpu,
            force_dark: cfg.force_dark,
            download_ask_path: cfg.download_ask_path,
            download_dir: cfg.download_dir.clone(),
            win_x: cfg.win_x,
            win_y: cfg.win_y,
            win_w: cfg.win_w,
            win_h: cfg.win_h,
            win_max: cfg.win_max,
            env_failed: false,
            pending_startup_urls: startup_urls,
            update_checking: false,
            update_available: None,
            update_note: None,
            extensions: launara_data_dir()
                .map(|d| crate::extensions::load_registry(&d))
                .unwrap_or_default(),
            ext_busy: false,
            ext_status: None,
            ext_synced_profiles: std::collections::HashSet::new(),
            removed_ext_wv_ids: Vec::new(),
            ext_popup_hwnd: None,
            ext_popover_hwnd: None,
            ext_popover_view: None,
            popover_mode: 0,
            link_peek_hwnd: None,
            link_peek_url: String::new(),
            link_peek_meta: ui::link_peek_view::LinkMeta::default(),
            link_peek_loading: false,
            link_peek_expanded: false,
            link_peek_pinned: false,
            link_peek_read_scroll: 0,
            link_peek_seq: 0,
            link_peek_hover: ui::link_peek_view::PeekBtn::None,
            link_peek_origin: POINT::default(),
            link_peek_entered: false,
            link_peek_fade_start: None,
            link_peek_grace_until: None,
            link_peek_copied_until: None,
            link_peek_closed_at: None,
            link_peek_cache: Vec::new(),
            link_peek_delay_ms: cfg.link_peek_delay_ms,
            pending_bug_diag: None,
            pending_bug_incident: false,
            d2d_recreate_burst: (0, None),
            music: launara_data_dir()
                .map(|d| crate::music::store::load(&d))
                .unwrap_or_default(),
            music_tx,
            music_rx,
            music_audio_view: None,
            music_audio_ready: false,
            music_quickplay_pending: false,
            pet: crate::pet::PetState::new(
                cfg.pet_enabled,
                cfg.pet_calm_mode,
                if is_private {
                    crate::pet::store::PetData::default()
                } else {
                    launara_data_dir()
                        .map(|d| crate::pet::store::load_pet_data(&d))
                        .unwrap_or_default()
                },
            ),
            pet_hwnd: None,
            pet_renderer: None,
            pet_anim_active: false,
            pet_ledges_cache: Vec::new(),
            pet_ai_tx,
            pet_ai_rx,
            pet_last_music_id: String::new(),
            pet_last_audio_tab_id: 0,
            pet_ram_nudge_unix: 0,
            pet_battery_warned: false,
            pet_was_downloading: false,
            clipboard_listener_ok: false,
            search: cfg.search,
            startup_restore: cfg.startup_restore,
            show_bookmarks: cfg.show_bookmarks,
            show_meter: cfg.show_meter,
            force_https: cfg.force_https,
            strip_trackers: cfg.strip_trackers,
            block_trackers: cfg.block_trackers,
            doh_enabled: cfg.doh_enabled,
            password_autosave: cfg.password_autosave,
            clear_on_exit: cfg.clear_on_exit,
            auto_update_check: cfg.auto_update_check,
            block_autoplay: cfg.block_autoplay,
            language: cfg.language,
            settings_open: false,
            sidebar_open: true,
            zen_mode: false,
            split_tab_id: None,
            split_ratio: 0.5,
            split_dragging: false,
            zen_peek: false,
            zen_edge_ticks: 0,
            zen_leave_ticks: 0,
            peek_require_leave: false,
            peek_anim: 0.0,
            peek_target: 0.0,
            peek_anim_running: false,
            peek_cur_w: 0,
            rail_wheel_accum: 0,
            default_zoom: cfg.default_zoom,
            settings_tab: 0,
            settings_scroll: 0,
            firstrun_open: firstrun,
            confirm_clear_data: false,
            preserved,
            hover: Hit::None,
            tooltip: None,
            client_w: client.right - client.left,
            client_h: client.bottom - client.top,
            dpi: GetDpiForWindow(hwnd).max(96),
            creating: false,
            favicons: std::collections::HashMap::new(),
            html_fullscreen: false,
            html_fullscreen_tab: None,
            browser_fullscreen: false,
            pre_fs_state: None,
            sidebar_scroll: 0,
            sidebar_drag: None,
            folders: data.folders.clone(),
            next_folder_id: data.next_folder_id,
            tab_anim_offsets: std::collections::HashMap::new(),
            drag_anim_last: None,
            edit_brush: CreateSolidBrush(colorref(theme::colors(theme_index).field)),
            edit_brush_color: theme::colors(theme_index).field,
            edit_font: Default::default(),
        });
        let app_ptr = Box::into_raw(app);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, app_ptr as isize);
        SetWindowLongPtrW(popup, GWLP_USERDATA, app_ptr as isize);
        SetWindowLongPtrW(peek_hwnd, GWLP_USERDATA, app_ptr as isize);
        let app = &mut *app_ptr;
        // Frameless mulai berlaku: paksa hitung ulang frame
        // (WM_NCCALCSIZE) lalu baca ukuran klien sebenarnya.
        app.apply_dwm();
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        let mut client2 = RECT::default();
        let _ = GetClientRect(hwnd, &mut client2);
        app.client_w = client2.right - client2.left;
        app.client_h = client2.bottom - client2.top;

        app.refresh_edit_font();
        app.sync_permission_decisions();
        app.sync_tracker_blocker();
        app.sync_privacy_settings();
        webview::set_download_config(app.download_ask_path, app.download_dir.clone());
        webview::set_context_menu_en(app.language.is_en());
        webview::set_link_peek_delay_ms(app.link_peek_delay_ms);
        // Pulihkan tab sesi lalu sebagai tab tidur tanpa controller;
        // WebView2 environment & tab aktif dimuat lazy setelah jendela tampil
        // agar startup terasa instan tanpa white flash.
        for rec in &data.tabs {
            app.tabs.push(Tab {
                id: rec.id,
                ruang: rec.ruang,
                title: rec.title.clone(),
                url: rec.url.clone(),
                view: None,
                state: TabState::Discarded,
                last_active: Instant::now(),
                slept_at: None,
                parent: rec.parent,
                origin: rec.origin,
                created_unix: rec.created_unix,
                purpose: rec.purpose.clone(),
                parent_url: rec.parent_url.clone(),
                parent_title: rec.parent_title.clone(),
                history: rec.history.clone(),
                zoom: cfg.default_zoom as f64 / 100.0,
                playing_audio: false,
                muted: false,
                pinned: rec.pinned,
                group_color: rec.group_color,
                folder_id: rec.folder_id,
                burn: false,
                showing_error: false,
                site_color: None,
            });
        }
        // Meter RAM awal (proses utama) langsung terisi, lalu timer memperbaruinya.
        app.ram_bytes = hemat::measure::own_private_bytes();
        let _ = SetTimer(Some(hwnd), TIMER_ID, 2000, None);
        // Pulihkan posisi & ukuran jendela terakhir bila valid di monitor aktif;
        // selain itu buka maximized.
        let restore_rc = RECT {
            left: cfg.win_x,
            top: cfg.win_y,
            right: cfg.win_x + cfg.win_w,
            bottom: cfg.win_y + cfg.win_h,
        };
        let valid_pos = !cfg.win_max
            && cfg.win_w >= 480
            && cfg.win_h >= 360
            && !windows::Win32::Graphics::Gdi::MonitorFromRect(
                &restore_rc,
                windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONULL,
            )
            .is_invalid();
        if valid_pos {
            app.is_maximized = false;
            let _ = SetWindowPos(
                hwnd,
                None,
                cfg.win_x,
                cfg.win_y,
                cfg.win_w,
                cfg.win_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = ShowWindow(hwnd, windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL);
        } else {
            app.is_maximized = true;
            let _ = ShowWindow(hwnd, SW_MAXIMIZE);
        }
        app.layout_children();
        if !app.is_private {
            app.clipboard_listener_ok = AddClipboardFormatListener(hwnd).is_ok();
        }
        app.pet_sync_and_paint();
        app.invalidate();
        let _ = PostMessageW(Some(hwnd), WM_LAZY_INIT, WPARAM(0), LPARAM(0));
        if !is_private {
            if let Some(ref dir) = resolved_data_dir {
                crate::bug_report::start_freeze_watchdog(
                    hwnd.0 as isize,
                    WM_HEARTBEAT_PING,
                    dir.clone(),
                );
            }
        }

        // Message loop + pintasan keyboard tingkat chrome.
        // Catatan: tombol yang ditekan saat fokus di dalam halaman web
        // diterima WebView2, bukan loop ini (batas shell v0.1).
        let mut msg = MSG::default();
        loop {
            let result = GetMessageW(&mut msg, None, 0, 0).0;
            if result == 0 {
                break;
            }
            if result == -1 {
                break;
            }
            if msg.message == WM_KEYDOWN && handle_shortcut(app, msg.wParam.0) {
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        drop(Box::from_raw(app_ptr));
        if let Some(mtx) = instance_mutex {
            let _ = CloseHandle(mtx);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_url_parsing_handles_flags_and_urls() {
        let args: Vec<String> = vec![
            "launara.exe".into(),
            "--private".into(),
            "https://example.com/a".into(),
            "example.org".into(),
            "   ".into(),
        ];
        assert_eq!(
            parse_startup_urls(&args),
            vec!["https://example.com/a", "https://example.org"]
        );
    }

    #[test]
    fn ctrl_enter_wraps_single_host() {
        assert_eq!(
            expand_ctrl_enter_url("wikipedia"),
            Some("https://www.wikipedia.com".into())
        );
        assert_eq!(expand_ctrl_enter_url("example.org"), None);
        assert_eq!(expand_ctrl_enter_url("https://a.com"), None);
        assert_eq!(expand_ctrl_enter_url("cari sesuatu"), None);
    }

    #[test]
    fn fase1_browser_accelerators_active() {
        assert!(webview::is_browser_accelerator(false, false, false, 0x74)); // F5
        assert!(webview::is_browser_accelerator(true, false, false, 0x09)); // Ctrl+Tab
        assert!(webview::is_browser_accelerator(true, true, false, 0x09)); // Ctrl+Shift+Tab
        assert!(webview::is_browser_accelerator(true, false, false, 0x21)); // Ctrl+PgUp
        assert!(webview::is_browser_accelerator(true, false, false, 0x22)); // Ctrl+PgDn
        assert!(webview::is_browser_accelerator(true, false, false, 0x31)); // Ctrl+1
        assert!(webview::is_browser_accelerator(true, false, false, 0x39)); // Ctrl+9
        assert!(webview::is_browser_accelerator(true, false, false, 0x4B)); // Ctrl+K
        assert!(webview::is_browser_accelerator(false, false, true, 0x44)); // Alt+D
        assert!(webview::is_browser_accelerator(true, false, false, 0x50)); // Ctrl+P
    }

    #[test]
    fn autocomplete_prioritizes_bookmarks_and_dedupes() {
        let bms = vec![Bookmark {
            title: "Rust Docs".into(),
            url: "https://doc.rust-lang.org/".into(),
        }];
        let hist = vec![
            HistEntry {
                unix: 10,
                url: "https://doc.rust-lang.org/".into(),
                title: "Rust Docs".into(),
            },
            HistEntry {
                unix: 20,
                url: "https://crates.io/crates/windows".into(),
                title: "windows crate".into(),
            },
            HistEntry {
                unix: 30,
                url: "https://rust-lang.org/".into(),
                title: "Rust Lang".into(),
            },
        ];
        let res = address_suggestions("rust", &bms, &hist, 5);
        assert_eq!(res.len(), 2);
        assert!(res[0].is_bookmark);
        assert_eq!(res[0].url, "https://doc.rust-lang.org/");
        assert!(!res[1].is_bookmark);
        assert_eq!(res[1].url, "https://rust-lang.org/");
        assert!(address_suggestions("   ", &bms, &hist, 5).is_empty());
    }

    #[test]
    fn zoom_steps_clamp_and_reset() {
        assert_eq!(next_zoom(1.0, 1), 1.1);
        assert_eq!(next_zoom(1.1, 1), 1.25);
        assert_eq!(next_zoom(3.0, 1), 3.0);
        assert_eq!(next_zoom(1.0, -1), 0.9);
        assert_eq!(next_zoom(0.5, -1), 0.5);
        assert_eq!(next_zoom(1.75, 0), 1.0);
    }

    #[test]
    fn alamat_vs_pencarian() {
        assert_eq!(resolve_address("example.com"), "https://example.com");
        assert_eq!(
            resolve_address("https://example.org/"),
            "https://example.org/"
        );
        assert_eq!(resolve_address("localhost:8080"), "https://localhost:8080");
        assert_eq!(
            resolve_address("harga prop pack"),
            "https://duckduckgo.com/?q=harga%20prop%20pack"
        );
        assert_eq!(resolve_address("  "), HOME_URL);
    }

    #[test]
    fn split_view_rects_partition_width_cleanly() {
        let (l, d, r) = compute_split_rects(1006, 700, 0.5, 6);
        assert_eq!(l.left, 0);
        assert_eq!(l.right, 500);
        assert_eq!(d.left, 500);
        assert_eq!(d.right, 506);
        assert_eq!(r.left, 506);
        assert_eq!(r.right, 1006);
        // Clamp extremes
        let (l2, d2, r2) = compute_split_rects(1006, 700, 0.05, 6);
        assert!(l2.right >= 180);
        assert_eq!(d2.left, l2.right);
        assert_eq!(r2.left, d2.right);
        assert_eq!(r2.right, 1006);
    }

    #[test]
    fn favicon_host_normalization() {
        assert_eq!(
            favicon_host_key("https://www.GitHub.com/Lau-Studio"),
            "github.com"
        );
        assert_eq!(favicon_host_key("http://localhost:8080/app"), "localhost");
        assert_eq!(favicon_host_key("https://docs.rs/windows"), "docs.rs");
    }

    #[test]
    fn preserve_tab_url_against_synthetic_navigate_to_string_data_uris() {
        // Home page marker restores launara://home even when pressing Back from an external site.
        assert_eq!(
            resolve_tab_url_on_source_change(
                "https://github.com/Lau-Studio",
                "data:text/html;charset=utf-8,%3C!doctype%20html%3E%3C!--launara-home--%3E",
                false,
            )
            .as_deref(),
            Some("launara://home")
        );
        // WebView2 NavigateToString reports about:blank on Back to home (even if title is empty/about:blank).
        assert_eq!(
            resolve_tab_url_on_source_change("https://www.wikipedia.org/", "about:blank", false,)
                .as_deref(),
            Some("launara://home")
        );
        // Failed HTTP(S) error page (showing_error=true or <!--launara-error-->) preserves the original failed URL.
        assert!(should_preserve_tab_url_on_source_change(
            "https://offline.example.com/path",
            "data:text/html,%3C!doctype%20html%3E%3C!--launara-error--%3E<h1>Error</h1>",
            true,
        ));
        assert!(should_preserve_tab_url_on_source_change(
            "https://offline.example.com",
            "about:blank",
            true,
        ));
        // Real HTTP(S) redirects update tab.url normally.
        assert_eq!(
            resolve_tab_url_on_source_change(
                "https://httpbin.org/redirect",
                "https://httpbin.org/get",
                false,
            )
            .as_deref(),
            Some("https://httpbin.org/get")
        );
        // Explicit user-typed data: URLs still update normally.
        assert_eq!(
            resolve_tab_url_on_source_change(
                "data:text/plain,first",
                "data:text/plain,second",
                false,
            )
            .as_deref(),
            Some("data:text/plain,second")
        );
    }

    #[test]
    fn burn_tabs_never_enter_persistent_archive_and_unicode_autocomplete_matches() {
        assert!(!should_archive_closed_tab(true));
        assert!(should_archive_closed_tab(false));

        let bms = vec![Bookmark {
            title: "Übersicht — Документация".into(),
            url: "https://example.org/docs".into(),
        }];
        let hits = address_suggestions("über", &bms, &[], 5);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].url, "https://example.org/docs");
    }
}
