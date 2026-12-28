//! Tata letak, hit testing, dan gambar chrome Launara (v0.7).
//!
//! Chrome empat baris mengikuti prototipe Space
//! `prototipe-ui-launara`: (1) logo Roda Orbit + wordmark, chip
//! Ruang, tombol Tema/Pengaturan, lalu minimize/maximize/close
//! gambar sendiri karena jendela frameless; (2) tab kapsul radius
//! 9 (pasif transparan tanpa pemisah, aktif garis bawah gradien
//! 2px) + tombol + bulat; (3) navigasi bulat ghost, address pill
//! radius 999 berisi ikon kunci, EDIT native, chip Tujuan tab
//! bila ada, dan bintang bookmark, lalu tombol Buat Kapsul pill
//! gradien, Pantau dengan badge, Izin situs, meter RAM Mode
//! Hemat, tombol Tidurkan, dan tombol panel; (4) bookmark kecil
//! dengan garis bawah 1px, bisa disembunyikan di Pengaturan.
//!
//! Permukaan datar opak garis 1px; gradien/alpha hanya aksen
//! kecil (garis tab aktif, tombol utama, meter RAM, swatch/
//! banner/miniatur tema, badge, bayangan popover, hover). Panel
//! samping 346px datar dengan tab teks garis bawah 2px dan isi
//! daftar baris 1px, bukan kartu. Menu Ruang adalah popover
//! jendela popup sendiri (airspace WebView2); Pengaturan dan
//! first-run memperluas chrome seperti v0.6 karena EDIT native
//! di dalamnya adalah anak jendela utama.
//!
//! Semua gambar lewat `render::Painter` (Direct2D/DirectWrite);
//! modul ini tidak lagi memakai GDI.

use windows::Win32::Foundation::RECT;

use crate::app::{App, EditMode, PanelTab};
use crate::hemat::{self, TabState};
use crate::render::{Align, Icon, Painter, Weight};
use crate::settings::{self, AiService, SearchEngine};
use crate::theme::{self, Colors, THEMES};

/// Tinggi header drag & lebar rel/sidebar kiri gaya Linear/Arc (Opsi B: 0 baris atas).
pub const TOPBAR_H: i32 = 34;
pub const RAIL_W: i32 = 46;
pub const SIDEBAR_W: i32 = 248;
/// Lebar panel samping kanan (logis), tinggi baris dan kepalanya.
pub const PANEL_W: i32 = 346;
#[allow(dead_code)]
pub const PANEL_ROW_H: i32 = 44;
#[allow(dead_code)]
pub const PANEL_HEADER_H: i32 = 24;
/// Batas gulir Pengaturan (logis) sebagai pagar pengaman; batas
/// sebenarnya dihitung dari tinggi isi di `layout`.
pub const SETTINGS_SCROLL_MAKS: i32 = 1600;

/// Elemen yang bisa diklik.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hit {
    None,
    ToggleSidebar,
    RailPanel(usize),
    Tab(usize),
    CloseTab(usize),
    MuteTab(usize),
    NewTab,
    Back,
    Forward,
    Reload,
    Home,
    ThemeButton,
    Bookmark(usize),
    BookmarkDelete(usize),
    BookmarkStar,
    ThemeCard(usize),
    SleepOthers,
    Meter,
    HematToggle,
    IdleChoice(usize),
    RuangButton,
    RuangItem(usize),
    RuangNew,
    RuangRename(usize),
    RuangDelete(usize),
    RuangMenu,
    PanelButton,
    ExtButton,
    PinnedExt(usize),
    PantauButton,
    #[allow(dead_code)]
    PanelEntry(usize),
    #[allow(dead_code)]
    PanelEntryDelete(usize),
    #[allow(dead_code)]
    PanelTab(usize),
    KapsulButton,
    OpenIzinPanel,
    AiServiceChoice(usize),
    AiCustomUrl,
    OpenAiPanel,
    AiByokNote,
    Panel,
    PanelClose,
    PanelAiSend,
    PanelAiPrompt,
    PanelAiService,
    PanelScrollbar,
    SettingsButton,
    SettingsPanel,
    SettingsTab(usize),
    SettingsClose,
    SettingsScrollbar,
    ToggleBookmarks,
    ToggleMeter,
    ForceDarkToggle,
    SearchEngine(usize),
    StartupRestore(bool),
    DiscardChoice(usize),
    MemLimitChoice(usize),
    RamCacheToggle,
    NoGpuToggle,
    AwakeAdd,
    AwakeDelete(usize),
    ForceHttpsToggle,
    StripTrackersToggle,
    BlockTrackersToggle,
    DohToggle,
    PasswordAutosaveToggle,
    BlockAutoplayToggle,
    ClearOnExitToggle,
    AdblockAllowDelete(usize),
    ClearData,
    OpenDataFolder,
    LanguageChoice(bool),
    FirstrunHemat,
    FirstrunStart,
    Firstrun,
    Minimize,
    Maximize,
    CloseWindow,
    FindPrev,
    FindNext,
    FindClose,
    Suggestion(usize),
    ImportBookmarksEdgeChrome,
    ImportBookmarksHtml,
    ExportBookmarksHtml,
    ImportPasswordsCsv,
    DownloadAskToggle,
    DownloadDirChoose,
    CheckUpdates,
    ExportMarkdown,
    OpenPrivateWindow,
    ToggleFullScreen,
    ShortcutRow(usize),
    ZoomChoice(usize),
}

/// Geometri chrome untuk lebar jendela dan keadaan saat ini.
/// Semua rect piksel fisik koordinat klien jendela utama, kecuali
/// `ruang_menu`/`ruang_items`/`ruang_new` yang koordinat lokal
/// jendela popover menu Ruang.
pub struct Layout {
    /// Lebar rel + sidebar kiri (posisi x mulai WebView2 & baris atas).
    pub left_w: i32,
    /// Batas kanan WebView2 (jendela dikurangi panel samping kanan).
    pub content_w: i32,
    pub rail_rect: RECT,
    pub sidebar_rect: Option<RECT>,
    pub toggle_sidebar: RECT,
    pub fullscreen_button: RECT,
    /// Tombol ikon mode di rel kiri (index ke PanelTab::ALL, rect).
    pub rail_panels: Vec<(usize, RECT)>,
    pub sidebar_header: Option<RECT>,
    pub sidebar_scroll_rect: Option<RECT>,
    pub sidebar_scroll_max: i32,
    pub sidebar_fav_header: Option<RECT>,
    pub sidebar_tabs_header: Option<RECT>,
    pub sidebar_ruang_header: Option<RECT>,
    pub sidebar_ruang_add: Option<RECT>,
    pub sidebar_ruang_input: Option<RECT>,
    pub logo: RECT,
    /// Pil Ruang vertikal di sidebar kiri (id ruang, rect).
    pub ruang_pills: Vec<(usize, RECT)>,
    /// Tombol '+' / kelola Ruang di header sidebar (membuka popover).
    pub ruang_button: RECT,
    pub theme_button: RECT,
    pub settings_button: RECT,
    pub minimize: RECT,
    pub maximize: RECT,
    pub close_window: RECT,
    /// (indeks runtime, rect) tab ruang aktif yang tampil.
    pub tabs: Vec<(usize, RECT)>,
    pub new_tab: RECT,
    pub back: RECT,
    pub forward: RECT,
    pub reload: RECT,
    pub home: RECT,
    pub address: RECT,
    pub bookmark_star: RECT,
    /// Chip Tujuan tab aktif di dalam address pill, bila ada.
    pub purpose_chip: Option<RECT>,
    pub kapsul_button: RECT,
    pub pantau_button: RECT,
    pub izin_button: RECT,
    pub meter: RECT,
    pub sleep_button: RECT,
    pub panel_button: RECT,
    pub ext_button: RECT,
    pub pinned_exts: Vec<(String, String, RECT)>,
    pub bookmarks: Vec<RECT>,
    pub panel: Option<RECT>,
    pub panel_web_rect: Option<RECT>,
    pub panel_close: Option<RECT>,
    pub panel_ai_send: Option<RECT>,
    pub panel_ai_prompt: Option<RECT>,
    pub panel_ai_service: Option<RECT>,
    pub panel_tabs: Vec<RECT>,
    pub panel_entries: Vec<RECT>,
    pub panel_scrollbar: Option<(RECT, RECT)>,
    /// Batas gulir panel dalam piksel logis.
    pub panel_scroll_max: i32,
    pub purpose_rect: Option<RECT>,
    pub ruang_menu: Option<RECT>,
    /// (id ruang, rect baris, rect tombol hapus) lokal popover.
    pub ruang_items: Vec<(usize, RECT, RECT)>,
    pub ruang_new: Option<RECT>,
    pub settings_panel: Option<RECT>,
    pub settings_sidebar: Option<RECT>,
    pub settings_sidebar_hits: Vec<(Hit, RECT)>,
    pub settings_cards: Vec<RECT>,
    pub settings_banner: Option<RECT>,
    /// (hit, rect) baris/chip Pengaturan yang terlihat.
    pub settings_hits: Vec<(Hit, RECT)>,
    /// (judul bagian, rect) kepala bagian Pengaturan.
    pub settings_headers: Vec<(String, RECT)>,
    pub settings_scrollbar: Option<(RECT, RECT)>,
    pub settings_scroll_max: i32,
    pub awake_input: Option<RECT>,
    /// Rect isian URL kustom AI di Pengaturan.
    pub ai_input: Option<RECT>,
    /// Area WebView Panel AI di bawah baris kontrol panel.
    pub ai_rect: Option<RECT>,
    /// Area EDIT multiline di bawah baris Simpan/Batal panel.
    pub multi_rect: Option<RECT>,
    pub firstrun_card: Option<RECT>,
    pub firstrun_hits: Vec<(Hit, RECT)>,
    pub find_bar: Option<RECT>,
    pub find_input: Option<RECT>,
    pub find_prev: Option<RECT>,
    pub find_next: Option<RECT>,
    pub find_close: Option<RECT>,
    pub suggest_menu: Option<RECT>,
    pub suggest_items: Vec<(usize, RECT)>,
    pub chrome_h: i32,
}

fn rect(l: i32, t: i32, r: i32, b: i32) -> RECT {
    RECT {
        left: l,
        top: t,
        right: r,
        bottom: b,
    }
}

fn contains(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn center(r: &RECT) -> (i32, i32) {
    ((r.left + r.right) / 2, (r.top + r.bottom) / 2)
}

/// Lebar chip Tujuan (fisik) untuk tab aktif; 0 bila tab tidak
/// punya tujuan atau EDIT sedang dipakai mode lain.
#[allow(dead_code)]
pub fn purpose_chip_w(app: &App) -> i32 {
    if app.edit_mode != EditMode::Address {
        return 0;
    }
    let Some(tab) = app.tabs.get(app.active) else {
        return 0;
    };
    let chars = tab.purpose.chars().count();
    if chars == 0 {
        return 0;
    }
    app.scale(30 + (chars.min(24) as i32) * 6)
        .min(app.scale(190))
}

/// Lebar tiap tab panel samping (fisik) mengikuti panjang label;
/// totalnya bisa melebihi panel pada bahasa Inggris, stripnya
/// digulir horizontal.
pub fn panel_tab_widths(app: &App) -> Vec<i32> {
    PanelTab::ALL
        .iter()
        .map(|t| app.scale(16 + t.label(app.language.is_en()).chars().count() as i32 * 6))
        .collect()
}

/// Batas gulir strip tab panel (fisik).
pub fn panel_tabs_scroll_max(app: &App) -> i32 {
    let widths = panel_tab_widths(app);
    let total: i32 = widths.iter().sum::<i32>() + app.scale(2) * (widths.len() as i32 - 1);
    let panel_w = app
        .scale(PANEL_W)
        .min((app.client_w / 2).max(app.scale(220)));
    (total + app.scale(16) - panel_w).max(0)
}

/// Hitung tata letak jendela utama. Saat FullScreen (`zen_mode`), `left_w` selalu 0
/// sehingga halaman WebView2 tidak pernah bergeser walau sidebar peek melayang di atasnya.
pub fn layout(app: &App) -> Layout {
    layout_inner(app, false)
}

/// Hitung tata letak khusus jendela overlay sidebar peek transparan di mode FullScreen.
pub fn layout_peek(app: &App) -> Layout {
    layout_inner(app, true)
}

fn layout_inner(app: &App, force_peek: bool) -> Layout {
    let s = |v: i32| app.scale(v);
    let full_w = app.client_w.max(s(420));
    let full_h = app.client_h.max(s(260));

    // --- Rel ikon paling kiri (46px) + sidebar kiri gaya Linear/Arc (248px) ---
    let zen_hidden = !force_peek && app.zen_mode && !app.settings_open && !app.firstrun_open;
    let rail_w = if zen_hidden { 0 } else { s(RAIL_W) };
    let side_w = if (force_peek || app.sidebar_open) && !app.settings_open && !zen_hidden {
        s(SIDEBAR_W).min((full_w / 3).max(s(210)))
    } else {
        0
    };
    let left_w = rail_w + side_w;
    let rail_rect = rect(0, 0, rail_w, full_h);
    let sidebar_rect = if side_w > 0 {
        Some(rect(rail_w, 0, left_w, full_h))
    } else {
        None
    };

    let panel_w = if app.panel_open && !app.settings_open {
        s(PANEL_W).min(((full_w - left_w) / 2).max(s(220)))
    } else {
        0
    };
    let content_w = (full_w - panel_w).max(left_w + s(240));
    let top_h = if zen_hidden { 0 } else { s(TOPBAR_H) };

    // --- Isi Rel Ikon Kiri (0..rail_w) ---
    let rail_cx = rail_w / 2;
    let logo = rect(rail_cx - s(11), s(7), rail_cx + s(11), s(29));
    let rbtn = s(32);
    let rx0 = rail_cx - rbtn / 2;
    let toggle_sidebar = rect(rx0, s(44), rx0 + rbtn, s(44) + rbtn);
    let fullscreen_button = rect(rx0, s(82), rx0 + rbtn, s(82) + rbtn);
    // 5 mode utama di rel kiri: AI(0), Catatan/Kapsul(3), Jejak(2), Pantau(5), Unduhan(7).
    // Izin tidak jadi ikon permanen — muncul otomatis saat situs minta izin
    // atau lewat Pengaturan -> Privasi & Izin.
    let mut rail_panels = Vec::new();
    if !zen_hidden {
        for (pos, tab_idx) in [0usize, 3, 2, 5, 7].iter().enumerate() {
            let ry = s(124) + pos as i32 * s(38);
            rail_panels.push((*tab_idx, rect(rx0, ry, rx0 + rbtn, ry + rbtn)));
        }
    }
    // Bawah rel: Pengaturan, Tema, Tidurkan tab lain
    let settings_button = rect(rx0, full_h - s(10) - rbtn, rx0 + rbtn, full_h - s(10));
    let theme_button = rect(
        rx0,
        settings_button.top - s(6) - rbtn,
        rx0 + rbtn,
        settings_button.top - s(6),
    );
    let sleep_button = rect(
        rx0,
        theme_button.top - s(6) - rbtn,
        rx0 + rbtn,
        theme_button.top - s(6),
    );

    let mut tabs = Vec::new();
    let mut bookmarks = Vec::new();
    let mut ruang_pills = Vec::new();
    let mut sidebar_header = None;
    let mut sidebar_scroll_rect = None;
    let mut sidebar_scroll_max = 0;
    let mut sidebar_fav_header = None;
    let mut sidebar_tabs_header = None;
    let mut sidebar_ruang_header = None;
    let mut sidebar_ruang_add = None;
    let mut sidebar_ruang_input = None;
    let pantau_button = rect(0, 0, 0, 0);
    let izin_button = rect(0, 0, 0, 0);

    // Opsi B: saat sidebar terbuka, SEMUA navigasi, address bar,
    // tombol jendela, tab, bookmark, Ruang & RAM masuk sidebar kiri
    // -> chrome_h = 0 (WebView2 penuh 100% dari tepi paling atas!).
    // Saat sidebar ditutup / Pengaturan terbuka, tampil strip tipis 34px di atas.
    let (
        ruang_button,
        new_tab,
        back,
        forward,
        reload,
        home,
        address,
        bookmark_star,
        purpose_chip,
        kapsul_button,
        meter,
        panel_button,
        ext_button,
        pinned_exts,
        minimize,
        maximize,
        close_window,
        mut chrome_h,
    ) = if let Some(sb) = sidebar_rect {
        sidebar_header = Some(rect(sb.left, 0, sb.right, top_h));
        // Baris 1 sidebar (y=0..34): Ruang aktif di kiri + tombol jendela (— □ ×) di kanan
        let cw = s(28);
        let close_window = rect(sb.right - cw, 0, sb.right, top_h);
        let maximize = rect(close_window.left - cw, 0, close_window.left, top_h);
        let minimize = rect(maximize.left - cw, 0, maximize.left, top_h);
        let rb = rect(minimize.left - s(24), s(5), minimize.left - s(2), s(29));

        // Baris 2 sidebar (y=38..64): < > ↻ ⌂ | [Kapsul] [Jejak] [+]
        let nav_y = top_h + s(4);
        let nb = s(26);
        let back = rect(sb.left + s(8), nav_y, sb.left + s(8) + nb, nav_y + nb);
        let forward = rect(back.right + s(2), nav_y, back.right + s(2) + nb, nav_y + nb);
        let reload = rect(
            forward.right + s(2),
            nav_y,
            forward.right + s(2) + nb,
            nav_y + nb,
        );
        let home = rect(
            reload.right + s(2),
            nav_y,
            reload.right + s(2) + nb,
            nav_y + nb,
        );
        let nt = rect(sb.right - s(8) - nb, nav_y, sb.right - s(8), nav_y + nb);
        let panel_button = rect(nt.left - s(4) - nb, nav_y, nt.left - s(4), nav_y + nb);
        let kapsul_button = rect(
            panel_button.left - s(4) - nb,
            nav_y,
            panel_button.left - s(4),
            nav_y + nb,
        );
        // Saat sidebar terbuka, ikon Ekstensi ditaruh rapi di rel kiri tepat di bawah Unduhan,
        // diikuti ikon ekstensi yang di-pin (maks 4, berhenti sebelum tombol tidur).
        let mut pinned_exts = Vec::new();
        let ext_button = if !zen_hidden {
            let ry = s(124) + 5 * s(38);
            let eb = rect(rx0, ry, rx0 + rbtn, ry + rbtn);
            let mut py = ry + s(38);
            for ext in app
                .extensions
                .iter()
                .filter(|e| e.enabled && e.pinned)
                .take(4)
            {
                if py + rbtn >= sleep_button.top - s(8) {
                    break;
                }
                pinned_exts.push((
                    ext.id.clone(),
                    ext.name.clone(),
                    rect(rx0, py, rx0 + rbtn, py + rbtn),
                ));
                py += s(36);
            }
            eb
        } else {
            rect(0, 0, 0, 0)
        };

        // Baris 3 sidebar (y=70..100): Address Bar Pill (gaya Arc/Linear)
        let addr_y = nav_y + nb + s(6);
        let address = rect(sb.left + s(8), addr_y, sb.right - s(8), addr_y + s(30));
        let bookmark_star = rect(
            address.right - s(26),
            address.top + s(2),
            address.right - s(3),
            address.bottom - s(2),
        );
        let purpose_chip = None;

        // Footer bawah sidebar: meter RAM ringkas (y = full_h - 32..full_h - 6)
        let meter = rect(
            sb.left + s(8),
            full_h - s(32),
            sb.right - s(8),
            full_h - s(6),
        );

        // Bagian Ruang disematkan di atas meter RAM (dengan tombol '+' inline)
        let ruang_count = app.ruangs.len().min(5) as i32;
        let adding_ruang = app.edit_mode == EditMode::NewRuang && !app.ruang_menu_open;
        let ruang_section_h =
            s(28) + ruang_count * s(26) + if adding_ruang { s(32) } else { 0 } + s(10);
        let ruang_top = (meter.top - ruang_section_h).max(address.bottom + s(100));
        sidebar_ruang_header = Some(rect(
            sb.left + s(12),
            ruang_top + s(4),
            sb.right - s(34),
            ruang_top + s(22),
        ));
        sidebar_ruang_add = Some(rect(
            sb.right - s(30),
            ruang_top + s(2),
            sb.right - s(8),
            ruang_top + s(24),
        ));
        let mut ry = ruang_top + s(24);
        for r in app.ruangs.iter().take(5) {
            ruang_pills.push((r.id, rect(sb.left + s(8), ry, sb.right - s(8), ry + s(24))));
            ry += s(26);
        }
        if adding_ruang {
            sidebar_ruang_input =
                Some(rect(sb.left + s(8), ry + s(2), sb.right - s(8), ry + s(28)));
        }

        let scroll_top = address.bottom + s(6);
        let scroll_bottom = (ruang_top - s(4)).max(scroll_top + s(40));
        sidebar_scroll_rect = Some(rect(sb.left, scroll_top, sb.right, scroll_bottom));
        let scroll_view_h = (scroll_bottom - scroll_top).max(1);

        let content_top = scroll_top + s(4);
        let mut y = content_top;
        // Hitung tinggi total konten terlebih dahulu agar scroll ter-clamp.
        if app.show_bookmarks && !app.bookmarks.is_empty() {
            y += s(20) + app.bookmarks.len() as i32 * s(26) + s(6);
        }
        let vis_tabs = app.visible_tabs();
        y += s(20) + vis_tabs.len() as i32 * s(32) + s(6);
        let total_h = y - content_top;
        sidebar_scroll_max = (total_h - scroll_view_h).max(0);
        let scroll_off = app.sidebar_scroll.clamp(0, sidebar_scroll_max);

        let mut y = content_top - scroll_off;
        // Bagian Favorit (Bookmark vertikal) bila ada
        if app.show_bookmarks && !app.bookmarks.is_empty() {
            sidebar_fav_header = Some(rect(sb.left + s(12), y, sb.right - s(12), y + s(18)));
            y += s(20);
            for _ in &app.bookmarks {
                bookmarks.push(rect(sb.left + s(8), y, sb.right - s(8), y + s(24)));
                y += s(26);
            }
            y += s(6);
        }

        // Bagian Tab Terbuka (Vertical Tabs gaya Linear)
        sidebar_tabs_header = Some(rect(sb.left + s(12), y, sb.right - s(12), y + s(18)));
        y += s(20);
        for idx in vis_tabs {
            tabs.push((idx, rect(sb.left + s(8), y, sb.right - s(8), y + s(30))));
            y += s(32);
        }

        (
            rb,
            nt,
            back,
            forward,
            reload,
            home,
            address,
            bookmark_star,
            purpose_chip,
            kapsul_button,
            meter,
            panel_button,
            ext_button,
            pinned_exts,
            minimize,
            maximize,
            close_window,
            0,
        )
    } else {
        // Fallback strip tipis 34px saat sidebar ditutup atau di halaman Pengaturan
        let nt = rect(
            rx0,
            s(88) + 5 * s(38) + s(8),
            rx0 + rbtn,
            s(88) + 5 * s(38) + s(8) + rbtn,
        );
        let rb = rect(rx0, s(44), rx0 + rbtn, s(44) + rbtn);
        let btn = s(24);
        let by = s(5);
        let back = rect(left_w + s(8), by, left_w + s(8) + btn, by + btn);
        let forward = rect(back.right + s(2), by, back.right + s(2) + btn, by + btn);
        let reload = rect(
            forward.right + s(2),
            by,
            forward.right + s(2) + btn,
            by + btn,
        );
        let home = rect(reload.right + s(2), by, reload.right + s(2) + btn, by + btn);
        let close_window = rect(full_w - s(38), 0, full_w, top_h);
        let maximize = rect(close_window.left - s(38), 0, close_window.left, top_h);
        let minimize = rect(maximize.left - s(38), 0, maximize.left, top_h);
        let panel_button = rect(
            minimize.left - s(6) - btn,
            by,
            minimize.left - s(6),
            by + btn,
        );
        let kapsul_button = rect(
            panel_button.left - s(4) - btn,
            by,
            panel_button.left - s(4),
            by + btn,
        );
        let ext_button = rect(
            kapsul_button.left - s(4) - btn,
            by,
            kapsul_button.left - s(4),
            by + btn,
        );
        // Ekstensi yang di-pin tampil langsung di sebelah kiri ikon puzzle toolbar atas (maks 6).
        let mut pinned_exts = Vec::new();
        let mut left_edge = ext_button.left;
        for ext in app
            .extensions
            .iter()
            .filter(|e| e.enabled && e.pinned)
            .take(6)
        {
            let r = rect(left_edge - s(4) - btn, by, left_edge - s(4), by + btn);
            if r.left < home.right + s(130) {
                break;
            }
            left_edge = r.left;
            pinned_exts.push((ext.id.clone(), ext.name.clone(), r));
        }
        let meter = rect(0, 0, 0, 0);
        let address = rect(
            home.right + s(8),
            s(4),
            (left_edge - s(8)).max(home.right + s(110)),
            s(30),
        );
        let bookmark_star = rect(
            address.right - s(26),
            address.top + s(2),
            address.right - s(3),
            address.bottom - s(2),
        );
        let purpose_chip = None;
        (
            rb,
            nt,
            back,
            forward,
            reload,
            home,
            address,
            bookmark_star,
            purpose_chip,
            kapsul_button,
            meter,
            panel_button,
            ext_button,
            pinned_exts,
            minimize,
            maximize,
            close_window,
            top_h,
        )
    };

    // --- Popover menu Ruang: koordinat lokal jendela popup,
    // tidak memperluas chrome dan tidak menimpa WebView2 karena
    // jendelanya sendiri. ---
    let (ruang_menu, ruang_items, ruang_new) = if app.ruang_menu_open {
        let menu_w = s(340);
        let row_h = s(38);
        let pad = s(6);
        let menu_h = pad * 2 + row_h * (app.ruangs.len() as i32 + 1);
        let menu = rect(0, 0, menu_w, menu_h);
        let mut items = Vec::new();
        for (i, r) in app.ruangs.iter().enumerate() {
            let y = pad + i as i32 * row_h;
            let row = rect(pad, y, menu_w - pad, y + row_h - s(2));
            let del = rect(
                row.right - s(56),
                y + s(3),
                row.right - s(4),
                y + row_h - s(5),
            );
            items.push((r.id, row, del));
        }
        let ny = pad + app.ruangs.len() as i32 * row_h;
        let new_row = rect(pad, ny, menu_w - pad, ny + row_h - s(2));
        (Some(menu), items, Some(new_row))
    } else {
        (None, Vec::new(), None)
    };

    // --- Halaman Pengaturan penuh: sidebar kiri 220px +
    // isi kanan terpusat dan bisa digulir; WebView disembunyikan. ---
    let (
        settings_panel,
        settings_sidebar,
        settings_sidebar_hits,
        settings_cards,
        settings_banner,
        settings_hits,
        settings_headers,
        awake_input,
        ai_input,
        settings_scrollbar,
        settings_scroll_max,
    ) = if app.settings_open {
        let top = chrome_h;
        let bottom = app.client_h.max(top + s(260));
        let panel = rect(rail_w, top, full_w, bottom);
        let side_w_set = s(220).min(((full_w - rail_w) / 3).max(s(160)));
        let sidebar = rect(rail_w, top, rail_w + side_w_set, bottom);
        let mut side_hits = Vec::new();
        side_hits.push((
            Hit::SettingsClose,
            rect(
                sidebar.right - s(40),
                top + s(14),
                sidebar.right - s(12),
                top + s(42),
            ),
        ));
        for i in 0..6usize {
            let y = top + s(58) + i as i32 * s(38);
            side_hits.push((
                Hit::SettingsTab(i),
                rect(sidebar.left + s(12), y, sidebar.right - s(12), y + s(34)),
            ));
        }
        let body = rect(sidebar.right, top, full_w, bottom);
        let body_h = (body.bottom - body.top).max(1);
        let mut geo = settings_geometry(app, body, app.settings_scroll);
        let scroll_max = ((geo.content_h - body_h).max(0) as f32 / app.scale_f()).ceil() as i32;
        if app.settings_scroll > scroll_max {
            geo = settings_geometry(app, body, scroll_max);
        }
        let scrollbar = scrollbar_rects(
            body,
            geo.content_h,
            app.scale(app.settings_scroll.min(scroll_max)),
            s(6),
        );
        (
            Some(panel),
            Some(sidebar),
            side_hits,
            geo.cards,
            geo.banner,
            geo.hits,
            geo.headers,
            geo.awake_input,
            geo.ai_input,
            scrollbar,
            scroll_max,
        )
    } else {
        (
            None,
            None,
            Vec::new(),
            Vec::new(),
            None,
            Vec::new(),
            Vec::new(),
            None,
            None,
            None,
            0,
        )
    };

    // --- Kartu first-run memperluas chrome; web di bawahnya
    // disembunyikan app.rs selama kartu tampil. ---
    let (firstrun_card, firstrun_hits) = if app.firstrun_open {
        let top = chrome_h;
        let card_h = s(356);
        let avail_w = (full_w - left_w).max(s(320));
        let card_w = s(660).min(avail_w - s(24));
        let left = left_w + (avail_w - card_w) / 2;
        let card = rect(left, top + s(14), left + card_w, top + s(14) + card_h);
        let hits = firstrun_geometry(app, card);
        chrome_h += s(14) + card_h + s(14);
        (Some(card), hits)
    } else {
        (None, Vec::new())
    };

    // --- Panel samping di kanan: header 42px bersih (tanpa 7 tab) +
    // WebView2 modern penuh di bawahnya (AI chat atau panel HTML/CSS). ---
    let (
        panel,
        panel_web_rect,
        panel_close,
        panel_ai_send,
        panel_ai_prompt,
        panel_ai_service,
        panel_tabs,
        panel_entries,
        panel_scrollbar,
        panel_scroll_max,
        purpose_rect,
        ai_rect,
        multi_rect,
    ) = if app.panel_open && !app.settings_open {
        let panel = rect(
            content_w,
            chrome_h,
            app.client_w,
            app.client_h.max(chrome_h),
        );
        let hdr_h = s(42);
        let close_r = rect(
            panel.right - s(36),
            panel.top + s(7),
            panel.right - s(8),
            panel.top + s(35),
        );
        let (ai_send, ai_prompt, ai_svc) = if app.panel_tab == PanelTab::Ai {
            let svc_w = s(74);
            let svc = rect(
                close_r.left - s(4) - svc_w,
                panel.top + s(9),
                close_r.left - s(4),
                panel.top + s(33),
            );
            let prm_w = s(62);
            let prm = rect(
                svc.left - s(4) - prm_w,
                panel.top + s(9),
                svc.left - s(4),
                panel.top + s(33),
            );
            let snd_w = s(60);
            let snd = rect(
                prm.left - s(4) - snd_w,
                panel.top + s(9),
                prm.left - s(4),
                panel.top + s(33),
            );
            (Some(snd), Some(prm), Some(svc))
        } else {
            (None, None, None)
        };
        let body = rect(
            panel.left + 1,
            panel.top + hdr_h + 1,
            panel.right,
            panel.bottom,
        );
        let ai_rect = if app.panel_tab == PanelTab::Ai {
            Some(body)
        } else {
            None
        };
        let web_rect = if app.panel_tab != PanelTab::Ai {
            Some(body)
        } else {
            None
        };
        (
            Some(panel),
            web_rect,
            Some(close_r),
            ai_send,
            ai_prompt,
            ai_svc,
            Vec::new(),
            Vec::new(),
            None,
            0,
            None,
            ai_rect,
            None,
        )
    } else {
        (
            None,
            None,
            None,
            None,
            None,
            None,
            Vec::new(),
            Vec::new(),
            None,
            0,
            None,
            None,
            None,
        )
    };

    // Bilah Cari di Halaman (Ctrl+F): strip tipis 38px di atas WebView2 agar bebas airspace.
    let (find_bar, find_input, find_prev, find_next, find_close) =
        if app.find_open && !app.settings_open && !app.firstrun_open {
            let fh = s(38);
            let bar = rect(left_w, chrome_h, content_w, chrome_h + fh);
            let close_r = rect(
                bar.right - s(34),
                bar.top + s(6),
                bar.right - s(8),
                bar.bottom - s(6),
            );
            let next_r = rect(
                close_r.left - s(28),
                bar.top + s(6),
                close_r.left - s(2),
                bar.bottom - s(6),
            );
            let prev_r = rect(
                next_r.left - s(28),
                bar.top + s(6),
                next_r.left - s(2),
                bar.bottom - s(6),
            );
            let inp_r = rect(
                bar.left + s(10),
                bar.top + s(5),
                (prev_r.left - s(68)).max(bar.left + s(120)),
                bar.bottom - s(5),
            );
            (
                Some(bar),
                Some(inp_r),
                Some(prev_r),
                Some(next_r),
                Some(close_r),
            )
        } else {
            (None, None, None, None, None)
        };

    // Dropdown Autocomplete Address Bar (koordinat lokal jendela popover).
    let (suggest_menu, suggest_items) = if !app.ruang_menu_open && !app.suggestions.is_empty() {
        let row_h = s(40);
        let pad = s(6);
        let menu_w = (address.right - address.left).max(s(320)).min(s(520));
        let menu_h = pad * 2 + app.suggestions.len() as i32 * row_h;
        let mut items = Vec::with_capacity(app.suggestions.len());
        let mut iy = pad;
        for i in 0..app.suggestions.len() {
            items.push((i, rect(pad, iy, menu_w - pad, iy + row_h - s(2))));
            iy += row_h;
        }
        (Some(rect(0, 0, menu_w, menu_h)), items)
    } else {
        (None, Vec::new())
    };

    Layout {
        left_w,
        content_w,
        rail_rect,
        sidebar_rect,
        toggle_sidebar,
        fullscreen_button,
        rail_panels,
        sidebar_header,
        sidebar_scroll_rect,
        sidebar_scroll_max,
        sidebar_fav_header,
        sidebar_tabs_header,
        sidebar_ruang_header,
        sidebar_ruang_add,
        sidebar_ruang_input,
        logo,
        ruang_pills,
        ruang_button,
        theme_button,
        settings_button,
        minimize,
        maximize,
        close_window,
        tabs,
        new_tab,
        back,
        forward,
        reload,
        home,
        address,
        bookmark_star,
        purpose_chip,
        kapsul_button,
        pantau_button,
        izin_button,
        meter,
        sleep_button,
        panel_button,
        ext_button,
        pinned_exts,
        bookmarks,
        panel,
        panel_web_rect,
        panel_close,
        panel_ai_send,
        panel_ai_prompt,
        panel_ai_service,
        panel_tabs,
        panel_entries,
        panel_scrollbar,
        panel_scroll_max,
        purpose_rect,
        ruang_menu,
        ruang_items,
        ruang_new,
        settings_panel,
        settings_sidebar,
        settings_sidebar_hits,
        settings_cards,
        settings_banner,
        settings_hits,
        settings_headers,
        settings_scrollbar,
        settings_scroll_max,
        awake_input,
        ai_input,
        ai_rect,
        multi_rect,
        firstrun_card,
        firstrun_hits,
        find_bar,
        find_input,
        find_prev,
        find_next,
        find_close,
        suggest_menu,
        suggest_items,
        chrome_h,
    }
}

/// Rect track + thumb scrollbar vertikal di tepi kanan `area`.
/// None bila isi muat seluruhnya.
fn scrollbar_rects(area: RECT, content_h: i32, scroll_px: i32, width: i32) -> Option<(RECT, RECT)> {
    let track_h = area.bottom - area.top;
    if content_h <= track_h || track_h <= 0 {
        return None;
    }
    let track = rect(
        area.right - width - 2,
        area.top + 2,
        area.right - 2,
        area.bottom - 2,
    );
    let thumb_h = ((track_h as f32 * track_h as f32 / content_h as f32) as i32).max(28);
    let max_scroll = (content_h - track_h).max(1);
    let thumb_y = track.top
        + ((track.bottom - track.top - thumb_h) as f32 * scroll_px as f32 / max_scroll as f32)
            as i32;
    Some((
        track,
        rect(track.left, thumb_y, track.right, thumb_y + thumb_h),
    ))
}

/// Teks dwibahasa untuk label chrome/Pengaturan/first-run.
pub fn tr<'a>(app: &App, id: &'a str, en: &'a str) -> &'a str {
    if app.language.is_en() {
        en
    } else {
        id
    }
}

struct SettingsGeometry {
    banner: Option<RECT>,
    cards: Vec<RECT>,
    hits: Vec<(Hit, RECT)>,
    headers: Vec<(String, RECT)>,
    awake_input: Option<RECT>,
    ai_input: Option<RECT>,
    /// Tinggi isi total (fisik) untuk scrollbar/batas gulir.
    content_h: i32,
}

/// Geometri isi halaman Pengaturan per tab kategori (konten terpusat
/// konten terpusat maks 780px dalam kartu membulat). `scroll` piksel logis.
fn settings_geometry(app: &App, body: RECT, scroll: i32) -> SettingsGeometry {
    let s = |v: i32| app.scale(v);
    let mut hits: Vec<(Hit, RECT)> = Vec::new();
    let mut headers: Vec<(String, RECT)> = Vec::new();
    let mut cards: Vec<RECT> = Vec::new();
    let mut awake_input: Option<RECT> = None;
    let mut ai_input: Option<RECT> = None;

    let body_w = (body.right - body.left).max(s(320));
    let max_w = s(780).min(body_w - s(48));
    let left = body.left + ((body_w - max_w) / 2).max(s(20));
    let right = left + max_w;
    let pad = s(18);
    let in_l = left + pad;
    let in_r = right - pad;
    let mut y = body.top + s(24) - s(scroll);
    let row_h = s(44);
    let chip_h = s(32);

    let chips = |hits: &mut Vec<(Hit, RECT)>, y: i32, items: &[(Hit, i32)]| -> i32 {
        let mut x = in_l;
        for (hit, w_logis) in items {
            let wdt = s(*w_logis);
            if x + wdt > in_r {
                break;
            }
            hits.push((*hit, rect(x, y, x + wdt, y + chip_h)));
            x += wdt + s(8);
        }
        y + chip_h + s(12)
    };

    // Semua tab Pengaturan menampilkan banner hero seragam dengan ilustrasi piksel minimalis.
    let banner = Some(rect(left, y, right, y + s(96)));
    y += s(96) + s(18);

    match app.settings_tab {
        // 0: Tampilan (grid miniatur tema + toggle antarmuka)
        0 => {
            // Kartu Tema
            let card_top = y;
            y += s(14);
            headers.push((
                tr(app, "Tema", "Theme").to_string(),
                rect(in_l, y, in_r, y + s(26)),
            ));
            y += s(34);
            let cols = 4;
            let gap_x = s(14);
            let gap_y = s(14);
            let card_w = (in_r - in_l - gap_x * (cols - 1)) / cols;
            let cell_h = s(108);
            for i in 0..THEMES.len() {
                let cx = in_l + (i as i32 % cols) * (card_w + gap_x);
                let cy = y + (i as i32 / cols) * (cell_h + gap_y);
                hits.push((Hit::ThemeCard(i), rect(cx, cy, cx + card_w, cy + cell_h)));
            }
            let rows = ((THEMES.len() as i32) + cols - 1) / cols;
            y += rows * cell_h + (rows - 1).max(0) * gap_y + s(16);
            cards.push(rect(left, card_top, right, y));
            y += s(16);

            // Kartu Antarmuka
            let card2_top = y;
            y += s(14);
            headers.push((
                tr(app, "Antarmuka", "Interface").to_string(),
                rect(in_l, y, in_r, y + s(26)),
            ));
            y += s(30);
            hits.push((Hit::ToggleBookmarks, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::ToggleMeter, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::ToggleFullScreen, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::ForceDarkToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(8);
            headers.push((
                tr(app, "Bahasa / Language", "Language / Bahasa").to_string(),
                rect(in_l, y, in_r, y + s(24)),
            ));
            y += s(30);
            y = chips(
                &mut hits,
                y,
                &[
                    (Hit::LanguageChoice(true), 110),
                    (Hit::LanguageChoice(false), 156),
                ],
            );
            y += s(8);
            headers.push((
                tr(app, "Perbesar Halaman Bawaan (%)", "Default Page Zoom (%)").to_string(),
                rect(in_l, y, in_r, y + s(24)),
            ));
            y += s(30);
            y = chips(
                &mut hits,
                y,
                &[
                    (Hit::ZoomChoice(0), 60),
                    (Hit::ZoomChoice(1), 60),
                    (Hit::ZoomChoice(2), 60),
                    (Hit::ZoomChoice(3), 60),
                    (Hit::ZoomChoice(4), 66),
                    (Hit::ZoomChoice(5), 66),
                    (Hit::ZoomChoice(6), 66),
                    (Hit::ZoomChoice(7), 66),
                    (Hit::ZoomChoice(8), 66),
                    (Hit::ZoomChoice(9), 66),
                ],
            );
            y += s(6);
            cards.push(rect(left, card2_top, right, y));
            y += s(20);
        }
        // 1: Awal & Pencarian
        1 => {
            let card_top = y;
            y += s(16);
            headers.push((
                tr(app, "Mesin Pencari Bawaan", "Default Search Engine").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(36);
            y = chips(
                &mut hits,
                y,
                &[
                    (Hit::SearchEngine(0), 130),
                    (Hit::SearchEngine(1), 100),
                    (Hit::SearchEngine(2), 90),
                    (Hit::SearchEngine(3), 110),
                ],
            );
            y += s(8);
            headers.push((
                tr(app, "Saat Launara Dibuka", "On Startup").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(36);
            y = chips(
                &mut hits,
                y,
                &[
                    (Hit::StartupRestore(true), 250),
                    (Hit::StartupRestore(false), 210),
                ],
            );
            y += s(8);
            cards.push(rect(left, card_top, right, y));
            y += s(20);
        }
        // 2: Mode Hemat & RAM
        2 => {
            let card_top = y;
            y += s(16);
            headers.push((
                tr(app, "Mode Hemat & Tidur Tab", "Memory Saver & Tab Sleep").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            hits.push((Hit::HematToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(10);
            y = chips(
                &mut hits,
                y,
                &[
                    (Hit::IdleChoice(0), 92),
                    (Hit::IdleChoice(1), 72),
                    (Hit::IdleChoice(2), 68),
                    (Hit::IdleChoice(3), 68),
                    (Hit::IdleChoice(4), 76),
                    (Hit::IdleChoice(5), 76),
                ],
            );
            y = chips(
                &mut hits,
                y,
                &[
                    (Hit::DiscardChoice(0), 124),
                    (Hit::DiscardChoice(1), 140),
                    (Hit::DiscardChoice(2), 146),
                ],
            );
            y += s(6);
            headers.push((
                tr(
                    app,
                    "Batas RAM Otomatis (tidurkan tab terlama)",
                    "Automatic RAM Limit (sleep oldest tab)",
                )
                .to_string(),
                rect(in_l, y, in_r, y + s(24)),
            ));
            y += s(28);
            y = chips(
                &mut hits,
                y,
                &[
                    (Hit::MemLimitChoice(0), 76),
                    (Hit::MemLimitChoice(1), 82),
                    (Hit::MemLimitChoice(2), 82),
                    (Hit::MemLimitChoice(3), 86),
                    (Hit::MemLimitChoice(4), 86),
                    (Hit::MemLimitChoice(5), 86),
                ],
            );
            y += s(6);
            hits.push((Hit::RamCacheToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::NoGpuToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(6);
            cards.push(rect(left, card_top, right, y));
            y += s(16);

            let card2_top = y;
            y += s(16);
            headers.push((
                tr(
                    app,
                    "Jangan tidurkan domain ini",
                    "Never sleep these domains",
                )
                .to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            for (i, _) in app.awake.iter().enumerate() {
                hits.push((Hit::AwakeDelete(i), rect(in_l, y, in_r, y + s(36))));
                y += s(36);
            }
            let input = rect(in_l, y + s(4), in_l + s(360).min(in_r - in_l), y + s(38));
            hits.push((Hit::AwakeAdd, input));
            awake_input = Some(input);
            y += s(52);
            cards.push(rect(left, card2_top, right, y));
            y += s(20);
        }
        // 3: Privasi & Izin
        3 => {
            let card_top = y;
            y += s(16);
            headers.push((
                tr(app, "Privasi & Keamanan", "Privacy & Security").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            hits.push((Hit::BlockTrackersToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::ForceHttpsToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::StripTrackersToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::DohToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::PasswordAutosaveToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::BlockAutoplayToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::ClearOnExitToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::OpenIzinPanel, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::ClearData, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(12);
            cards.push(rect(left, card_top, right, y));
            y += s(16);

            if !app.adblock_allow.is_empty() {
                let card2_top = y;
                y += s(16);
                headers.push((
                    tr(
                        app,
                        "Pengecualian blokir pelacak (popup anti-adblock)",
                        "Tracker blocker exceptions (anti-adblock sites)",
                    )
                    .to_string(),
                    rect(in_l, y, in_r, y + s(28)),
                ));
                y += s(34);
                for (i, _) in app.adblock_allow.iter().enumerate() {
                    hits.push((Hit::AdblockAllowDelete(i), rect(in_l, y, in_r, y + s(36))));
                    y += s(36);
                }
                y += s(10);
                cards.push(rect(left, card2_top, right, y));
                y += s(20);
            }
        }
        // 4: AI
        4 => {
            let card_top = y;
            y += s(16);
            headers.push((
                tr(app, "Layanan Panel AI", "AI Panel Service").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(36);
            y = chips(
                &mut hits,
                y,
                &[
                    (Hit::AiServiceChoice(0), 110),
                    (Hit::AiServiceChoice(1), 90),
                    (Hit::AiServiceChoice(2), 90),
                    (Hit::AiServiceChoice(3), 110),
                    (Hit::AiServiceChoice(4), 110),
                ],
            );
            let ai_input_rect = rect(in_l, y, in_l + s(440).min(in_r - in_l), y + s(34));
            hits.push((Hit::AiCustomUrl, ai_input_rect));
            ai_input = Some(ai_input_rect);
            y += s(44);
            hits.push((Hit::OpenAiPanel, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::AiByokNote, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(12);
            cards.push(rect(left, card_top, right, y));
            y += s(20);
        }
        // 5: Data & Tentang
        _ => {
            let card_top = y;
            y += s(16);
            headers.push((
                tr(app, "Data & Tentang Launara", "Data & About Launara").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            hits.push((Hit::OpenDataFolder, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((
                Hit::ImportBookmarksEdgeChrome,
                rect(in_l, y, in_r, y + row_h),
            ));
            y += row_h;
            hits.push((Hit::ImportBookmarksHtml, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::ExportBookmarksHtml, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::ImportPasswordsCsv, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::DownloadAskToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::DownloadDirChoose, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::ExportMarkdown, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::OpenPrivateWindow, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::CheckUpdates, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::SettingsPanel, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(12);
            cards.push(rect(left, card_top, right, y));
            y += s(16);

            // Kartu Pintasan Keyboard
            let card_sc = y;
            y += s(16);
            headers.push((
                tr(app, "Pintasan Keyboard", "Keyboard Shortcuts").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            for i in 0..8usize {
                hits.push((Hit::ShortcutRow(i), rect(in_l, y, in_r, y + row_h)));
                y += row_h;
            }
            y += s(10);
            cards.push(rect(left, card_sc, right, y));
            y += s(20);
        }
    }

    SettingsGeometry {
        banner,
        cards,
        hits,
        headers,
        awake_input,
        ai_input,
        content_h: y + s(scroll) - body.top,
    }
}

/// Geometri kartu first-run: tema (live preview), mesin pencari,
/// bahasa, Mode Hemat, tombol Mulai.
fn firstrun_geometry(app: &App, card: RECT) -> Vec<(Hit, RECT)> {
    let s = |v: i32| app.scale(v);
    let mut hits = Vec::new();
    let left = card.left + s(24);
    let right = card.right - s(24);
    let cols = 4;
    let gap = s(8);
    let card_w = (right - left - gap * (cols - 1)) / cols;
    let grid_top = card.top + s(92);
    for i in 0..THEMES.len() {
        let cx = left + (i as i32 % cols) * (card_w + gap);
        let cy = grid_top + (i as i32 / cols) * (s(44) + gap);
        hits.push((Hit::ThemeCard(i), rect(cx, cy, cx + card_w, cy + s(44))));
    }
    let mut y = grid_top + 2 * s(44) + gap + s(14);
    let mut x = left;
    for (i, w_logis) in [130, 100, 90, 110].iter().enumerate() {
        hits.push((Hit::SearchEngine(i), rect(x, y, x + s(*w_logis), y + s(30))));
        x += s(*w_logis) + s(8);
    }
    y += s(42);
    hits.push((
        Hit::LanguageChoice(false),
        rect(left, y, left + s(150), y + s(30)),
    ));
    hits.push((
        Hit::LanguageChoice(true),
        rect(left + s(158), y, left + s(308), y + s(30)),
    ));
    hits.push((Hit::FirstrunHemat, rect(left + s(330), y, right, y + s(30))));
    y += s(46);
    hits.push((
        Hit::FirstrunStart,
        rect(right - s(160), y, right, y + s(38)),
    ));
    hits
}

/// Elemen apa di titik (x, y) koordinat klien jendela utama.
pub fn hit_test(app: &App, x: i32, y: i32) -> Hit {
    hit_test_inner(app, x, y, false)
}

/// Elemen apa di titik (x, y) koordinat lokal jendela overlay sidebar peek.
pub fn peek_hit_test(app: &App, x: i32, y: i32) -> Hit {
    hit_test_inner(app, x, y, true)
}

fn hit_test_inner(app: &App, x: i32, y: i32, force_peek: bool) -> Hit {
    let lay = if force_peek {
        layout_peek(app)
    } else {
        layout(app)
    };
    for (hit, r) in &lay.firstrun_hits {
        if contains(r, x, y) {
            return *hit;
        }
    }
    if let Some(card) = lay.firstrun_card {
        if contains(&card, x, y) {
            return Hit::Firstrun;
        }
    }
    if let Some(panel) = lay.settings_panel {
        if contains(&panel, x, y) {
            for (hit, r) in &lay.settings_sidebar_hits {
                if contains(r, x, y) {
                    return *hit;
                }
            }
            if let Some((track, _)) = lay.settings_scrollbar {
                if contains(&track, x, y) {
                    return Hit::SettingsScrollbar;
                }
            }
            for (hit, r) in &lay.settings_hits {
                if contains(r, x, y) && r.bottom > panel.top && r.top < panel.bottom {
                    return *hit;
                }
            }
            return Hit::SettingsPanel;
        }
    }
    if let Some(panel) = lay.panel {
        if contains(&panel, x, y) {
            if let Some(r) = lay.panel_close {
                if contains(&r, x, y) {
                    return Hit::PanelClose;
                }
            }
            if let Some(r) = lay.panel_ai_send {
                if contains(&r, x, y) {
                    return Hit::PanelAiSend;
                }
            }
            if let Some(r) = lay.panel_ai_prompt {
                if contains(&r, x, y) {
                    return Hit::PanelAiPrompt;
                }
            }
            if let Some(r) = lay.panel_ai_service {
                if contains(&r, x, y) {
                    return Hit::PanelAiService;
                }
            }
            return Hit::Panel;
        }
    }
    if let Some(r) = lay.find_close {
        if contains(&r, x, y) {
            return Hit::FindClose;
        }
    }
    if let Some(r) = lay.find_next {
        if contains(&r, x, y) {
            return Hit::FindNext;
        }
    }
    if let Some(r) = lay.find_prev {
        if contains(&r, x, y) {
            return Hit::FindPrev;
        }
    }
    if lay.rail_rect.right > 0 && contains(&lay.toggle_sidebar, x, y) {
        return Hit::ToggleSidebar;
    }
    if lay.rail_rect.right > 0 && contains(&lay.fullscreen_button, x, y) {
        return Hit::ToggleFullScreen;
    }
    for (idx, r) in &lay.rail_panels {
        if contains(r, x, y) {
            return Hit::RailPanel(*idx);
        }
    }
    if contains(&lay.close_window, x, y) {
        return Hit::CloseWindow;
    }
    if contains(&lay.maximize, x, y) {
        return Hit::Maximize;
    }
    if contains(&lay.minimize, x, y) {
        return Hit::Minimize;
    }
    if contains(&lay.settings_button, x, y) {
        return Hit::SettingsButton;
    }
    if contains(&lay.theme_button, x, y) {
        return Hit::ThemeButton;
    }
    if let Some(r) = lay.sidebar_ruang_add {
        if contains(&r, x, y) {
            return Hit::RuangNew;
        }
    }
    for (id, r) in &lay.ruang_pills {
        if contains(r, x, y) {
            if app.ruangs.len() > 1 && x >= r.right - app.scale(20) {
                return Hit::RuangDelete(*id);
            }
            if x >= r.right - app.scale(38) {
                return Hit::RuangRename(*id);
            }
            return Hit::RuangItem(*id);
        }
    }
    if contains(&lay.ruang_button, x, y) {
        return Hit::RuangButton;
    }
    let in_sb_scroll = lay
        .sidebar_scroll_rect
        .map(|sr| contains(&sr, x, y))
        .unwrap_or(true);
    if in_sb_scroll {
        for (idx, r) in &lay.tabs {
            if contains(r, x, y) {
                let show_close = *idx == app.active
                    || app.hover == Hit::Tab(*idx)
                    || app.hover == Hit::CloseTab(*idx)
                    || app.hover == Hit::MuteTab(*idx)
                    || r.right - r.left > app.scale(150);
                if show_close && x >= r.right - app.scale(26) {
                    return Hit::CloseTab(*idx);
                }
                if let Some(t) = app.tabs.get(*idx) {
                    if t.playing_audio || t.muted {
                        let mute_right = if show_close {
                            r.right - app.scale(26)
                        } else {
                            r.right - app.scale(4)
                        };
                        let mute_left = mute_right - app.scale(20);
                        if x >= mute_left && x < mute_right {
                            return Hit::MuteTab(*idx);
                        }
                    }
                }
                return Hit::Tab(*idx);
            }
        }
    }
    if contains(&lay.new_tab, x, y) {
        return Hit::NewTab;
    }
    if contains(&lay.back, x, y) {
        return Hit::Back;
    }
    if contains(&lay.forward, x, y) {
        return Hit::Forward;
    }
    if contains(&lay.reload, x, y) {
        return Hit::Reload;
    }
    if contains(&lay.home, x, y) {
        return Hit::Home;
    }
    if contains(&lay.kapsul_button, x, y) {
        return Hit::KapsulButton;
    }
    if contains(&lay.pantau_button, x, y) {
        return Hit::PantauButton;
    }
    if contains(&lay.izin_button, x, y) {
        return Hit::OpenIzinPanel;
    }
    if contains(&lay.sleep_button, x, y) {
        return Hit::SleepOthers;
    }
    if lay.meter.right > lay.meter.left && contains(&lay.meter, x, y) {
        return Hit::Meter;
    }
    if contains(&lay.panel_button, x, y) {
        return Hit::PanelButton;
    }
    if lay.ext_button.right > lay.ext_button.left && contains(&lay.ext_button, x, y) {
        return Hit::ExtButton;
    }
    for (i, (_, _, r)) in lay.pinned_exts.iter().enumerate() {
        if contains(r, x, y) {
            return Hit::PinnedExt(i);
        }
    }
    if contains(&lay.bookmark_star, x, y) {
        return Hit::BookmarkStar;
    }
    if in_sb_scroll {
        for (i, r) in lay.bookmarks.iter().enumerate() {
            if contains(r, x, y) {
                if (app.hover == Hit::Bookmark(i) || app.hover == Hit::BookmarkDelete(i))
                    && x >= r.right - app.scale(22)
                {
                    return Hit::BookmarkDelete(i);
                }
                return Hit::Bookmark(i);
            }
        }
    }
    Hit::None
}

/// Elemen apa di titik lokal jendela popover (menu Ruang atau autocomplete).
pub fn popup_hit_test(app: &App, x: i32, y: i32) -> Hit {
    let lay = layout(app);
    if !app.ruang_menu_open && !app.suggestions.is_empty() {
        for (i, row) in &lay.suggest_items {
            if contains(row, x, y) {
                return Hit::Suggestion(*i);
            }
        }
        return Hit::None;
    }
    for (id, row, del) in &lay.ruang_items {
        if contains(del, x, y) && app.ruangs.len() > 1 {
            return Hit::RuangDelete(*id);
        }
        if contains(row, x, y) {
            return Hit::RuangItem(*id);
        }
    }
    if let Some(r) = lay.ruang_new {
        if contains(&r, x, y) {
            return Hit::RuangNew;
        }
    }
    Hit::RuangMenu
}

/// Rect satu hit untuk cincin fokus keyboard / overlay pressed.
pub fn hit_rect(app: &App, hit: Hit) -> Option<RECT> {
    let lay = layout(app);
    let found = match hit {
        Hit::ToggleSidebar => Some(lay.toggle_sidebar),
        Hit::ToggleFullScreen if !app.settings_open => Some(lay.fullscreen_button),
        Hit::RailPanel(i) => lay
            .rail_panels
            .iter()
            .find(|(idx, _)| *idx == i)
            .map(|(_, r)| *r),
        Hit::Meter => Some(lay.meter),
        Hit::FindPrev => lay.find_prev,
        Hit::FindNext => lay.find_next,
        Hit::FindClose => lay.find_close,
        Hit::PanelClose => lay.panel_close,
        Hit::PanelAiSend => lay.panel_ai_send,
        Hit::PanelAiPrompt => lay.panel_ai_prompt,
        Hit::PanelAiService => lay.panel_ai_service,
        Hit::RuangButton => Some(lay.ruang_button),
        Hit::ThemeButton => Some(lay.theme_button),
        Hit::SettingsButton => Some(lay.settings_button),
        Hit::Minimize => Some(lay.minimize),
        Hit::Maximize => Some(lay.maximize),
        Hit::CloseWindow => Some(lay.close_window),
        Hit::NewTab => Some(lay.new_tab),
        Hit::Back => Some(lay.back),
        Hit::Forward => Some(lay.forward),
        Hit::Reload => Some(lay.reload),
        Hit::Home => Some(lay.home),
        Hit::KapsulButton => Some(lay.kapsul_button),
        Hit::PantauButton => Some(lay.pantau_button),
        Hit::OpenIzinPanel => Some(lay.izin_button),
        Hit::SleepOthers => Some(lay.sleep_button),
        Hit::PanelButton => Some(lay.panel_button),
        Hit::ExtButton => Some(lay.ext_button),
        Hit::PinnedExt(i) => lay.pinned_exts.get(i).map(|(_, _, r)| *r),
        Hit::BookmarkStar => Some(lay.bookmark_star),
        Hit::Tab(i) | Hit::CloseTab(i) | Hit::MuteTab(i) => {
            lay.tabs.iter().find(|(idx, _)| *idx == i).map(|(_, r)| *r)
        }
        Hit::Bookmark(i) | Hit::BookmarkDelete(i) => lay.bookmarks.get(i).copied(),
        Hit::PanelTab(i) => lay.panel_tabs.get(i).copied(),
        Hit::PanelEntry(i) | Hit::PanelEntryDelete(i) => lay.panel_entries.get(i).copied(),
        _ => lay
            .settings_hits
            .iter()
            .chain(lay.firstrun_hits.iter())
            .find(|(h, _)| *h == hit)
            .map(|(_, r)| *r),
    };
    found
}

/// Teks tooltip saat kursor berhenti sejenak di atas tombol/ikon chrome.
pub fn tooltip_text(app: &App, hit: Hit) -> Option<String> {
    let s = match hit {
        Hit::ToggleSidebar => {
            if app.sidebar_open {
                tr(app, "Sembunyikan sidebar (Ctrl+B)", "Hide sidebar (Ctrl+B)")
            } else {
                tr(app, "Tampilkan sidebar (Ctrl+B)", "Show sidebar (Ctrl+B)")
            }
        }
        Hit::ToggleFullScreen => {
            if app.zen_mode {
                tr(
                    app,
                    "Keluar FullScreen (Ctrl+Shift+B)",
                    "Exit FullScreen (Ctrl+Shift+B)",
                )
            } else {
                tr(
                    app,
                    "FullScreen (Ctrl+Shift+B)",
                    "FullScreen (Ctrl+Shift+B)",
                )
            }
        }
        Hit::RailPanel(idx) => match PanelTab::ALL.get(idx).copied() {
            Some(PanelTab::Ai) => tr(app, "Panel AI (Ctrl+Shift+A)", "AI Panel (Ctrl+Shift+A)"),
            Some(PanelTab::Kapsul) => {
                tr(app, "Catatan: Kapsul & Klaim", "Notes: Capsules & Claims")
            }
            Some(PanelTab::Jejak) => tr(
                app,
                "Jejak Tab & Riwayat Global",
                "Tab Trail & Global History",
            ),
            Some(PanelTab::Pantau) => tr(app, "Pantau Perubahan Halaman", "Page Watch"),
            Some(PanelTab::Unduhan) => tr(app, "Unduhan", "Downloads"),
            Some(PanelTab::Izin) => tr(app, "Izin Situs", "Site Permissions"),
            _ => return None,
        },
        Hit::SleepOthers => tr(app, "Tidurkan tab lain (Mode Hemat)", "Sleep other tabs"),
        Hit::RuangButton => tr(
            app,
            "Menu cepat (Burn Tab, Grup Warna, Mode Baca, PiP)",
            "Quick menu (Burn Tab, Tab Groups, Reader, PiP)",
        ),
        Hit::ThemeButton => tr(app, "Tema tampilan", "Appearance theme"),
        Hit::SettingsButton => tr(app, "Pengaturan (Ctrl+,)", "Settings (Ctrl+,)"),
        Hit::Back => tr(app, "Mundur (Alt+←)", "Back (Alt+←)"),
        Hit::Forward => tr(app, "Maju (Alt+→)", "Forward (Alt+→)"),
        Hit::Reload => tr(app, "Muat ulang (Ctrl+R)", "Reload (Ctrl+R)"),
        Hit::Home => tr(app, "Beranda", "Home"),
        Hit::NewTab => tr(app, "Tab baru (Ctrl+T)", "New tab (Ctrl+T)"),
        Hit::KapsulButton => tr(
            app,
            "Tangkap Kapsul Bukti (Ctrl+Shift+K)",
            "Capture Capsule (Ctrl+Shift+K)",
        ),
        Hit::PanelButton => tr(
            app,
            "Buka/tutup panel samping (Ctrl+J)",
            "Toggle side panel (Ctrl+J)",
        ),
        Hit::ExtButton => tr(
            app,
            "Ekstensi aktif & nonaktif (Ctrl+Shift+E)",
            "Extensions (Ctrl+Shift+E)",
        ),
        Hit::PinnedExt(i) => {
            return layout(app)
                .pinned_exts
                .get(i)
                .map(|(_, name, _)| name.clone());
        }
        Hit::BookmarkStar => {
            if app.active_bookmarked() {
                tr(app, "Sudah di-bookmark (Ctrl+D)", "Bookmarked (Ctrl+D)")
            } else {
                tr(
                    app,
                    "Tambahkan ke bookmark (Ctrl+D)",
                    "Add to bookmarks (Ctrl+D)",
                )
            }
        }
        Hit::Meter => tr(app, "Mode Hemat & RAM", "Memory Saver & RAM"),
        Hit::MuteTab(i) => {
            if app.tabs.get(i).map(|t| t.muted).unwrap_or(false) {
                tr(app, "Bunyikan tab", "Unmute tab")
            } else {
                tr(app, "Bisukan tab", "Mute tab")
            }
        }
        Hit::CloseTab(_) => tr(app, "Tutup tab", "Close tab"),
        Hit::FindPrev => tr(
            app,
            "Hasil sebelumnya (Shift+Enter)",
            "Previous match (Shift+Enter)",
        ),
        Hit::FindNext => tr(app, "Hasil berikutnya (Enter)", "Next match (Enter)"),
        Hit::FindClose => tr(app, "Tutup pencarian (Esc)", "Close find (Esc)"),
        Hit::PanelClose => tr(app, "Tutup panel", "Close panel"),
        Hit::Minimize => tr(app, "Kecilkan", "Minimize"),
        Hit::Maximize => {
            if app.is_maximized {
                tr(app, "Kembalikan ukuran", "Restore")
            } else {
                tr(app, "Perbesar", "Maximize")
            }
        }
        Hit::CloseWindow => tr(app, "Tutup Launara", "Close Launara"),
        _ => return None,
    };
    Some(s.to_string())
}

/// Ukuran kotak tooltip (piksel fisik) untuk satu baris teks.
pub fn tooltip_size(app: &App, text: &str) -> (i32, i32) {
    let w = (text.chars().count() as i32 * 7 + 26).clamp(64, 340);
    (app.scale(w), app.scale(30))
}

/// Urutan fokus keyboard chrome (F6/Tab saat fokus di chrome).
pub fn focus_order(app: &App) -> Vec<Hit> {
    let mut order = vec![Hit::RuangButton];
    for (idx, _) in layout(app).tabs {
        order.push(Hit::Tab(idx));
    }
    order.extend([
        Hit::NewTab,
        Hit::Back,
        Hit::Forward,
        Hit::Reload,
        Hit::Home,
        Hit::KapsulButton,
        Hit::PantauButton,
        Hit::OpenIzinPanel,
        Hit::SleepOthers,
        Hit::PanelButton,
        Hit::ExtButton,
        Hit::ThemeButton,
        Hit::SettingsButton,
        Hit::Minimize,
        Hit::Maximize,
        Hit::CloseWindow,
    ]);
    // Tombol yang disembunyikan di jendela sangat sempit tidak
    // ikut putaran fokus (cincinnya tidak terlihat).
    order.retain(|h| hit_rect(app, *h).map(|r| r.right > r.left).unwrap_or(false));
    order
}

/// Inisial host untuk favicon huruf, mis. "example.com" -> "E".
fn host_initial(url: &str) -> String {
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or("")
        .trim_start_matches("www.");
    host.chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "L".to_string())
}

// ---------------------------------------------------------------------------
// Gambar chrome. Painter sudah BeginDraw oleh pemanggil (app.rs).
// ---------------------------------------------------------------------------

/// Tombol ikon bulat ghost: hover/pressed alpha, ikon 16px.
fn ghost_icon(p: &mut Painter, app: &App, r: &RECT, hit: Hit, icon: Icon, color: u32, c: &Colors) {
    if app.pressed == hit {
        p.round_fill_alpha(r, 999.0, c.hover, 0.9);
    } else if app.hover == hit {
        p.round_fill_alpha(r, 999.0, c.hover, 0.55);
    }
    let (cx, cy) = center(r);
    p.icon(icon, cx, cy, 16.0, color);
}

/// Chip pilihan Pengaturan/first-run: radius 6 datar, cincin
/// aksen bila terpilih.
fn chip(
    p: &mut Painter,
    app: &App,
    r: &RECT,
    label: &str,
    selected: bool,
    hover: bool,
    c: &Colors,
) {
    p.round_fill(r, 6.0, if selected || hover { c.hover } else { c.field });
    if selected {
        p.round_outline(r, 6.0, c.accent, 1.5);
    }
    p.text(
        label,
        r,
        if selected { c.text } else { c.dim },
        12.5,
        if selected {
            Weight::SemiBold
        } else {
            Weight::Normal
        },
        Align::Center,
    );
    let _ = app;
}

/// Baris pengaturan datar: label kiri, keadaan kanan, garis 1px.
fn setting_row(
    p: &mut Painter,
    app: &App,
    r: &RECT,
    label: &str,
    value: &str,
    hover: bool,
    c: &Colors,
) {
    let s = |v: i32| app.scale(v);
    if hover {
        p.round_fill_alpha(r, 6.0, c.hover, 0.55);
    }
    let label_rect = rect(r.left + s(10), r.top, r.right - s(170), r.bottom);
    p.text(
        label,
        &label_rect,
        c.text,
        13.0,
        Weight::Normal,
        Align::Left,
    );
    let value_rect = rect(r.right - s(170), r.top, r.right - s(10), r.bottom);
    p.text(
        value,
        &value_rect,
        c.dim,
        12.5,
        Weight::Normal,
        Align::Right,
    );
    p.line(
        r.left + s(10),
        r.bottom - 1,
        r.right - s(10),
        r.bottom - 1,
        c.hover,
        1.0,
    );
}

fn on_off(app: &App, v: bool) -> &'static str {
    if v {
        tr(app, "aktif", "on")
    } else {
        tr(app, "nonaktif", "off")
    }
}

/// Baris pengaturan dengan saklar toggle pil.
fn setting_toggle(
    p: &mut Painter,
    app: &App,
    r: &RECT,
    label: &str,
    on: bool,
    hover: bool,
    c: &Colors,
) {
    let s = |v: i32| app.scale(v);
    if hover {
        p.round_fill_alpha(r, 8.0, c.hover, 0.45);
    }
    let label_rect = rect(r.left + s(10), r.top, r.right - s(70), r.bottom);
    p.text(
        label,
        &label_rect,
        c.text,
        13.0,
        Weight::Normal,
        Align::Left,
    );
    let cy = (r.top + r.bottom) / 2;
    let sw = rect(r.right - s(48), cy - s(11), r.right - s(10), cy + s(11));
    if on {
        p.gradient_round(&sw, 999.0, c.grad_a, c.grad_b);
    } else {
        p.round_fill(&sw, 999.0, c.bar);
        p.round_outline(&sw, 999.0, c.hover, 1.0);
    }
    let knob_x = if on {
        sw.right - s(11)
    } else {
        sw.left + s(11)
    };
    p.ellipse_fill(knob_x, cy, 7.0, 7.0, 0xffffff);
}

/// Miniatur jendela satu tema (bingkai miniatur + nama terpusat di bawah).
fn theme_card(p: &mut Painter, app: &App, r: &RECT, i: usize, c: &Colors, name_below: bool) {
    let s = |v: i32| app.scale(v);
    let tc = theme::colors(i);
    if name_below {
        let preview = rect(r.left, r.top, r.right, r.bottom - s(24));
        if i == app.theme {
            p.round_outline(
                &rect(
                    preview.left - s(2),
                    preview.top - s(2),
                    preview.right + s(2),
                    preview.bottom + s(2),
                ),
                12.0,
                c.accent,
                2.0,
            );
        } else if app.hover == Hit::ThemeCard(i) {
            p.round_outline(
                &rect(
                    preview.left - s(2),
                    preview.top - s(2),
                    preview.right + s(2),
                    preview.bottom + s(2),
                ),
                12.0,
                c.hover,
                1.5,
            );
        }
        p.round_fill(&preview, 10.0, tc.page);
        p.round_outline(&preview, 10.0, tc.hover, 1.0);

        // Baris atas miniatur: dot aksen + pil alamat
        let dot = rect(
            preview.left + s(8),
            preview.top + s(8),
            preview.left + s(15),
            preview.top + s(15),
        );
        p.gradient_round(&dot, 999.0, tc.grad_a, tc.grad_b);
        let addr = rect(
            preview.left + s(21),
            preview.top + s(7),
            preview.right - s(8),
            preview.top + s(17),
        );
        p.round_fill(&addr, 999.0, tc.field);

        // Bar gradien utama tengah (ciri khas picker tema)
        let block = rect(
            preview.left + s(8),
            preview.top + s(28),
            preview.right - s(8),
            preview.top + s(44),
        );
        p.gradient_round(&block, 7.0, tc.grad_a, tc.grad_b);

        // Dua kartu kecil di bawah bar gradien
        let mid = (preview.left + preview.right) / 2;
        let cell_l = rect(
            preview.left + s(8),
            preview.top + s(54),
            mid - s(4),
            preview.bottom - s(10),
        );
        let cell_r = rect(
            mid + s(4),
            preview.top + s(54),
            preview.right - s(8),
            preview.bottom - s(10),
        );
        p.round_fill(&cell_l, 5.0, tc.field);
        p.round_fill(&cell_r, 5.0, tc.field);

        // Nama tema terpusat di bawah kartu miniatur
        let name = rect(r.left, preview.bottom + s(4), r.right, r.bottom);
        p.text(
            THEMES[i].name,
            &name,
            if i == app.theme || app.hover == Hit::ThemeCard(i) {
                c.text
            } else {
                c.dim
            },
            12.0,
            if i == app.theme {
                Weight::SemiBold
            } else {
                Weight::Normal
            },
            Align::Center,
        );
        return;
    }

    // Varian ringkas untuk kartu first-run
    if i == app.theme {
        p.round_outline(
            &rect(r.left - s(2), r.top - s(2), r.right + s(2), r.bottom + s(2)),
            12.0,
            c.accent,
            2.0,
        );
    } else if app.hover == Hit::ThemeCard(i) {
        p.round_outline(
            &rect(r.left - s(2), r.top - s(2), r.right + s(2), r.bottom + s(2)),
            12.0,
            c.hover,
            1.0,
        );
    }
    p.round_fill(r, 10.0, tc.page);
    let bar = rect(r.left, r.top, r.right, r.top + s(13));
    p.round_fill(&bar, 10.0, tc.bar);
    p.fill(
        &rect(bar.left, bar.bottom - s(6), bar.right, bar.bottom),
        tc.bar,
    );
    let dot = rect(r.left + s(6), r.top + s(4), r.left + s(12), r.top + s(10));
    p.gradient_round(&dot, 3.0, tc.grad_a, tc.grad_b);
    let addr = rect(r.left + s(16), r.top + s(3), r.right - s(6), r.top + s(11));
    p.round_fill(&addr, 4.0, tc.field);
    let block = rect(r.left + s(6), r.top + s(18), r.right - s(6), r.top + s(27));
    p.gradient_round(&block, 4.0, tc.grad_a, tc.grad_b);
    let name = rect(
        r.left + s(6),
        r.top + s(29),
        r.right - s(6),
        r.bottom - s(2),
    );
    p.text(
        THEMES[i].name,
        &name,
        if i == app.theme { c.text } else { c.dim },
        12.0,
        if i == app.theme {
            Weight::SemiBold
        } else {
            Weight::Normal
        },
        Align::Left,
    );
}

/// Ilustrasi piksel minimalis sederhana di sisi kanan banner tiap tab Pengaturan.
fn draw_settings_pixel_art(p: &mut Painter, banner: &RECT, app: &App, tab: usize) {
    let c = theme::colors(app.theme);
    let s = |v: i32| app.scale(v);
    let width = s(240);
    let left = banner.right - width - s(16);
    if left < banner.left + s(300) {
        return;
    }
    let h = banner.bottom - banner.top;
    let step = (h / 11).max(4);
    let cols = width / step;

    // Pola tinggi kolom (0..=9 sel) bergaya piksel minimalis seragam dengan skyline.
    const ART_SEARCH: [i32; 24] = [
        1, 2, 3, 4, 5, 4, 3, 2, 3, 5, 7, 8, 7, 5, 4, 3, 4, 6, 5, 4, 3, 2, 2, 1,
    ];
    const ART_MEMORY: [i32; 24] = [
        2, 2, 5, 5, 2, 7, 7, 3, 8, 8, 4, 6, 6, 3, 9, 9, 4, 5, 5, 2, 6, 6, 3, 2,
    ];
    const ART_PRIVACY: [i32; 24] = [
        1, 2, 2, 4, 4, 3, 5, 6, 7, 8, 9, 9, 9, 8, 7, 6, 5, 3, 4, 4, 2, 2, 1, 1,
    ];
    const ART_AI: [i32; 24] = [
        1, 1, 3, 2, 4, 6, 4, 3, 5, 8, 6, 9, 6, 8, 5, 3, 4, 6, 4, 2, 3, 2, 1, 1,
    ];
    const ART_DATA: [i32; 24] = [
        2, 5, 5, 5, 1, 7, 7, 7, 1, 8, 8, 8, 1, 6, 6, 6, 1, 7, 7, 7, 1, 4, 4, 2,
    ];

    let profile: &[i32] = match tab {
        0 => &theme::SKYLINE,
        1 => &ART_SEARCH,
        2 => &ART_MEMORY,
        3 => &ART_PRIVACY,
        4 => &ART_AI,
        _ => &ART_DATA,
    };

    for col in 0..cols {
        let idx = (col as usize * profile.len()) / cols.max(1) as usize;
        let cells = profile[idx.min(profile.len() - 1)];
        let x = left + col * step;
        let bh = (cells * step).min(h);
        p.fill_alpha(
            &rect(x, banner.bottom - bh, x + step, banner.bottom),
            0x000000,
            0.45,
        );
        if cells >= 5 {
            p.fill(
                &rect(
                    x,
                    banner.bottom - bh,
                    x + step,
                    banner.bottom - bh + (step / 2).max(2),
                ),
                c.grad_b,
            );
        }
        // Titik piksel aksen halus (jendela / bintang / LED / node) sesuai kategori.
        let show_dot = match tab {
            1 => cells >= 7 && col % 3 == 0,
            2 => cells >= 6 && col % 2 == 1,
            3 => cells >= 7 && col % 2 == 0,
            4 => cells >= 5 && col % 3 == 1,
            5 => cells >= 5 && col % 2 == 0,
            _ => cells >= 6 && col % 2 == 0,
        };
        if show_dot {
            let dot_sz = (step / 2).max(2);
            p.fill(
                &rect(
                    x + step / 4,
                    banner.bottom - bh + step * 2,
                    x + step / 4 + dot_sz,
                    banner.bottom - bh + step * 2 + dot_sz,
                ),
                c.accent,
            );
        }
    }

    // Aksen bintang/partikel piksel melayang halus di langit untuk tab Pencarian & AI.
    if tab == 1 || tab == 4 {
        let dot = (step / 2).max(3);
        for &(cx_frac, cy_steps) in &[(0.18f32, 2), (0.42, 1), (0.76, 2), (0.88, 3)] {
            let px = left + (width as f32 * cx_frac) as i32;
            let py = banner.top + cy_steps * step;
            p.fill_alpha(&rect(px, py, px + dot, py + dot), c.accent, 0.75);
        }
    }
}

/// Scrollbar tipis: thumb membulat, track transparan.
fn draw_scrollbar(p: &mut Painter, bar: Option<(RECT, RECT)>, hover: bool, c: &Colors) {
    if let Some((_, thumb)) = bar {
        p.round_fill_alpha(&thumb, 3.0, if hover { c.accent } else { c.hover }, 0.9);
    }
}

/// Gambar seluruh chrome jendela utama.
pub fn draw(p: &mut Painter, app: &App) {
    draw_inner(p, app, false);
}

/// Gambar rel ikon + sidebar di jendela overlay peek transparan & blur (FullScreen).
pub fn draw_peek(p: &mut Painter, app: &App) {
    draw_inner(p, app, true);
}

fn draw_inner(p: &mut Painter, app: &App, force_peek: bool) {
    let c: Colors = theme::colors(app.theme);
    let lay = if force_peek {
        layout_peek(app)
    } else {
        layout(app)
    };
    let s = |v: i32| app.scale(v);

    if force_peek {
        p.clear_transparent();
    } else {
        // Latar utama memakai c.bar agar sudut kiri atas WebView2 yang membulat
        // menyatu mulus ke bingkai rel + baris atas (tanpa celah).
        p.clear(c.bar);
    }

    // --- 1. Rel Ikon Paling Kiri (46px, gaya Linear) ---
    if lay.rail_rect.right > 0 {
        let peek = force_peek || (app.zen_mode && app.zen_peek);
        if !peek {
            p.fill(&lay.rail_rect, c.bar);
        }
        // Garis pemisah rel kiri: saat top strip aktif (chrome_h > 0), mulai setelah
        // radius lengkung sudut 10px supaya menyambung mulus ke busur sudut anti-aliased.
        let corner_rad = if !peek
            && !app.zen_mode
            && lay.find_bar.is_none()
            && !app.settings_open
            && !app.firstrun_open
        {
            s(10)
        } else {
            0
        };
        let line_y0 = if lay.chrome_h > 0 && lay.sidebar_rect.is_none() {
            lay.chrome_h + corner_rad
        } else {
            0
        };
        let line_alpha = if lay.sidebar_rect.is_some() {
            0.18
        } else {
            0.45
        };
        p.line_alpha(
            (lay.rail_rect.right - 1, line_y0),
            (lay.rail_rect.right - 1, app.client_h),
            c.hover,
            1.0,
            line_alpha,
        );
        p.logo(&lay.logo, c.bar, c.grad_a, c.grad_b);
        // Tombol toggle sidebar kiri
        {
            let r = &lay.toggle_sidebar;
            let active = app.sidebar_open && !app.settings_open && !app.zen_mode;
            if active {
                p.round_fill(r, 8.0, c.field);
                p.round_outline(r, 8.0, c.hover, 1.0);
            } else if app.hover == Hit::ToggleSidebar {
                p.round_fill_alpha(r, 8.0, c.hover, 0.55);
            }
            let (cx, cy) = center(r);
            p.icon(
                Icon::Panel,
                cx,
                cy,
                15.0,
                if active { c.text } else { c.dim },
            );
        }
        // Tombol khusus toggle mode FullScreen (Ctrl+Shift+B)
        {
            let r = &lay.fullscreen_button;
            let active = app.zen_mode;
            let hover = app.hover == Hit::ToggleFullScreen;
            if active {
                p.round_fill(r, 8.0, c.field);
                p.round_outline(r, 8.0, c.accent, 1.0);
                let ind = rect(r.left - s(5), r.top + s(8), r.left - s(2), r.bottom - s(8));
                p.gradient_round(&ind, 2.0, c.grad_a, c.grad_b);
            } else if hover {
                p.round_fill_alpha(r, 8.0, c.hover, 0.55);
            }
            let (cx, cy) = center(r);
            p.icon(
                Icon::Maximize,
                cx,
                cy,
                14.0,
                if active || hover { c.text } else { c.dim },
            );
        }
    }
    // 4 Ikon mode cepat di rel: AI, Catatan (Kapsul/Klaim), Jejak, Pantau
    for (tab_idx, r) in &lay.rail_panels {
        let tab = PanelTab::ALL[*tab_idx];
        let active = app.panel_open
            && !app.settings_open
            && (app.panel_tab == tab
                || (tab == PanelTab::Kapsul && app.panel_tab == PanelTab::Klaim)
                || (tab == PanelTab::Ai && app.panel_tab == PanelTab::Prompt));
        let hover = app.hover == Hit::RailPanel(*tab_idx);
        if active {
            p.round_fill(r, 8.0, c.field);
            p.round_outline(r, 8.0, c.hover, 1.0);
            let ind = rect(r.left - s(5), r.top + s(8), r.left - s(2), r.bottom - s(8));
            p.gradient_round(&ind, 2.0, c.grad_a, c.grad_b);
        } else if hover {
            p.round_fill_alpha(r, 8.0, c.hover, 0.55);
        }
        let icon = match tab {
            PanelTab::Ai => Icon::Search,
            PanelTab::Jejak => Icon::Home,
            PanelTab::Kapsul => Icon::Kapsul,
            PanelTab::Pantau => Icon::Eye,
            PanelTab::Izin => Icon::Shield,
            PanelTab::Unduhan => Icon::Download,
            _ => Icon::Panel,
        };
        let (cx, cy) = center(r);
        p.icon(
            icon,
            cx,
            cy,
            15.0,
            if active || hover { c.text } else { c.dim },
        );
        if tab == PanelTab::Pantau && app.pantau_changed_unread() {
            p.ellipse_fill(r.right - s(6), r.top + s(6), 3.5, 3.5, 0x22c55e);
        }
        if tab == PanelTab::Unduhan && app.has_active_downloads() {
            p.ellipse_fill(r.right - s(6), r.top + s(6), 3.5, 3.5, 0xf59e0b);
        }
    }
    // Bawah rel: Tidurkan, Tema (swatch gradien), Pengaturan (hanya saat rel terlihat)
    if lay.rail_rect.right > 0 {
        {
            let r = &lay.sleep_button;
            let bisa = app.visible_tabs().iter().any(|&i| {
                i != app.active
                    && app.tabs[i].state == TabState::Awake
                    && !settings::is_whitelisted(&app.awake, &app.tabs[i].url)
            });
            if bisa {
                ghost_icon(p, app, r, Hit::SleepOthers, Icon::Moon, c.dim, &c);
            } else {
                let (cx, cy) = center(r);
                p.icon_alpha(Icon::Moon, cx, cy, 15.0, c.dim, 0.35);
            }
        }
        {
            let r = &lay.theme_button;
            if app.hover == Hit::ThemeButton || (app.settings_open && app.settings_tab == 0) {
                p.round_fill_alpha(r, 8.0, c.hover, 0.65);
            }
            let (cx, cy) = center(r);
            let swatch = rect(cx - s(8), cy - s(8), cx + s(8), cy + s(8));
            p.gradient_round(&swatch, 5.0, c.grad_a, c.grad_b);
            p.round_outline(&swatch, 5.0, c.accent, 1.0);
        }
        {
            let r = &lay.settings_button;
            if app.settings_open {
                p.round_fill(r, 8.0, c.field);
                p.round_outline(r, 8.0, c.hover, 1.0);
            } else if app.hover == Hit::SettingsButton {
                p.round_fill_alpha(r, 8.0, c.hover, 0.55);
            }
            let (cx, cy) = center(r);
            p.icon(
                Icon::Gear,
                cx,
                cy,
                15.0,
                if app.settings_open { c.accent } else { c.dim },
            );
        }
        // Jika sidebar ditutup, gambar tombol + tab baru di rel kiri
        if lay.sidebar_rect.is_none() {
            ghost_icon(p, app, &lay.new_tab, Hit::NewTab, Icon::Plus, c.dim, &c);
        }
    }

    // --- 2. Sidebar Kiri Gaya Linear (216px, bisa di-collapse) ---
    if let Some(sb) = lay.sidebar_rect {
        let peek = force_peek || (app.zen_mode && app.zen_peek);
        // Warna latar sidebar sama persis dengan rel kiri (`c.bar`) agar menyatu & senada;
        // saat peek, biarkan alpha=0 supaya DWM Acrylic gelap transparan 40% tampil bersih.
        if !peek {
            p.fill(&sb, c.bar);
        }
        let sb_line_y0 = if !peek
            && !app.zen_mode
            && lay.find_bar.is_none()
            && !app.settings_open
            && !app.firstrun_open
        {
            s(10)
        } else {
            0
        };
        p.line_alpha(
            (sb.right - 1, sb_line_y0),
            (sb.right - 1, app.client_h),
            c.hover,
            1.0,
            0.45,
        );

        // Header sidebar: nama Ruang aktif + tombol kelola Ruang + lingkaran '+' Tab Baru
        if let Some(hdr) = lay.sidebar_header {
            let title_r = rect(
                hdr.left + s(12),
                hdr.top,
                lay.ruang_button.left - s(4),
                hdr.bottom,
            );
            p.text(
                app.active_ruang_name(),
                &title_r,
                c.text,
                13.5,
                Weight::SemiBold,
                Align::Left,
            );
            // Tombol kelola Ruang (tiga titik horizontal)
            {
                let r = &lay.ruang_button;
                if app.hover == Hit::RuangButton || app.ruang_menu_open {
                    p.round_fill_alpha(r, 6.0, c.hover, 0.7);
                }
                let (cx, cy) = center(r);
                for dx in [-5, 0, 5] {
                    p.ellipse_fill(cx + s(dx), cy, 1.4, 1.4, c.dim);
                }
            }
            // Tombol lingkaran '+' Tab Baru (persis Linear)
            {
                let r = &lay.new_tab;
                p.round_fill(
                    r,
                    999.0,
                    if app.hover == Hit::NewTab {
                        c.hover
                    } else {
                        c.field
                    },
                );
                p.round_outline(r, 999.0, c.hover, 1.0);
                let (cx, cy) = center(r);
                p.icon(Icon::Plus, cx, cy, 13.0, c.text);
            }
            p.line_alpha(
                (sb.left, hdr.bottom - 1),
                (sb.right, hdr.bottom - 1),
                c.hover,
                1.0,
                0.45,
            );
        }

        // Area gulir vertikal Favorit + Tab Terbuka (di-clip agar tidak
        // menimpa header address bar atau footer Ruang di bawah).
        if let Some(sr) = lay.sidebar_scroll_rect {
            p.push_clip(&sr);
        }
        // Bagian Favorit (Bookmark vertikal)
        if let Some(fh) = lay.sidebar_fav_header {
            p.text(
                tr(app, "Favorit", "Favorites"),
                &fh,
                c.dim,
                11.5,
                Weight::SemiBold,
                Align::Left,
            );
            for (i, r) in lay.bookmarks.iter().enumerate() {
                let b = &app.bookmarks[i];
                let hover = app.hover == Hit::Bookmark(i) || app.hover == Hit::BookmarkDelete(i);
                if hover {
                    p.round_fill_alpha(r, 6.0, c.hover, 0.55);
                }
                let fav = rect(r.left + s(6), r.top + s(5), r.left + s(22), r.top + s(21));
                let b_host = crate::app::favicon_host_key(&b.url);
                let drew_fav = app
                    .favicons
                    .get(&b_host)
                    .map(|png| p.favicon(&b_host, png, &fav, 1.0))
                    .unwrap_or(false);
                if !drew_fav {
                    p.round_fill(&fav, 4.0, c.field);
                    p.text(
                        &host_initial(&b.url),
                        &fav,
                        c.accent,
                        10.5,
                        Weight::SemiBold,
                        Align::Center,
                    );
                }
                let label = rect(
                    fav.right + s(7),
                    r.top,
                    r.right - if hover { s(22) } else { s(6) },
                    r.bottom,
                );
                p.text(
                    &b.title,
                    &label,
                    if hover { c.text } else { c.dim },
                    12.5,
                    Weight::Normal,
                    Align::Left,
                );
                if hover {
                    let (cx, cy) = (r.right - s(11), (r.top + r.bottom) / 2);
                    p.icon(
                        Icon::Close,
                        cx,
                        cy,
                        10.0,
                        if app.hover == Hit::BookmarkDelete(i) {
                            c.text
                        } else {
                            c.dim
                        },
                    );
                }
            }
        }

        // Bagian Tab Terbuka (Vertical Tabs gaya Linear)
        if let Some(th) = lay.sidebar_tabs_header {
            p.text(
                tr(app, "Tab Terbuka", "Open Tabs"),
                &th,
                c.dim,
                11.5,
                Weight::SemiBold,
                Align::Left,
            );
        }
        for (i, r) in &lay.tabs {
            let i = *i;
            let tab = &app.tabs[i];
            let active = i == app.active;
            let hover = app.hover == Hit::Tab(i)
                || app.hover == Hit::CloseTab(i)
                || app.hover == Hit::MuteTab(i);
            if active {
                p.round_fill(r, 7.0, c.field);
                p.round_outline(r, 7.0, c.hover, 1.0);
                let accent = rect(r.left + s(2), r.top + s(6), r.left + s(5), r.bottom - s(6));
                if tab.group_color > 0 {
                    let gc = match tab.group_color {
                        1 => 0x6366F1,
                        2 => 0x10B981,
                        3 => 0xF59E0B,
                        4 => 0xF43F5E,
                        _ => 0x06B6D4,
                    };
                    p.round_fill(&accent, 2.0, gc);
                } else if tab.burn {
                    p.round_fill(&accent, 2.0, 0xF97316);
                } else {
                    p.gradient_round(&accent, 2.0, c.grad_a, c.grad_b);
                }
            } else {
                if hover {
                    p.round_fill_alpha(r, 7.0, c.hover, 0.45);
                }
                if tab.group_color > 0 || tab.burn {
                    let accent = rect(r.left + s(2), r.top + s(8), r.left + s(5), r.bottom - s(8));
                    let gc = if tab.burn {
                        0xF97316
                    } else {
                        match tab.group_color {
                            1 => 0x6366F1,
                            2 => 0x10B981,
                            3 => 0xF59E0B,
                            4 => 0xF43F5E,
                            _ => 0x06B6D4,
                        }
                    };
                    p.round_fill(&accent, 2.0, gc);
                }
            }
            let fav = rect(r.left + s(9), r.top + s(6), r.left + s(27), r.top + s(24));
            let t_host = crate::app::favicon_host_key(&tab.url);
            let fav_alpha = if tab.state == TabState::Awake {
                1.0
            } else {
                0.55
            };
            let fav_img = rect(
                fav.left + s(1),
                fav.top + s(1),
                fav.right - s(1),
                fav.bottom - s(1),
            );
            let drew_fav = app
                .favicons
                .get(&t_host)
                .map(|png| p.favicon(&t_host, png, &fav_img, fav_alpha))
                .unwrap_or(false);
            if !drew_fav {
                p.round_fill(&fav, 5.0, if active { c.deep } else { c.hover });
                let fav_color = if tab.state == TabState::Awake {
                    c.text
                } else {
                    theme::lerp(c.dim, c.bar, 0.35)
                };
                p.text(
                    &host_initial(&tab.url),
                    &fav,
                    fav_color,
                    11.0,
                    Weight::SemiBold,
                    Align::Center,
                );
            }
            let title_color = if active {
                c.text
            } else {
                match tab.state {
                    TabState::Awake => c.dim,
                    TabState::LowMemory => theme::lerp(c.dim, c.bar, 0.25),
                    TabState::Sleeping => theme::lerp(c.dim, c.bar, 0.45),
                    TabState::Discarded => theme::lerp(c.dim, c.bar, 0.6),
                }
            };
            let has_audio = tab.playing_audio || tab.muted;
            let pin_w = if tab.pinned { s(16) } else { 0 };
            let audio_w = if has_audio { s(20) } else { 0 };
            let mark_w = if tab.state == TabState::Awake {
                0
            } else {
                s(16)
            };
            let title_rect = rect(
                fav.right + s(8),
                r.top,
                r.right - if active || hover { s(24) } else { s(8) } - pin_w - audio_w - mark_w,
                r.bottom,
            );
            p.text(
                &tab.title,
                &title_rect,
                title_color,
                12.5,
                if active {
                    Weight::SemiBold
                } else {
                    Weight::Normal
                },
                Align::Left,
            );
            let cy = (r.top + r.bottom) / 2;
            let mut right_edge = r.right - if active || hover { s(26) } else { s(6) };
            if has_audio {
                let ax = right_edge - s(9);
                if app.hover == Hit::MuteTab(i) {
                    p.round_fill_alpha(
                        &rect(ax - s(8), cy - s(8), ax + s(8), cy + s(8)),
                        999.0,
                        c.hover,
                        0.9,
                    );
                }
                p.icon(
                    if tab.muted {
                        Icon::VolumeMuted
                    } else {
                        Icon::Volume
                    },
                    ax,
                    cy,
                    11.5,
                    if tab.muted { c.dim } else { c.accent },
                );
                right_edge -= s(20);
            }
            if tab.pinned {
                let px = right_edge - s(7);
                p.icon(Icon::Pin, px, cy, 10.5, c.accent);
                right_edge -= s(16);
            }
            let mark_cx = right_edge - s(6);
            let mark_cy = cy;
            match tab.state {
                TabState::Sleeping => p.icon_filled(Icon::Moon, mark_cx, mark_cy, 12.0, c.dim),
                TabState::Discarded => {
                    p.icon_alpha(Icon::Moon, mark_cx, mark_cy, 12.0, c.dim, 0.55)
                }
                TabState::LowMemory => p.ellipse_fill(mark_cx, mark_cy, 3.0, 3.0, c.accent),
                TabState::Awake => {}
            }
            if active || hover {
                let cx = r.right - s(13);
                let cy = (r.top + r.bottom) / 2;
                if app.hover == Hit::CloseTab(i) {
                    p.round_fill_alpha(
                        &rect(cx - s(8), cy - s(8), cx + s(8), cy + s(8)),
                        999.0,
                        c.hover,
                        0.9,
                    );
                }
                p.icon(
                    Icon::Close,
                    cx,
                    cy,
                    10.5,
                    if app.hover == Hit::CloseTab(i) {
                        c.text
                    } else {
                        c.dim
                    },
                );
            }
        }
        if let Some(sr) = lay.sidebar_scroll_rect {
            p.pop_clip();
            if lay.sidebar_scroll_max > 0 {
                let track_h = (sr.bottom - sr.top).max(1);
                let total_h = track_h + lay.sidebar_scroll_max;
                let thumb_h = ((track_h * track_h) / total_h).max(s(22)).min(track_h);
                let off = app.sidebar_scroll.clamp(0, lay.sidebar_scroll_max);
                let thumb_y = sr.top + ((track_h - thumb_h) * off) / lay.sidebar_scroll_max;
                let thumb = rect(sr.right - s(4), thumb_y, sr.right - s(1), thumb_y + thumb_h);
                p.round_fill_alpha(&thumb, 2.0, c.dim, 0.45);
            }
        }

        // Bagian Ruang di bawah sidebar
        if let Some(rh) = lay.sidebar_ruang_header {
            p.line_alpha(
                (sb.left + s(10), rh.top - s(6)),
                (sb.right - s(10), rh.top - s(6)),
                c.hover,
                1.0,
                0.45,
            );
            p.text(
                tr(app, "Ruang", "Spaces"),
                &rh,
                c.dim,
                11.5,
                Weight::SemiBold,
                Align::Left,
            );
            if let Some(add_r) = lay.sidebar_ruang_add {
                let hover = app.hover == Hit::RuangNew;
                if hover {
                    p.round_fill_alpha(&add_r, 6.0, c.hover, 0.75);
                }
                let (cx, cy) = center(&add_r);
                p.icon(Icon::Plus, cx, cy, 12.0, if hover { c.text } else { c.dim });
            }
            for (id, r) in &lay.ruang_pills {
                let active = *id == app.active_ruang;
                let renaming = app.edit_mode == EditMode::RenameRuang(*id);
                let confirming = app.confirm_delete_ruang == Some(*id);
                let row_hover = matches!(
                    app.hover,
                    Hit::RuangItem(h) | Hit::RuangRename(h) | Hit::RuangDelete(h) if h == *id
                );
                if renaming {
                    p.round_fill(r, 6.0, c.field);
                    p.round_outline(r, 6.0, c.accent, 1.5);
                    continue;
                }
                if active {
                    p.round_fill(r, 6.0, c.field);
                } else if row_hover || confirming {
                    p.round_fill_alpha(r, 6.0, c.hover, 0.45);
                }
                let cy = (r.top + r.bottom) / 2;
                let dot = rect(r.left + s(9), cy - s(3), r.left + s(15), cy + s(3));
                p.round_fill(&dot, 2.0, if active { c.accent } else { c.dim });
                let name = app
                    .ruangs
                    .iter()
                    .find(|x| x.id == *id)
                    .map(|x| x.name.as_str())
                    .unwrap_or("Ruang");
                let right_pad = if row_hover || confirming { s(40) } else { s(8) };
                let label = rect(r.left + s(22), r.top, r.right - right_pad, r.bottom);
                p.text(
                    name,
                    &label,
                    if active || row_hover { c.text } else { c.dim },
                    12.5,
                    if active {
                        Weight::SemiBold
                    } else {
                        Weight::Normal
                    },
                    Align::Left,
                );
                if row_hover || confirming {
                    // Tombol Rename (pensil/kapsul mini)
                    let rcx = r.right - s(29);
                    if app.hover == Hit::RuangRename(*id) {
                        p.round_fill_alpha(
                            &rect(rcx - s(8), cy - s(8), rcx + s(8), cy + s(8)),
                            4.0,
                            c.hover,
                            0.9,
                        );
                    }
                    p.icon(
                        Icon::Kapsul,
                        rcx,
                        cy,
                        10.5,
                        if app.hover == Hit::RuangRename(*id) {
                            c.text
                        } else {
                            c.dim
                        },
                    );
                    // Tombol Hapus (x) bila lebih dari 1 ruang
                    if app.ruangs.len() > 1 {
                        let dcx = r.right - s(11);
                        let del_hot = app.hover == Hit::RuangDelete(*id) || confirming;
                        if del_hot {
                            p.round_fill_alpha(
                                &rect(dcx - s(8), cy - s(8), dcx + s(8), cy + s(8)),
                                4.0,
                                if confirming { 0xef4444 } else { c.hover },
                                if confirming { 0.85 } else { 0.9 },
                            );
                        }
                        p.icon(
                            Icon::Close,
                            dcx,
                            cy,
                            10.0,
                            if del_hot { 0xffffff } else { c.dim },
                        );
                    }
                }
            }
            if let Some(inp) = lay.sidebar_ruang_input {
                p.round_fill(&inp, 6.0, c.field);
                p.round_outline(&inp, 6.0, c.accent, 1.5);
            }
        }
    }

    // --- 3. Baris Atas Fallback (hanya digambar saat chrome_h > 0,
    // yaitu saat sidebar ditutup atau halaman Pengaturan terbuka) ---
    if lay.chrome_h > 0 {
        p.fill(&rect(lay.left_w, 0, app.client_w, lay.chrome_h), c.bar);
        let top_line_x0 = if !app.zen_mode
            && lay.find_bar.is_none()
            && !app.settings_open
            && !app.firstrun_open
            && lay.left_w > 0
        {
            lay.left_w + s(10)
        } else {
            (lay.left_w - 1).max(0)
        };
        p.line_alpha(
            (top_line_x0, lay.chrome_h - 1),
            (app.client_w, lay.chrome_h - 1),
            c.hover,
            1.0,
            0.45,
        );
    }
    for (r, hit, icon, enabled) in [
        (lay.back, Hit::Back, Icon::Back, app.can_back()),
        (lay.forward, Hit::Forward, Icon::Forward, app.can_forward()),
        (lay.reload, Hit::Reload, Icon::Reload, true),
        (lay.home, Hit::Home, Icon::Home, true),
    ] {
        if enabled {
            ghost_icon(p, app, &r, hit, icon, c.text, &c);
        } else {
            let (cx, cy) = center(&r);
            p.icon_alpha(icon, cx, cy, 14.0, c.dim, 0.4);
        }
    }

    // Address pill (di dalam sidebar saat Opsi B aktif, atau di strip atas saat collapse)
    let addr_radius = if lay.sidebar_rect.is_some() {
        8.0
    } else {
        999.0
    };
    p.round_fill(&lay.address, addr_radius, c.field);
    p.round_outline(
        &lay.address,
        addr_radius,
        if app.address_focused {
            c.accent
        } else {
            c.hover
        },
        if app.address_focused { 1.5 } else { 1.0 },
    );
    {
        let url = app
            .tabs
            .get(app.active)
            .map(|t| t.url.as_str())
            .unwrap_or("");
        let icon = if url.starts_with("https://") {
            Icon::Lock
        } else {
            Icon::Search
        };
        let cy = (lay.address.top + lay.address.bottom) / 2;
        p.icon(icon, lay.address.left + s(16), cy, 13.0, c.dim);
        if force_peek || app.edit_mode != EditMode::Address {
            let r = rect(
                lay.address.left + s(32),
                lay.address.top,
                lay.bookmark_star.left - s(6),
                lay.address.bottom,
            );
            p.text(
                url,
                &r,
                if force_peek { c.text } else { c.dim },
                12.5,
                Weight::Normal,
                Align::Left,
            );
        }
    }
    if let Some(chip_rect) = lay.purpose_chip {
        if let Some(tab) = app.tabs.get(app.active) {
            p.round_fill_alpha(&chip_rect, 999.0, c.hover, 0.75);
            p.ellipse_fill(
                chip_rect.left + s(10),
                (chip_rect.top + chip_rect.bottom) / 2,
                3.0,
                3.0,
                c.accent,
            );
            let label = rect(
                chip_rect.left + s(18),
                chip_rect.top,
                chip_rect.right - s(8),
                chip_rect.bottom,
            );
            p.text(
                &tab.purpose,
                &label,
                c.dim,
                11.5,
                Weight::Normal,
                Align::Left,
            );
        }
    }
    {
        let r = &lay.bookmark_star;
        if app.hover == Hit::BookmarkStar {
            p.round_fill_alpha(r, 999.0, c.hover, 0.7);
        }
        let (cx, cy) = center(r);
        if app.active_bookmarked() {
            p.icon_filled(Icon::Star, cx, cy, 14.0, c.accent);
        } else {
            p.icon(Icon::Star, cx, cy, 14.0, c.dim);
        }
    }

    // Tombol Buat Kapsul ramping
    {
        let r = &lay.kapsul_button;
        p.gradient_round(r, 999.0, c.deep, c.grad_a);
        p.round_outline(r, 999.0, c.grad_b, 1.0);
        if app.pressed == Hit::KapsulButton {
            p.round_fill_alpha(r, 999.0, 0x000000, 0.18);
        } else if app.hover == Hit::KapsulButton {
            p.round_fill_alpha(r, 999.0, 0xffffff, 0.10);
        }
        let cy = (r.top + r.bottom) / 2;
        if r.right - r.left > s(54) {
            p.icon(Icon::Kapsul, r.left + s(15), cy, 13.5, 0xffffff);
            let label = rect(r.left + s(26), r.top, r.right - s(6), r.bottom);
            p.text(
                tr(app, "Buat Kapsul", "Capsule"),
                &label,
                0xffffff,
                12.0,
                Weight::SemiBold,
                Align::Left,
            );
        } else {
            p.icon(Icon::Kapsul, (r.left + r.right) / 2, cy, 14.0, 0xffffff);
        }
    }

    // Meter RAM mini (bisa diklik untuk membuka panel Mode Hemat & RAM)
    if lay.meter.right > lay.meter.left && (app.show_meter || app.savings.is_some()) {
        if app.hover == Hit::Meter || (app.panel_open && app.panel_tab == PanelTab::Hemat) {
            p.round_fill_alpha(&lay.meter, 6.0, c.hover, 0.55);
        }
        let meter_text = if let Some((text, _)) = &app.savings {
            text.clone()
        } else if let Some(bytes) = app.ram_bytes {
            format!("±{}", hemat::format_ram(bytes))
        } else {
            "RAM".to_string()
        };
        let cy = (lay.meter.top + lay.meter.bottom) / 2;
        p.icon(Icon::Leaf, lay.meter.left + s(9), cy, 13.0, c.accent);
        let bar_w = s(32);
        let label = rect(
            lay.meter.left + s(20),
            lay.meter.top,
            lay.meter.right - bar_w - s(8),
            lay.meter.bottom,
        );
        p.text(
            &meter_text,
            &label,
            c.dim,
            11.5,
            Weight::Normal,
            Align::Left,
        );
        let track = rect(
            lay.meter.right - bar_w - s(4),
            cy - s(2),
            lay.meter.right - s(4),
            cy + s(2),
        );
        p.round_fill(&track, 2.0, c.hover);
        let fill_frac = app
            .ram_bytes
            .map(|b| (b as f32 / (1536.0 * 1024.0 * 1024.0)).clamp(0.18, 1.0))
            .unwrap_or(0.35);
        let fill_w = ((track.right - track.left) as f32 * fill_frac).round() as i32;
        let garis = rect(
            track.left,
            track.top,
            track.left + fill_w.max(s(6)),
            track.bottom,
        );
        p.gradient_round(&garis, 2.0, c.grad_a, c.grad_b);
    }

    // Tombol Panel Kanan (Jejak/AI)
    {
        let r = &lay.panel_button;
        if app.panel_open && !app.settings_open {
            p.round_fill_alpha(r, 999.0, c.hover, 0.85);
        } else if app.hover == Hit::PanelButton {
            p.round_fill_alpha(r, 999.0, c.hover, 0.55);
        }
        let cy = (r.top + r.bottom) / 2;
        let icon_x = if r.right - r.left > s(54) {
            r.left + s(14)
        } else {
            (r.left + r.right) / 2
        };
        p.icon(
            Icon::Panel,
            icon_x,
            cy,
            14.0,
            if app.panel_open && !app.settings_open {
                c.accent
            } else {
                c.text
            },
        );
        if r.right - r.left > s(54) {
            let label = rect(r.left + s(25), r.top, r.right - s(6), r.bottom);
            p.text(
                tr(app, "Jejak", "Trail"),
                &label,
                c.text,
                12.0,
                Weight::Normal,
                Align::Left,
            );
        }
        if app.pantau_changed_unread() {
            p.ellipse_fill(r.right - s(7), r.top + s(6), 3.0, 3.0, 0x22c55e);
        }
    }

    // Tombol Ekstensi (puzzle) di toolbar atas (mode lipat) atau rel kiri (mode sidebar)
    if lay.ext_button.right > lay.ext_button.left {
        let r = &lay.ext_button;
        let ext_open = app.panel_open && app.panel_tab == PanelTab::Ekstensi && !app.settings_open;
        if ext_open {
            p.round_fill_alpha(r, 999.0, c.hover, 0.85);
        } else if app.hover == Hit::ExtButton {
            p.round_fill_alpha(r, 999.0, c.hover, 0.55);
        }
        let cx = (r.left + r.right) / 2;
        let cy = (r.top + r.bottom) / 2;
        p.icon(
            Icon::Extensions,
            cx,
            cy,
            14.0,
            if ext_open { c.accent } else { c.text },
        );
        if app.extensions.iter().any(|e| e.enabled) {
            p.ellipse_fill(r.right - s(7), r.top + s(6), 3.0, 3.0, 0x22c55e);
        }
    }

    // Ikon ekstensi yang di-pin (toolbar atas saat lipat, atau rel kiri saat sidebar terbuka)
    for (i, (_, name, r)) in lay.pinned_exts.iter().enumerate() {
        let hovered = app.hover == Hit::PinnedExt(i);
        p.round_fill_alpha(r, 8.0, c.hover, if hovered { 0.9 } else { 0.45 });
        let mono = crate::panel_ui::ext_monogram(name);
        p.text(
            &mono,
            r,
            if hovered { c.accent } else { c.text },
            10.5,
            Weight::Bold,
            Align::Center,
        );
    }

    // Tombol jendela gambar sendiri (— □ ×)
    for (r, hit, icon) in [
        (lay.minimize, Hit::Minimize, Icon::Minimize),
        (
            lay.maximize,
            Hit::Maximize,
            if app.is_maximized {
                Icon::Restore
            } else {
                Icon::Maximize
            },
        ),
        (lay.close_window, Hit::CloseWindow, Icon::Close),
    ] {
        let hover = app.hover == hit;
        let pressed = app.pressed == hit;
        if hit == Hit::CloseWindow && (hover || pressed) {
            p.fill_alpha(&r, 0xe81123, if pressed { 0.75 } else { 1.0 });
        } else if pressed {
            p.fill_alpha(&r, c.hover, 0.95);
        } else if hover {
            p.fill_alpha(&r, c.hover, 0.6);
        }
        let (cx, cy) = center(&r);
        let col = if hit == Hit::CloseWindow && (hover || pressed) {
            0xffffff
        } else {
            c.text
        };
        p.icon(icon, cx, cy, 14.0, col);
    }

    // Garis bawah tipis baris atas sudah digambar di atas saat chrome_h > 0.

    // Bilah Cari di Halaman (Ctrl+F) di atas WebView2.
    if let Some(bar) = lay.find_bar {
        p.fill(&bar, c.bar);
        p.line(
            bar.left,
            bar.bottom - 1,
            bar.right,
            bar.bottom - 1,
            c.hover,
            1.0,
        );
        if let Some(inp) = lay.find_input {
            p.round_fill(&inp, 7.0, c.field);
            p.round_outline(&inp, 7.0, c.accent, 1.0);
        }
        if let (Some(inp), Some(prev_r)) = (lay.find_input, lay.find_prev) {
            let status_r = rect(inp.right + s(6), bar.top, prev_r.left - s(4), bar.bottom);
            let txt = if app.find_status.is_empty() {
                tr(app, "Cari...", "Find...")
            } else {
                app.find_status.as_str()
            };
            p.text(txt, &status_r, c.dim, 12.0, Weight::Normal, Align::Center);
        }
        if let Some(r) = lay.find_prev {
            ghost_icon(p, app, &r, Hit::FindPrev, Icon::Back, c.text, &c);
        }
        if let Some(r) = lay.find_next {
            ghost_icon(p, app, &r, Hit::FindNext, Icon::Forward, c.text, &c);
        }
        if let Some(r) = lay.find_close {
            ghost_icon(p, app, &r, Hit::FindClose, Icon::Close, c.dim, &c);
        }
    }

    if lay.panel.is_some() {
        draw_panel(p, app, &lay, &c);
    }
    if lay.settings_panel.is_some() {
        draw_settings(p, app, &lay, &c);
    }
    if lay.firstrun_card.is_some() {
        draw_firstrun(p, app, &lay, &c);
    }

    // Cincin fokus keyboard di atas segalanya.
    if app.focus_hit != Hit::None {
        if let Some(r) = hit_rect(app, app.focus_hit) {
            let ring = rect(r.left - s(2), r.top - s(2), r.right + s(2), r.bottom + s(2));
            p.round_outline(&ring, 8.0, c.accent, 1.5);
        }
    }
}

/// Header bersih 42px panel samping (tanpa 7 tab); isi di bawahnya
/// dirender WebView2 (AI Chat atau PanelView HTML/CSS modern).
fn draw_panel(p: &mut Painter, app: &App, lay: &Layout, c: &Colors) {
    let s = |v: i32| app.scale(v);
    let Some(panel) = lay.panel else {
        return;
    };
    p.fill(&panel, c.page);
    p.line(
        panel.left,
        panel.top,
        panel.left,
        panel.bottom,
        c.hover,
        1.0,
    );

    let hdr_h = s(42);
    p.fill(
        &rect(panel.left + 1, panel.top, panel.right, panel.top + hdr_h),
        c.bar,
    );
    p.line(
        panel.left,
        panel.top + hdr_h,
        panel.right,
        panel.top + hdr_h,
        c.hover,
        1.0,
    );

    let title = match app.panel_tab {
        PanelTab::Ai => "AI",
        PanelTab::Prompt => "Prompt",
        PanelTab::Kapsul | PanelTab::Klaim => tr(app, "Catatan", "Notes"),
        PanelTab::Jejak => tr(app, "Jejak", "Trail"),
        PanelTab::Pantau => tr(app, "Pantau", "Watch"),
        PanelTab::Izin => tr(app, "Izin Situs", "Permissions"),
        PanelTab::Hemat => tr(app, "Mode Hemat & RAM", "Memory & RAM"),
        PanelTab::Unduhan => tr(app, "Unduhan", "Downloads"),
        PanelTab::Byok => "BYOK AI",
        PanelTab::Ekstensi => tr(app, "Ekstensi", "Extensions"),
    };
    let title_right = lay
        .panel_ai_send
        .or(lay.panel_close)
        .map(|r| r.left - s(6))
        .unwrap_or(panel.right - s(40));
    let title_r = rect(
        panel.left + s(14),
        panel.top,
        title_right,
        panel.top + hdr_h,
    );
    p.text(title, &title_r, c.text, 13.5, Weight::SemiBold, Align::Left);

    if let Some(r) = lay.panel_ai_send {
        let hover = app.hover == Hit::PanelAiSend;
        p.gradient_round(&r, 6.0, c.deep, c.grad_a);
        if hover {
            p.round_fill_alpha(&r, 6.0, 0xffffff, 0.12);
        }
        p.text(
            tr(app, "Kirim", "Send"),
            &r,
            0xffffff,
            11.5,
            Weight::SemiBold,
            Align::Center,
        );
    }
    if let Some(r) = lay.panel_ai_prompt {
        let hover = app.hover == Hit::PanelAiPrompt;
        p.round_fill(&r, 6.0, if hover { c.hover } else { c.field });
        p.round_outline(&r, 6.0, c.hover, 1.0);
        p.text("Prompt", &r, c.text, 11.5, Weight::Normal, Align::Center);
    }
    if let Some(r) = lay.panel_ai_service {
        let hover = app.hover == Hit::PanelAiService;
        p.round_fill(&r, 6.0, if hover { c.hover } else { c.field });
        p.round_outline(&r, 6.0, c.hover, 1.0);
        p.text(
            app.ai_service.name(app.language.is_en()),
            &r,
            c.dim,
            11.0,
            Weight::Normal,
            Align::Center,
        );
    }
    if let Some(r) = lay.panel_close {
        let hover = app.hover == Hit::PanelClose;
        if hover {
            p.round_fill_alpha(&r, 999.0, c.hover, 0.75);
        }
        let (cx, cy) = center(&r);
        p.icon(
            Icon::Close,
            cx,
            cy,
            12.0,
            if hover { c.text } else { c.dim },
        );
    }
}

/// Panel Pengaturan: banner tema + lima bagian (+AI), baris datar.
fn draw_settings(p: &mut Painter, app: &App, lay: &Layout, c: &Colors) {
    let s = |v: i32| app.scale(v);
    let Some(panel) = lay.settings_panel else {
        return;
    };
    p.fill(&panel, c.page);
    p.line(panel.left, panel.top, panel.right, panel.top, c.hover, 1.0);

    // --- Sidebar kiri Pengaturan ---
    if let Some(side) = lay.settings_sidebar {
        p.fill(&side, c.bar);
        p.line(
            side.right - 1,
            side.top,
            side.right - 1,
            side.bottom,
            c.hover,
            1.0,
        );
        let title_r = rect(
            side.left + s(18),
            side.top + s(14),
            side.right - s(44),
            side.top + s(42),
        );
        p.text(
            tr(app, "Pengaturan", "Settings"),
            &title_r,
            c.text,
            15.0,
            Weight::SemiBold,
            Align::Left,
        );
        let labels = [
            tr(app, "Tampilan", "Appearance"),
            tr(app, "Awal & Pencarian", "Startup & Search"),
            tr(app, "Mode Hemat & RAM", "Memory Saver"),
            tr(app, "Privasi & Izin", "Privacy & Permissions"),
            "AI",
            tr(app, "Data & Tentang", "Data & About"),
        ];
        for (hit, r) in &lay.settings_sidebar_hits {
            let hover = app.hover == *hit;
            match *hit {
                Hit::SettingsClose => {
                    if hover {
                        p.round_fill_alpha(r, 999.0, c.hover, 0.8);
                    }
                    let (cx, cy) = center(r);
                    p.icon(
                        Icon::Close,
                        cx,
                        cy,
                        13.0,
                        if hover { c.text } else { c.dim },
                    );
                }
                Hit::SettingsTab(idx) => {
                    let active = app.settings_tab == idx;
                    if active {
                        p.round_fill(r, 8.0, c.field);
                        let bar = rect(r.left + s(3), r.top + s(8), r.left + s(6), r.bottom - s(8));
                        p.gradient_round(&bar, 2.0, c.grad_a, c.grad_b);
                    } else if hover {
                        p.round_fill_alpha(r, 8.0, c.hover, 0.55);
                    }
                    let tr_rect = rect(r.left + s(16), r.top, r.right - s(8), r.bottom);
                    p.text(
                        labels.get(idx).copied().unwrap_or(""),
                        &tr_rect,
                        if active || hover { c.text } else { c.dim },
                        13.0,
                        if active {
                            Weight::SemiBold
                        } else {
                            Weight::Normal
                        },
                        Align::Left,
                    );
                }
                _ => {}
            }
        }
    }

    let body = lay
        .settings_sidebar
        .map(|side| rect(side.right, panel.top, panel.right, panel.bottom))
        .unwrap_or(panel);
    p.push_clip(&body);

    // Kartu pembungkus kontainer Pengaturan
    for card in &lay.settings_cards {
        if card.bottom <= body.top || card.top >= body.bottom {
            continue;
        }
        p.round_fill(card, 12.0, c.field);
        p.round_outline(card, 12.0, c.hover, 1.0);
    }

    if let Some(banner) = lay.settings_banner {
        if banner.bottom > body.top && banner.top < body.bottom {
            p.gradient_round(&banner, 14.0, c.deep, c.grad_b);
            draw_settings_pixel_art(p, &banner, app, app.settings_tab);
            let (b_title, b_sub) = match app.settings_tab {
                0 => (
                    tr(app, "Tampilan", "Appearance"),
                    tr(
                        app,
                        "Tema, warna, dan tampilan antarmuka",
                        "Themes, colors, and interface layout",
                    ),
                ),
                1 => (
                    tr(app, "Awal & Pencarian", "Startup & Search"),
                    tr(
                        app,
                        "Mesin pencari bawaan dan perilaku saat dibuka",
                        "Default search engine and startup behavior",
                    ),
                ),
                2 => (
                    tr(app, "Mode Hemat & RAM", "Memory Saver"),
                    tr(
                        app,
                        "Tidur tab otomatis, batas RAM, dan optimasi mesin",
                        "Tab sleep timers, RAM limits, and engine tuning",
                    ),
                ),
                3 => (
                    tr(app, "Privasi & Izin", "Privacy & Permissions"),
                    tr(
                        app,
                        "Pemblokir iklan, DNS over HTTPS, dan izin situs",
                        "Ad blocker, DNS over HTTPS, and site permissions",
                    ),
                ),
                4 => (
                    tr(app, "Asisten AI", "AI Assistant"),
                    tr(
                        app,
                        "Panel samping AI web dan asisten BYOK lokal",
                        "Web AI side panel and local BYOK assistant",
                    ),
                ),
                _ => (
                    tr(app, "Data & Tentang", "Data & About"),
                    tr(
                        app,
                        "Cadangan data, migrasi browser, dan pembaruan",
                        "Backups, browser migration, and verified updates",
                    ),
                ),
            };
            let title = rect(
                banner.left + s(24),
                banner.top + s(18),
                banner.left + s(400),
                banner.top + s(50),
            );
            p.text(
                b_title,
                &title,
                0xffffff,
                22.0,
                Weight::SemiBold,
                Align::Left,
            );
            let sub = rect(
                banner.left + s(24),
                banner.top + s(54),
                banner.left + s(440),
                banner.bottom - s(14),
            );
            p.text(b_sub, &sub, 0xe4e4e7, 12.5, Weight::Normal, Align::Left);
        }
    }

    for (title, r) in &lay.settings_headers {
        if r.bottom <= body.top || r.top >= body.bottom {
            continue;
        }
        let label = rect(r.left + s(2), r.top, r.right, r.bottom);
        p.text(title, &label, c.text, 14.0, Weight::SemiBold, Align::Left);
    }

    let mut awake_seen = 0usize;
    for (hit, r) in &lay.settings_hits {
        if r.bottom <= body.top || r.top >= body.bottom {
            if let Hit::AwakeDelete(_) = hit {
                awake_seen += 1;
            }
            continue;
        }
        let hover = app.hover == *hit;
        match *hit {
            Hit::ThemeCard(i) => theme_card(p, app, r, i, c, true),
            Hit::ToggleBookmarks => setting_toggle(
                p,
                app,
                r,
                tr(app, "Baris bookmark", "Bookmarks bar"),
                app.show_bookmarks,
                hover,
                c,
            ),
            Hit::ToggleMeter => setting_toggle(
                p,
                app,
                r,
                tr(app, "Meter RAM", "RAM meter"),
                app.show_meter,
                hover,
                c,
            ),
            Hit::ToggleFullScreen => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "FullScreen (sembunyikan rel kiri · Ctrl+Shift+B)",
                    "FullScreen (hide left rail · Ctrl+Shift+B)",
                ),
                app.zen_mode,
                hover,
                c,
            ),
            Hit::ForceDarkToggle => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "Paksa Mode Gelap di Halaman Web (Force Dark)",
                    "Force Dark Mode on Web Pages",
                ),
                app.force_dark,
                hover,
                c,
            ),
            Hit::ZoomChoice(i) => {
                let pct = settings::ZOOM_CHOICES[i];
                chip(
                    p,
                    app,
                    r,
                    &format!("{pct}%"),
                    app.default_zoom == pct,
                    hover,
                    c,
                );
            }
            Hit::LanguageChoice(en) => chip(
                p,
                app,
                r,
                if en { "English" } else { "Bahasa Indonesia" },
                app.language.is_en() == en,
                hover,
                c,
            ),
            Hit::ShortcutRow(i) => {
                let (label, key) = match i {
                    0 => (
                        tr(app, "Buka / tutup sidebar kiri", "Toggle left sidebar"),
                        "Ctrl+B",
                    ),
                    1 => (
                        tr(
                            app,
                            "FullScreen (sembunyikan rel kiri)",
                            "FullScreen (hide left rail)",
                        ),
                        "Ctrl+Shift+B",
                    ),
                    2 => (
                        tr(app, "FullScreen layar penuh monitor", "Monitor fullscreen"),
                        "F11",
                    ),
                    3 => (tr(app, "Cari di halaman", "Find in page"), "Ctrl+F"),
                    4 => (
                        tr(app, "Buka kembali tab tertutup", "Reopen closed tab"),
                        "Ctrl+Shift+T",
                    ),
                    5 => (
                        tr(
                            app,
                            "Jendela Privat (InPrivate)",
                            "Private Window (InPrivate)",
                        ),
                        "Ctrl+Shift+N",
                    ),
                    6 => (
                        tr(app, "Tangkap Kapsul Bukti", "Capture Evidence Capsule"),
                        "Ctrl+Shift+K",
                    ),
                    _ => (tr(app, "Panel AI", "AI Panel"), "Ctrl+Shift+A"),
                };
                setting_row(p, app, r, label, key, false, c);
            }
            Hit::SearchEngine(i) => chip(
                p,
                app,
                r,
                SearchEngine::ALL[i].name(),
                app.search.index() == i,
                hover,
                c,
            ),
            Hit::StartupRestore(restore) => chip(
                p,
                app,
                r,
                if restore {
                    tr(
                        app,
                        "Pulihkan ruang & tab terakhir",
                        "Restore last spaces & tabs",
                    )
                } else {
                    tr(app, "Halaman awal baru", "New start page")
                },
                app.startup_restore == restore,
                hover,
                c,
            ),
            Hit::HematToggle => setting_toggle(
                p,
                app,
                r,
                tr(app, "Mode Hemat", "Memory Saver"),
                app.hemat_enabled,
                hover,
                c,
            ),
            Hit::IdleChoice(i) => {
                let val = hemat::IDLE_CHOICES[i];
                let label = if val == 0 {
                    tr(app, "Tidur: mati", "Sleep: off").to_string()
                } else if val == hemat::IDLE_30S {
                    tr(app, "30 dtk", "30 sec").to_string()
                } else {
                    format!("{val} {}", tr(app, "mnt", "min"))
                };
                chip(p, app, r, &label, app.idle_minutes == val, hover, c);
            }
            Hit::DiscardChoice(i) => {
                let menit = settings::DISCARD_CHOICES[i];
                let label = if menit == 0 {
                    tr(app, "Discard: mati", "Discard: off").to_string()
                } else {
                    format!("Discard {menit} {}", tr(app, "mnt", "min"))
                };
                chip(p, app, r, &label, app.discard_minutes == menit, hover, c);
            }
            Hit::MemLimitChoice(i) => {
                let mb = settings::MEM_LIMIT_CHOICES[i];
                let label = if mb == 0 {
                    tr(app, "Mati", "Off").to_string()
                } else if mb >= 1024 {
                    format!("{:.1} GB", mb as f32 / 1024.0)
                } else {
                    format!("{mb} MB")
                };
                chip(p, app, r, &label, app.mem_limit_mb == mb, hover, c);
            }
            Hit::RamCacheToggle => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "Cache RAM saja (hemat disk, butuh restart)",
                    "RAM-only cache (minimal disk cache, restart required)",
                ),
                app.ram_cache,
                hover,
                c,
            ),
            Hit::NoGpuToggle => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "Nonaktifkan GPU Chromium (hemat RAM, butuh restart)",
                    "Disable Chromium GPU (lower RAM, restart required)",
                ),
                app.no_gpu,
                hover,
                c,
            ),
            Hit::AwakeDelete(_) => {
                let domain = app.awake.get(awake_seen).cloned().unwrap_or_default();
                awake_seen += 1;
                setting_row(
                    p,
                    app,
                    r,
                    &domain,
                    tr(app, "klik untuk hapus", "click to remove"),
                    hover,
                    c,
                );
            }
            Hit::AwakeAdd => {
                p.round_fill(
                    r,
                    8.0,
                    if app.edit_mode == EditMode::AwakeDomain {
                        c.hover
                    } else {
                        c.bar
                    },
                );
                p.round_outline(r, 8.0, c.hover, 1.0);
                if app.edit_mode != EditMode::AwakeDomain {
                    let label = rect(r.left + s(12), r.top, r.right - s(8), r.bottom);
                    p.text(
                        tr(
                            app,
                            "+ Tambah domain, mis. web.whatsapp.com",
                            "+ Add domain, e.g. web.whatsapp.com",
                        ),
                        &label,
                        c.dim,
                        12.5,
                        Weight::Normal,
                        Align::Left,
                    );
                }
            }
            Hit::BlockTrackersToggle => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "Blokir pelacak & iklan ringan",
                    "Block trackers & light ads",
                ),
                app.block_trackers,
                hover,
                c,
            ),
            Hit::AdblockAllowDelete(i) => {
                let domain = app.adblock_allow.get(i).cloned().unwrap_or_default();
                setting_row(
                    p,
                    app,
                    r,
                    &domain,
                    tr(
                        app,
                        "klik untuk aktifkan blokir lagi",
                        "click to re-enable blocking",
                    ),
                    hover,
                    c,
                );
            }
            Hit::ForceHttpsToggle => setting_toggle(
                p,
                app,
                r,
                tr(app, "Paksa HTTPS", "Force HTTPS"),
                app.force_https,
                hover,
                c,
            ),
            Hit::StripTrackersToggle => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "Bersihkan parameter tracker URL",
                    "Strip URL tracker parameters",
                ),
                app.strip_trackers,
                hover,
                c,
            ),
            Hit::DohToggle => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "DNS over HTTPS (DoH) otomatis",
                    "Automatic DNS over HTTPS (DoH)",
                ),
                app.doh_enabled,
                hover,
                c,
            ),
            Hit::PasswordAutosaveToggle => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "Simpan sandi & isi otomatis",
                    "Save passwords & autofill",
                ),
                app.password_autosave,
                hover,
                c,
            ),
            Hit::BlockAutoplayToggle => setting_toggle(
                p,
                app,
                r,
                tr(app, "Blokir autoplay media", "Block media autoplay"),
                app.block_autoplay,
                hover,
                c,
            ),
            Hit::ClearOnExitToggle => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "Hapus data otomatis saat keluar",
                    "Clear browsing data on exit",
                ),
                app.clear_on_exit,
                hover,
                c,
            ),
            Hit::ClearData => setting_row(
                p,
                app,
                r,
                tr(app, "Hapus data browsing", "Clear browsing data"),
                if app.confirm_clear_data {
                    tr(app, "klik lagi untuk menghapus", "click again to clear")
                } else {
                    ""
                },
                hover,
                c,
            ),
            Hit::OpenDataFolder => setting_row(
                p,
                app,
                r,
                tr(app, "Folder data", "Data folder"),
                &app.data_dir_text(),
                hover,
                c,
            ),
            Hit::ImportBookmarksEdgeChrome => setting_row(
                p,
                app,
                r,
                tr(
                    app,
                    "Import Bookmark & Riwayat (13 Browser)",
                    "Import Bookmarks & History (13 Browsers)",
                ),
                tr(
                    app,
                    "Chrome, Edge, Brave, Firefox, Zen, dll.",
                    "Chrome, Edge, Brave, Firefox, Zen, etc.",
                ),
                hover,
                c,
            ),
            Hit::ImportBookmarksHtml => setting_row(
                p,
                app,
                r,
                tr(app, "Import Bookmark HTML", "Import HTML Bookmarks"),
                tr(
                    app,
                    "pilih berkas bookmarks.html",
                    "choose bookmarks.html file",
                ),
                hover,
                c,
            ),
            Hit::ExportBookmarksHtml => setting_row(
                p,
                app,
                r,
                tr(app, "Ekspor Bookmark ke HTML", "Export Bookmarks to HTML"),
                tr(
                    app,
                    "simpan format Netscape HTML",
                    "save Netscape HTML format",
                ),
                hover,
                c,
            ),
            Hit::ImportPasswordsCsv => setting_row(
                p,
                app,
                r,
                tr(app, "Import Sandi (CSV)", "Import Passwords (CSV)"),
                tr(
                    app,
                    "simpan aman ke Windows Credential Manager",
                    "store securely in Windows Credential Manager",
                ),
                hover,
                c,
            ),
            Hit::DownloadAskToggle => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "Tanya lokasi simpan sebelum mengunduh",
                    "Ask where to save each file before downloading",
                ),
                app.download_ask_path,
                hover,
                c,
            ),
            Hit::DownloadDirChoose => {
                let sub = if app.download_dir.is_empty() {
                    tr(app, "Bawaan (Downloads)", "Default (Downloads)")
                } else {
                    &app.download_dir
                };
                setting_row(
                    p,
                    app,
                    r,
                    tr(app, "Folder Unduhan Kustom", "Custom Download Folder"),
                    sub,
                    hover,
                    c,
                );
            }
            Hit::ExportMarkdown => setting_row(
                p,
                app,
                r,
                tr(
                    app,
                    "Ekspor Catatan ke Markdown",
                    "Export Notes to Markdown",
                ),
                tr(
                    app,
                    "Kapsul & Klaim ruang aktif",
                    "Active space Capsules & Claims",
                ),
                hover,
                c,
            ),
            Hit::OpenPrivateWindow => setting_row(
                p,
                app,
                r,
                tr(
                    app,
                    "Jendela Privat (InPrivate)",
                    "Private Window (InPrivate)",
                ),
                "Ctrl+Shift+N",
                hover,
                c,
            ),
            Hit::CheckUpdates => {
                let status = app.update_status_text();
                setting_row(
                    p,
                    app,
                    r,
                    tr(
                        app,
                        "Periksa Pembaruan (GitHub Releases · SHA-256)",
                        "Check for Updates (GitHub Releases · SHA-256)",
                    ),
                    &status,
                    hover,
                    c,
                );
            }
            Hit::OpenIzinPanel => {
                let value = if app.izins.is_empty() {
                    tr(
                        app,
                        "belum ada izin tercatat",
                        "no permissions recorded yet",
                    )
                    .to_string()
                } else {
                    format!(
                        "{} {}",
                        app.izins.len(),
                        tr(app, "keputusan tersimpan", "saved decisions")
                    )
                };
                setting_row(
                    p,
                    app,
                    r,
                    tr(app, "Izin Terlihat", "Visible Permissions"),
                    &value,
                    hover,
                    c,
                );
            }
            Hit::AiServiceChoice(i) => chip(
                p,
                app,
                r,
                AiService::ALL[i].name(app.language.is_en()),
                app.ai_service.index() == i,
                hover,
                c,
            ),
            Hit::AiCustomUrl => {
                p.round_fill(
                    r,
                    8.0,
                    if app.edit_mode == EditMode::AiCustomUrl {
                        c.hover
                    } else {
                        c.bar
                    },
                );
                p.round_outline(r, 8.0, c.hover, 1.0);
                if app.edit_mode != EditMode::AiCustomUrl {
                    let label = rect(r.left + s(12), r.top, r.right - s(8), r.bottom);
                    let teks = if app.ai_custom_url.trim().is_empty() {
                        tr(
                            app,
                            "+ URL kustom layanan AI, mis. ai.example.com",
                            "+ Custom AI service URL, e.g. ai.example.com",
                        )
                        .to_string()
                    } else {
                        app.ai_custom_url.clone()
                    };
                    p.text(&teks, &label, c.dim, 12.5, Weight::Normal, Align::Left);
                }
            }
            Hit::OpenAiPanel => setting_row(
                p,
                app,
                r,
                tr(app, "Panel AI", "AI panel"),
                &format!(
                    "{} · {}",
                    app.ai_service.name(app.language.is_en()),
                    tr(app, "klik untuk membuka", "click to open")
                ),
                hover,
                c,
            ),
            Hit::AiByokNote => {
                let has_key = crate::ai_byok::has_api_key();
                setting_row(
                    p,
                    app,
                    r,
                    tr(
                        app,
                        "BYOK API Langsung (Credential Manager)",
                        "Direct BYOK API (Credential Manager)",
                    ),
                    if has_key {
                        tr(
                            app,
                            "kunci tersimpan · klik untuk buka",
                            "key saved · click to open",
                        )
                    } else {
                        tr(
                            app,
                            "belum diatur · klik untuk buka",
                            "not set · click to open",
                        )
                    },
                    hover,
                    c,
                );
            }
            Hit::SettingsPanel => {
                setting_row(
                    p,
                    app,
                    r,
                    "Launara",
                    &format!("v{}", env!("CARGO_PKG_VERSION")),
                    hover,
                    c,
                );
            }
            _ => {}
        }
    }
    p.pop_clip();
    draw_scrollbar(
        p,
        lay.settings_scrollbar,
        app.hover == Hit::SettingsScrollbar,
        c,
    );
}

/// Kartu first-run satu kartu: logo, tema live preview, pilihan.
fn draw_firstrun(p: &mut Painter, app: &App, lay: &Layout, c: &Colors) {
    let s = |v: i32| app.scale(v);
    let Some(card) = lay.firstrun_card else {
        return;
    };
    p.fill(
        &rect(0, card.top - s(14), lay.content_w, card.bottom + s(14)),
        c.page,
    );
    p.round_fill(&card, 14.0, c.bar);
    p.round_outline(&card, 14.0, c.hover, 1.0);
    let left = card.left + s(24);
    let right = card.right - s(24);
    let logo = rect(left, card.top + s(18), left + s(30), card.top + s(48));
    p.logo(&logo, c.bar, c.grad_a, c.grad_b);
    let title = rect(left + s(40), card.top + s(16), right, card.top + s(46));
    p.text(
        tr(app, "Selamat datang di Launara", "Welcome to Launara"),
        &title,
        c.text,
        20.0,
        Weight::SemiBold,
        Align::Left,
    );
    let sub = rect(left + s(40), card.top + s(46), right, card.top + s(68));
    p.text(
        tr(
            app,
            "Pilih tema, mesin pencari, dan bahasa. Semua bisa diubah lagi di Pengaturan.",
            "Pick a theme, search engine, and language. You can change everything later in Settings.",
        ),
        &sub,
        c.dim,
        12.5,
        Weight::Normal,
        Align::Left,
    );
    for (hit, r) in &lay.firstrun_hits {
        let hover = app.hover == *hit;
        match *hit {
            Hit::ThemeCard(i) => theme_card(p, app, r, i, c, false),
            Hit::SearchEngine(i) => chip(
                p,
                app,
                r,
                SearchEngine::ALL[i].name(),
                app.search.index() == i,
                hover,
                c,
            ),
            Hit::LanguageChoice(en) => chip(
                p,
                app,
                r,
                if en { "English" } else { "Bahasa Indonesia" },
                app.language.is_en() == en,
                hover,
                c,
            ),
            Hit::FirstrunHemat => chip(
                p,
                app,
                r,
                &format!(
                    "{}: {}",
                    tr(app, "Mode Hemat", "Memory Saver"),
                    on_off(app, app.hemat_enabled)
                ),
                app.hemat_enabled,
                hover,
                c,
            ),
            Hit::FirstrunStart => {
                p.gradient_round(r, 6.0, c.deep, c.grad_b);
                if hover {
                    p.round_fill_alpha(r, 6.0, 0xffffff, 0.10);
                }
                p.text(
                    tr(app, "Mulai", "Start"),
                    r,
                    0xffffff,
                    14.0,
                    Weight::SemiBold,
                    Align::Center,
                );
            }
            _ => {}
        }
    }
}

/// Gambar popover menu Ruang (jendela popup sendiri, radius 6,
/// bayangan DWM). Koordinat lokal popover.
pub fn draw_popup(p: &mut Painter, app: &App) {
    let c: Colors = theme::colors(app.theme);
    let lay = layout(app);
    let s = |v: i32| app.scale(v);
    if !app.ruang_menu_open && app.suggestions.is_empty() {
        if let Some((ref text, _)) = app.tooltip {
            let (tw, th) = tooltip_size(app, text);
            let box_r = rect(0, 0, tw, th);
            p.clear(c.field);
            p.round_fill(&box_r, 6.0, c.field);
            p.round_outline(&rect(0, 0, tw - 1, th - 1), 6.0, c.hover, 1.0);
            p.text(text, &box_r, c.text, 12.5, Weight::Normal, Align::Center);
            return;
        }
    }
    if !app.ruang_menu_open && !app.suggestions.is_empty() {
        let Some(menu) = lay.suggest_menu else {
            return;
        };
        p.clear(c.bar);
        p.round_fill(&menu, 8.0, c.bar);
        p.round_outline(
            &rect(menu.left, menu.top, menu.right - 1, menu.bottom - 1),
            8.0,
            c.hover,
            1.0,
        );
        for (i, row) in &lay.suggest_items {
            let Some(item) = app.suggestions.get(*i) else {
                continue;
            };
            let selected = app.suggestion_sel == Some(*i);
            let hover = app.hover == Hit::Suggestion(*i);
            if selected || hover {
                p.round_fill_alpha(row, 6.0, c.hover, if selected { 0.9 } else { 0.55 });
            }
            let ic = if item.is_bookmark {
                Icon::Star
            } else {
                Icon::Search
            };
            p.icon(
                ic,
                row.left + s(14),
                (row.top + row.bottom) / 2,
                12.5,
                if item.is_bookmark { c.accent } else { c.dim },
            );
            let title_r = rect(
                row.left + s(28),
                row.top + s(3),
                row.right - s(8),
                row.top + s(20),
            );
            let url_r = rect(
                row.left + s(28),
                row.top + s(20),
                row.right - s(8),
                row.bottom - s(2),
            );
            p.text(
                &item.title,
                &title_r,
                c.text,
                12.5,
                Weight::SemiBold,
                Align::Left,
            );
            p.text(&item.url, &url_r, c.dim, 11.0, Weight::Normal, Align::Left);
        }
        return;
    }
    let Some(menu) = lay.ruang_menu else {
        return;
    };
    p.clear(c.bar);
    p.round_fill(&menu, 6.0, c.bar);
    p.round_outline(
        &rect(menu.left, menu.top, menu.right - 1, menu.bottom - 1),
        6.0,
        c.hover,
        1.0,
    );
    for (id, row, del) in &lay.ruang_items {
        let aktif = *id == app.active_ruang;
        if aktif || app.hover == Hit::RuangItem(*id) {
            p.round_fill_alpha(row, 6.0, c.hover, if aktif { 0.85 } else { 0.55 });
        }
        if aktif {
            p.icon(
                Icon::Check,
                row.left + s(14),
                (row.top + row.bottom) / 2,
                13.0,
                c.accent,
            );
        }
        let name = app
            .ruangs
            .iter()
            .find(|r| r.id == *id)
            .map(|r| r.name.as_str())
            .unwrap_or("?");
        let jumlah = app.tabs.iter().filter(|t| t.ruang == *id).count();
        let label = rect(row.left + s(28), row.top, del.left - s(44), row.bottom);
        p.text(
            name,
            &label,
            if aktif { c.text } else { c.dim },
            13.0,
            if aktif {
                Weight::SemiBold
            } else {
                Weight::Normal
            },
            Align::Left,
        );
        let count = rect(del.left - s(44), row.top, del.left - s(6), row.bottom);
        p.text(
            &format!("{jumlah} tab"),
            &count,
            c.dim,
            12.0,
            Weight::Normal,
            Align::Right,
        );
        if app.ruangs.len() > 1 {
            if app.confirm_delete_ruang == Some(*id) {
                p.round_fill(del, 6.0, c.deep);
                p.text(
                    "Hapus?",
                    del,
                    0xffffff,
                    12.0,
                    Weight::SemiBold,
                    Align::Center,
                );
            } else {
                let (cx, cy) = center(del);
                // Tombol hapus kecil di ujung kanan baris.
                let x_rect = rect(del.right - s(26), del.top, del.right, del.bottom);
                let (xcx, xcy) = center(&x_rect);
                let _ = (cx, cy);
                p.icon(
                    Icon::Close,
                    xcx,
                    xcy,
                    11.0,
                    if app.hover == Hit::RuangDelete(*id) {
                        c.text
                    } else {
                        c.dim
                    },
                );
            }
        }
    }
    if let Some(new_row) = lay.ruang_new {
        p.round_fill(
            &new_row,
            6.0,
            if app.edit_mode == EditMode::NewRuang || app.hover == Hit::RuangNew {
                c.hover
            } else {
                c.field
            },
        );
        if app.edit_mode != EditMode::NewRuang {
            p.icon(
                Icon::Plus,
                new_row.left + s(14),
                (new_row.top + new_row.bottom) / 2,
                13.0,
                c.dim,
            );
            let label = rect(
                new_row.left + s(28),
                new_row.top,
                new_row.right - s(8),
                new_row.bottom,
            );
            p.text(
                tr(app, "Ruang baru", "New space"),
                &label,
                c.dim,
                13.0,
                Weight::Normal,
                Align::Left,
            );
        }
    }
}
