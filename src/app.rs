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

use std::path::PathBuf;
use std::time::{Duration, Instant};

use windows::core::{s, w, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, GlobalFree, ERROR_ALREADY_EXISTS, HANDLE, HINSTANCE, HWND, LPARAM,
    LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    DWMWCP_ROUND, DWMWCP_ROUNDSMALL,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, CreateCompatibleDC, CreateDIBSection, CreateSolidBrush, DeleteDC,
    DeleteObject, EndPaint, GetMonitorInfoW, InvalidateRect, MonitorFromWindow, ScreenToClient,
    SelectObject, SetBkColor, SetBkMode, SetTextColor, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, FONT_CHARSET, FONT_CLIP_PRECISION,
    FONT_OUTPUT_PRECISION, FONT_QUALITY, HDC, MONITORINFO, MONITOR_DEFAULTTONEAREST, OPAQUE,
    PAINTSTRUCT,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
    COPYDATASTRUCT,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, GetKeyState, ReleaseCapture, SetCapture, SetFocus, TrackMouseEvent, TME_LEAVE,
    TME_NONCLIENT, TRACKMOUSEEVENT, VK_CONTROL, VK_ESCAPE, VK_LEFT, VK_LMENU, VK_RETURN, VK_RIGHT,
};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, FindWindowW, GetClientRect, GetCursorPos, GetForegroundWindow, GetMessageW,
    GetParent, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, IsIconic,
    IsZoomed, KillTimer, LoadCursorW, LoadIconW, MessageBoxW, MoveWindow, PostMessageW,
    PostQuitMessage, RegisterClassW, SendMessageW, SetCursor, SetForegroundWindow, SetParent,
    SetTimer, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow, TrackPopupMenu,
    TranslateMessage, UpdateLayeredWindow, CS_DBLCLKS, CW_USEDEFAULT, EN_KILLFOCUS, EN_SETFOCUS,
    GWLP_USERDATA, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTMAXBUTTON,
    HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, HWND_TOP, IDC_ARROW, IDC_HAND, MB_ICONERROR, MB_OK,
    MF_GRAYED, MF_SEPARATOR, MF_STRING, MINMAXINFO, MSG, NCCALCSIZE_PARAMS, SM_CXFRAME,
    SM_CXPADDEDBORDER, SM_CYFRAME, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER,
    SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SW_SHOW,
    TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, ULW_ALPHA, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_ACTIVATE, WM_APP, WM_CLOSE, WM_COMMAND, WM_COPYDATA, WM_CTLCOLOREDIT, WM_DESTROY,
    WM_DPICHANGED, WM_ERASEBKGND, WM_GETMINMAXINFO, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MBUTTONDOWN, WM_MOUSEMOVE, WM_MOVE, WM_NCCALCSIZE, WM_NCHITTEST, WM_NCLBUTTONDOWN,
    WM_NCLBUTTONUP, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE, WM_PAINT, WM_RBUTTONDOWN, WM_SETCURSOR,
    WM_SIZE, WM_TIMER, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_VISIBLE,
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

static UPDATE_RESULT: std::sync::Mutex<Option<crate::updater::UpdateOutcome>> =
    std::sync::Mutex::new(None);
static EXT_INSTALL_RESULT: std::sync::Mutex<Option<Result<crate::extensions::ExtensionRecord, String>>> =
    std::sync::Mutex::new(None);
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
const TIMER_ID: usize = 1;
/// Timer tunda tooltip hover (450 ms).
const TOOLTIP_TIMER_ID: usize = 2;
/// Timer pantau tepi kiri saat mode FullScreen (150 ms) untuk auto-peek sidebar.
const ZEN_TIMER_ID: usize = 3;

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
    /// Burn Tab sementara: tidak disimpan ke `data.txt`, hangus saat ditutup.
    pub burn: bool,
}

impl Tab {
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
}

impl PanelTab {
    pub const ALL: [PanelTab; 8] = [
        PanelTab::Ai,
        PanelTab::Prompt,
        PanelTab::Jejak,
        PanelTab::Kapsul,
        PanelTab::Klaim,
        PanelTab::Pantau,
        PanelTab::Izin,
        PanelTab::Unduhan,
    ];
    pub fn label(self, en: bool) -> &'static str {
        match (self, en) {
            (PanelTab::Ai, _) => "AI",
            (PanelTab::Prompt, _) => "Prompt",
            (PanelTab::Jejak, false) => "Jejak",
            (PanelTab::Jejak, true) => "Trail",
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
    /// Jendela overlay sidebar peek transparan + DWM Acrylic blur di mode FullScreen
    /// (melayang di atas halaman WebView2 tanpa menggeser halaman web).
    peek_hwnd: HWND,
    peek_shown: bool,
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
    ext_popup_hwnd: Option<HWND>,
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
    pub block_autoplay: bool,
    pub language: Language,
    /// Whitelist domain anti-tidur; kosong sampai pengguna menambah.
    pub awake: Vec<String>,
    /// Pengecualian pemblokir pelacak per domain (untuk situs anti-adblock).
    pub adblock_allow: Vec<String>,
    pub settings_open: bool,
    /// Sidebar kiri gaya Linear terbuka (true) atau diringkas ke rel ikon.
    pub sidebar_open: bool,
    /// Mode FullScreen (Ctrl+Shift+B): sembunyikan rel ikon kiri 46px + sidebar + top strip.
    pub zen_mode: bool,
    /// Sidebar muncul sementara (transparan/peek) saat kursor diam di tepi kiri di mode FullScreen.
    pub zen_peek: bool,
    zen_edge_ticks: u8,
    zen_leave_ticks: u8,
    /// Persentase zoom halaman bawaan dari Pengaturan (50..=200, bawaan 100).
    pub default_zoom: u32,
    /// Tab kategori aktif di halaman Pengaturan (0..=5).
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
    /// Fullscreen browser via F11.
    pub browser_fullscreen: bool,
    /// State jendela sebelum masuk fullscreen agar bisa dipulihkan utuh.
    pre_fs_state: Option<(bool, RECT)>,
    /// Offset gulir vertikal daftar Favorit + Tab di sidebar kiri (piksel).
    pub sidebar_scroll: i32,
    /// State drag-and-drop urutan tab di sidebar: (indeks tab, y awal, sudah bergerak).
    tab_drag: Option<(usize, i32, bool)>,
    edit_brush: windows::Win32::Graphics::Gdi::HBRUSH,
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

    /// Atribut DWM jendela frameless: mode gelap mengikuti
    /// luminansi bar tema, sudut membulat Windows 11, dan frame
    /// diperluas 1px supaya bayangan jendela tetap ada.
    fn apply_dwm(&self) {
        let c = theme::colors(self.theme);
        let lum = (0.2126 * ((c.bar >> 16) & 0xff) as f32
            + 0.7152 * ((c.bar >> 8) & 0xff) as f32
            + 0.0722 * (c.bar & 0xff) as f32)
            / 255.0;
        let dark: i32 = if lum < 0.5 { 1 } else { 0 };
        let corner: i32 = DWMWCP_ROUND.0;
        let corner_small: i32 = DWMWCP_ROUNDSMALL.0;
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
        let show = !self.firstrun_open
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
            let c = theme::colors(self.theme);
            let br = ((c.bar >> 16) & 0xff) as f32;
            let bg = ((c.bar >> 8) & 0xff) as f32;
            let bb = (c.bar & 0xff) as f32;
            let hr = ((c.hover >> 16) & 0xff) as f32;
            let hg = ((c.hover >> 8) & 0xff) as f32;
            let hb = (c.hover & 0xff) as f32;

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
                    let pixels = std::slice::from_raw_parts_mut(
                        bits as *mut u32,
                        (size * size) as usize,
                    );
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
                    let sz = SIZE {
                        cx: size,
                        cy: size,
                    };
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
            let _ = ShowWindow(
                self.corner_hwnd,
                windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD(4),
            );
        }
    }

    fn peek_acrylic_abgr(&self) -> u32 {
        let c = theme::colors(self.theme);
        let r = ((c.bar >> 16) & 0xff) as u32;
        let g = ((c.bar >> 8) & 0xff) as u32;
        let b = (c.bar & 0xff) as u32;
        // 0x99 (~60% solid = 40% transparan blur) dengan warna gelap c.bar
        (0x99u32 << 24) | (b << 16) | (g << 8) | r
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

    /// Gambar jendela overlay sidebar peek transparan + blur satu frame Direct2D.
    fn paint_peek(&mut self) {
        if !self.peek_shown || self.peek_hwnd.is_invalid() {
            return;
        }
        let lay = ui::layout_peek(self);
        let pw = lay.left_w.max(1);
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
        let want = self.zen_mode
            && self.zen_peek
            && !self.settings_open
            && !self.firstrun_open
            && !self.is_fullscreen();
        if want {
            let lay = ui::layout_peek(self);
            let pw = lay.left_w.max(self.scale(46));
            let ph = self.client_h.max(1);
            let mut origin = POINT { x: 0, y: 0 };
            unsafe {
                let _ = ClientToScreen(self.hwnd, &mut origin);
                let _ = SetWindowPos(
                    self.peek_hwnd,
                    None,
                    origin.x,
                    origin.y,
                    pw,
                    ph,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                if !self.peek_shown {
                    let sheet = MARGINS {
                        cxLeftWidth: -1,
                        cxRightWidth: -1,
                        cyTopHeight: -1,
                        cyBottomHeight: -1,
                    };
                    let _ = DwmExtendFrameIntoClientArea(self.peek_hwnd, &sheet);
                    apply_acrylic_blur(self.peek_hwnd, self.peek_acrylic_abgr());
                    let _ = ShowWindow(
                        self.peek_hwnd,
                        windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD(4),
                    );
                    self.peek_shown = true;
                }
                let _ = InvalidateRect(Some(self.peek_hwnd), None, false);
            }
        } else if self.peek_shown {
            unsafe {
                let _ = ShowWindow(self.peek_hwnd, SW_HIDE);
            }
            self.peek_shown = false;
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
                    // SW_SHOWNOACTIVATE (4): tampilkan dropdown tanpa mencuri fokus ketik dari EDIT.
                    let _ = ShowWindow(
                        self.popup,
                        windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD(4),
                    );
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
                let clamped_x = cx.clamp(self.scale(8), (self.client_w - tw - self.scale(8)).max(self.scale(8)));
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
                    let _ = ShowWindow(
                        self.popup,
                        windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD(4),
                    );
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
            for req in reqs {
                drop(req);
            }
            return;
        };
        for req in reqs {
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
                let dark: i32 = 1;
                let _ = DwmSetWindowAttribute(
                    popup_hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE,
                    &dark as *const i32 as *const core::ffi::c_void,
                    std::mem::size_of::<i32>() as u32,
                );
                let mut rc = RECT::default();
                let _ = GetClientRect(popup_hwnd, &mut rc);
                if let Ok(view) = webview::attach_popup_window(&env, popup_hwnd, req) {
                    view.set_bounds(rc);
                    let boxed = Box::into_raw(Box::new(view));
                    SetWindowLongPtrW(popup_hwnd, GWLP_USERDATA, boxed as isize);
                } else {
                    let _ = DestroyWindow(popup_hwnd);
                }
            }
        }
    }

    fn open_path_shell(path: &str, select_in_folder: bool) {
        if path.trim().is_empty() {
            return;
        }
        unsafe {
            if select_in_folder {
                let arg = format!("/select,\"{}\"", path.replace('"', ""));
                let arg_w: Vec<u16> = arg.encode_utf16().chain(Some(0)).collect();
                let _ = ShellExecuteW(
                    None,
                    w!("open"),
                    w!("explorer.exe"),
                    PCWSTR(arg_w.as_ptr()),
                    PCWSTR::null(),
                    SW_SHOW,
                );
            } else {
                let path_w: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
                let _ = ShellExecuteW(
                    None,
                    w!("open"),
                    PCWSTR(path_w.as_ptr()),
                    PCWSTR::null(),
                    PCWSTR::null(),
                    SW_SHOW,
                );
            }
        }
    }

    /// Buka proses Launara baru dalam mode Privat (InPrivate).
    fn launch_private_window(&mut self) {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).arg("--private").spawn();
        }
    }

    /// Ekspor seluruh Kapsul & Klaim ruang aktif ke berkas Markdown di Downloads.
    fn export_notes_markdown(&mut self) {
        let ruang_name = self.active_ruang_name().to_string();
        let kapsuls: Vec<Kapsul> = self
            .kapsuls
            .iter()
            .filter(|k| k.ruang == self.active_ruang)
            .cloned()
            .collect();
        let klaims: Vec<Klaim> = self
            .klaims
            .iter()
            .filter(|k| k.ruang == self.active_ruang)
            .cloned()
            .collect();
        let md = bukti::export_notes_markdown(&ruang_name, &kapsuls, &klaims);
        let safe_name: String = ruang_name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect();
        let dir = std::env::var_os("USERPROFILE")
            .map(|p| PathBuf::from(p).join("Downloads"))
            .or_else(|| data_path().and_then(|p| p.parent().map(|d| d.to_path_buf())))
            .unwrap_or_else(|| PathBuf::from("."));
        let _ = std::fs::create_dir_all(&dir);
        let file_path = dir.join(format!(
            "Launara-Catatan-{}-{}.md",
            safe_name,
            store::now_unix()
        ));
        match std::fs::write(&file_path, md) {
            Ok(()) => {
                if let Some(s) = file_path.to_str() {
                    Self::open_path_shell(s, true);
                }
                self.toast(
                    self.tr("Catatan diekspor ke Markdown", "Notes exported to Markdown")
                        .to_string(),
                );
            }
            Err(e) => self.toast(format!("Gagal ekspor: {e}")),
        }
    }

    /// Impor bookmark & riwayat otomatis dari hingga 13 browser terpasang
    /// (Chrome, Edge, Brave, Vivaldi, Opera/GX, Arc, Chromium, Firefox, LibreWolf, Waterfox, Zen, Floorp).
    fn import_bookmarks_edge_chrome(&mut self) {
        let (bms, hists, sources) = crate::migrate::import_all_browsers();
        let mut added_bm = 0usize;
        for b in bms {
            if store::add_bookmark(&mut self.bookmarks, &b.title, &b.url) {
                added_bm += 1;
            }
        }
        let mut added_h = 0usize;
        for h in hists {
            if store::push_global_history(&mut self.global_history, h.unix_secs, &h.url, &h.title) {
                added_h += 1;
            }
        }
        if added_bm > 0 || added_h > 0 {
            self.dirty = true;
            self.save_data();
            self.invalidate_chrome();
            let src_txt = if sources.is_empty() {
                String::new()
            } else {
                format!(" ({})", sources.join(", "))
            };
            self.toast(format!(
                "{} {added_bm} bookmark, {added_h} {}{src_txt}",
                self.tr("Berhasil impor", "Imported"),
                self.tr("riwayat", "history")
            ));
        } else {
            self.toast(
                self.tr(
                    "Tidak ada bookmark/riwayat baru ditemukan dari 13 browser",
                    "No new bookmarks/history found across 13 browsers",
                )
                .to_string(),
            );
        }
    }

    /// Ekspor seluruh bookmark ke berkas Netscape HTML standar.
    fn export_bookmarks_html(&mut self) {
        let html = crate::migrate::export_bookmarks_html(&self.bookmarks);
        let dir = if !self.download_dir.is_empty() {
            PathBuf::from(&self.download_dir)
        } else {
            std::env::var_os("USERPROFILE")
                .map(|p| PathBuf::from(p).join("Downloads"))
                .unwrap_or_else(|| PathBuf::from("."))
        };
        let _ = std::fs::create_dir_all(&dir);
        let file_path = dir.join(format!("Launara-Bookmarks-{}.html", store::now_unix()));
        match std::fs::write(&file_path, html) {
            Ok(()) => {
                if let Some(s) = file_path.to_str() {
                    Self::open_path_shell(s, true);
                }
                self.toast(format!(
                    "{} ({})",
                    self.tr("Bookmark diekspor ke HTML", "Bookmarks exported to HTML"),
                    self.bookmarks.len()
                ));
            }
            Err(e) => self.toast(format!("Export failed: {e}")),
        }
    }

    /// Impor sandi CSV (Chrome/Edge/Firefox) ke Windows Credential Manager.
    fn import_passwords_csv(&mut self) {
        use windows::Win32::UI::Controls::Dialogs::{
            GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_PATHMUSTEXIST, OPENFILENAMEW,
        };
        let mut file_buf = vec![0u16; 520];
        let filter: Vec<u16> = "CSV Passwords (*.csv)\0*.csv\0All Files (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();
        let mut ofn = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: self.hwnd,
            lpstrFilter: PCWSTR(filter.as_ptr()),
            lpstrFile: windows::core::PWSTR(file_buf.as_mut_ptr()),
            nMaxFile: file_buf.len() as u32,
            Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST,
            ..Default::default()
        };
        if !unsafe { GetOpenFileNameW(&mut ofn).as_bool() } {
            return;
        }
        let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        let path = String::from_utf16_lossy(&file_buf[..end]);
        let Ok(content) = std::fs::read_to_string(&path) else {
            self.toast(
                self.tr("Gagal membaca berkas CSV", "Failed to read CSV file")
                    .to_string(),
            );
            return;
        };
        let entries = crate::migrate::parse_password_csv(&content);
        let mut saved = 0usize;
        for e in &entries {
            if crate::migrate::save_password_credential(e) {
                saved += 1;
            }
        }
        self.toast(format!(
            "{} {saved} {}",
            self.tr("Berhasil simpan", "Saved"),
            self.tr(
                "sandi ke Windows Credential Manager",
                "passwords to Windows Credential Manager"
            )
        ));
    }

    /// Pilih folder unduhan kustom via dialog folder Windows.
    fn choose_download_dir(&mut self) {
        use windows::Win32::System::Com::CoTaskMemFree;
        use windows::Win32::UI::Shell::{
            SHBrowseForFolderW, SHGetPathFromIDListW, BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS,
            BROWSEINFOW,
        };
        let title_w: Vec<u16> = self
            .tr("Pilih folder unduhan Launara", "Choose Launara download folder")
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let bi = BROWSEINFOW {
            hwndOwner: self.hwnd,
            lpszTitle: PCWSTR(title_w.as_ptr()),
            ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
            ..Default::default()
        };
        let pidl = unsafe { SHBrowseForFolderW(&bi) };
        if !pidl.is_null() {
            let mut buf = [0u16; 260];
            if unsafe { SHGetPathFromIDListW(pidl, &mut buf).as_bool() } {
                let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                self.download_dir = String::from_utf16_lossy(&buf[..end]);
                webview::set_download_config(self.download_ask_path, self.download_dir.clone());
                self.save_config();
                self.refresh_panel_ui();
                self.invalidate();
            }
            unsafe {
                CoTaskMemFree(Some(pidl as *const core::ffi::c_void));
            }
        }
    }

    /// Impor bookmark dari berkas HTML (ekspor Chrome/Edge/Firefox) via dialog Windows.
    fn import_bookmarks_html(&mut self) {
        use windows::Win32::UI::Controls::Dialogs::{
            GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_PATHMUSTEXIST, OPENFILENAMEW,
        };
        let mut file_buf = vec![0u16; 520];
        let filter: Vec<u16> = "HTML Bookmarks (*.html;*.htm)\0*.html;*.htm\0All Files (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();
        let mut ofn = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: self.hwnd,
            lpstrFilter: PCWSTR(filter.as_ptr()),
            lpstrFile: windows::core::PWSTR(file_buf.as_mut_ptr()),
            nMaxFile: file_buf.len() as u32,
            Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST,
            ..Default::default()
        };
        let ok = unsafe { GetOpenFileNameW(&mut ofn).as_bool() };
        if !ok {
            return;
        }
        let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        let path = String::from_utf16_lossy(&file_buf[..end]);
        let Ok(html) = std::fs::read_to_string(&path) else {
            self.toast(
                self.tr("Gagal membaca berkas HTML", "Failed to read HTML file")
                    .to_string(),
            );
            return;
        };
        let mut added = 0usize;
        for b in store::parse_netscape_bookmarks_html(&html) {
            if store::add_bookmark(&mut self.bookmarks, &b.title, &b.url) {
                added += 1;
            }
        }
        if added > 0 {
            self.dirty = true;
            self.save_data();
            self.invalidate_chrome();
        }
        self.toast(format!(
            "{} {added} bookmark",
            self.tr("Berhasil impor", "Imported")
        ));
    }

    pub fn update_status_text(&self) -> String {
        if self.update_checking {
            return self.tr("Memeriksa...", "Checking...").to_string();
        }
        if let Some((ref tag, _, _)) = self.update_available {
            return format!(
                "{} {tag}",
                self.tr("Klik untuk pasang", "Click to install")
            );
        }
        if let Some(ref note) = self.update_note {
            return note.clone();
        }
        format!(
            "v{} · {}",
            crate::updater::CURRENT_VERSION,
            self.tr("klik untuk cek", "click to check")
        )
    }

    fn trigger_update_check(&mut self) {
        if self.update_checking {
            return;
        }
        if let Some((tag, setup_url, sha_url)) = self.update_available.clone() {
            self.update_checking = true;
            self.update_note = Some(format!(
                "{} {tag}...",
                self.tr("Mengunduh & verifikasi SHA-256", "Downloading & verifying SHA-256")
            ));
            self.invalidate();
            let hwnd_val = self.hwnd.0 as usize;
            std::thread::spawn(move || {
                let res = crate::updater::download_and_verify_update(
                    &setup_url,
                    sha_url.as_deref(),
                );
                match res {
                    Ok(path) => {
                        let _ = std::process::Command::new(&path).arg("--update").spawn();
                        unsafe {
                            let _ = PostMessageW(
                                Some(HWND(hwnd_val as *mut core::ffi::c_void)),
                                WM_CLOSE,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                    }
                    Err(err) => {
                        if let Ok(mut slot) = UPDATE_RESULT.lock() {
                            *slot = Some(crate::updater::UpdateOutcome::Error(err));
                        }
                        unsafe {
                            let _ = PostMessageW(
                                Some(HWND(hwnd_val as *mut core::ffi::c_void)),
                                WM_UPDATE_DONE,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                    }
                }
            });
            return;
        }
        self.update_checking = true;
        self.update_note = None;
        self.invalidate();
        let hwnd_val = self.hwnd.0 as usize;
        std::thread::spawn(move || {
            let outcome = crate::updater::check_latest_release();
            if let Ok(mut slot) = UPDATE_RESULT.lock() {
                *slot = Some(outcome);
            }
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(hwnd_val as *mut core::ffi::c_void)),
                    WM_UPDATE_DONE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        });
    }

    /// Unduh & pasang ekstensi dari Chrome Web Store di background thread (non-blocking).
    fn install_extension_cws(&mut self, input: String) {
        if self.ext_busy || input.trim().is_empty() {
            return;
        }
        let Some(data_dir) = launara_data_dir() else {
            self.toast(
                self.tr("Folder data tidak tersedia", "Data folder unavailable")
                    .to_string(),
            );
            return;
        };
        self.ext_busy = true;
        self.ext_status = None;
        self.refresh_panel_ui();
        let hwnd_val = self.hwnd.0 as usize;
        std::thread::spawn(move || {
            let outcome = crate::extensions::install_from_cws(&data_dir, &input);
            if let Ok(mut slot) = EXT_INSTALL_RESULT.lock() {
                *slot = Some(outcome);
            }
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(hwnd_val as *mut core::ffi::c_void)),
                    WM_EXT_DONE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        });
    }

    /// Muat ekstensi developer unpacked lewat dialog pemilih folder Windows.
    fn load_extension_unpacked(&mut self) {
        let title = self.tr(
            "Pilih folder ekstensi (harus berisi manifest.json)",
            "Select unpacked extension folder (must contain manifest.json)",
        );
        let Some(folder) = crate::extensions::pick_unpacked_folder(self.hwnd, title) else {
            return;
        };
        match crate::extensions::load_unpacked_dir(&folder) {
            Ok(rec) => self.finish_install_extension(rec),
            Err(err) => {
                self.ext_status = Some(err.clone());
                self.toast(err);
                self.refresh_panel_ui();
            }
        }
    }

    /// Daftarkan ekstensi yang baru diekstrak/dipilih ke WebView2 Profile7 & registry.
    fn finish_install_extension(&mut self, mut rec: crate::extensions::ExtensionRecord) {
        let mut reg_err: Option<String> = None;
        if let Some(view) = self.active_view() {
            match view.add_browser_extension(std::path::Path::new(&rec.path)) {
                Ok((wv_id, _)) => {
                    rec.wv_id = wv_id;
                }
                Err(e) => reg_err = Some(e),
            }
        }
        if let Some(existing) = self.extensions.iter_mut().find(|e| e.id == rec.id) {
            *existing = rec.clone();
        } else {
            self.extensions.push(rec.clone());
        }
        if let Some(dir) = launara_data_dir() {
            crate::extensions::save_registry(&dir, &self.extensions);
        }
        let msg = if let Some(err) = reg_err {
            format!("{} ({err})", rec.name)
        } else {
            format!(
                "{}: {} v{}",
                self.tr("Ekstensi terpasang", "Extension installed"),
                rec.name,
                rec.version
            )
        };
        self.ext_status = Some(msg.clone());
        self.toast(msg);
        self.refresh_panel_ui();
    }

    /// Aktifkan/matikan ekstensi yang terpasang.
    fn toggle_extension(&mut self, id: &str) {
        let Some(pos) = self.extensions.iter().position(|e| e.id == id) else {
            return;
        };
        let next = !self.extensions[pos].enabled;
        self.extensions[pos].enabled = next;
        let wv_id = self.extensions[pos].wv_id.clone();
        let path = self.extensions[pos].path.clone();
        if !wv_id.is_empty() {
            for t in &self.tabs {
                if let Some(ref v) = t.view {
                    v.set_browser_extension_enabled(&wv_id, next);
                }
            }
        } else if next {
            if let Some(view) = self.active_view() {
                if let Ok((new_id, _)) = view.add_browser_extension(std::path::Path::new(&path)) {
                    self.extensions[pos].wv_id = new_id;
                }
            }
        }
        if let Some(dir) = launara_data_dir() {
            crate::extensions::save_registry(&dir, &self.extensions);
        }
        self.refresh_panel_ui();
    }

    /// Buka halaman popup (jendela kecil mengambang ~380x540 di dekat ikon Ekstensi)
    /// atau halaman opsi (tab penuh) milik ekstensi (`chrome-extension://<wv_id>/...`).
    fn open_extension_page(&mut self, id: &str, options: bool) {
        let Some(ext) = self.extensions.iter().find(|e| e.id == id).cloned() else {
            return;
        };
        let url = if options {
            ext.options_url()
        } else {
            ext.popup_url()
        };
        let Some(u) = url else {
            self.toast(
                self.tr(
                    "Halaman ekstensi belum siap (buka tab web dulu)",
                    "Extension page not ready yet (open a web tab first)",
                )
                .to_string(),
            );
            return;
        };
        if options {
            self.new_tab(&u, Origin::Manual, 0);
            return;
        }
        // Tutup popup ekstensi sebelumnya bila masih terbuka agar tidak menumpuk.
        if let Some(old) = self.ext_popup_hwnd.take() {
            unsafe {
                let _ = DestroyWindow(old);
            }
        }
        let Some(env) = self.ensure_env() else {
            self.new_tab(&u, Origin::Manual, 0);
            return;
        };
        let pw = self.scale(380);
        let ph = self.scale(540);
        let lay = ui::layout(self);
        let mut pt = if lay.ext_button.right > lay.ext_button.left {
            POINT {
                x: (lay.ext_button.right - pw).max(lay.ext_button.left),
                y: lay.ext_button.bottom + self.scale(6),
            }
        } else {
            POINT {
                x: self.client_w - pw - self.scale(16),
                y: self.scale(44),
            }
        };
        let mut wr = RECT::default();
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut pt);
            let _ = GetWindowRect(self.hwnd, &mut wr);
        }
        let px = pt.x.clamp(wr.left + 8, (wr.right - pw - 8).max(wr.left + 8));
        let py = pt.y.clamp(wr.top + 8, (wr.bottom - ph - 8).max(wr.top + 8));
        let title_w: Vec<u16> = ext.name.encode_utf16().chain(std::iter::once(0)).collect();
        let prof = webview::profile_name_for_ruang(self.active_ruang, self.is_private);
        unsafe {
            let instance = GetModuleHandleW(None)
                .map(|h| HINSTANCE(h.0))
                .unwrap_or_default();
            let style = windows::Win32::UI::WindowsAndMessaging::WS_OVERLAPPED
                | windows::Win32::UI::WindowsAndMessaging::WS_CAPTION
                | windows::Win32::UI::WindowsAndMessaging::WS_SYSMENU
                | windows::Win32::UI::WindowsAndMessaging::WS_THICKFRAME
                | WS_CLIPCHILDREN
                | WS_VISIBLE;
            let Ok(popup_hwnd) = CreateWindowExW(
                windows::Win32::UI::WindowsAndMessaging::WS_EX_TOOLWINDOW,
                w!("LaunaraOAuthPopup"),
                PCWSTR(title_w.as_ptr()),
                style,
                px,
                py,
                pw,
                ph,
                Some(self.hwnd),
                None,
                Some(instance),
                None,
            ) else {
                self.new_tab(&u, Origin::Manual, 0);
                return;
            };
            let dark: i32 = if self.theme_is_dark() { 1 } else { 0 };
            let _ = DwmSetWindowAttribute(
                popup_hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &dark as *const i32 as *const core::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
            let mut rc = RECT::default();
            let _ = GetClientRect(popup_hwnd, &mut rc);
            if let Ok(view) = webview::attach_url_popup_window(
                &env,
                popup_hwnd,
                &u,
                Some(&prof),
                self.is_private,
            ) {
                view.set_bounds(rc);
                let boxed = Box::into_raw(Box::new(view));
                SetWindowLongPtrW(popup_hwnd, GWLP_USERDATA, boxed as isize);
                self.ext_popup_hwnd = Some(popup_hwnd);
            } else {
                let _ = DestroyWindow(popup_hwnd);
                self.new_tab(&u, Origin::Manual, 0);
            }
        }
    }

    /// Hapus ekstensi dari WebView2, registry, dan hapus folder terkelola (khusus CWS).
    fn remove_extension(&mut self, id: &str) {
        let Some(pos) = self.extensions.iter().position(|e| e.id == id) else {
            return;
        };
        let rec = self.extensions.remove(pos);
        if !rec.wv_id.is_empty() {
            for t in &self.tabs {
                if let Some(ref v) = t.view {
                    v.remove_browser_extension(&rec.wv_id);
                }
            }
        }
        if let Some(dir) = launara_data_dir() {
            crate::extensions::remove_extension_files(&dir, &rec);
            crate::extensions::save_registry(&dir, &self.extensions);
        }
        let msg = format!(
            "{}: {}",
            self.tr("Ekstensi dihapus", "Extension removed"),
            rec.name
        );
        self.ext_status = Some(msg.clone());
        self.toast(msg);
        self.refresh_panel_ui();
    }

    /// Kirim pesan ke API BYOK di background thread menggunakan kunci dari Credential Manager.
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
                FONT_QUALITY(5),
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

    /// Baris panel sesuai tab panel aktif. Selama EDIT multiline
    /// berjalan, baris panel menjadi tombol Simpan/Batal di atas
    /// kotak isian.
    pub fn panel_entries(&self) -> Vec<PanelEntry> {
        if self.edit_mode.is_multi() {
            return self.multi_edit_entries();
        }
        match self.panel_tab {
            PanelTab::Ai => self.ai_entries(),
            PanelTab::Prompt => self.prompt_entries(),
            PanelTab::Jejak => self.jejak_entries(),
            PanelTab::Kapsul => self.kapsul_entries(),
            PanelTab::Klaim => self.klaim_entries(),
            PanelTab::Pantau => self.pantau_entries(),
            PanelTab::Izin => self.izin_entries(),
            PanelTab::Hemat | PanelTab::Unduhan | PanelTab::Byok | PanelTab::Ekstensi => Vec::new(),
        }
    }

    /// Baris di atas EDIT multiline: konteks + Simpan/Batal.
    fn multi_edit_entries(&self) -> Vec<PanelEntry> {
        let (judul, sub) = match self.edit_mode {
            EditMode::PromptBody => {
                if self.editing_prompt.is_some() {
                    (
                        self.tr("Sunting isi prompt", "Edit prompt body"),
                        self.tr("simpan = versi baru", "saving creates a new version"),
                    )
                } else {
                    (
                        self.tr("Isi prompt baru", "New prompt body"),
                        self.tr(
                            "tulis atau tempel isi prompt, lalu simpan",
                            "write or paste the prompt, then save",
                        ),
                    )
                }
            }
            EditMode::AiResult => (
                self.tr("Hasil AI untuk kapsul", "AI result for capsule"),
                self.tr(
                    "tempelanmu sendiri, bukan otomatis",
                    "your own paste, not auto-captured",
                ),
            ),
            _ => (
                self.tr("Isi versi prompt", "Prompt version body"),
                self.tr("hanya lihat", "view only"),
            ),
        };
        let mut out = vec![PanelEntry::header(format!("{judul} — {sub}"))];
        if self.edit_mode == EditMode::PromptVersionView {
            let terkini = self
                .viewing_version
                .and_then(|(id, no)| {
                    self.prompts
                        .iter()
                        .find(|pr| pr.id == id)
                        .map(|pr| pr.current_no() == no)
                })
                .unwrap_or(false);
            out.push(PanelEntry::row(
                if terkini {
                    self.tr("Ini versi terkini", "This is the current version")
                        .to_string()
                } else {
                    self.tr(
                        "Pulihkan versi ini sebagai versi baru",
                        "Restore this version as a new version",
                    )
                    .to_string()
                },
                String::new(),
                if terkini {
                    PanelAction::None
                } else {
                    PanelAction::PulihkanVersi
                },
            ));
            out.push(PanelEntry::row(
                self.tr("Kembali", "Back").to_string(),
                self.tr("Esc", "Esc").to_string(),
                PanelAction::BatalEditMulti,
            ));
        } else {
            out.push(PanelEntry::row(
                self.tr("Simpan", "Save").to_string(),
                self.tr("Ctrl+Enter", "Ctrl+Enter").to_string(),
                PanelAction::SimpanEditMulti,
            ));
            out.push(PanelEntry::row(
                self.tr("Batal", "Cancel").to_string(),
                self.tr("Esc", "Esc").to_string(),
                PanelAction::BatalEditMulti,
            ));
        }
        out
    }

    /// Baris kontrol Panel AI di atas WebView layanan AI. WebView
    /// sendiri mengisi sisa panel di bawah baris-baris ini
    /// (ui::layout ai_rect).
    fn ai_entries(&self) -> Vec<PanelEntry> {
        let en = self.language.is_en();
        let url = self
            .ai_service
            .resolve_url(&self.ai_custom_url)
            .unwrap_or_else(|| {
                self.tr("URL kustom belum diisi", "custom URL not set yet")
                    .to_string()
            });
        vec![
            PanelEntry::row(
                self.tr("Kirim halaman ini ke AI", "Send this page to AI")
                    .to_string(),
                format!(
                    "{} {} {}",
                    self.tr("salin judul+URL+teks maks", "copies title+URL+text, max"),
                    prompt::KONTEKS_MAKS,
                    self.tr("karakter; tempel manual", "chars; paste manually")
                ),
                PanelAction::KirimKeAi,
            ),
            PanelEntry::row(
                self.tr("Simpan hasil sebagai kapsul", "Save result as capsule")
                    .to_string(),
                self.tr(
                    "tempel hasil AI + prompt + sumber",
                    "paste AI result + prompt + source",
                )
                .to_string(),
                PanelAction::SimpanHasilKapsul,
            ),
            PanelEntry::row(
                format!(
                    "{}: {}",
                    self.tr("Layanan", "Service"),
                    self.ai_service.name(en)
                ),
                format!(
                    "{url} · {}",
                    self.tr("klik untuk ganti layanan", "click to switch service")
                ),
                PanelAction::AiGantiLayanan,
            ),
            PanelEntry::row(
                self.tr("URL kustom layanan AI", "Custom AI service URL")
                    .to_string(),
                if self.ai_custom_url.trim().is_empty() {
                    self.tr(
                        "klik untuk mengisi URL sendiri",
                        "click to set your own URL",
                    )
                    .to_string()
                } else {
                    self.ai_custom_url.clone()
                },
                PanelAction::AiUrlKustom,
            ),
            PanelEntry::header(
                self.tr(
                    "Akunmu sendiri · sesi profil WebView2 sama",
                    "Your account · shared WebView2 profile session",
                )
                .to_string(),
            ),
            PanelEntry::header(
                self.tr(
                    "BYOK menyusul · tutup panel = controller ditutup",
                    "BYOK later · closing panel closes controller",
                )
                .to_string(),
            ),
        ]
    }

    /// Baris Kotak Prompt ruang aktif.
    fn prompt_entries(&self) -> Vec<PanelEntry> {
        let now = store::now_unix();
        let mut out = vec![PanelEntry::row(
            self.tr("Prompt baru", "New prompt").to_string(),
            self.tr(
                "klik, tulis judul, Enter, lalu isi prompt",
                "click, write a title, Enter, then the prompt body",
            )
            .to_string(),
            PanelAction::PromptBaru,
        )];
        let list: Vec<&Prompt> = self
            .prompts
            .iter()
            .filter(|pr| pr.ruang == self.active_ruang)
            .collect();
        out.push(PanelEntry::header(format!(
            "{} ({})",
            self.tr("Kotak Prompt ruang ini", "Prompt box for this space"),
            list.len()
        )));
        if list.is_empty() {
            out.push(PanelEntry::row(
                self.tr("Belum ada prompt", "No prompts yet").to_string(),
                self.tr(
                    "prompt tersimpan per ruang dengan riwayat versi",
                    "prompts are saved per space with version history",
                )
                .to_string(),
                PanelAction::None,
            ));
        }
        for pr in list.iter().rev() {
            let terpilih = self.selected_prompt == Some(pr.id);
            let mut e = PanelEntry::row(
                format!("{} · v{}", pr.title, pr.current_no()),
                format!(
                    "{} · {}",
                    store::waktu_relatif(pr.current().map(|v| v.unix).unwrap_or(0), now),
                    prompt::truncate_chars(pr.body(), 90)
                ),
                PanelAction::PilihPrompt(pr.id),
            );
            e.deletable = true;
            if terpilih {
                e.kind = PanelKind::Current;
            }
            out.push(e);
        }
        if let Some(sel) = self.selected_prompt {
            if let Some(pr) = self
                .prompts
                .iter()
                .find(|pr| pr.id == sel && pr.ruang == self.active_ruang)
            {
                out.push(PanelEntry::header(format!(
                    "{}: {} (v{})",
                    self.tr("Prompt terpilih", "Selected prompt"),
                    pr.title,
                    pr.current_no()
                )));
                out.push(PanelEntry::row(
                    self.tr("Salin prompt ke clipboard", "Copy prompt to clipboard")
                        .to_string(),
                    self.tr("tempel di mana saja", "paste it anywhere")
                        .to_string(),
                    PanelAction::SalinPrompt,
                ));
                out.push(PanelEntry::row(
                    self.tr(
                        "Salin prompt + konteks halaman ini",
                        "Copy prompt + this page context",
                    )
                    .to_string(),
                    format!(
                        "{} {} {}",
                        self.tr("maks", "max"),
                        prompt::KONTEKS_MAKS,
                        self.tr(
                            "karakter; buka panel AI, tempel manual",
                            "chars; opens AI panel, paste manually"
                        )
                    ),
                    PanelAction::SalinPromptKonteks,
                ));
                out.push(PanelEntry::row(
                    self.tr("Sunting isi (versi baru)", "Edit body (new version)")
                        .to_string(),
                    self.tr(
                        "versi lama tetap di riwayat",
                        "old versions stay in history",
                    )
                    .to_string(),
                    PanelAction::SuntingPrompt,
                ));
                out.push(PanelEntry::row(
                    self.tr("Ganti judul", "Rename").to_string(),
                    pr.title.clone(),
                    PanelAction::JudulPrompt,
                ));
                out.push(PanelEntry::row(
                    self.tr("Simpan hasil sebagai kapsul", "Save result as capsule")
                        .to_string(),
                    self.tr(
                        "tempel hasil AI; prompt ini + sumber halaman aktif ikut",
                        "paste the AI result; this prompt + active page source included",
                    )
                    .to_string(),
                    PanelAction::SimpanHasilKapsul,
                ));
                out.push(PanelEntry::header(
                    self.tr("Riwayat versi", "Version history").to_string(),
                ));
                for v in pr.versions.iter().rev() {
                    let terkini = v.version == pr.current_no();
                    let mut e = PanelEntry::row(
                        format!(
                            "v{} · {}{}",
                            v.version,
                            store::waktu_relatif(v.unix, now),
                            if terkini {
                                self.tr(" · terkini", " · current")
                            } else {
                                ""
                            }
                        ),
                        prompt::truncate_chars(&v.body, 90),
                        PanelAction::LihatVersi(pr.id, v.version),
                    );
                    if terkini {
                        e.kind = PanelKind::Current;
                    }
                    out.push(e);
                }
            }
        }
        out
    }

    fn kapsul_entries(&self) -> Vec<PanelEntry> {
        let en = self.language.is_en();
        let now = store::now_unix();
        let mut out = vec![PanelEntry::row(
            self.tr("Buat kapsul dari teks terpilih", "Capsule selected text")
                .to_string(),
            self.tr(
                "tanpa teks terpilih: kapsul halaman (judul + URL)",
                "no selection: page capsule (title + URL)",
            )
            .to_string(),
            PanelAction::BuatKapsul,
        )];
        let list: Vec<&Kapsul> = self
            .kapsuls
            .iter()
            .filter(|k| k.ruang == self.active_ruang)
            .collect();
        out.push(PanelEntry::header(format!(
            "{} ({})",
            self.tr("Kapsul ruang ini", "Capsules in this space"),
            list.len()
        )));
        if list.is_empty() {
            out.push(PanelEntry::row(
                self.tr("Belum ada kapsul", "No capsules yet").to_string(),
                self.tr(
                    "pilih teks di halaman, lalu buat kapsul",
                    "select text on a page, then make a capsule",
                )
                .to_string(),
                PanelAction::None,
            ));
        }
        for k in list.iter().rev() {
            let label = if k.ai {
                format!(
                    "[AI] {}",
                    if k.prompt_title.trim().is_empty() {
                        self.tr("Hasil AI", "AI result").to_string()
                    } else {
                        k.prompt_title.clone()
                    }
                )
            } else if k.quote.trim().is_empty() {
                format!(
                    "{} ({})",
                    k.title,
                    self.tr("kapsul halaman", "page capsule")
                )
            } else {
                k.quote.clone()
            };
            let sub = if k.ai {
                format!(
                    "{} · {} · {}",
                    store::waktu_relatif(k.unix, now),
                    prompt::truncate_chars(k.result.trim(), 90),
                    if k.url.is_empty() {
                        self.tr("tanpa sumber halaman", "no page source")
                            .to_string()
                    } else {
                        k.url.clone()
                    }
                )
            } else {
                format!(
                    "{} · {} · {}",
                    store::waktu_relatif(k.unix, now),
                    k.title,
                    k.url
                )
            };
            let mut e = PanelEntry::row(label, sub, PanelAction::BukaKapsul(k.id));
            e.deletable = true;
            out.push(e);
        }
        let _ = en;
        out
    }

    fn klaim_entries(&self) -> Vec<PanelEntry> {
        let en = self.language.is_en();
        let mut out = vec![PanelEntry::row(
            self.tr("Tulis klaim baru", "Write a new claim").to_string(),
            self.tr(
                "klik, tulis klaim, Enter untuk menyimpan",
                "click, write the claim, Enter to save",
            )
            .to_string(),
            PanelAction::KlaimBaru,
        )];
        let list: Vec<&Klaim> = self
            .klaims
            .iter()
            .filter(|k| k.ruang == self.active_ruang)
            .collect();
        out.push(PanelEntry::header(format!(
            "{} ({})",
            self.tr("Buku Klaim ruang ini", "Claims in this space"),
            list.len()
        )));
        if list.is_empty() {
            out.push(PanelEntry::row(
                self.tr("Belum ada klaim", "No claims yet").to_string(),
                String::new(),
                PanelAction::None,
            ));
        }
        for k in &list {
            let status = bukti::claim_status(k, &self.kapsuls);
            let terpilih = self.selected_klaim == Some(k.id);
            let mut e = PanelEntry::row(
                k.text.clone(),
                format!(
                    "{} · {} {} {}",
                    status.label(en),
                    k.kapsul_ids.len(),
                    self.tr("kapsul tertaut", "linked capsules"),
                    if terpilih {
                        self.tr("· terpilih", "· selected")
                    } else {
                        ""
                    }
                ),
                PanelAction::PilihKlaim(k.id),
            );
            e.deletable = true;
            if terpilih {
                e.kind = PanelKind::Current;
            }
            out.push(e);
        }
        if let Some(sel) = self.selected_klaim {
            if let Some(klaim) = self.klaims.iter().find(|k| k.id == sel) {
                out.push(PanelEntry::header(
                    self.tr(
                        "Tautkan kapsul ke klaim terpilih",
                        "Link capsules to selected claim",
                    )
                    .to_string(),
                ));
                let kaps: Vec<&Kapsul> = self
                    .kapsuls
                    .iter()
                    .filter(|k| k.ruang == self.active_ruang)
                    .collect();
                if kaps.is_empty() {
                    out.push(PanelEntry::row(
                        self.tr("Belum ada kapsul di ruang ini", "No capsules in this space")
                            .to_string(),
                        String::new(),
                        PanelAction::None,
                    ));
                }
                for k in kaps.iter().rev() {
                    let tertaut = klaim.kapsul_ids.contains(&k.id);
                    let label = if k.ai {
                        format!(
                            "[AI] {}",
                            if k.prompt_title.trim().is_empty() {
                                k.title.clone()
                            } else {
                                k.prompt_title.clone()
                            }
                        )
                    } else if k.quote.trim().is_empty() {
                        k.title.clone()
                    } else {
                        k.quote.clone()
                    };
                    out.push(PanelEntry::row(
                        format!("{} {}", if tertaut { "[x]" } else { "[ ]" }, label),
                        k.url.clone(),
                        PanelAction::TautKapsul(k.id),
                    ));
                }
            }
        }
        out
    }

    fn pantau_entries(&self) -> Vec<PanelEntry> {
        let now = store::now_unix();
        let aktif_url = self
            .tabs
            .get(self.active)
            .map(|t| t.url.clone())
            .unwrap_or_default();
        let sudah = self
            .pantaus
            .iter()
            .any(|p| p.ruang == self.active_ruang && p.url == aktif_url);
        let mut out = vec![
            PanelEntry::row(
                if sudah {
                    self.tr("Berhenti memantau halaman ini", "Stop watching this page")
                        .to_string()
                } else {
                    self.tr("Pantau halaman ini", "Watch this page").to_string()
                },
                aktif_url,
                PanelAction::TogglePantau,
            ),
            PanelEntry::row(
                self.tr("Cek semua pantauan sekarang", "Check all watches now")
                    .to_string(),
                self.tr(
                    "dicek satu per satu di latar, tab tidak diganggu",
                    "checked one by one in the background",
                )
                .to_string(),
                PanelAction::CekPantau,
            ),
        ];
        let list: Vec<&Pantau> = self
            .pantaus
            .iter()
            .filter(|p| p.ruang == self.active_ruang)
            .collect();
        out.push(PanelEntry::header(format!(
            "{} ({})",
            self.tr("Pantauan ruang ini", "Watches in this space"),
            list.len()
        )));
        if list.is_empty() {
            out.push(PanelEntry::row(
                self.tr("Belum ada pantauan", "No watches yet").to_string(),
                self.tr(
                    "pantau harga/stok/syarat, Launara memberi tahu bila berubah",
                    "watch a price/stock/terms page for changes",
                )
                .to_string(),
                PanelAction::None,
            ));
        }
        for p in list.iter().rev() {
            let sub = if p.changed {
                format!(
                    "{} {}: {} -> {}",
                    self.tr("berubah", "changed"),
                    store::waktu_relatif(p.changed_unix, now),
                    p.prev_snippet,
                    p.new_snippet
                )
            } else {
                format!(
                    "{} {} · {}",
                    self.tr("terakhir dicek", "last checked"),
                    store::waktu_relatif(p.last_check_unix, now),
                    p.url
                )
            };
            let mut e = PanelEntry::row(p.title.clone(), sub, PanelAction::BukaPantau(p.id));
            e.dot = p.changed;
            e.deletable = true;
            out.push(e);
        }
        out
    }

    fn izin_entries(&self) -> Vec<PanelEntry> {
        let en = self.language.is_en();
        let mut out = Vec::new();
        if let Some((_, _, domain, kind)) = &self.pending_permission {
            out.push(PanelEntry::header(
                self.tr("Permintaan izin menunggu", "Permission request waiting")
                    .to_string(),
            ));
            out.push(PanelEntry::row(
                format!("{} · {}", domain, bukti::permission_label(*kind, en)),
                self.tr(
                    "izin belum diberikan selama menunggu keputusanmu",
                    "not granted while waiting for your decision",
                )
                .to_string(),
                PanelAction::None,
            ));
            out.push(PanelEntry::row(
                self.tr("Izinkan dan ingat", "Allow and remember")
                    .to_string(),
                domain.clone(),
                PanelAction::IzinIzinkan,
            ));
            out.push(PanelEntry::row(
                self.tr("Tolak dan ingat", "Deny and remember").to_string(),
                domain.clone(),
                PanelAction::IzinTolak,
            ));
        }
        out.push(PanelEntry::header(format!(
            "{} ({})",
            self.tr("Keputusan izin tersimpan", "Saved permission decisions"),
            self.izins.len()
        )));
        if self.izins.is_empty() {
            out.push(PanelEntry::row(
                self.tr("Belum ada izin tercatat", "No permissions recorded yet")
                    .to_string(),
                self.tr(
                    "situs yang meminta kamera/mikrofon/lokasi akan muncul di sini",
                    "sites asking for camera/mic/location will appear here",
                )
                .to_string(),
                PanelAction::None,
            ));
        }
        for (i, izin) in self.izins.iter().enumerate() {
            let mut e = PanelEntry::row(
                format!(
                    "{} · {}",
                    izin.domain,
                    bukti::permission_label(izin.kind, en)
                ),
                format!(
                    "{} · {}",
                    if izin.allow {
                        self.tr("Diizinkan", "Allowed")
                    } else {
                        self.tr("Ditolak", "Denied")
                    },
                    self.tr(
                        "klik untuk membalik, x untuk mencabut",
                        "click to flip, x to revoke"
                    )
                ),
                PanelAction::IzinBalik(i),
            );
            e.deletable = true;
            out.push(e);
        }
        out
    }

    /// Baris-baris panel Jejak untuk tab aktif: tujuan, asal,
    /// silsilah (leluhur -> tab ini -> anak), lalu riwayat.
    fn jejak_entries(&self) -> Vec<PanelEntry> {
        let mut out = Vec::new();
        let Some(tab) = self.tabs.get(self.active) else {
            return out;
        };
        let now = store::now_unix();
        out.push(PanelEntry {
            label: "Tujuan".to_string(),
            sub: if tab.purpose.is_empty() {
                "klik untuk menulis tujuan tab ini".to_string()
            } else {
                tab.purpose.clone()
            },
            indent: 0,
            kind: PanelKind::Row,
            action: PanelAction::Purpose,
            dot: false,
            deletable: false,
        });
        let asal_sub = if tab.parent != 0 && !tab.parent_title.is_empty() {
            format!("{} · {}", tab.parent_title, tab.parent_url)
        } else {
            format!("ruang {}", self.active_ruang_name())
        };
        out.push(PanelEntry {
            label: format!(
                "Asal: {} · {}",
                tab.origin.label(),
                store::waktu_relatif(tab.created_unix, now)
            ),
            sub: asal_sub,
            indent: 0,
            kind: PanelKind::Row,
            action: PanelAction::None,
            dot: false,
            deletable: false,
        });
        let domain = settings::host_of(&tab.url);
        let dilindungi = self.active_whitelisted();
        out.push(PanelEntry {
            label: if dilindungi {
                "Jangan tidurkan situs ini: aktif".to_string()
            } else {
                "Jangan tidurkan situs ini".to_string()
            },
            sub: match &domain {
                Some(d) => format!(
                    "{d} · klik untuk {}",
                    if dilindungi {
                        "melepas"
                    } else {
                        "melindungi dari tidur otomatis"
                    }
                ),
                None => "halaman ini tidak punya domain".to_string(),
            },
            indent: 0,
            kind: PanelKind::Row,
            action: PanelAction::ToggleAwake,
            dot: false,
            deletable: false,
        });
        out.push(PanelEntry {
            label: "Silsilah".to_string(),
            sub: String::new(),
            indent: 0,
            kind: PanelKind::Header,
            action: PanelAction::None,
            dot: false,
            deletable: false,
        });
        // Leluhur dari akar ke induk langsung.
        let chain = store::ancestor_chain(tab.id, |cur| {
            self.record_snapshot(cur).map(|(_, _, _, parent)| parent)
        });
        let depth = chain.len() as i32;
        for (d, id) in chain.iter().enumerate() {
            let (title, url, _, _) = self.record_snapshot(*id).unwrap_or_default();
            let action = match self.tabs.iter().position(|t| t.id == *id) {
                Some(idx) => PanelAction::SwitchTab(idx),
                None => PanelAction::OpenChild { url: url.clone() },
            };
            out.push(PanelEntry {
                label: title,
                sub: url,
                indent: d as i32,
                kind: PanelKind::Row,
                action,
                dot: false,
                deletable: false,
            });
        }
        out.push(PanelEntry {
            label: format!("{} (tab ini)", tab.title),
            sub: tab.url.clone(),
            indent: depth,
            kind: PanelKind::Current,
            action: PanelAction::None,
            dot: false,
            deletable: false,
        });
        for (i, child) in self.tabs.iter().enumerate() {
            if child.parent == tab.id {
                out.push(PanelEntry {
                    label: child.title.clone(),
                    sub: child.url.clone(),
                    indent: depth + 1,
                    kind: PanelKind::Row,
                    action: PanelAction::SwitchTab(i),
                    dot: false,
                    deletable: false,
                });
            }
        }
        out.push(PanelEntry {
            label: "Riwayat tab ini".to_string(),
            sub: String::new(),
            indent: 0,
            kind: PanelKind::Header,
            action: PanelAction::None,
            dot: false,
            deletable: false,
        });
        if tab.history.is_empty() {
            out.push(PanelEntry {
                label: "Belum ada riwayat".to_string(),
                sub: String::new(),
                indent: 0,
                kind: PanelKind::Row,
                action: PanelAction::None,
                dot: false,
                deletable: false,
            });
        }
        for h in tab.history.iter().rev().take(15) {
            out.push(PanelEntry {
                label: if h.title.is_empty() {
                    h.url.clone()
                } else {
                    h.title.clone()
                },
                sub: format!("{} · {}", store::waktu_relatif(h.unix, now), h.url),
                indent: 0,
                kind: PanelKind::Row,
                action: PanelAction::OpenChild { url: h.url.clone() },
                dot: false,
                deletable: false,
            });
        }
        out
    }

    // --- Fase 2: Kapsul / Klaim / Pantau / Izin ---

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

    fn ensure_env(&mut self) -> Option<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Environment> {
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
        let c = theme::colors(self.theme);
        let lum = (0.2126 * ((c.bar >> 16) & 0xff) as f32
            + 0.7152 * ((c.bar >> 8) & 0xff) as f32
            + 0.0722 * (c.bar & 0xff) as f32)
            / 255.0;
        lum < 0.5
    }

    fn sync_webview_themes(&self) {
        let c = theme::colors(self.theme);
        let dark = self.theme_is_dark();
        for tab in &self.tabs {
            if let Some(view) = &tab.view {
                view.apply_theme_bg(c.bar, dark);
                view.set_force_dark(self.force_dark);
            }
        }
        if let Some(view) = &self.ai_view {
            view.apply_theme_bg(c.bar, dark);
        }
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

    /// Tangani pesan aksi dari panel samping HTML/CSS modern.
    fn on_panel_msg(&mut self, msg: &str) {
        if let Some(rest) = msg.strip_prefix("tab:") {
            match rest {
                "kapsul" => self.show_panel(PanelTab::Kapsul),
                "klaim" => self.show_panel(PanelTab::Klaim),
                "ai" => self.show_panel(PanelTab::Ai),
                "prompt" => self.show_panel(PanelTab::Prompt),
                _ => {}
            }
            return;
        }
        if msg == "kapsul:capture" {
            self.buat_kapsul();
            return;
        }
        if let Some(id) = msg.strip_prefix("kapsul:open:").and_then(|s| s.parse::<usize>().ok()) {
            if let Some(k) = self.kapsuls.iter().find(|k| k.id == id) {
                let (url, parent) = (k.url.clone(), k.tab_id);
                if !url.is_empty() && url != "about:blank" {
                    self.new_tab(&url, Origin::Kapsul, parent);
                }
            }
            return;
        }
        if let Some(id) = msg.strip_prefix("kapsul:copy:").and_then(|s| s.parse::<usize>().ok()) {
            if let Some(k) = self.kapsuls.iter().find(|k| k.id == id) {
                let text = if k.ai && !k.result.trim().is_empty() {
                    k.result.clone()
                } else if !k.quote.trim().is_empty() {
                    format!("{}\n— {} ({})", k.quote, k.title, k.url)
                } else {
                    format!("{} — {}", k.title, k.url)
                };
                if self.clipboard_set(&text) {
                    self.toast(self.tr("Kapsul disalin", "Capsule copied").to_string());
                }
            }
            return;
        }
        if let Some(id) = msg.strip_prefix("kapsul:del:").and_then(|s| s.parse::<usize>().ok()) {
            self.kapsuls.retain(|k| k.id != id);
            for kl in &mut self.klaims {
                kl.kapsul_ids.retain(|&kid| kid != id);
            }
            self.dirty = true;
            self.refresh_panel_ui();
            return;
        }
        if let Some(text) = msg.strip_prefix("klaim:add:") {
            let text = text.trim();
            if !text.is_empty() {
                let id = self.next_klaim_id;
                self.next_klaim_id += 1;
                self.klaims.push(Klaim {
                    id,
                    ruang: self.active_ruang,
                    text: text.to_string(),
                    kapsul_ids: Vec::new(),
                });
                self.dirty = true;
                self.refresh_panel_ui();
            }
            return;
        }
        if let Some(rest) = msg.strip_prefix("klaim:link:") {
            let mut parts = rest.split(':');
            if let (Some(kl_id), Some(kp_id)) = (
                parts.next().and_then(|s| s.parse::<usize>().ok()),
                parts.next().and_then(|s| s.parse::<usize>().ok()),
            ) {
                if let Some(kl) = self.klaims.iter_mut().find(|k| k.id == kl_id) {
                    if !kl.kapsul_ids.contains(&kp_id) {
                        kl.kapsul_ids.push(kp_id);
                        self.dirty = true;
                    }
                }
                self.refresh_panel_ui();
            }
            return;
        }
        if let Some(rest) = msg.strip_prefix("klaim:unlink:") {
            let mut parts = rest.split(':');
            if let (Some(kl_id), Some(kp_id)) = (
                parts.next().and_then(|s| s.parse::<usize>().ok()),
                parts.next().and_then(|s| s.parse::<usize>().ok()),
            ) {
                if let Some(kl) = self.klaims.iter_mut().find(|k| k.id == kl_id) {
                    kl.kapsul_ids.retain(|&id| id != kp_id);
                    self.dirty = true;
                }
                self.refresh_panel_ui();
            }
            return;
        }
        if let Some(id) = msg.strip_prefix("klaim:del:").and_then(|s| s.parse::<usize>().ok()) {
            self.klaims.retain(|k| k.id != id);
            self.dirty = true;
            self.refresh_panel_ui();
            return;
        }
        if let Some(text) = msg.strip_prefix("jejak:purpose:") {
            if let Some(tab) = self.tabs.get_mut(self.active) {
                tab.purpose = text.trim().to_string();
                self.dirty = true;
            }
            self.invalidate_chrome();
            self.refresh_panel_ui();
            return;
        }
        if msg == "jejak:awake" {
            self.toggle_awake_current();
            self.refresh_panel_ui();
            return;
        }
        if let Some(idx) = msg.strip_prefix("jejak:switch:").and_then(|s| s.parse::<usize>().ok()) {
            self.switch_tab(idx);
            self.refresh_panel_ui();
            return;
        }
        if let Some(url) = msg.strip_prefix("jejak:nav:") {
            let parent = self.tabs.get(self.active).map(|t| t.id).unwrap_or(0);
            self.new_tab(url, Origin::Jejak, parent);
            self.refresh_panel_ui();
            return;
        }
        if msg == "pantau:add" {
            self.toggle_pantau_current();
            self.refresh_panel_ui();
            return;
        }
        if msg == "pantau:check_all" {
            self.queue_pantau_checks();
            self.toast(self.tr("Memeriksa pantauan...", "Checking watches...").to_string());
            return;
        }
        if let Some(id) = msg.strip_prefix("pantau:check:").and_then(|s| s.parse::<usize>().ok()) {
            if !self.pantau_queue.contains(&id) {
                self.pantau_queue.push(id);
                self.pantau_next();
            }
            return;
        }
        if let Some(id) = msg.strip_prefix("pantau:open:").and_then(|s| s.parse::<usize>().ok()) {
            let target = self.pantaus.iter_mut().find(|p| p.id == id).map(|p| {
                p.changed = false;
                p.url.clone()
            });
            if let Some(url) = target {
                self.dirty = true;
                self.new_tab(&url, Origin::Pantau, 0);
                self.refresh_panel_ui();
            }
            return;
        }
        if let Some(id) = msg.strip_prefix("pantau:del:").and_then(|s| s.parse::<usize>().ok()) {
            self.pantaus.retain(|p| p.id != id);
            self.dirty = true;
            self.refresh_panel_ui();
            self.invalidate_chrome();
            return;
        }
        if let Some(rest) = msg.strip_prefix("prompt:add:") {
            if let Some((title, body)) = rest.split_once('\n') {
                let (title, body) = (title.trim(), body.trim());
                if !title.is_empty() && !body.is_empty() {
                    let id = self.next_prompt_id;
                    if let Some(pr) =
                        prompt::new_prompt(id, self.active_ruang, title, body, store::now_unix())
                    {
                        self.next_prompt_id += 1;
                        self.prompts.push(pr);
                        self.dirty = true;
                        self.refresh_panel_ui();
                    }
                }
            }
            return;
        }
        if let Some(id) = msg.strip_prefix("prompt:copy:").and_then(|s| s.parse::<usize>().ok()) {
            if let Some(pr) = self.prompts.iter().find(|p| p.id == id) {
                let body = pr.body().to_string();
                if self.clipboard_set(&body) {
                    self.toast(self.tr("Prompt disalin", "Prompt copied").to_string());
                }
            }
            return;
        }
        if let Some(id) = msg.strip_prefix("prompt:use:").and_then(|s| s.parse::<usize>().ok()) {
            if let Some(pr) = self.prompts.iter().find(|p| p.id == id) {
                let body = pr.body().to_string();
                self.mulai_kirim_ke_ai(body);
            }
            return;
        }
        if let Some(id) = msg.strip_prefix("prompt:del:").and_then(|s| s.parse::<usize>().ok()) {
            self.prompts.retain(|p| p.id != id);
            self.dirty = true;
            self.refresh_panel_ui();
            return;
        }
        if msg.starts_with("izin:allow:") {
            self.resolve_pending_permission(true);
            self.refresh_panel_ui();
            return;
        }
        if msg.starts_with("izin:deny:") {
            self.resolve_pending_permission(false);
            self.refresh_panel_ui();
            return;
        }
        if msg == "hemat:sleep_others" {
            self.sleep_others();
            self.refresh_panel_ui();
            return;
        }
        if msg == "hemat:toggle_adblock_site" {
            self.toggle_adblock_allow_current();
            self.refresh_panel_ui();
            return;
        }
        if msg == "jejak:clear_history" {
            self.global_history.clear();
            self.dirty = true;
            self.refresh_panel_ui();
            return;
        }
        if let Some(id) = msg.strip_prefix("dl:pause:").and_then(|s| s.parse::<usize>().ok()) {
            webview::pause_download(id);
            if let Some(d) = self.downloads.iter_mut().find(|d| d.id == id) {
                d.paused = true;
            }
            self.refresh_panel_ui();
            return;
        }
        if let Some(id) = msg.strip_prefix("dl:resume:").and_then(|s| s.parse::<usize>().ok()) {
            webview::resume_download(id);
            if let Some(d) = self.downloads.iter_mut().find(|d| d.id == id) {
                d.paused = false;
            }
            self.refresh_panel_ui();
            return;
        }
        if msg == "dl:toggle_ask" {
            self.download_ask_path = !self.download_ask_path;
            webview::set_download_config(self.download_ask_path, self.download_dir.clone());
            self.save_config();
            self.refresh_panel_ui();
            return;
        }
        if msg == "dl:choose_dir" {
            self.choose_download_dir();
            return;
        }
        if let Some(id) = msg.strip_prefix("dl:cancel:").and_then(|s| s.parse::<usize>().ok()) {
            webview::cancel_download(id);
            return;
        }
        if let Some(id) = msg.strip_prefix("dl:open:").and_then(|s| s.parse::<usize>().ok()) {
            if let Some(d) = self.downloads.iter().find(|d| d.id == id) {
                Self::open_path_shell(&d.path, false);
            }
            return;
        }
        if let Some(id) = msg.strip_prefix("dl:folder:").and_then(|s| s.parse::<usize>().ok()) {
            if let Some(d) = self.downloads.iter().find(|d| d.id == id) {
                Self::open_path_shell(&d.path, true);
            }
            return;
        }
        if msg == "dl:clear" {
            self.downloads.retain(|d| d.state == 0);
            self.refresh_panel_ui();
            return;
        }
        if msg == "catatan:export_md" {
            self.export_notes_markdown();
            return;
        }
        if let Some(code) = msg.strip_prefix("byok:prov:") {
            self.byok_provider = crate::ai_byok::ByokProvider::from_code(code);
            self.byok_model.clear();
            self.refresh_panel_ui();
            return;
        }
        if let Some(m) = msg.strip_prefix("byok:model:") {
            self.byok_model = m.trim().to_string();
            return;
        }
        if let Some(key) = msg.strip_prefix("byok:save_key:") {
            match crate::ai_byok::save_api_key(key) {
                Ok(()) => self.toast(
                    self.tr(
                        "Kunci API disimpan ke Windows Credential Manager",
                        "API key saved to Windows Credential Manager",
                    )
                    .to_string(),
                ),
                Err(e) => self.toast(e),
            }
            self.refresh_panel_ui();
            return;
        }
        if msg == "byok:del_key" {
            let _ = crate::ai_byok::delete_api_key();
            self.toast(
                self.tr("Kunci API dihapus", "API key deleted").to_string(),
            );
            self.refresh_panel_ui();
            return;
        }
        if msg == "byok:clear" {
            self.byok_messages.clear();
            self.refresh_panel_ui();
            return;
        }
        if let Some(prompt) = msg.strip_prefix("byok:send:") {
            self.send_byok_chat(prompt.trim().to_string());
            return;
        }
        if msg == "ext:open_cws" {
            self.new_tab("https://chromewebstore.google.com/", Origin::Manual, 0);
            return;
        }
        if let Some(input) = msg.strip_prefix("ext:install_cws:") {
            self.install_extension_cws(input.trim().to_string());
            return;
        }
        if msg == "ext:load_unpacked" {
            self.load_extension_unpacked();
            return;
        }
        if let Some(id) = msg.strip_prefix("ext:toggle:") {
            self.toggle_extension(id);
            return;
        }
        if let Some(id) = msg.strip_prefix("ext:popup:") {
            self.open_extension_page(id, false);
            return;
        }
        if let Some(id) = msg.strip_prefix("ext:options:") {
            self.open_extension_page(id, true);
            return;
        }
        if let Some(id) = msg.strip_prefix("ext:remove:") {
            self.remove_extension(id);
            return;
        }
        if let Some(prompt) = msg.strip_prefix("byok:send_page:") {
            let p = prompt.trim().to_string();
            let ask = if p.is_empty() {
                self.tr("Ringkas halaman ini.", "Summarize this page.")
                    .to_string()
            } else {
                p
            };
            self.pending_byok_prompt = Some(ask);
            if let Some(tab) = self.tabs.get(self.active) {
                if let Some(view) = &tab.view {
                    view.execute_script(
                        self.hwnd,
                        tab.id,
                        webview::SCRIPT_AI_KONTEKS,
                        "(document.body ? document.body.innerText : '').slice(0, 12000)",
                    );
                    return;
                }
            }
            if let Some(p) = self.pending_byok_prompt.take() {
                self.send_byok_chat(p);
            }
            return;
        }
        if msg == "hemat:discard_sleeping" {
            let mut count = 0usize;
            for i in 0..self.tabs.len() {
                if i == self.active {
                    continue;
                }
                if self.tabs[i].state == TabState::Sleeping
                    && !settings::is_whitelisted(&self.awake, &self.tabs[i].url)
                {
                    if let Some(view) = self.tabs[i].view.take() {
                        view.close();
                    }
                    self.tabs[i].state = TabState::Discarded;
                    count += 1;
                }
            }
            if count > 0 {
                self.toast(format!(
                    "{count} {}",
                    self.tr("tab tidur di-discard", "sleeping tabs discarded")
                ));
            } else {
                self.toast(
                    self.tr(
                        "Tidak ada tab tidur untuk di-discard",
                        "No sleeping tabs to discard",
                    )
                    .to_string(),
                );
            }
            self.invalidate_chrome();
            self.refresh_panel_ui();
            return;
        }
        if let Some(idx) = msg
            .strip_prefix("hemat:discard_tab:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if idx < self.tabs.len()
                && idx != self.active
                && !settings::is_whitelisted(&self.awake, &self.tabs[idx].url)
            {
                if let Some(view) = self.tabs[idx].view.take() {
                    view.close();
                }
                self.tabs[idx].state = TabState::Discarded;
                self.invalidate_chrome();
                self.refresh_panel_ui();
            }
            return;
        }
        if let Some(idx) = msg
            .strip_prefix("hemat:switch:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if let Some(tab) = self.tabs.get(idx) {
                let ruang = tab.ruang;
                if ruang != self.active_ruang {
                    self.switch_ruang(ruang);
                }
                self.switch_tab(idx);
                self.refresh_panel_ui();
            }
            return;
        }
        if msg == "hemat:open_settings" {
            self.hide_panel();
            self.settings_open = true;
            self.settings_tab = 2;
            self.settings_scroll = 0;
            self.layout_children();
            self.invalidate();
            return;
        }
        if let Some(rest) = msg.strip_prefix("izin:revoke:") {
            if let Some((dom, kind_s)) = rest.rsplit_once(':') {
                if let Ok(kind) = kind_s.parse::<i32>() {
                    self.izins.retain(|x| !(x.domain == dom && x.kind == kind));
                    self.sync_permission_decisions();
                    self.dirty = true;
                    self.refresh_panel_ui();
                }
            }
        }
    }

    /// Buat controller Panel AI bila belum ada dan layanan punya
    /// URL yang bisa dibuka. Sesi login berbagi profil WebView2
    /// yang sama dengan tab biasa (satu environment), dinyatakan
    /// di panel/README. URL kustom belum diisi: tidak membuka
    /// apa pun, baris kontrol menyatakan itu.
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
        let result =
            webview::create_tab_view(&env, self.hwnd, AI_VIEW_ID, &url, Some(&prof), self.is_private);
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
                    let combined = format!(
                        "{byok_p}\n\n---\nHalaman: {title}\nURL: {url}\n\n{text}"
                    );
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
        if self.is_fullscreen() {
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
            for (i, tab) in self.tabs.iter().enumerate() {
                if let Some(view) = &tab.view {
                    view.set_bounds(full);
                    view.set_visible(i == self.active);
                }
            }
            return;
        }
        self.sync_popup();
        self.sync_peek();
        let lay = ui::layout(self);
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
            EditMode::AwakeDomain => lay.awake_input.unwrap_or(lay.address),
            EditMode::AiCustomUrl => lay.ai_input.or(lay.purpose_rect).unwrap_or(lay.address),
            EditMode::Find => lay.find_input.unwrap_or(lay.address),
            EditMode::Address => lay.address,
            EditMode::PromptBody | EditMode::AiResult | EditMode::PromptVersionView => lay.address,
        };
        let inset = if self.edit_mode == EditMode::Address {
            s(34)
        } else {
            s(10)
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
            let edit_y = edit_rect.top + ((edit_rect.bottom - edit_rect.top - edit_h) / 2).max(s(2));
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
                    || (self.zen_mode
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
        let content_top = lay
            .find_bar
            .map(|r| r.bottom)
            .unwrap_or(lay.chrome_h);
        let cw = (lay.content_w - lay.left_w).max(1);
        let ch = (self.client_h - content_top).max(1);
        let show_web = !self.firstrun_open && !self.settings_open;
        unsafe {
            let _ = MoveWindow(self.content_host, lay.left_w, content_top, cw, ch, true);
            let _ = ShowWindow(
                self.content_host,
                if show_web { SW_SHOW } else { SW_HIDE },
            );
        }
        self.sync_corner_mask();
        let local_bounds = RECT {
            left: 0,
            top: 0,
            right: cw,
            bottom: ch,
        };
        for (i, tab) in self.tabs.iter().enumerate() {
            if let Some(view) = &tab.view {
                view.set_bounds(local_bounds);
                view.set_visible(i == self.active && show_web);
            }
        }
        // Panel AI: controller tersendiri di area panel di bawah
        // baris kontrol; tersembunyi selama EDIT multiline hasil
        // AI menempati area itu (controller tetap hidup karena tab
        // AI tidak ditutup), dan tidak ada sama sekali bila tab
        // panel lain yang terbuka.
        if let Some(view) = &self.ai_view {
            match lay.ai_rect {
                Some(r) if !self.edit_mode.is_multi() && !self.firstrun_open && !self.settings_open => {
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
            let initial_url = if is_home { "about:blank" } else { url.as_str() };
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
                    }
                    if self.pending_clear_ruangs.remove(&ruang) {
                        let _ = view.clear_browsing_data_all();
                    }
                    if !self.ext_synced_profiles.contains(&prof) && !self.extensions.is_empty() {
                        self.ext_synced_profiles.insert(prof.clone());
                        let mut changed = false;
                        for ext in &mut self.extensions {
                            if ext.enabled && std::path::Path::new(&ext.path).exists() {
                                if let Ok((wv_id, _)) = view.add_browser_extension(std::path::Path::new(&ext.path)) {
                                    if !wv_id.is_empty() && ext.wv_id != wv_id {
                                        ext.wv_id = wv_id;
                                        changed = true;
                                    }
                                }
                            }
                        }
                        if changed {
                            if let Some(dir) = launara_data_dir() {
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
        if self.creating {
            return;
        }
        let url_owned = self.apply_privacy(url);
        let url = &url_owned;
        if self.edit_mode == EditMode::Purpose {
            self.end_edit();
        }
        let id = self.next_id;
        self.next_id += 1;
        if let Some(prev) = self.tabs.get_mut(self.active) {
            prev.last_active = Instant::now();
        }
        let (parent_url, parent_title) = if parent != 0 {
            match self.record_snapshot(parent) {
                Some((title, url, _, _)) => (url, title),
                None => (String::new(), String::new()),
            }
        } else {
            (String::new(), String::new())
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
            burn: false,
        });
        self.active = self.tabs.len() - 1;
        self.last_tab_per_ruang.insert(self.active_ruang, id);
        self.create_view(self.active);
        self.dirty = true;
        self.set_address_text(if url == crate::home_page::HOME_URL { "" } else { url });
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
        let dir = launara_data_dir();
        crate::home_page::render_home_html(
            &c,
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

    /// Terapkan ukuran jendela monitor penuh saat masuk fullscreen, atau
    /// pulihkan posisi/maximized sebelumnya saat keluar fullscreen.
    fn apply_fullscreen_window(&mut self) {
        let want = self.is_fullscreen();
        unsafe {
            if want && self.pre_fs_state.is_none() {
                let mut rc = RECT::default();
                let _ = GetWindowRect(self.hwnd, &mut rc);
                self.pre_fs_state = Some((self.is_maximized, rc));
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
        self.invalidate();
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
        unsafe {
            if on {
                let _ = SetTimer(Some(self.hwnd), ZEN_TIMER_ID, 150, None);
            } else {
                let _ = KillTimer(Some(self.hwnd), ZEN_TIMER_ID);
            }
        }
        self.layout_children();
        self.invalidate();
    }

    /// Pantau posisi kursor saat mode FullScreen: diam di tepi kiri ~0,45 dtk -> peek sidebar;
    /// keluar dari sidebar ~0,6 dtk -> sembunyikan lagi otomatis.
    fn on_zen_timer(&mut self) {
        if !self.zen_mode || self.settings_open || self.firstrun_open {
            return;
        }
        let mut pt = POINT::default();
        unsafe {
            let fg = GetForegroundWindow();
            if fg != self.hwnd && fg != self.peek_hwnd && fg != self.popup {
                self.zen_edge_ticks = 0;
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
        if !self.zen_peek {
            if pt.x >= 0 && pt.x <= self.scale(8) {
                self.zen_edge_ticks = self.zen_edge_ticks.saturating_add(1);
                if self.zen_edge_ticks >= 3 {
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
                || self.edit_mode != EditMode::Address;
            let lay = ui::layout_peek(self);
            if !busy && pt.x > lay.left_w + self.scale(16) {
                self.zen_leave_ticks = self.zen_leave_ticks.saturating_add(1);
                if self.zen_leave_ticks >= 4 {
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
        if index == self.active || index >= self.tabs.len() {
            return;
        }
        let tab = &mut self.tabs[index];
        if let Some(view) = &tab.view {
            view.set_visible(false);
            if !view.try_suspend(self.hwnd, tab.id) {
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
        self.tabs[index].ruang = target_ruang;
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
                self.sync_active();
            }
        } else {
            self.invalidate_chrome();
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
                let mut rec = tab.record();
                if let Some(view) = tab.view.take() {
                    view.close();
                }
                rec.history.clear();
                self.arsip.push(rec);
            } else {
                i += 1;
            }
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
        let tab = self.tabs.remove(from);
        self.tabs.insert(to, tab);
        if let Some(aid) = active_id {
            if let Some(pos) = self.tabs.iter().position(|t| t.id == aid) {
                self.active = pos;
            }
        }
        self.dirty = true;
        true
    }

    /// Tampilkan menu konteks klik kanan Win32 native untuk tab `index`.
    fn show_tab_context_menu(&mut self, index: usize, client_x: i32, client_y: i32) {
        let Some(tab) = self.tabs.get(index) else {
            return;
        };
        let pinned = tab.pinned;
        let muted = tab.muted;
        let is_active = index == self.active;
        let cur_ruang = tab.ruang;
        let en = self.tr("id", "en") == "en";
        let other_ruangs: Vec<(usize, String)> = self
            .ruangs
            .iter()
            .filter(|r| r.id != cur_ruang)
            .map(|r| (r.id, r.name.clone()))
            .collect();

        const CMD_PIN: usize = 1;
        const CMD_DUP: usize = 2;
        const CMD_MUTE: usize = 3;
        const CMD_SLEEP: usize = 4;
        const CMD_CLOSE_OTHERS: usize = 5;
        const CMD_CLOSE: usize = 6;
        const CMD_NEW_BURN: usize = 7;
        const CMD_GROUP_BASE: usize = 20; // 20..=25 (0=None, 1..=5 warna)
        const CMD_MOVE_BASE: usize = 100;
        let cur_group = self.tabs[index].group_color;

        let cmd = unsafe {
            let Ok(menu) = CreatePopupMenu() else {
                return;
            };
            let add_item = |target_menu: windows::Win32::UI::WindowsAndMessaging::HMENU,
                            id: usize,
                            label: &str,
                            grayed: bool,
                            checked: bool| {
                let w: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
                let mut flags = MF_STRING;
                if grayed {
                    flags |= MF_GRAYED;
                }
                if checked {
                    flags |= windows::Win32::UI::WindowsAndMessaging::MF_CHECKED;
                }
                let _ = AppendMenuW(target_menu, flags, id, PCWSTR(w.as_ptr()));
            };
            add_item(
                menu,
                CMD_PIN,
                match (pinned, en) {
                    (true, false) => "Lepas pin tab",
                    (true, true) => "Unpin tab",
                    (false, false) => "Pin tab",
                    (false, true) => "Pin tab",
                },
                false,
                false,
            );
            add_item(
                menu,
                CMD_DUP,
                if en { "Duplicate tab" } else { "Duplikat tab" },
                false,
                false,
            );
            add_item(
                menu,
                CMD_MUTE,
                match (muted, en) {
                    (true, false) => "Bunyikan tab",
                    (true, true) => "Unmute tab",
                    (false, false) => "Bisukan tab",
                    (false, true) => "Mute tab",
                },
                false,
                false,
            );
            add_item(
                menu,
                CMD_SLEEP,
                if en { "Sleep tab" } else { "Tidurkan tab" },
                is_active,
                false,
            );
            // Submenu warna Tab Group (tanpa perlu pintasan keyboard).
            if let Ok(sub) = CreatePopupMenu() {
                let colors_lbl = if en {
                    ["None", "Indigo", "Emerald", "Amber", "Rose", "Cyan"]
                } else {
                    ["Tanpa warna", "Indigo", "Hijau", "Kuning", "Merah muda", "Biru muda"]
                };
                for (ci, lbl) in colors_lbl.iter().enumerate() {
                    add_item(sub, CMD_GROUP_BASE + ci, lbl, false, cur_group as usize == ci);
                }
                let sub_title: Vec<u16> = (if en { "Tab Group Color" } else { "Warna Grup Tab" })
                    .encode_utf16()
                    .chain(std::iter::once(0))
                    .collect();
                let _ = AppendMenuW(
                    menu,
                    windows::Win32::UI::WindowsAndMessaging::MF_POPUP,
                    sub.0 as usize,
                    PCWSTR(sub_title.as_ptr()),
                );
            }
            add_item(
                menu,
                CMD_NEW_BURN,
                if en {
                    "New Burn Tab (temporary)"
                } else {
                    "Buka Burn Tab (sementara)"
                },
                false,
                false,
            );
            if !other_ruangs.is_empty() {
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                for (k, (_, name)) in other_ruangs.iter().enumerate() {
                    let lbl = if en {
                        format!("Move to {name}")
                    } else {
                        format!("Pindah ke Ruang {name}")
                    };
                    add_item(menu, CMD_MOVE_BASE + k, &lbl, false, false);
                }
            }
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            add_item(
                menu,
                CMD_CLOSE_OTHERS,
                if en {
                    "Close other tabs"
                } else {
                    "Tutup tab lain"
                },
                false,
                false,
            );
            add_item(
                menu,
                CMD_CLOSE,
                if en { "Close tab" } else { "Tutup tab" },
                false,
                false,
            );

            let mut pt = POINT {
                x: client_x,
                y: client_y,
            };
            let _ = ClientToScreen(self.hwnd, &mut pt);
            let chosen = TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD,
                pt.x,
                pt.y,
                Some(0),
                self.hwnd,
                None,
            );
            let _ = DestroyMenu(menu);
            chosen.0 as usize
        };

        match cmd {
            CMD_PIN => self.toggle_pin_tab(index),
            CMD_DUP => self.duplicate_tab(index),
            CMD_MUTE => self.toggle_mute_tab(index),
            CMD_SLEEP => self.sleep_single_tab(index),
            CMD_NEW_BURN => self.new_burn_tab(),
            CMD_CLOSE_OTHERS => self.close_other_tabs(index),
            CMD_CLOSE => self.close_tab(index),
            c if c >= CMD_GROUP_BASE && c < CMD_GROUP_BASE + 6 => {
                if let Some(t) = self.tabs.get_mut(index) {
                    t.group_color = (c - CMD_GROUP_BASE) as u8;
                    self.dirty = true;
                    self.invalidate_chrome();
                }
            }
            c if c >= CMD_MOVE_BASE && c < CMD_MOVE_BASE + other_ruangs.len() => {
                let target = other_ruangs[c - CMD_MOVE_BASE].0;
                self.move_tab_to_ruang(index, target);
            }
            _ => {}
        }
    }

    /// Menu cepat dari tombol titik tiga (`...`) di header sidebar:
    /// akses 1-klik untuk Burn Tab, Jendela Privat, Warna Grup Tab,
    /// Reader Mode, Picture-in-Picture, FullScreen, Cetak, dan Pengaturan.
    fn show_quick_menu(&mut self) {
        let en = self.language.is_en();
        let cur_group = self.tabs.get(self.active).map(|t| t.group_color).unwrap_or(0);
        const CMD_BURN: usize = 1;
        const CMD_PRIVATE: usize = 2;
        const CMD_READER: usize = 3;
        const CMD_PIP: usize = 4;
        const CMD_FULLSCREEN: usize = 5;
        const CMD_PRINT: usize = 6;
        const CMD_SETTINGS: usize = 7;
        const CMD_EXTENSIONS: usize = 8;
        const CMD_GROUP_BASE: usize = 20;

        let lay = ui::layout(self);
        let anchor = lay.ruang_button;
        let cmd = unsafe {
            let Ok(menu) = CreatePopupMenu() else {
                return;
            };
            let add_item = |target_menu: windows::Win32::UI::WindowsAndMessaging::HMENU,
                            id: usize,
                            label: &str,
                            checked: bool| {
                let w: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
                let flags = if checked {
                    MF_STRING | windows::Win32::UI::WindowsAndMessaging::MF_CHECKED
                } else {
                    MF_STRING
                };
                let _ = AppendMenuW(target_menu, flags, id, PCWSTR(w.as_ptr()));
            };
            add_item(
                menu,
                CMD_BURN,
                if en {
                    "New Burn Tab (temporary)"
                } else {
                    "Buka Burn Tab (sementara)"
                },
                false,
            );
            add_item(
                menu,
                CMD_PRIVATE,
                if en {
                    "New Private Window"
                } else {
                    "Jendela Privat Baru"
                },
                false,
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            if let Ok(sub) = CreatePopupMenu() {
                let colors_lbl = if en {
                    ["None", "Indigo", "Emerald", "Amber", "Rose", "Cyan"]
                } else {
                    ["Tanpa warna", "Indigo", "Hijau", "Kuning", "Merah muda", "Biru muda"]
                };
                for (ci, lbl) in colors_lbl.iter().enumerate() {
                    add_item(sub, CMD_GROUP_BASE + ci, lbl, cur_group as usize == ci);
                }
                let sub_title: Vec<u16> = (if en {
                    "Active Tab Group Color"
                } else {
                    "Warna Grup Tab Aktif"
                })
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
                let _ = AppendMenuW(
                    menu,
                    windows::Win32::UI::WindowsAndMessaging::MF_POPUP,
                    sub.0 as usize,
                    PCWSTR(sub_title.as_ptr()),
                );
            }
            add_item(
                menu,
                CMD_READER,
                if en { "Reader Mode" } else { "Mode Baca (Reader)" },
                false,
            );
            add_item(
                menu,
                CMD_PIP,
                if en {
                    "Picture-in-Picture (Video)"
                } else {
                    "Video Mengambang (PiP)"
                },
                false,
            );
            add_item(
                menu,
                CMD_FULLSCREEN,
                if en { "FullScreen Mode" } else { "Mode FullScreen" },
                self.zen_mode,
            );
            add_item(
                menu,
                CMD_PRINT,
                if en { "Print Page..." } else { "Cetak Halaman..." },
                false,
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            add_item(
                menu,
                CMD_EXTENSIONS,
                if en { "Extensions" } else { "Ekstensi" },
                self.panel_open && self.panel_tab == PanelTab::Ekstensi,
            );
            add_item(
                menu,
                CMD_SETTINGS,
                if en { "Settings" } else { "Pengaturan" },
                self.settings_open,
            );

            let mut pt = POINT {
                x: anchor.left,
                y: anchor.bottom + 4,
            };
            let _ = ClientToScreen(self.hwnd, &mut pt);
            let chosen = TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD,
                pt.x,
                pt.y,
                Some(0),
                self.hwnd,
                None,
            );
            let _ = DestroyMenu(menu);
            chosen.0 as usize
        };

        match cmd {
            CMD_BURN => self.new_burn_tab(),
            CMD_PRIVATE => self.launch_private_window(),
            CMD_READER => {
                if let Some(v) = self.active_view() {
                    v.run_script_fire_and_forget(webview::READER_MODE_JS);
                }
            }
            CMD_PIP => {
                if let Some(v) = self.active_view() {
                    v.run_script_fire_and_forget(webview::PIP_TOGGLE_JS);
                }
            }
            CMD_FULLSCREEN => {
                let next = !self.zen_mode;
                self.set_zen_mode(next);
            }
            CMD_PRINT => {
                if let Some(v) = self.active_view() {
                    v.show_print_ui();
                }
            }
            CMD_EXTENSIONS => {
                if self.panel_open && self.panel_tab == PanelTab::Ekstensi {
                    self.panel_open = false;
                    self.layout_children();
                    self.invalidate();
                } else {
                    self.show_panel(PanelTab::Ekstensi);
                }
            }
            CMD_SETTINGS => {
                self.settings_open = !self.settings_open;
                self.layout_children();
                self.invalidate();
            }
            c if c >= CMD_GROUP_BASE && c < CMD_GROUP_BASE + 6 => {
                if let Some(t) = self.tabs.get_mut(self.active) {
                    t.group_color = (c - CMD_GROUP_BASE) as u8;
                    self.dirty = true;
                    self.invalidate_chrome();
                }
            }
            _ => {}
        }
    }

    /// Popup cepat Ekstensi dari tombol puzzle di toolbar atas / rel kiri:
    /// menampilkan daftar ekstensi aktif & nonaktif beserta aksi Popup, Opsi,
    /// Toggle aktif/nonaktif, Hapus, Kelola Ekstensi, dan Buka Chrome Web Store.
    fn show_extensions_menu(&mut self) {
        let en = self.language.is_en();
        let lay = ui::layout(self);
        let anchor = lay.ext_button;
        if anchor.right <= anchor.left {
            self.show_panel(PanelTab::Ekstensi);
            return;
        }
        const CMD_MANAGE: usize = 1;
        const CMD_OPEN_CWS: usize = 2;
        const CMD_EXT_BASE: usize = 100; // per ekstensi: +0 toggle, +1 popup, +2 options, +3 remove

        let exts = self.extensions.clone();
        let active_count = exts.iter().filter(|e| e.enabled).count();
        let inactive_count = exts.len().saturating_sub(active_count);

        let cmd = unsafe {
            let Ok(menu) = CreatePopupMenu() else {
                return;
            };
            let add_item = |target: windows::Win32::UI::WindowsAndMessaging::HMENU,
                            id: usize,
                            label: &str,
                            flags: windows::Win32::UI::WindowsAndMessaging::MENU_ITEM_FLAGS| {
                let w: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
                let _ = AppendMenuW(target, flags, id, PCWSTR(w.as_ptr()));
            };
            let gray = MF_STRING | windows::Win32::UI::WindowsAndMessaging::MF_GRAYED;

            if exts.is_empty() {
                add_item(
                    menu,
                    0,
                    if en {
                        "No extensions installed"
                    } else {
                        "Belum ada ekstensi terpasang"
                    },
                    gray,
                );
            } else {
                if active_count > 0 {
                    let hdr = if en {
                        format!("Active ({active_count})")
                    } else {
                        format!("Aktif ({active_count})")
                    };
                    add_item(menu, 0, &hdr, gray);
                    for (idx, ext) in exts.iter().enumerate().filter(|(_, e)| e.enabled) {
                        let base = CMD_EXT_BASE + idx * 4;
                        if let Ok(sub) = CreatePopupMenu() {
                            if ext.popup_url().is_some() {
                                add_item(
                                    sub,
                                    base + 1,
                                    if en { "Open Popup" } else { "Buka Popup" },
                                    MF_STRING,
                                );
                            }
                            if ext.options_url().is_some() {
                                add_item(
                                    sub,
                                    base + 2,
                                    if en { "Open Options" } else { "Buka Opsi" },
                                    MF_STRING,
                                );
                            }
                            add_item(
                                sub,
                                base,
                                if en { "Disable" } else { "Nonaktifkan" },
                                MF_STRING,
                            );
                            add_item(
                                sub,
                                base + 3,
                                if en { "Remove" } else { "Hapus" },
                                MF_STRING,
                            );
                            let lbl = format!("● {}  (v{})", ext.name, ext.version);
                            let w: Vec<u16> = lbl.encode_utf16().chain(std::iter::once(0)).collect();
                            let _ = AppendMenuW(
                                menu,
                                windows::Win32::UI::WindowsAndMessaging::MF_POPUP,
                                sub.0 as usize,
                                PCWSTR(w.as_ptr()),
                            );
                        }
                    }
                }
                if inactive_count > 0 {
                    if active_count > 0 {
                        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                    }
                    let hdr = if en {
                        format!("Disabled ({inactive_count})")
                    } else {
                        format!("Nonaktif ({inactive_count})")
                    };
                    add_item(menu, 0, &hdr, gray);
                    for (idx, ext) in exts.iter().enumerate().filter(|(_, e)| !e.enabled) {
                        let base = CMD_EXT_BASE + idx * 4;
                        if let Ok(sub) = CreatePopupMenu() {
                            add_item(
                                sub,
                                base,
                                if en { "Enable" } else { "Aktifkan" },
                                MF_STRING,
                            );
                            add_item(
                                sub,
                                base + 3,
                                if en { "Remove" } else { "Hapus" },
                                MF_STRING,
                            );
                            let lbl = format!("○ {}  (v{})", ext.name, ext.version);
                            let w: Vec<u16> = lbl.encode_utf16().chain(std::iter::once(0)).collect();
                            let _ = AppendMenuW(
                                menu,
                                windows::Win32::UI::WindowsAndMessaging::MF_POPUP,
                                sub.0 as usize,
                                PCWSTR(w.as_ptr()),
                            );
                        }
                    }
                }
            }

            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            add_item(
                menu,
                CMD_MANAGE,
                if en {
                    "Manage Extensions..."
                } else {
                    "Kelola Ekstensi..."
                },
                MF_STRING,
            );
            add_item(
                menu,
                CMD_OPEN_CWS,
                if en {
                    "Open Chrome Web Store"
                } else {
                    "Buka Chrome Web Store"
                },
                MF_STRING,
            );

            let mut pt = POINT {
                x: anchor.left,
                y: anchor.bottom + 4,
            };
            let _ = ClientToScreen(self.hwnd, &mut pt);
            let chosen = TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD,
                pt.x,
                pt.y,
                Some(0),
                self.hwnd,
                None,
            );
            let _ = DestroyMenu(menu);
            chosen.0 as usize
        };

        match cmd {
            CMD_MANAGE => self.show_panel(PanelTab::Ekstensi),
            CMD_OPEN_CWS => self.new_tab("https://chromewebstore.google.com/", Origin::Manual, 0),
            c if c >= CMD_EXT_BASE => {
                let offset = c - CMD_EXT_BASE;
                let idx = offset / 4;
                let op = offset % 4;
                if let Some(ext) = exts.get(idx) {
                    match op {
                        0 => self.toggle_extension(&ext.id),
                        1 => self.open_extension_page(&ext.id, false),
                        2 => self.open_extension_page(&ext.id, true),
                        3 => self.remove_extension(&ext.id),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        let was_active = index == self.active;
        let mut tab = self.tabs.remove(index);
        let is_burn = tab.burn;
        // Jejak anak tidak putus: catatan tab tertutup masuk arsip (kecuali Burn Tab).
        let mut rec = tab.record();
        if let Some(view) = tab.view.take() {
            view.close();
        }
        if !is_burn {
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
            self.new_tab(&self.home_url(), Origin::Manual, 0);
            return;
        }
        if was_active || self.active >= self.tabs.len() {
            // Pilih tab terlihat terdekat dari posisi lama.
            self.active = *visible
                .iter()
                .min_by_key(|&&i| (i as i32 - index as i32).abs())
                .unwrap();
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
                if let Some(view) = tab.view {
                    view.close();
                }
            } else {
                i += 1;
            }
        }
        self.ruangs.retain(|r| r.id != ruang);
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

    /// Tidurkan satu tab nonaktif. TrySuspend adalah mekanisme
    /// sleeping tabs WebView2; bila ditolak (callback
    /// EVENT_SLEEP_FAIL, mis. audio berjalan) tab jatuh ke level
    /// memori LOW, bukan dipaksa beku.
    fn sleep_tab(&mut self, index: usize) {
        if index == self.active || index >= self.tabs.len() {
            return;
        }
        if settings::is_whitelisted(&self.awake, &self.tabs[index].url) {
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
        }
    }

    /// Tombol "Tidurkan tab lain": bekukan semua tab nonaktif yang
    /// masih hidup, lalu ukur ulang RAM beberapa detik kemudian
    /// untuk laporan hemat yang terukur, bukan klaim.
    fn sleep_others(&mut self) {
        let before = hemat::measure::total_working_set();
        let mut slept = 0;
        for i in self.visible_tabs() {
            if i != self.active
                && self.tabs[i].state == TabState::Awake
                && !settings::is_whitelisted(&self.awake, &self.tabs[i].url)
            {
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
        let mut changed = false;
        if let Some(total) = self.measure_ram() {
            if self.ram_bytes != Some(total) {
                self.ram_bytes = Some(total);
                changed = true;
            }
            // Batas RAM otomatis: tidurkan 1 tab bangun terlama saat RAM melewati ambang.
            if hemat::exceeds_mem_limit(self.hemat_enabled, self.mem_limit_mb, total) {
                let oldest = self
                    .tabs
                    .iter()
                    .enumerate()
                    .filter(|&(i, t)| {
                        i != self.active
                            && t.state == TabState::Awake
                            && !settings::is_whitelisted(&self.awake, &t.url)
                    })
                    .min_by_key(|&(_, t)| t.last_active)
                    .map(|(i, _)| i);
                if let Some(idx) = oldest {
                    self.sleep_tab(idx);
                    changed = true;
                }
            }
        }
        let now = Instant::now();
        for i in 0..self.tabs.len() {
            let idle_secs = now.duration_since(self.tabs[i].last_active).as_secs();
            if hemat::should_sleep(
                self.hemat_enabled,
                self.idle_minutes,
                i == self.active,
                settings::is_whitelisted(&self.awake, &self.tabs[i].url),
                self.tabs[i].state,
                idle_secs,
            ) {
                self.sleep_tab(i);
                changed = true;
            }
            // Discard: tab yang sudah tidur melewati ambang ditutup
            // controller-nya penuh, RAM bebas, reload saat diklik.
            let slept_secs = self.tabs[i]
                .slept_at
                .map(|t| now.duration_since(t).as_secs());
            if self.tabs[i].view.is_some()
                && settings::should_discard(
                    self.discard_minutes,
                    i == self.active,
                    settings::is_whitelisted(&self.awake, &self.tabs[i].url),
                    slept_secs,
                )
            {
                self.discard_tab(i);
                changed = true;
            }
        }
        if let Some((before, due)) = self.pending_savings {
            if now >= due {
                self.pending_savings = None;
                if let Some(after) = hemat::measure::total_working_set() {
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
    }

    /// Setelah tab aktif berubah: bangunkan bila tidur, tampilkan
    /// view-nya, samakan address bar.
    fn sync_active(&mut self) {
        self.wake_tab(self.active);
        let url = self
            .tabs
            .get(self.active)
            .map(|t| t.url.clone())
            .unwrap_or_default();
        self.set_address_text(if url == crate::home_page::HOME_URL { "" } else { &url });
        self.layout_children();
        self.invalidate();
    }

    fn navigate_active(&mut self, url: &str) {
        let is_home = url == crate::home_page::HOME_URL;
        let url_owned = if is_home {
            url.to_string()
        } else {
            self.apply_privacy(url)
        };
        let url = &url_owned;
        let home_html = if is_home {
            Some(self.render_home_html())
        } else {
            None
        };
        if let Some(tab) = self.tabs.get_mut(self.active) {
            tab.url = url.to_string();
            if is_home {
                tab.title = "Launara".to_string();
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
            block_autoplay: self.block_autoplay,
            language: self.language,
            ai_service: self.ai_service,
            ai_custom_url: self.ai_custom_url.clone(),
        }
    }

    fn sync_tracker_blocker(&self) {
        webview::set_tracker_blocker(self.block_trackers, self.adblock_allow.clone());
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
                self.tr("Blokir pelacak aktif lagi di", "Tracker blocker re-enabled on")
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
        if index == self.active || index >= self.tabs.len() {
            return;
        }
        if settings::is_whitelisted(&self.awake, &self.tabs[index].url) {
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
        if self.edit_mode != EditMode::Address {
            self.cancel_edit_state();
        }
        self.bookmarks.clear();
        self.global_history.clear();
        self.awake.clear();
        self.adblock_allow.clear();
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
        let c = theme::colors(self.theme);
        unsafe {
            let brush = CreateSolidBrush(colorref(c.field));
            let _ = DeleteObject(self.edit_brush.into());
            self.edit_brush = brush;
        }
        self.sync_webview_themes();
        self.refresh_panel_ui();
        self.invalidate();
    }

    /// Mulai menulis di kontrol EDIT baris tunggal untuk mode
    /// tertentu: pindahkan EDIT ke baris panel `entry` (atau
    /// isian Pengaturan), isi teks awal, fokuskan, pilih semua.
    fn start_edit(&mut self, mode: EditMode, initial: &str, entry: usize) {
        self.edit_mode = mode;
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
                if let Some(v) = self.active_view() {
                    v.go_back();
                }
            }
            Hit::Forward => {
                if let Some(v) = self.active_view() {
                    v.go_forward();
                }
            }
            Hit::Reload => {
                if let Some(v) = self.active_view() {
                    v.reload();
                }
            }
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
                self.sidebar_open = !self.sidebar_open;
                self.ruang_menu_open = false;
                self.layout_children();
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
                }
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
                self.settings_tab = i.min(5);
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
                self.force_dark = !self.force_dark;
                self.sync_webview_themes();
                self.save_config();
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
                self.toast(format!(
                    "{} {pct}%",
                    self.tr("Zoom bawaan", "Default zoom")
                ));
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
                webview::set_context_menu_en(en);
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
            Hit::RuangItem(id) => self.switch_ruang(id),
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
                        self.tr("Klik × lagi untuk hapus ruang", "Click × again to delete space")
                            .to_string(),
                    );
                    self.invalidate();
                }
            }
            Hit::RuangMenu => {}
            Hit::PanelButton => self.toggle_panel(),
            Hit::ExtButton => self.show_extensions_menu(),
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
                for (from, url) in webview::take_new_windows() {
                    if from == AI_VIEW_ID {
                        self.new_tab(&url, Origin::Tautan, 0);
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
            && index == self.active
        {
            // Callback tiba setelah pengguna membangunkan tab ini:
            // tab aktif tidak boleh tertinggal beku/hemat.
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
            // WebView2 menolak membekukan tab ini; turunkan level
            // memorinya saja dan tandai apa adanya di tab bar.
            if let Some(view) = &self.tabs[index].view {
                view.set_low_memory(true);
            }
            self.tabs[index].state = TabState::LowMemory;
            self.invalidate_chrome();
            return;
        }
        if kind == webview::EVENT_PROCESS_FAILED {
            // Pemulihan otomatis saat proses renderer WebView2 crash.
            if let Some(view) = &self.tabs[index].view {
                view.reload();
            }
            if index == self.active {
                self.savings = Some((
                    if self.language.is_en() {
                        "Tab recovered from crash".to_string()
                    } else {
                        "Tab pulih otomatis dari crash".to_string()
                    },
                    Instant::now() + Duration::from_secs(5),
                ));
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
            // Tautan target baru / Ctrl+klik / window.open dari tab
            // induk: buka sebagai tab anak di ruang induknya.
            let parent_id = self.tabs[index].id;
            let parent_ruang = self.tabs[index].ruang;
            for (from, url) in webview::take_new_windows() {
                if from == parent_id {
                    if parent_ruang != self.active_ruang {
                        self.switch_ruang(parent_ruang);
                    }
                    self.new_tab(&url, Origin::Tautan, parent_id);
                }
            }
            return;
        }
        if kind == webview::EVENT_FULLSCREEN {
            if index == self.active {
                let fs = self.tabs[index]
                    .view
                    .as_ref()
                    .map(|v| v.contains_fullscreen())
                    .unwrap_or(false);
                if fs != self.html_fullscreen {
                    self.html_fullscreen = fs;
                    self.apply_fullscreen_window();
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
                self.tabs[index].playing_audio = playing;
                self.tabs[index].muted = muted;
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
        if kind == webview::EVENT_SOURCE || kind == webview::EVENT_NAV_DONE {
            if let Some(url) = source {
                if !url.is_empty() && url != "about:blank" {
                    self.tabs[index].url = url;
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
                if !title.trim().is_empty() {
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
                self.set_address_text(&url);
            }
        }
        self.invalidate();
    }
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

fn launara_data_dir() -> Option<PathBuf> {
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
        let cfg = self.current_config();
        let _ = std::fs::write(path, settings::render_config(&cfg));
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
            next_tab_id: self.next_id,
            next_ruang_id: self.next_ruang_id,
            next_kapsul_id: self.next_kapsul_id,
            next_klaim_id: self.next_klaim_id,
            next_pantau_id: self.next_pantau_id,
            next_prompt_id: self.next_prompt_id,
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
            let alt = GetKeyState(VK_LMENU.0 as i32) < 0;
            if ctrl && !alt {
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
                            while pos > 0 && (chars[pos - 1] == b' ' as u16 || chars[pos - 1] == b'/' as u16) {
                                pos -= 1;
                            }
                            while pos > 0 && chars[pos - 1] != b' ' as u16 && chars[pos - 1] != b'/' as u16 {
                                pos -= 1;
                            }
                            SendMessageW(hwnd, EM_SETSEL, Some(WPARAM(pos)), Some(LPARAM(end as isize)));
                        }
                        SendMessageW(hwnd, WM_CUT, None, None);
                        return LRESULT(0);
                    }
                    _ => {}
                }
            }
            if wparam.0 == VK_RETURN.0 as usize {
                let parent = HWND(refdata as *mut core::ffi::c_void);
                let shift = if GetKeyState(0x10) < 0 { 1 } else { 0 };
                let ctrl = if GetKeyState(VK_CONTROL.0 as i32) < 0 { 2 } else { 0 };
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
            let alt = GetKeyState(VK_LMENU.0 as i32) < 0;
            if ctrl && !alt {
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
                            while pos > 0
                                && matches!(chars[pos - 1], 0x20 | 0x09 | 0x0A | 0x0D)
                            {
                                pos -= 1;
                            }
                            while pos > 0
                                && !matches!(chars[pos - 1], 0x20 | 0x09 | 0x0A | 0x0D)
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
/// ke jendela utama agar sudut kiri atas konten dapat dibulatkan dengan `SetWindowRgn`.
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
        if msg == WM_ERASEBKGND {
            return LRESULT(1);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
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
                let c = theme::colors(app.theme);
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
                    } else if notify == EN_CHANGE && !app.suppress_edit_change.get() {
                        if app.edit_mode == EditMode::Address {
                            app.update_suggestions();
                        }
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
                    app.tab_drag = Some((i, y, false));
                }
                app.on_click(hit);
                app.invalidate();
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                app.pressed = Hit::None;
                app.tab_drag = None;
                app.invalidate();
                LRESULT(0)
            }
            WM_MBUTTONDOWN => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                match ui::peek_hit_test(app, x, y) {
                    Hit::Tab(i) | Hit::CloseTab(i) | Hit::MuteTab(i) => app.close_tab(i),
                    _ => {}
                }
                LRESULT(0)
            }
            WM_RBUTTONDOWN => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                if let Hit::Tab(i) | Hit::CloseTab(i) | Hit::MuteTab(i) =
                    ui::peek_hit_test(app, x, y)
                {
                    app.show_tab_context_menu(i, x, y);
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                if let Some((drag_idx, start_y, mut dragging)) = app.tab_drag {
                    if !dragging && (y - start_y).abs() >= app.scale(5) {
                        dragging = true;
                        app.tab_drag = Some((drag_idx, start_y, true));
                    }
                    if dragging {
                        let lay = ui::layout_peek(app);
                        if let Some((target_idx, _)) = lay
                            .tabs
                            .iter()
                            .find(|(_, r)| y >= r.top && y < r.bottom)
                            .copied()
                        {
                            if target_idx != drag_idx && app.reorder_tab(drag_idx, target_idx) {
                                app.tab_drag = Some((target_idx, y, true));
                                let _ = InvalidateRect(Some(hwnd), None, false);
                            }
                        }
                        return LRESULT(0);
                    }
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
                let delta = ((wparam.0 >> 16) & 0xffff) as i16 as i32;
                let lay = ui::layout_peek(app);
                if lay.sidebar_scroll_max > 0 {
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
                app.close_ruang_menu();
                let _ = SetFocus(Some(app.hwnd));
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
                LRESULT(0)
            }
            WM_SIZE => {
                app.client_w = (lparam.0 & 0xffff) as i32;
                app.client_h = ((lparam.0 >> 16) & 0xffff) as i32;
                // SIZE_MAXIMIZED = 2, SIZE_RESTORED = 0.
                if wparam.0 == 2 {
                    app.is_maximized = true;
                } else if wparam.0 == 0 {
                    app.is_maximized = false;
                }
                app.layout_children();
                app.invalidate();
                LRESULT(0)
            }
            WM_DPICHANGED => {
                app.dpi = (wparam.0 & 0xffff) as u32;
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
                app.invalidate();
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
                        None => if down { 0 } else { len - 1 },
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
                        app.tab_drag = Some((i, y, false));
                    }
                    app.on_click(hit);
                }
                app.invalidate();
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                app.pressed = Hit::None;
                app.scroll_drag = None;
                app.tab_drag = None;
                let _ = ReleaseCapture();
                app.invalidate();
                LRESULT(0)
            }
            WM_RBUTTONDOWN => {
                // Klik kanan bookmark menghapusnya; klik kanan tab membuka menu konteks.
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                match ui::hit_test(app, x, y) {
                    Hit::Bookmark(i) | Hit::BookmarkDelete(i) => app.delete_bookmark(i),
                    Hit::Tab(i) | Hit::CloseTab(i) | Hit::MuteTab(i) => {
                        app.show_tab_context_menu(i, x, y);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_MBUTTONDOWN => {
                // Klik tengah (middle-click) pada tab menutupnya.
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                if let Hit::Tab(i) | Hit::CloseTab(i) | Hit::MuteTab(i) = ui::hit_test(app, x, y) {
                    app.close_tab(i);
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
                if let Some((drag_idx, start_y, mut dragging)) = app.tab_drag {
                    if !dragging && (y - start_y).abs() >= app.scale(5) {
                        dragging = true;
                        app.tab_drag = Some((drag_idx, start_y, true));
                    }
                    if dragging {
                        let lay = ui::layout(app);
                        if let Some((target_idx, _)) = lay
                            .tabs
                            .iter()
                            .find(|(_, r)| y >= r.top && y < r.bottom)
                            .copied()
                        {
                            if target_idx != drag_idx && app.reorder_tab(drag_idx, target_idx) {
                                app.tab_drag = Some((target_idx, y, true));
                                app.invalidate_chrome();
                            }
                        }
                        return LRESULT(0);
                    }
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
                let in_sidebar = lay
                    .sidebar_rect
                    .map(|r| pt.x >= r.left && pt.x < r.right && pt.y >= r.top && pt.y < r.bottom)
                    .unwrap_or(false);
                if in_sidebar && lay.sidebar_scroll_max > 0 {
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
                let c = theme::colors(app.theme);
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
                app.refresh_panel_ui();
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
                let res = UPDATE_RESULT.lock().ok().and_then(|mut s| s.take());
                if let Some(outcome) = res {
                    match outcome {
                        crate::updater::UpdateOutcome::UpToDate(v) => {
                            let msg = format!(
                                "{} ({v})",
                                app.tr("Sudah versi terbaru", "Up to date")
                            );
                            app.update_note = Some(msg.clone());
                            app.toast(msg);
                        }
                        crate::updater::UpdateOutcome::Available {
                            tag,
                            setup_url,
                            sha256_url,
                        } => {
                            let msg = format!(
                                "{} {tag}",
                                app.tr("Pembaruan tersedia:", "Update available:")
                            );
                            app.update_available = Some((tag, setup_url, sha256_url));
                            app.update_note = Some(msg.clone());
                            app.toast(msg);
                        }
                        crate::updater::UpdateOutcome::Error(e) => {
                            app.update_note = Some(e.clone());
                            app.toast(e);
                        }
                    }
                }
                app.invalidate();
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
                    app.invalidate();
                }
                LRESULT(0)
            }
            WM_TIMER => {
                if wparam.0 == TOOLTIP_TIMER_ID {
                    let _ = KillTimer(Some(hwnd), TOOLTIP_TIMER_ID);
                    if !app.ruang_menu_open && app.suggestions.is_empty() {
                        if let (Some(text), Some(anchor)) =
                            (ui::tooltip_text(app, app.hover), ui::hit_rect(app, app.hover))
                        {
                            app.tooltip = Some((text, anchor));
                            app.sync_popup();
                        }
                    }
                } else if wparam.0 == ZEN_TIMER_ID {
                    app.on_zen_timer();
                } else {
                    app.on_timer();
                }
                LRESULT(0)
            }
            WM_COPYDATA => {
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
                let _ = KillTimer(Some(hwnd), TIMER_ID);
                let _ = KillTimer(Some(hwnd), TOOLTIP_TIMER_ID);
                let _ = KillTimer(Some(hwnd), ZEN_TIMER_ID);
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
                webview::deny_all_pending_permissions();
                webview::complete_all_pending_popups();
                if let Some(view) = app.pantau_view.take() {
                    view.close();
                }
                app.close_ai_view();
                app.close_panel_view();
                // Tutup semua controller sebelum jendela hilang.
                for tab in app.tabs.drain(..) {
                    if let Some(view) = tab.view {
                        view.close();
                    }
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
            lpszClassName: w!("LaunaraMainWindow"),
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
        // Kelas jendela overlay sidebar peek transparan + blur (mode FullScreen).
        let peek_class = WNDCLASSW {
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

        let raw_args: Vec<String> = std::env::args().collect();
        let is_private = raw_args.iter().any(|a| a == "--private");
        let startup_urls = parse_startup_urls(&raw_args);
        let mut instance_mutex: Option<HANDLE> = None;
        if !is_private {
            if let Ok(mtx) = CreateMutexW(None, false, w!("Local\\LaunaraSingleInstance")) {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    if let Ok(existing) =
                        FindWindowW(w!("LaunaraMainWindow"), PCWSTR::null())
                    {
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
            w!("LaunaraMainWindow"),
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
        // Placeholder address pill: "Tujuan" saat EDIT kosong.
        SendMessageW(
            edit,
            EM_SETCUEBANNER,
            Some(WPARAM(1)),
            Some(LPARAM(w!("Tujuan").0 as isize)),
        );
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
        let theme_index = cfg.theme;
        // First-run hanya bila config.txt belum ada sama sekali (tidak di mode Privat).
        let firstrun =
            !is_private && settings::is_first_run(config_path().map(|p| p.exists()).unwrap_or(true));
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);

        let data_full = if is_private {
            let mut d = store::Data::default();
            d.ruangs = vec![store::Ruang {
                id: 1,
                name: "Privat".to_string(),
            }];
            d.active_ruang = 1;
            d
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
                next_tab_id: data_full.next_tab_id,
                next_ruang_id: data_full.next_ruang_id.max(pribadi.id + 1),
                next_kapsul_id: data_full.next_kapsul_id,
                next_klaim_id: data_full.next_klaim_id,
                next_pantau_id: data_full.next_pantau_id,
                next_prompt_id: data_full.next_prompt_id,
            };
            (fresh, Some(data_full))
        };
        let app = Box::new(App {
            hwnd,
            popup,
            popup_shown: false,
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
            ext_popup_hwnd: None,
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
            block_autoplay: cfg.block_autoplay,
            language: cfg.language,
            settings_open: false,
            sidebar_open: true,
            zen_mode: false,
            zen_peek: false,
            zen_edge_ticks: 0,
            zen_leave_ticks: 0,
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
            browser_fullscreen: false,
            pre_fs_state: None,
            sidebar_scroll: 0,
            tab_drag: None,
            edit_brush: CreateSolidBrush(colorref(theme::colors(theme_index).field)),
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
                burn: false,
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
        app.invalidate();
        let _ = PostMessageW(Some(hwnd), WM_LAZY_INIT, WPARAM(0), LPARAM(0));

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

/// Ctrl+T/W/L/R, Alt+panah, dan fokus keyboard chrome
/// (F6/Tab berputar, Enter/Space mengaktifkan, Esc menutup
/// permukaan). Mengembalikan true bila ditangani.
fn handle_shortcut(app: &mut App, vk: usize) -> bool {
    unsafe {
        let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
        let shift = GetKeyState(0x10) < 0; // VK_SHIFT
        let alt = GetKeyState(VK_LMENU.0 as i32) < 0;
        let focus = GetFocus();
        // Esc menutup fullscreen browser / Pengaturan / fokus chrome.
        if vk == VK_ESCAPE.0 as usize && app.browser_fullscreen {
            app.browser_fullscreen = false;
            app.apply_fullscreen_window();
            return true;
        }
        if vk == VK_ESCAPE.0 as usize && focus == app.hwnd {
            if app.settings_open {
                app.settings_open = false;
                app.layout_children();
                app.invalidate();
                return true;
            }
            if app.focus_hit != Hit::None {
                app.focus_hit = Hit::None;
                app.invalidate();
                return true;
            }
            return false;
        }
        // F6 (0x75) atau Tab dari chrome/address: putar fokus.
        if !ctrl
            && !alt
            && ((vk == 0x75 && focus != app.edit_multi && focus != app.popup)
                || (vk == 0x09 && (focus == app.hwnd || focus == app.edit)))
        {
            let order = ui::focus_order(app);
            if order.is_empty() {
                return false;
            }
            let pos = order.iter().position(|h| *h == app.focus_hit);
            let next = match pos {
                Some(i) if shift => (i + order.len() - 1) % order.len(),
                Some(i) => (i + 1) % order.len(),
                None if shift => order.len() - 1,
                None => 0,
            };
            app.focus_hit = order[next];
            let _ = SetFocus(Some(app.hwnd));
            app.invalidate();
            return true;
        }
        // Enter/Space mengaktifkan elemen fokus chrome.
        if (vk == VK_RETURN.0 as usize || vk == 0x20)
            && focus == app.hwnd
            && app.focus_hit != Hit::None
        {
            let hit = app.focus_hit;
            app.on_click(hit);
            app.invalidate();
            return true;
        }
        dispatch_browser_shortcut(app, ctrl, shift, alt, vk as u16)
    }
}

/// Tangani pintasan keyboard tingkat browser yang diteruskan dari dalam WebView2.
fn handle_accelerator(app: &mut App, vk: usize, mods: isize) {
    let ctrl = (mods & webview::ACCEL_CTRL) != 0;
    let shift = (mods & webview::ACCEL_SHIFT) != 0;
    let alt = (mods & webview::ACCEL_ALT) != 0;
    if !ctrl && !alt && vk as u16 == 0x75 {
        // F6 dari dalam halaman web: pindahkan fokus ke address bar chrome.
        unsafe {
            let _ = SetFocus(Some(app.edit));
            SendMessageW(app.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
        return;
    }
    let _ = dispatch_browser_shortcut(app, ctrl, shift, alt, vk as u16);
}

fn dispatch_browser_shortcut(app: &mut App, ctrl: bool, shift: bool, alt: bool, vk: u16) -> bool {
    unsafe {
        match (ctrl, alt, vk) {
            (false, false, 0x74) => {
                // F5: muat ulang tab aktif.
                if let Some(v) = app.active_view() {
                    v.reload();
                }
                true
            }
            (false, false, 0x7A) => {
                // F11: toggle fullscreen browser.
                app.browser_fullscreen = !app.browser_fullscreen;
                app.apply_fullscreen_window();
                true
            }
            (true, false, 0x09) => {
                // Ctrl+Tab / Ctrl+Shift+Tab: putar tab di Ruang aktif.
                let vis = app.visible_tabs();
                if vis.len() > 1 {
                    let pos = vis.iter().position(|&i| i == app.active).unwrap_or(0);
                    let next = if shift {
                        (pos + vis.len() - 1) % vis.len()
                    } else {
                        (pos + 1) % vis.len()
                    };
                    app.switch_tab(vis[next]);
                }
                true
            }
            (true, false, 0x21) => {
                // Ctrl+PgUp: tab sebelumnya.
                let vis = app.visible_tabs();
                if vis.len() > 1 {
                    let pos = vis.iter().position(|&i| i == app.active).unwrap_or(0);
                    let next = (pos + vis.len() - 1) % vis.len();
                    app.switch_tab(vis[next]);
                }
                true
            }
            (true, false, 0x22) => {
                // Ctrl+PgDn: tab berikutnya.
                let vis = app.visible_tabs();
                if vis.len() > 1 {
                    let pos = vis.iter().position(|&i| i == app.active).unwrap_or(0);
                    let next = (pos + 1) % vis.len();
                    app.switch_tab(vis[next]);
                }
                true
            }
            (true, false, 0x31..=0x39) => {
                // Ctrl+1..8 lompat ke tab ke-N; Ctrl+9 lompat ke tab terakhir.
                let vis = app.visible_tabs();
                if !vis.is_empty() {
                    let idx = if vk == 0x39 {
                        vis.len() - 1
                    } else {
                        ((vk - 0x31) as usize).min(vis.len() - 1)
                    };
                    app.switch_tab(vis[idx]);
                }
                true
            }
            (true, false, 0x50) => {
                // Ctrl+P: dialog cetak bawaan browser.
                if let Some(v) = app.active_view() {
                    v.show_print_ui();
                }
                true
            }
            (true, false, 0x4B) if !shift => {
                // Ctrl+K: fokus address bar.
                if app.zen_mode {
                    app.set_zen_mode(false);
                }
                let _ = SetFocus(Some(app.edit));
                SendMessageW(app.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
                true
            }
            (false, true, 0x44) => {
                // Alt+D: fokus address bar.
                if app.zen_mode {
                    app.set_zen_mode(false);
                }
                let _ = SetFocus(Some(app.edit));
                SendMessageW(app.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
                true
            }
            (false, true, 0x52) => {
                // Alt+R: toggle Reader Mode (bebas distraksi).
                if let Some(v) = app.active_view() {
                    v.run_script_fire_and_forget(webview::READER_MODE_JS);
                }
                true
            }
            (false, true, 0x50) => {
                // Alt+P: toggle Picture-in-Picture video.
                if let Some(v) = app.active_view() {
                    v.run_script_fire_and_forget(webview::PIP_TOGGLE_JS);
                }
                true
            }
            (true, false, 0x47) if shift => {
                // Ctrl+Shift+G: putar warna Tab Group (0..=5).
                if let Some(t) = app.tabs.get_mut(app.active) {
                    t.group_color = (t.group_color + 1) % 6;
                    app.dirty = true;
                    app.invalidate_chrome();
                }
                true
            }
            (true, false, 0x55) if shift => {
                // Ctrl+Shift+U: buka Burn Tab sementara.
                app.new_burn_tab();
                true
            }
            (true, false, 0x45) if shift => {
                // Ctrl+Shift+E: buka/tutup panel Ekstensi.
                if app.panel_open && app.panel_tab == PanelTab::Ekstensi {
                    app.panel_open = false;
                    app.layout_children();
                    app.invalidate();
                } else {
                    app.show_panel(PanelTab::Ekstensi);
                }
                true
            }
            (true, _, 0x54) if shift => {
                // Ctrl+Shift+T: buka kembali tab tertutup terakhir.
                app.reopen_closed_tab();
                true
            }
            (true, _, 0x54) => {
                // Ctrl+T
                app.refresh_edit_font();
                let home = app.home_url();
                app.new_tab(&home, Origin::Manual, 0);
                true
            }
            (true, _, 0xBB | 0x6B) => {
                // Ctrl++ / Ctrl+Numpad+
                app.adjust_zoom(1);
                true
            }
            (true, _, 0xBD | 0x6D) => {
                // Ctrl+- / Ctrl+Numpad-
                app.adjust_zoom(-1);
                true
            }
            (true, _, 0x30 | 0x60) => {
                // Ctrl+0 / Ctrl+Numpad0
                app.adjust_zoom(0);
                true
            }
            (true, _, 0xBC) => {
                // Ctrl+, : panel Pengaturan.
                app.settings_open = !app.settings_open;
                app.ruang_menu_open = false;
                app.layout_children();
                app.invalidate();
                true
            }
            (true, _, 0x4B) if shift => {
                // Ctrl+Shift+K: kapsul bukti dari teks terpilih.
                app.buat_kapsul();
                true
            }
            (true, _, 0x42) if shift => {
                // Ctrl+Shift+B: toggle mode FullScreen (sembunyikan penuh rel kiri 46px + sidebar).
                let next = !app.zen_mode;
                app.set_zen_mode(next);
                true
            }
            (true, _, 0x42) => {
                // Ctrl+B: buka/tutup sidebar kiri (keluar FullScreen bila sedang aktif).
                if app.zen_mode {
                    app.sidebar_open = true;
                    app.set_zen_mode(false);
                } else {
                    app.sidebar_open = !app.sidebar_open;
                    app.ruang_menu_open = false;
                    app.layout_children();
                    app.invalidate();
                }
                true
            }
            (true, _, 0x44) => {
                // Ctrl+D: bookmark halaman tab aktif.
                app.add_current_bookmark();
                true
            }
            (true, _, 0x46) => {
                // Ctrl+F: cari di halaman.
                app.open_find();
                true
            }
            (true, _, 0x4A) => {
                // Ctrl+J: panel samping buka/tutup
                app.toggle_panel();
                true
            }
            (true, _, 0x41) if shift => {
                // Ctrl+Shift+A: Panel AI
                if app.panel_open && app.panel_tab == PanelTab::Ai {
                    app.hide_panel();
                } else {
                    app.show_panel(PanelTab::Ai);
                }
                true
            }
            (true, _, 0x4E) if shift => {
                // Ctrl+Shift+N: Jendela Privat (InPrivate) baru
                app.launch_private_window();
                true
            }
            (true, _, 0x57) => {
                // Ctrl+W
                app.close_tab(app.active);
                true
            }
            (true, _, 0x4C) => {
                // Ctrl+L: fokus address bar dan pilih semua teks (keluar FullScreen bila aktif).
                if app.zen_mode {
                    app.set_zen_mode(false);
                }
                let _ = SetFocus(Some(app.edit));
                SendMessageW(app.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
                true
            }
            (true, _, 0x52) => {
                // Ctrl+R
                if let Some(v) = app.active_view() {
                    v.reload();
                }
                true
            }
            (_, true, v) if v == VK_LEFT.0 => {
                if let Some(view) = app.active_view() {
                    view.go_back();
                }
                true
            }
            (_, true, v) if v == VK_RIGHT.0 => {
                if let Some(view) = app.active_view() {
                    view.go_forward();
                }
                true
            }
            _ => false,
        }
    }
}

/// Langkah zoom standar browser (50% - 300%).
const ZOOM_STEPS: &[f64] = &[
    0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0,
];

pub fn next_zoom(current: f64, dir: i32) -> f64 {
    if dir == 0 {
        return 1.0;
    }
    if dir > 0 {
        for &step in ZOOM_STEPS {
            if step > current + 0.005 {
                return step;
            }
        }
        *ZOOM_STEPS.last().unwrap()
    } else {
        for &step in ZOOM_STEPS.iter().rev() {
            if step < current - 0.005 {
                return step;
            }
        }
        ZOOM_STEPS[0]
    }
}

/// Wndproc jendela popup OAuth (mempertahankan `window.opener`).
extern "system" fn oauth_popup_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_SIZE => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut webview::PopupView;
                if !ptr.is_null() {
                    let mut rc = RECT::default();
                    let _ = GetClientRect(hwnd, &mut rc);
                    (*ptr).set_bounds(rc);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut webview::PopupView;
                if !ptr.is_null() {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    let view = Box::from_raw(ptr);
                    view.close();
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// Filter saran autocomplete address bar dari bookmark + riwayat global.
/// Bookmark diprioritaskan di atas riwayat; duplikat URL dibuang.
pub fn address_suggestions(
    query: &str,
    bookmarks: &[Bookmark],
    history: &[HistEntry],
    limit: usize,
) -> Vec<Suggestion> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() || limit == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for b in bookmarks {
        if out.len() >= limit {
            break;
        }
        if (b.url.to_ascii_lowercase().contains(&q) || b.title.to_ascii_lowercase().contains(&q))
            && !out.iter().any(|s: &Suggestion| s.url == b.url)
        {
            out.push(Suggestion {
                title: if b.title.is_empty() {
                    b.url.clone()
                } else {
                    b.title.clone()
                },
                url: b.url.clone(),
                is_bookmark: true,
            });
        }
    }
    for h in history.iter().rev() {
        if out.len() >= limit {
            break;
        }
        if (h.url.to_ascii_lowercase().contains(&q) || h.title.to_ascii_lowercase().contains(&q))
            && !out.iter().any(|s: &Suggestion| s.url == h.url)
        {
            out.push(Suggestion {
                title: if h.title.is_empty() {
                    h.url.clone()
                } else {
                    h.title.clone()
                },
                url: h.url.clone(),
                is_bookmark: false,
            });
        }
    }
    out
}

/// Bungkus kata tunggal (tanpa skema, spasi, atau titik) menjadi `https://www.<kata>.com`
/// untuk pintasan `Ctrl+Enter` di address bar.
pub fn expand_ctrl_enter_url(input: &str) -> Option<String> {
    let s = input.trim();
    if s.is_empty()
        || s.contains(char::is_whitespace)
        || s.contains("://")
        || s.contains('.')
        || s.contains('/')
        || s.contains(':')
    {
        return None;
    }
    Some(format!("https://www.{s}.com"))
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
    fn favicon_host_normalization() {
        assert_eq!(favicon_host_key("https://www.GitHub.com/Lau-Studio"), "github.com");
        assert_eq!(favicon_host_key("http://localhost:8080/app"), "localhost");
        assert_eq!(favicon_host_key("https://docs.rs/windows"), "docs.rs");
    }
}
