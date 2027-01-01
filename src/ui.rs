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
pub mod link_peek_view;
mod popup_view;
mod settings_view;

pub use popup_view::{draw_popup, popup_hit_test};
use settings_view::{draw_firstrun, draw_settings, firstrun_geometry, settings_geometry};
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
    FolderHeader(usize),
    FolderNewTab(usize),
    NewFolder,
    AutoGroupDomain,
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
    PetToggle,
    PetCalmToggle,
    PetSkinChoice(usize),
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
    AdblockStatsInfo,
    OpenExtensionsFromAdblock,
    AdblockAllowEmpty,
    AdblockRuleDelete(usize),
    AdblockRulesClearAll,
    AdblockRulesEmpty,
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
    AutoUpdateCheck,
    ExportMarkdown,
    OpenPrivateWindow,
    ToggleFullScreen,
    ShortcutRow(usize),
    ZoomChoice(usize),
    LinkPeekChoice(usize),
    MusicIsland,
    MusicIslandToggle,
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
    pub new_folder_btn: Option<RECT>,
    pub auto_group_btn: Option<RECT>,
    /// (id folder, rect header) untuk folder tab di ruang aktif.
    pub folder_headers: Vec<(usize, RECT)>,
    /// Garis panduan pohon vertikal untuk folder yang sedang dibuka (folder_id, x, y_top, y_bot).
    pub folder_guides: Vec<(usize, i32, i32, i32)>,
    /// Kontainer pembungkus halus untuk folder yang sedang dibuka (folder_id, rect).
    pub folder_containers: Vec<(usize, RECT)>,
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
    pub music_island: Option<RECT>,
    pub music_island_toggle: Option<RECT>,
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
    // 6 mode utama di rel kiri: AI(0), Catatan/Kapsul(3), Jejak(2), Pantau(5), Unduhan(7), Musik(8).
    // Izin tidak jadi ikon permanen — muncul otomatis saat situs minta izin
    // atau lewat Pengaturan -> Privasi & Izin.
    let mut rail_panels = Vec::new();
    if !zen_hidden {
        for (pos, tab_idx) in [0usize, 3, 2, 5, 7, 8].iter().enumerate() {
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
    let mut folder_headers = Vec::new();
    let mut folder_guides = Vec::new();
    let mut folder_containers = Vec::new();
    let mut new_folder_btn = None;
    let mut auto_group_btn = None;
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
        music_island,
        music_island_toggle,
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
        // Saat sidebar terbuka, ikon Ekstensi ditaruh rapi di rel kiri tepat di bawah Musik,
        // diikuti ikon ekstensi yang di-pin (maks 4, berhenti sebelum tombol tidur).
        let mut pinned_exts = Vec::new();
        let ext_button = if !zen_hidden {
            let ry = s(124) + rail_panels.len() as i32 * s(38);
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

        // Dynamic Island v2 Pill (hanya muncul saat ada lagu aktif / dimuat).
        let island_reserve = if app.music.current.is_some() {
            s(34)
        } else {
            0
        };

        // Bagian Ruang disematkan di atas meter RAM / Dynamic Island (dengan tombol '+' inline)
        let ruang_count = app.ruangs.len().min(5) as i32;
        let adding_ruang = app.edit_mode == EditMode::NewRuang && !app.ruang_menu_open;
        let ruang_section_h =
            s(28) + ruang_count * s(26) + if adding_ruang { s(32) } else { 0 } + s(10);
        let ruang_top = (meter.top - island_reserve - ruang_section_h).max(address.bottom + s(100));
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
        let vis_folders = app.visible_folders();
        let pinned_tabs: Vec<usize> = vis_tabs
            .iter()
            .copied()
            .filter(|&i| app.tabs[i].pinned)
            .collect();
        let ungrouped_tabs: Vec<usize> = vis_tabs
            .iter()
            .copied()
            .filter(|&i| {
                !app.tabs[i].pinned
                    && (app.tabs[i].folder_id == 0
                        || !vis_folders.iter().any(|f| f.id == app.tabs[i].folder_id))
            })
            .collect();
        let mut folder_h_total = 0;
        for f in &vis_folders {
            folder_h_total += s(30);
            if !f.collapsed {
                let cnt = vis_tabs
                    .iter()
                    .filter(|&&i| !app.tabs[i].pinned && app.tabs[i].folder_id == f.id)
                    .count() as i32;
                folder_h_total += cnt * s(32);
                if cnt > 0 {
                    folder_h_total += s(5);
                }
            }
        }
        y += s(20)
            + pinned_tabs.len() as i32 * s(32)
            + folder_h_total
            + ungrouped_tabs.len() as i32 * s(32)
            + s(6);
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

        // Bagian Tab Terbuka (Vertical Tabs + Folder Collapsible)
        sidebar_tabs_header = Some(rect(sb.left + s(12), y, sb.right - s(48), y + s(18)));
        auto_group_btn = Some(rect(sb.right - s(46), y, sb.right - s(28), y + s(18)));
        new_folder_btn = Some(rect(sb.right - s(26), y, sb.right - s(8), y + s(18)));
        y += s(20);
        for idx in pinned_tabs {
            tabs.push((idx, rect(sb.left + s(8), y, sb.right - s(8), y + s(30))));
            y += s(32);
        }
        for f in &vis_folders {
            let hdr = rect(sb.left + s(8), y, sb.right - s(8), y + s(28));
            folder_headers.push((f.id, hdr));
            y += s(30);
            if !f.collapsed {
                let guide_top = y;
                let mut had_child = false;
                for &idx in &vis_tabs {
                    if !app.tabs[idx].pinned && app.tabs[idx].folder_id == f.id {
                        tabs.push((idx, rect(sb.left + s(20), y, sb.right - s(8), y + s(30))));
                        y += s(32);
                        had_child = true;
                    }
                }
                if had_child {
                    folder_guides.push((f.id, sb.left + s(15), guide_top, y - s(4)));
                    folder_containers.push((
                        f.id,
                        rect(sb.left + s(5), hdr.top - s(2), sb.right - s(5), y + s(1)),
                    ));
                    y += s(5);
                }
            }
        }
        for idx in ungrouped_tabs {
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
            if app.music.current.is_some() {
                Some(rect(
                    rail_w + s(8),
                    meter.top - s(32),
                    left_w - s(8),
                    meter.top - s(4),
                ))
            } else {
                None
            },
            if app.music.current.is_some() {
                Some(rect(
                    left_w - s(32),
                    meter.top - s(29),
                    left_w - s(11),
                    meter.top - s(7),
                ))
            } else {
                None
            },
        )
    } else {
        // Fallback strip tipis 34px saat sidebar ditutup atau di halaman Pengaturan
        let nt_y = s(124) + rail_panels.len() as i32 * s(38) + s(6);
        let nt = rect(rx0, nt_y, rx0 + rbtn, nt_y + rbtn);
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
        let (music_island, music_island_toggle) =
            if !zen_hidden && app.music.current.is_some() && left_edge - home.right > s(290) {
                let island_w = (left_edge - home.right - s(170)).clamp(s(120), s(210));
                let top_island = rect(left_edge - s(6) - island_w, s(5), left_edge - s(6), s(29));
                left_edge = top_island.left;
                let toggle = rect(
                    top_island.right - s(24),
                    top_island.top + s(2),
                    top_island.right - s(2),
                    top_island.bottom - s(2),
                );
                (Some(top_island), Some(toggle))
            } else {
                (None, None)
            };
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
            music_island,
            music_island_toggle,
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
        for i in 0..7usize {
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
        new_folder_btn,
        auto_group_btn,
        folder_headers,
        folder_guides,
        folder_containers,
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
        music_island,
        music_island_toggle,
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
        if let Some(ag) = lay.auto_group_btn {
            if contains(&ag, x, y) {
                return Hit::AutoGroupDomain;
            }
        }
        if let Some(nb) = lay.new_folder_btn {
            if contains(&nb, x, y) {
                return Hit::NewFolder;
            }
        }
        for (fid, r) in &lay.folder_headers {
            if contains(r, x, y) {
                if x >= r.right - app.scale(24) {
                    return Hit::FolderNewTab(*fid);
                }
                return Hit::FolderHeader(*fid);
            }
        }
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
    if let Some(r) = &lay.music_island_toggle {
        if contains(r, x, y) {
            return Hit::MusicIslandToggle;
        }
    }
    if let Some(r) = &lay.music_island {
        if contains(r, x, y) {
            return Hit::MusicIsland;
        }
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
        Hit::MusicIsland => lay.music_island,
        Hit::MusicIslandToggle => lay.music_island_toggle,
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
        Hit::OpenIzinPanel if !app.settings_open => Some(lay.izin_button),
        Hit::SleepOthers => Some(lay.sleep_button),
        Hit::PanelButton => Some(lay.panel_button),
        Hit::ExtButton => Some(lay.ext_button),
        Hit::PinnedExt(i) => lay.pinned_exts.get(i).map(|(_, _, r)| *r),
        Hit::BookmarkStar => Some(lay.bookmark_star),
        Hit::Tab(i) | Hit::CloseTab(i) | Hit::MuteTab(i) => {
            lay.tabs.iter().find(|(idx, _)| *idx == i).map(|(_, r)| *r)
        }
        Hit::FolderHeader(fid) | Hit::FolderNewTab(fid) => lay
            .folder_headers
            .iter()
            .find(|(id, _)| *id == fid)
            .map(|(_, r)| *r),
        Hit::NewFolder => lay.new_folder_btn,
        Hit::AutoGroupDomain => lay.auto_group_btn,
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
        Hit::NewFolder => tr(app, "Buat folder tab baru", "Create new tab folder"),
        Hit::AutoGroupDomain => tr(
            app,
            "Kelompokkan tab per domain",
            "Auto-group tabs by domain",
        ),
        Hit::FolderNewTab(_) => tr(app, "Buka tab baru di folder ini", "New tab in this folder"),
        Hit::FolderHeader(_) => tr(
            app,
            "Klik untuk buka/tutup · Klik ganda ganti nama · Klik kanan opsi",
            "Click to toggle · Double-click to rename · Right-click options",
        ),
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
            Some(PanelTab::Musik) => tr(app, "Launara Music", "Launara Music"),
            _ => return None,
        },
        Hit::SleepOthers => tr(app, "Tidurkan tab lain (Mode Hemat)", "Sleep other tabs"),
        Hit::RuangButton => tr(
            app,
            "Menu cepat (Burn Tab, Grup Warna, Mode Baca, PiP)",
            "Quick menu (Burn Tab, Tab Groups, Reader, PiP)",
        ),
        Hit::ThemeCard(i) => match i {
            0 => tr(
                app,
                "Nyx — Monokrom gelap arang netral",
                "Nyx — Neutral charcoal monochrome",
            ),
            1 => tr(
                app,
                "Proteus — Adaptif, menyatu otomatis dengan warna situs",
                "Proteus — Adaptive, blends seamlessly with website color",
            ),
            2 => tr(
                app,
                "Arcadia — Hijau zaitun tenang",
                "Arcadia — Calm olive green",
            ),
            3 => tr(
                app,
                "Apollo — Terakota bara hangat",
                "Apollo — Warm terracotta ember",
            ),
            4 => tr(
                app,
                "Aegean — Giok toska laut dalam",
                "Aegean — Deep sea jade teal",
            ),
            _ => return None,
        },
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
        Hit::MusicIsland => {
            if let Some(cur) = &app.music.current {
                return Some(format!("{} — {}", cur.title, cur.artist));
            }
            tr(
                app,
                "Launara Music — klik untuk expand",
                "Launara Music — click to expand",
            )
        }
        Hit::MusicIslandToggle => tr(app, "Play / Pause musik", "Play / Pause music"),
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
    let mut order = vec![Hit::ToggleSidebar, Hit::ToggleFullScreen, Hit::RuangButton];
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
        Hit::MusicIsland,
        Hit::Meter,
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
    let c: Colors = app.active_colors();
    let st = theme::style(app.theme);
    let seamless = st.seamless && !app.settings_open && !app.firstrun_open && !app.is_private;
    let chrome_bg = if app.is_private {
        if c.is_light {
            if app.window_active {
                0xDDD6EC
            } else {
                0xE7E1F2
            }
        } else if app.window_active {
            0x1b1726
        } else {
            0x231f30
        }
    } else if app.window_active {
        c.bar
    } else {
        c.frame_inactive
    };
    p.set_theme_shape(st.shape);
    let lay = if force_peek {
        layout_peek(app)
    } else {
        layout(app)
    };
    let s = |v: i32| app.scale(v);

    if force_peek {
        p.clear_transparent();
    } else {
        // Latar utama memakai chrome_bg (c.bar / c.frame_inactive) agar sudut
        // kiri atas WebView2 yang membulat menyatu mulus ke bingkai rel + baris atas.
        p.clear(chrome_bg);
    }

    // --- 1. Rel Ikon Paling Kiri (46px, gaya Linear) ---
    if lay.rail_rect.right > 0 {
        let peek = force_peek || (app.zen_mode && app.zen_peek);
        if !peek {
            p.fill(&lay.rail_rect, chrome_bg);
        }
        // Garis pemisah rel kiri: saat top strip aktif (chrome_h > 0), mulai setelah
        // radius lengkung sudut 10px supaya menyambung mulus ke busur sudut anti-aliased.
        let corner_rad = if !peek
            && !st.dwm_square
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
        if !seamless {
            p.line_alpha(
                (lay.rail_rect.right - 1, line_y0),
                (lay.rail_rect.right - 1, app.client_h),
                c.hover,
                1.0,
                line_alpha,
            );
        }
        p.logo(&lay.logo, chrome_bg, c.grad_a, c.grad_b);
        // Tombol toggle sidebar kiri
        {
            let r = &lay.toggle_sidebar;
            let active = app.sidebar_open && !app.settings_open && !app.zen_mode;
            if active {
                p.round_fill(r, st.r(8.0), c.field);
                p.round_outline(r, st.r(8.0), c.hover, st.border_w);
            } else if app.hover == Hit::ToggleSidebar {
                p.round_fill_alpha(r, st.r(8.0), c.hover, 0.55);
            }
            let (cx, cy) = center(r);
            let fg = if active { c.text } else { c.dim };
            if st.is_high_key() && active {
                p.icon_filled(Icon::Panel, cx, cy, 16.0, fg);
            } else {
                p.icon(Icon::Panel, cx, cy, 16.0, fg);
            }
        }
        // Tombol khusus toggle mode FullScreen (Ctrl+Shift+B)
        {
            let r = &lay.fullscreen_button;
            let active = app.zen_mode;
            let hover = app.hover == Hit::ToggleFullScreen;
            if active {
                p.round_fill(r, st.r(8.0), c.field);
                p.round_outline(r, st.r(8.0), c.accent, st.border_w);
                let ind = rect(r.left - s(5), r.top + s(8), r.left - s(2), r.bottom - s(8));
                p.gradient_round(&ind, st.r(2.0), c.grad_a, c.grad_b);
            } else if hover {
                p.round_fill_alpha(r, st.r(8.0), c.hover, 0.55);
            }
            let (cx, cy) = center(r);
            p.icon(
                Icon::Focus,
                cx,
                cy,
                16.0,
                if active || hover { c.text } else { c.dim },
            );
        }
        // Pemisah halus antar grup kontrol jendela <-> panel cepat di rel kiri.
        if let Some((_, first_panel)) = lay.rail_panels.first() {
            let dy = (lay.fullscreen_button.bottom + first_panel.top) / 2;
            let cx = (lay.rail_rect.left + lay.rail_rect.right) / 2;
            p.line_alpha((cx - s(9), dy), (cx + s(9), dy), c.border_subtle, 1.0, 0.65);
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
            p.round_fill(r, st.r(8.0), c.field);
            p.round_outline(r, st.r(8.0), c.border_subtle, st.border_w);
            let ind = rect(r.left - s(5), r.top + s(8), r.left - s(2), r.bottom - s(8));
            p.gradient_round(&ind, st.r(2.0), c.grad_a, c.grad_b);
        } else if hover {
            p.round_fill_alpha(r, st.r(8.0), c.hover, 0.55);
        }
        let icon = match tab {
            PanelTab::Ai => Icon::Sparkle,
            PanelTab::Jejak => Icon::Clock,
            PanelTab::Kapsul => Icon::Kapsul,
            PanelTab::Pantau => Icon::Eye,
            PanelTab::Izin => Icon::Shield,
            PanelTab::Unduhan => Icon::Download,
            PanelTab::Musik => Icon::Music,
            _ => Icon::Panel,
        };
        let (cx, cy) = center(r);
        let fg = if active || hover { c.text } else { c.dim };
        if st.is_high_key()
            && active
            && matches!(
                icon,
                Icon::Panel
                    | Icon::Kapsul
                    | Icon::Eye
                    | Icon::Shield
                    | Icon::Clock
                    | Icon::Music
                    | Icon::Extensions
                    | Icon::Gear
            )
        {
            p.icon_filled(icon, cx, cy, 16.0, fg);
        } else {
            p.icon(icon, cx, cy, 16.0, fg);
        }
        if tab == PanelTab::Pantau && app.pantau_changed_unread() {
            p.ellipse_fill(r.right - s(6), r.top + s(6), 3.5, 3.5, 0x22c55e);
        }
        if tab == PanelTab::Unduhan && app.has_active_downloads() {
            p.ellipse_fill(r.right - s(6), r.top + s(6), 3.5, 3.5, 0xf59e0b);
        }
        if tab == PanelTab::Musik && app.music.state == crate::music::PlaybackState::Playing {
            p.ellipse_fill(r.right - s(6), r.top + s(6), 3.0, 3.0, 0x22c55e);
        }
    }
    // Bawah rel: Tidurkan, Tema (swatch gradien), Pengaturan (hanya saat rel terlihat)
    if lay.rail_rect.right > 0 {
        if lay.sleep_button.bottom > lay.sleep_button.top {
            let dy = lay.sleep_button.top - s(6);
            let cx = (lay.rail_rect.left + lay.rail_rect.right) / 2;
            p.line_alpha((cx - s(9), dy), (cx + s(9), dy), c.border_subtle, 1.0, 0.65);
        }
        {
            let r = &lay.sleep_button;
            let split_idx = app.split_index();
            let bisa = app.visible_tabs().iter().any(|&i| {
                i != app.active
                    && split_idx != Some(i)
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
                p.round_fill_alpha(r, st.r(8.0), c.hover, 0.65);
            }
            let (cx, cy) = center(r);
            let swatch = rect(cx - s(8), cy - s(8), cx + s(8), cy + s(8));
            p.gradient_round(&swatch, st.r(5.0), c.grad_a, c.grad_b);
            p.round_outline(&swatch, st.r(5.0), c.accent, st.border_w);
        }
        {
            let r = &lay.settings_button;
            if app.settings_open {
                p.round_fill(r, st.r(8.0), c.field);
                p.round_outline(r, st.r(8.0), c.hover, st.border_w);
            } else if app.hover == Hit::SettingsButton {
                p.round_fill_alpha(r, st.r(8.0), c.hover, 0.55);
            }
            let (cx, cy) = center(r);
            let fg = if app.settings_open { c.accent } else { c.dim };
            if st.is_high_key() && app.settings_open {
                p.icon_filled(Icon::Gear, cx, cy, 16.0, fg);
            } else {
                p.icon(Icon::Gear, cx, cy, 16.0, fg);
            }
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
            p.fill(&sb, chrome_bg);
        }
        let sb_line_y0 = if !peek
            && !st.dwm_square
            && !app.zen_mode
            && lay.find_bar.is_none()
            && !app.settings_open
            && !app.firstrun_open
        {
            s(10)
        } else {
            0
        };
        if !seamless {
            p.line_alpha(
                (sb.right - 1, sb_line_y0),
                (sb.right - 1, app.client_h),
                c.hover,
                1.0,
                0.45,
            );
        }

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
                    st.r(999.0),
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
            if !seamless {
                p.line_alpha(
                    (sb.left, hdr.bottom - 1),
                    (sb.right, hdr.bottom - 1),
                    c.hover,
                    1.0,
                    0.45,
                );
            }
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

        // Bagian Tab Terbuka (Vertical Tabs + Folder Collapsible)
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
        if let Some(ag) = lay.auto_group_btn {
            let hover = app.hover == Hit::AutoGroupDomain;
            if hover {
                p.round_fill_alpha(&ag, st.r(5.0), c.hover, 0.7);
            }
            let (cx, cy) = center(&ag);
            p.icon(
                Icon::Sparkle,
                cx,
                cy,
                11.0,
                if hover { c.accent } else { c.dim },
            );
        }
        if let Some(nb) = lay.new_folder_btn {
            if app.hover == Hit::NewFolder {
                p.round_fill_alpha(&nb, st.r(5.0), c.hover, 0.7);
            }
            let (cx, cy) = center(&nb);
            p.icon(
                Icon::Plus,
                cx,
                cy,
                11.0,
                if app.hover == Hit::NewFolder {
                    c.text
                } else {
                    c.dim
                },
            );
        }
        let folder_accent = |fid: usize| -> u32 {
            let col = app
                .folders
                .iter()
                .find(|f| f.id == fid)
                .map(|f| f.color)
                .unwrap_or(0);
            match col {
                1 => 0x6366F1,
                2 => 0x10B981,
                3 => 0xF59E0B,
                4 => 0xF43F5E,
                5 => 0x06B6D4,
                _ => c.accent,
            }
        };
        // Kontainer lembut pembungkus folder terbuka (memisahkan blok folder dari tab luar).
        for &(fid, box_r) in &lay.folder_containers {
            let col = folder_accent(fid);
            p.round_fill_alpha(&box_r, st.r(8.0), col, if c.is_light { 0.06 } else { 0.07 });
        }
        // Garis panduan pohon vertikal berwarna sesuai folder.
        for &(fid, gx, gy0, gy1) in &lay.folder_guides {
            if gy1 > gy0 {
                let col = folder_accent(fid);
                p.line_alpha((gx, gy0), (gx, gy1), col, 1.5, 0.42);
            }
        }
        let drag_hover_folder = app
            .sidebar_drag
            .as_ref()
            .filter(|d| d.dragging)
            .and_then(|d| d.hover_folder);
        for (fid, r) in &lay.folder_headers {
            let Some(folder) = app.folders.iter().find(|f| f.id == *fid) else {
                continue;
            };
            let hover_hdr = app.hover == Hit::FolderHeader(*fid);
            let hover_plus = app.hover == Hit::FolderNewTab(*fid);
            let hover = hover_hdr || hover_plus;
            let is_drop = drag_hover_folder == Some(*fid);
            let dot_col = folder_accent(*fid);
            let mut count = 0usize;
            let mut has_active = false;
            let mut has_audio = false;
            let mut all_muted = true;
            let mut preview_urls: Vec<String> = Vec::with_capacity(3);
            for (ti, t) in app.tabs.iter().enumerate() {
                if t.ruang == app.active_ruang && !t.pinned && t.folder_id == *fid {
                    count += 1;
                    if preview_urls.len() < 3 {
                        preview_urls.push(t.url.clone());
                    }
                    if ti == app.active {
                        has_active = true;
                    }
                    if t.playing_audio {
                        has_audio = true;
                        if !t.muted {
                            all_muted = false;
                        }
                    }
                }
            }
            let collapsed_active = folder.collapsed && has_active;
            if is_drop {
                p.round_fill_alpha(r, st.r(6.0), dot_col, 0.18);
                p.round_outline(r, st.r(6.0), dot_col, 1.2);
            } else if collapsed_active {
                p.round_fill_alpha(r, st.r(6.0), c.field, 0.78);
            } else if hover {
                p.round_fill_alpha(r, st.r(6.0), c.hover, 0.45);
            }
            let cy = (r.top + r.bottom) / 2;
            if collapsed_active {
                let ind = rect(r.left + s(1), r.top + s(5), r.left + s(4), r.bottom - s(5));
                p.round_fill(&ind, st.r(2.0), dot_col);
            }
            p.icon(
                if folder.collapsed {
                    Icon::Forward
                } else {
                    Icon::ChevronDown
                },
                r.left + s(10),
                cy,
                10.0,
                if collapsed_active { c.text } else { c.dim },
            );
            // Ikon folder: 0..=9 vektor Lucide tajam, 10..=19 emoji berwarna.
            if let Some(emoji) = match folder.icon {
                10 => Some("📁"),
                11 => Some("⭐"),
                12 => Some("💻"),
                13 => Some("🎵"),
                14 => Some("📚"),
                15 => Some("🎮"),
                16 => Some("🔥"),
                17 => Some("💼"),
                18 => Some("❤️"),
                19 => Some("🌐"),
                _ => None,
            } {
                let er = rect(r.left + s(16), r.top, r.left + s(32), r.bottom);
                p.text(emoji, &er, c.text, 12.0, Weight::Normal, Align::Center);
            } else {
                let folder_icon = match folder.icon {
                    1 => Icon::Star,
                    2 => Icon::Sparkle,
                    3 => Icon::Music,
                    4 => Icon::Kapsul,
                    5 => Icon::Clock,
                    6 => Icon::Eye,
                    7 => Icon::Shield,
                    8 => Icon::Leaf,
                    9 => Icon::Pin,
                    _ => Icon::Folder,
                };
                p.icon(folder_icon, r.left + s(24), cy, 13.0, dot_col);
            }

            let show_fav_stack = folder.collapsed && !hover && !preview_urls.is_empty();
            let stack_w = if show_fav_stack {
                s(14) + ((preview_urls.len().saturating_sub(1)) as i32) * s(10) + s(4)
            } else {
                0
            };
            let right_pad = s(26) + if has_audio { s(16) } else { 0 } + stack_w;
            if app.edit_mode != crate::app::EditMode::RenameFolder(*fid) {
                let name_r = rect(
                    r.left + s(35),
                    r.top,
                    (r.right - right_pad).max(r.left + s(42)),
                    r.bottom,
                );
                p.text(
                    &folder.name,
                    &name_r,
                    if hover || is_drop || collapsed_active {
                        c.text
                    } else {
                        c.dim
                    },
                    12.0,
                    Weight::SemiBold,
                    Align::Left,
                );
            }
            // Tumpukan hingga 3 favicon mini saat folder terlipat.
            if show_fav_stack {
                let stack_right = r.right - s(24) - if has_audio { s(16) } else { 0 };
                let fsz = s(13);
                let fy = cy - fsz / 2;
                for (si, url) in preview_urls.iter().enumerate().rev() {
                    let fx = stack_right - fsz - ((preview_urls.len() - 1 - si) as i32) * s(10);
                    let fr = rect(fx, fy, fx + fsz, fy + fsz);
                    let ring = rect(fx - 1, fy - 1, fx + fsz + 1, fy + fsz + 1);
                    p.round_fill(&ring, 4.0, chrome_bg);
                    let f_host = crate::app::favicon_host_key(url);
                    let drew = app
                        .favicons
                        .get(&f_host)
                        .map(|png| p.favicon(&f_host, png, &fr, 1.0))
                        .unwrap_or(false);
                    if !drew {
                        p.round_fill(&fr, 3.5, c.field);
                        p.text(
                            &host_initial(url),
                            &fr,
                            dot_col,
                            8.5,
                            Weight::SemiBold,
                            Align::Center,
                        );
                    }
                }
            }
            if has_audio {
                let ax = r.right - s(33);
                p.icon(
                    if all_muted {
                        Icon::VolumeMuted
                    } else {
                        Icon::Volume
                    },
                    ax,
                    cy,
                    11.0,
                    if all_muted { c.dim } else { c.accent },
                );
            }
            if hover {
                let plus_r = rect(
                    r.right - s(22),
                    r.top + s(3),
                    r.right - s(4),
                    r.bottom - s(3),
                );
                if hover_plus {
                    p.round_fill_alpha(&plus_r, st.r(4.0), c.hover, 0.85);
                }
                let (px, py) = center(&plus_r);
                p.icon(
                    Icon::Plus,
                    px,
                    py,
                    10.5,
                    if hover_plus { c.text } else { c.dim },
                );
            } else {
                let cnt_r = rect(r.right - s(24), r.top, r.right - s(6), r.bottom);
                p.text(
                    &count.to_string(),
                    &cnt_r,
                    if collapsed_active { c.text } else { c.dim },
                    10.5,
                    Weight::Normal,
                    Align::Right,
                );
            }
        }
        let dragging_idx = app
            .sidebar_drag
            .as_ref()
            .filter(|d| d.dragging)
            .map(|d| d.tab_idx);
        let mut draw_order: Vec<(usize, usize, RECT, bool)> = lay
            .tabs
            .iter()
            .enumerate()
            .map(|(vis_idx, (idx, r))| {
                let is_drag = dragging_idx == Some(*idx);
                let mut draw_r = *r;
                if is_drag {
                    // Gambar slot placeholder halus di posisi mendarat tab.
                    p.round_fill_alpha(r, st.r(7.0), c.accent, 0.10);
                    p.round_outline(r, st.r(7.0), c.border_subtle, 1.0);
                    if let Some(d) = &app.sidebar_drag {
                        let h = draw_r.bottom - draw_r.top;
                        draw_r.top = d.visual_y.round() as i32;
                        draw_r.bottom = draw_r.top + h;
                    }
                } else if let Some(&off) = app.tab_anim_offsets.get(&app.tabs[*idx].id) {
                    let dy = off.round() as i32;
                    draw_r.top += dy;
                    draw_r.bottom += dy;
                }
                (vis_idx, *idx, draw_r, is_drag)
            })
            .collect();
        draw_order.sort_by_key(|(_, _, _, is_drag)| if *is_drag { 1u8 } else { 0u8 });
        for (vis_idx, i, r_val, is_drag) in draw_order {
            let r = &r_val;
            let tab = &app.tabs[i];
            let active = i == app.active;
            let hover = app.hover == Hit::Tab(i)
                || app.hover == Hit::CloseTab(i)
                || app.hover == Hit::MuteTab(i);
            if is_drag {
                let sh2 = rect(r.left - s(2), r.top + s(4), r.right + s(2), r.bottom + s(6));
                let sh1 = rect(r.left - s(1), r.top + s(2), r.right + s(1), r.bottom + s(3));
                p.round_fill_alpha(&sh2, st.r(8.0), 0x000000, 0.08);
                p.round_fill_alpha(&sh1, st.r(7.5), 0x000000, 0.14);
                p.themed_card(r, st, 7.0, c.field, c.accent);
            } else if active {
                p.themed_card(
                    r,
                    st,
                    7.0,
                    c.field,
                    if st.is_terminal() {
                        c.accent
                    } else {
                        c.border_subtle
                    },
                );
                let accent = rect(r.left + s(2), r.top + s(6), r.left + s(5), r.bottom - s(6));
                if tab.group_color > 0 {
                    let gc = match tab.group_color {
                        1 => 0x6366F1,
                        2 => 0x10B981,
                        3 => 0xF59E0B,
                        4 => 0xF43F5E,
                        _ => 0x06B6D4,
                    };
                    p.round_fill(&accent, st.r(2.0), gc);
                } else if tab.burn {
                    p.round_fill(&accent, st.r(2.0), 0xF97316);
                } else {
                    p.gradient_round(&accent, st.r(2.0), c.grad_a, c.grad_b);
                }
            } else {
                let is_split = app.split_index() == Some(i);
                if is_split {
                    p.round_fill_alpha(r, st.r(7.0), c.field, 0.7);
                    p.round_outline(r, st.r(7.0), c.accent, st.border_w);
                    let r_acc = rect(
                        r.right - s(5),
                        r.top + s(6),
                        r.right - s(2),
                        r.bottom - s(6),
                    );
                    p.round_fill(&r_acc, st.r(2.0), c.accent);
                } else if hover {
                    p.round_fill_alpha(r, st.r(7.0), c.hover, 0.45);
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
                    p.round_fill(&accent, st.r(2.0), gc);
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
                p.round_fill(&fav, 5.0, if active { c.accent } else { c.hover });
                let fav_color = if active {
                    c.on_accent
                } else if tab.state == TabState::Awake {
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
                    TabState::LowMemory => theme::lerp(c.dim, c.bar, 0.12),
                    TabState::Sleeping => theme::lerp(c.dim, c.bar, 0.15),
                    TabState::Discarded => theme::lerp(c.dim, c.bar, 0.28),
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
            let title_left = if st.is_tactical() {
                let idx_r = rect(fav.right + s(6), r.top, fav.right + s(24), r.bottom);
                p.text(
                    &format!("{:02}", vis_idx + 1),
                    &idx_r,
                    if active { c.accent } else { c.dim },
                    10.0,
                    Weight::SemiBold,
                    Align::Left,
                );
                fav.right + s(26)
            } else {
                fav.right + s(8)
            };
            let title_rect = rect(
                title_left,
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
            if !seamless {
                p.line_alpha(
                    (sb.left + s(10), rh.top - s(6)),
                    (sb.right - s(10), rh.top - s(6)),
                    c.hover,
                    1.0,
                    0.45,
                );
            }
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
        p.fill(&rect(lay.left_w, 0, app.client_w, lay.chrome_h), chrome_bg);
        if !seamless {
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
    }
    let hide_top_addr = !force_peek
        && app.peek_shown
        && !app.sidebar_open
        && !app.address_focused
        && lay.sidebar_rect.is_none();
    if !hide_top_addr {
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
            st.r(8.0)
        } else {
            st.r(999.0)
        };
        let addr_border = if app.address_focused || st.is_terminal() {
            c.accent
        } else {
            c.border_control
        };
        let mut addr_st = st;
        if app.address_focused {
            addr_st.border_w = st.border_w.max(2.0);
        }
        p.themed_card(
            &lay.address,
            addr_st,
            if lay.sidebar_rect.is_some() {
                8.0
            } else {
                999.0
            },
            c.field,
            addr_border,
        );
        let _ = addr_radius;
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
    }

    // Tombol Buat Kapsul ramping (tenang saat diam, sorot saat hover/klik)
    {
        let r = &lay.kapsul_button;
        let kr = st.r(999.0);
        let is_hover = app.hover == Hit::KapsulButton;
        let is_press = app.pressed == Hit::KapsulButton;
        let bg = if is_press || is_hover {
            c.hover
        } else {
            c.field
        };
        p.round_fill(r, kr, bg);
        p.round_outline(
            r,
            kr,
            if is_hover { c.accent } else { c.hover },
            st.border_w,
        );
        let fg = if is_hover || is_press { c.text } else { c.dim };
        let cy = (r.top + r.bottom) / 2;
        if r.right - r.left > s(54) {
            p.icon(Icon::Kapsul, r.left + s(15), cy, 13.5, fg);
            let label = rect(r.left + s(26), r.top, r.right - s(6), r.bottom);
            p.text(
                tr(app, "Buat Kapsul", "Capsule"),
                &label,
                fg,
                12.0,
                Weight::SemiBold,
                Align::Left,
            );
        } else {
            p.icon(Icon::Kapsul, (r.left + r.right) / 2, cy, 14.0, fg);
        }
    }

    // Dynamic Island v2 Pill (selaras identitas Monokrom, aksen lembut dari cover)
    if let Some(ir) = &lay.music_island {
        if let Some(cur) = &app.music.current {
            let glow = theme::mix_rgb(c.hover, cur.accent_rgb, 0.28);
            let playing = app.music.state == crate::music::PlaybackState::Playing;
            p.round_fill(ir, 9.0, c.field);
            p.round_outline(
                ir,
                9.0,
                if app.hover == Hit::MusicIsland {
                    c.accent
                } else {
                    glow
                },
                if app.hover == Hit::MusicIsland {
                    1.2
                } else {
                    0.9
                },
            );
            let cy = (ir.top + ir.bottom) / 2;
            p.icon(
                Icon::Music,
                ir.left + s(12),
                cy,
                12.0,
                if playing { c.accent } else { c.dim },
            );
            if let Some(trc) = &lay.music_island_toggle {
                let lbl_r = rect(ir.left + s(23), ir.top, trc.left - s(2), ir.bottom);
                p.text(
                    &cur.title,
                    &lbl_r,
                    c.text,
                    11.0,
                    Weight::Normal,
                    Align::Left,
                );
                if app.hover == Hit::MusicIslandToggle {
                    p.round_fill_alpha(trc, 6.0, c.hover, 0.85);
                }
                let (tx, ty) = center(trc);
                p.icon(
                    if playing { Icon::Pause } else { Icon::Play },
                    tx,
                    ty,
                    10.5,
                    if playing { c.accent } else { c.text },
                );
            }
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
                tr(app, "Riwayat", "History"),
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
        let hovered = app.hover == Hit::ExtButton;
        if ext_open {
            p.round_fill(r, 8.0, c.field);
            p.round_outline(r, 8.0, c.hover, 1.0);
            if lay.sidebar_rect.is_some() {
                let ind = rect(r.left - s(5), r.top + s(8), r.left - s(2), r.bottom - s(8));
                p.gradient_round(&ind, 2.0, c.grad_a, c.grad_b);
            }
        } else if hovered {
            p.round_fill_alpha(r, 8.0, c.hover, 0.55);
        }
        let cx = (r.left + r.right) / 2;
        let cy = (r.top + r.bottom) / 2;
        p.icon(
            Icon::Extensions,
            cx,
            cy,
            15.0,
            if ext_open || hovered { c.text } else { c.dim },
        );
        if app.extensions.iter().any(|e| e.enabled) {
            p.ellipse_fill(r.right - s(6), r.top + s(6), 3.0, 3.0, 0x22c55e);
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
        PanelTab::Jejak => tr(app, "Riwayat", "History"),
        PanelTab::Pantau => tr(app, "Pantau", "Watch"),
        PanelTab::Izin => tr(app, "Izin Situs", "Permissions"),
        PanelTab::Hemat => tr(app, "Mode Hemat & RAM", "Memory & RAM"),
        PanelTab::Unduhan => tr(app, "Unduhan", "Downloads"),
        PanelTab::Byok => "BYOK AI",
        PanelTab::Ekstensi => tr(app, "Ekstensi", "Extensions"),
        PanelTab::Musik => tr(app, "Launara Music", "Launara Music"),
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
        p.round_fill(&r, 6.0, c.accent);
        if hover {
            p.round_fill_alpha(&r, 6.0, c.on_accent, 0.14);
        }
        p.text(
            tr(app, "Kirim", "Send"),
            &r,
            c.on_accent,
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
