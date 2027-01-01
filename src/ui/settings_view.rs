//! Tampilan Pengaturan (Settings) & kartu First-Run Launara.

use windows::Win32::Foundation::RECT;

use super::*;

pub(super) struct SettingsGeometry {
    pub(super) banner: Option<RECT>,
    pub(super) cards: Vec<RECT>,
    pub(super) hits: Vec<(Hit, RECT)>,
    pub(super) headers: Vec<(String, RECT)>,
    pub(super) awake_input: Option<RECT>,
    pub(super) ai_input: Option<RECT>,
    /// Tinggi isi total (fisik) untuk scrollbar/batas gulir.
    pub(super) content_h: i32,
}

/// Geometri isi halaman Pengaturan per tab kategori (konten terpusat
/// konten terpusat maks 780px dalam kartu membulat). `scroll` piksel logis.
pub(super) fn settings_geometry(app: &App, body: RECT, scroll: i32) -> SettingsGeometry {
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
        layout_wrapped_chips(hits, in_l, in_r, y, chip_h, s(8), s(12), s(48), items, &s)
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
            let cols = if in_r - in_l >= s(580) { 5 } else { 3 };
            let gap_x = s(12);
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
            y += row_h;
            hits.push((Hit::PetToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::PetCalmToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(8);
            headers.push((
                tr(app, "Karakter Launara Pet", "Launara Pet Character").to_string(),
                rect(in_l, y, in_r, y + s(24)),
            ));
            y += s(30);
            y = chips(
                &mut hits,
                y,
                &[
                    (Hit::PetSkinChoice(0), 96),
                    (Hit::PetSkinChoice(1), 96),
                    (Hit::PetSkinChoice(2), 96),
                    (Hit::PetSkinChoice(3), 96),
                    (Hit::PetSkinChoice(4), 96),
                ],
            );
            y += s(4);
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
            y += s(8);
            headers.push((
                tr(
                    app,
                    "Intip Tautan (hover link luar · Shift+Hover instan · klik kanan)",
                    "Link Peek (hover external · Shift+Hover instant · right-click)",
                )
                .to_string(),
                rect(in_l, y, in_r, y + s(24)),
            ));
            y += s(30);
            y = chips(
                &mut hits,
                y,
                &[
                    (Hit::LinkPeekChoice(0), 78),
                    (Hit::LinkPeekChoice(1), 78),
                    (Hit::LinkPeekChoice(2), 86),
                    (Hit::LinkPeekChoice(3), 78),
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
        // 2: Mode Hemat & RAM — 3 kartu terpisah (Tidur Tab & RAM, Opsi Mesin, Pengecualian)
        2 => {
            // Kartu 1: Mode Hemat, Tidur Tab & Batas RAM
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
            cards.push(rect(left, card_top, right, y));
            y += s(16);

            // Kartu 2: Opsi Mesin (berlaku setelah restart)
            let card_eng = y;
            y += s(16);
            headers.push((
                tr(
                    app,
                    "Opsi Mesin (Perlu Restart)",
                    "Engine Options (Restart Required)",
                )
                .to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            hits.push((Hit::RamCacheToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::NoGpuToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(10);
            cards.push(rect(left, card_eng, right, y));
            y += s(16);

            // Kartu 3: Pengecualian Domain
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
        // 3: Privasi & Izin — 3 kartu terpisah (Koneksi & Privasi, Situs & Media, Data Browsing)
        3 => {
            // Kartu 1: Koneksi & Privasi
            let card_net = y;
            y += s(16);
            headers.push((
                tr(app, "Koneksi & Privasi", "Connection & Privacy").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            hits.push((Hit::ForceHttpsToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::StripTrackersToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::DohToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(12);
            cards.push(rect(left, card_net, right, y));
            y += s(16);

            // Kartu 2: Situs & Media
            let card_site = y;
            y += s(16);
            headers.push((
                tr(app, "Situs & Media", "Sites & Media").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            hits.push((Hit::PasswordAutosaveToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::BlockAutoplayToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::OpenIzinPanel, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(12);
            cards.push(rect(left, card_site, right, y));
            y += s(16);

            // Kartu 3: Data Browsing
            let card_clr = y;
            y += s(16);
            headers.push((
                tr(app, "Data Browsing", "Browsing Data").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            hits.push((Hit::ClearOnExitToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::ClearData, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(12);
            cards.push(rect(left, card_clr, right, y));
            y += s(20);
        }
        // 4: Adblock — 3 kartu terpisah (Perlindungan Iklan, Whitelist, Aturan Zap Mode)
        4 => {
            // Kartu 1: Perlindungan Iklan
            let card_ab = y;
            y += s(16);
            headers.push((
                tr(app, "Perlindungan Iklan", "Ad Protection").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            hits.push((Hit::BlockTrackersToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::AdblockStatsInfo, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((
                Hit::OpenExtensionsFromAdblock,
                rect(in_l, y, in_r, y + row_h),
            ));
            y += row_h + s(12);
            cards.push(rect(left, card_ab, right, y));
            y += s(16);

            // Kartu 2: Pengecualian Situs (Whitelist)
            let card_wl = y;
            y += s(16);
            headers.push((
                tr(app, "Pengecualian Situs (Whitelist)", "Whitelisted Sites").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            if app.adblock_allow.is_empty() {
                hits.push((Hit::AdblockAllowEmpty, rect(in_l, y, in_r, y + s(36))));
                y += s(36);
            } else {
                for (i, _) in app.adblock_allow.iter().enumerate() {
                    hits.push((Hit::AdblockAllowDelete(i), rect(in_l, y, in_r, y + s(36))));
                    y += s(36);
                }
            }
            y += s(12);
            cards.push(rect(left, card_wl, right, y));
            y += s(16);

            // Kartu 3: Aturan Zap Mode
            let card_zap = y;
            y += s(16);
            let zap_header = if app.adblock_rules.is_empty() {
                tr(app, "Aturan Zap Mode", "Zap Mode Rules").to_string()
            } else {
                format!(
                    "{} ({})",
                    tr(app, "Aturan Zap Mode", "Zap Mode Rules"),
                    app.adblock_rules.len()
                )
            };
            headers.push((zap_header, rect(in_l, y, in_r, y + s(28))));
            y += s(34);
            if app.adblock_rules.is_empty() {
                hits.push((Hit::AdblockRulesEmpty, rect(in_l, y, in_r, y + s(36))));
                y += s(36);
            } else {
                for (i, _) in app.adblock_rules.iter().enumerate() {
                    hits.push((Hit::AdblockRuleDelete(i), rect(in_l, y, in_r, y + s(36))));
                    y += s(36);
                }
                hits.push((Hit::AdblockRulesClearAll, rect(in_l, y, in_r, y + row_h)));
                y += row_h;
            }
            y += s(12);
            cards.push(rect(left, card_zap, right, y));
            y += s(20);
        }
        // 5: AI
        5 => {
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
        // 6: Data & Tentang — dipecah menjadi 4 kartu terpisah agar rapi & mudah dipindai
        _ => {
            // Kartu 1: Pembaruan & Tentang (paling atas agar langsung terlihat)
            let card_upd = y;
            y += s(16);
            headers.push((
                tr(app, "Pembaruan & Tentang", "Updates & About").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            hits.push((Hit::SettingsPanel, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::CheckUpdates, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::AutoUpdateCheck, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(12);
            cards.push(rect(left, card_upd, right, y));
            y += s(16);

            // Kartu 2: Unduhan
            let card_dl = y;
            y += s(16);
            headers.push((
                tr(app, "Unduhan", "Downloads").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            hits.push((Hit::DownloadAskToggle, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::DownloadDirChoose, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(12);
            cards.push(rect(left, card_dl, right, y));
            y += s(16);

            // Kartu 3: Impor, Ekspor & Data
            let card_data = y;
            y += s(16);
            headers.push((
                tr(app, "Impor, Ekspor & Data", "Import, Export & Data").to_string(),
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
            hits.push((Hit::ExportMarkdown, rect(in_l, y, in_r, y + row_h)));
            y += row_h;
            hits.push((Hit::OpenPrivateWindow, rect(in_l, y, in_r, y + row_h)));
            y += row_h + s(12);
            cards.push(rect(left, card_data, right, y));
            y += s(16);

            // Kartu 4: Pintasan Keyboard
            let card_sc = y;
            y += s(16);
            headers.push((
                tr(app, "Pintasan Keyboard", "Keyboard Shortcuts").to_string(),
                rect(in_l, y, in_r, y + s(28)),
            ));
            y += s(34);
            for i in 0..11usize {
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
pub(super) fn firstrun_geometry(app: &App, card: RECT) -> Vec<(Hit, RECT)> {
    let s = |v: i32| app.scale(v);
    let mut hits = Vec::new();
    let left = card.left + s(24);
    let right = card.right - s(24);
    let cols = 5;
    let gap = s(8);
    let card_w = (right - left - gap * (cols - 1)) / cols;
    let grid_top = card.top + s(92);
    for i in 0..THEMES.len() {
        let cx = left + (i as i32 % cols) * (card_w + gap);
        let cy = grid_top + (i as i32 / cols) * (s(44) + gap);
        hits.push((Hit::ThemeCard(i), rect(cx, cy, cx + card_w, cy + s(44))));
    }
    let rows = ((THEMES.len() as i32) + cols - 1) / cols;
    let mut y = grid_top + rows * s(44) + rows * gap + s(14);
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
        c.border_subtle,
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
        p.round_outline(&sw, 999.0, c.border_control, 1.0);
    }
    let knob_x = if on {
        sw.right - s(11)
    } else {
        sw.left + s(11)
    };
    p.ellipse_fill(knob_x, cy, 7.0, 7.0, if on { c.on_accent } else { c.dim });
}

/// Miniatur jendela satu tema (bingkai miniatur + nama terpusat di bawah).
fn theme_card(p: &mut Painter, app: &App, r: &RECT, i: usize, c: &Colors, name_below: bool) {
    let s = |v: i32| app.scale(v);
    let tc = theme::colors(i);
    let tst = theme::style(i);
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
                tst.r(12.0),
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
                tst.r(12.0),
                c.hover,
                1.5,
            );
        }
        p.themed_card(
            &preview,
            tst,
            10.0,
            tc.page,
            if tst.is_terminal() {
                tc.accent
            } else {
                tc.border_subtle
            },
        );

        // Baris atas miniatur: dot aksen + pil alamat
        let dot = rect(
            preview.left + s(8),
            preview.top + s(8),
            preview.left + s(15),
            preview.top + s(15),
        );
        p.gradient_round(&dot, tst.r(999.0), tc.grad_a, tc.grad_b);
        let addr = rect(
            preview.left + s(21),
            preview.top + s(7),
            preview.right - s(8),
            preview.top + s(17),
        );
        p.round_fill(&addr, tst.r(999.0), tc.field);

        // Bar gradien utama tengah (ciri khas picker tema)
        let block = rect(
            preview.left + s(8),
            preview.top + s(28),
            preview.right - s(8),
            preview.top + s(44),
        );
        p.gradient_round(&block, tst.r(7.0), tc.grad_a, tc.grad_b);
        if i == crate::theme::ADAPTIVE_THEME_IDX {
            p.round_fill_alpha(&block, tst.r(7.0), 0x090b10, 0.42);
            p.text(
                tr(app, "AUTO SITUS", "AUTO SITE"),
                &block,
                0xffffff,
                9.0,
                Weight::SemiBold,
                Align::Center,
            );
        }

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
        p.round_fill(&cell_l, tst.r(5.0), tc.field);
        p.round_fill(&cell_r, tst.r(5.0), tc.field);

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
            tst.r(12.0),
            c.accent,
            2.0,
        );
    } else if app.hover == Hit::ThemeCard(i) {
        p.round_outline(
            &rect(r.left - s(2), r.top - s(2), r.right + s(2), r.bottom + s(2)),
            tst.r(12.0),
            c.hover,
            1.0,
        );
    }
    p.round_fill(r, tst.r(10.0), tc.page);
    let bar = rect(r.left, r.top, r.right, r.top + s(13));
    p.round_fill(&bar, tst.r(10.0), tc.bar);
    p.fill(
        &rect(bar.left, bar.bottom - s(6), bar.right, bar.bottom),
        tc.bar,
    );
    let dot = rect(r.left + s(6), r.top + s(4), r.left + s(12), r.top + s(10));
    p.gradient_round(&dot, tst.r(3.0), tc.grad_a, tc.grad_b);
    let addr = rect(r.left + s(16), r.top + s(3), r.right - s(6), r.top + s(11));
    p.round_fill(&addr, tst.r(4.0), tc.field);
    let block = rect(r.left + s(6), r.top + s(18), r.right - s(6), r.top + s(27));
    p.gradient_round(&block, tst.r(4.0), tc.grad_a, tc.grad_b);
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
    let c = app.active_colors();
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
    const ART_ADBLOCK: [i32; 24] = [
        1, 1, 3, 5, 7, 8, 8, 7, 5, 4, 6, 9, 9, 6, 4, 5, 7, 8, 8, 7, 5, 3, 1, 1,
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
        4 => &ART_ADBLOCK,
        5 => &ART_AI,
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
            4 => cells >= 6 && col % 3 == 0,
            5 => cells >= 5 && col % 3 == 1,
            6 => cells >= 5 && col % 2 == 0,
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
    if tab == 1 || tab == 5 {
        let dot = (step / 2).max(3);
        for &(cx_frac, cy_steps) in &[(0.18f32, 2), (0.42, 1), (0.76, 2), (0.88, 3)] {
            let px = left + (width as f32 * cx_frac) as i32;
            let py = banner.top + cy_steps * step;
            p.fill_alpha(&rect(px, py, px + dot, py + dot), c.accent, 0.75);
        }
    }
}

/// Panel Pengaturan: banner tema + lima bagian (+AI), baris datar.
pub(super) fn draw_settings(p: &mut Painter, app: &App, lay: &Layout, c: &Colors) {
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
            "Adblock",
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
                        "HTTPS, DNS over HTTPS, izin situs, dan data browsing",
                        "HTTPS, DNS over HTTPS, site permissions, and browsing data",
                    ),
                ),
                4 => (
                    "Adblock",
                    tr(
                        app,
                        "Pemblokir iklan, filter YouTube, whitelist, dan aturan Zap",
                        "Ad blocker, YouTube filter, whitelist, and Zap rules",
                    ),
                ),
                5 => (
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
            Hit::PetToggle => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "Launara Pet (companion sinkron tema & menu radial)",
                    "Launara Pet (theme-synced companion & radial menu)",
                ),
                app.pet.enabled,
                hover,
                c,
            ),
            Hit::PetCalmToggle => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "Mode Tenang Pet (diam, tanpa patroli & notifikasi non-darurat)",
                    "Pet Calm Mode (quiet, no patrol or non-urgent bubbles)",
                ),
                app.pet.calm_mode,
                hover,
                c,
            ),
            Hit::PetSkinChoice(i) => {
                let lbl = match i {
                    0 => "Chibi Sora",
                    1 => "Chibi Ren",
                    2 => "Kai Skater",
                    3 => "Sera Angel",
                    _ => "Noel",
                };
                chip(p, app, r, lbl, app.pet.data.skin as usize == i, hover, c);
            }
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
            Hit::LinkPeekChoice(i) => {
                let ms = settings::LINK_PEEK_DELAY_CHOICES[i];
                let label = if ms == 0 {
                    tr(app, "Mati", "Off").to_string()
                } else {
                    format!("{ms} ms")
                };
                chip(p, app, r, &label, app.link_peek_delay_ms == ms, hover, c);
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
                        tr(app, "Palet Perintah (Command Palette)", "Command Palette"),
                        "Ctrl+Shift+P",
                    ),
                    1 => (
                        tr(
                            app,
                            "Split View (2 tab berdampingan)",
                            "Split View (side-by-side)",
                        ),
                        "Ctrl+Shift+S",
                    ),
                    2 => (
                        tr(app, "Buka / tutup sidebar kiri", "Toggle left sidebar"),
                        "Ctrl+B",
                    ),
                    3 => (
                        tr(
                            app,
                            "FullScreen (sembunyikan rel kiri)",
                            "FullScreen (hide left rail)",
                        ),
                        "Ctrl+Shift+B",
                    ),
                    4 => (
                        tr(app, "FullScreen layar penuh monitor", "Monitor fullscreen"),
                        "F11",
                    ),
                    5 => (tr(app, "Cari di halaman", "Find in page"), "Ctrl+F"),
                    6 => (
                        tr(app, "Buka kembali tab tertutup", "Reopen closed tab"),
                        "Ctrl+Shift+T",
                    ),
                    7 => (
                        tr(
                            app,
                            "Jendela Privat (InPrivate)",
                            "Private Window (InPrivate)",
                        ),
                        "Ctrl+Shift+N",
                    ),
                    8 => (
                        tr(app, "Tangkap Kapsul Bukti", "Capture Evidence Capsule"),
                        "Ctrl+Shift+K",
                    ),
                    9 => (tr(app, "Panel AI", "AI Panel"), "Ctrl+Shift+A"),
                    _ => (
                        tr(
                            app,
                            "Intip tautan instan (termasuk situs sama)",
                            "Instant link peek (including same-site)",
                        ),
                        "Shift+Hover",
                    ),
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
                    "Blokir iklan & pelacak (termasuk YouTube)",
                    "Block ads & trackers (including YouTube)",
                ),
                app.block_trackers,
                hover,
                c,
            ),
            Hit::AdblockStatsInfo => {
                let left = format!(
                    "{} {} + {}",
                    settings::TRACKER_AD_DOMAINS.len(),
                    tr(app, "domain filter", "filter domains"),
                    tr(
                        app,
                        "mitigasi YouTube 2-lapis",
                        "2-layer YouTube mitigation"
                    )
                );
                let right = format!(
                    "{} {}",
                    crate::webview::blocked_tracker_count(),
                    tr(app, "diblokir sesi ini", "blocked this session")
                );
                setting_row(p, app, r, &left, &right, false, c);
            }
            Hit::OpenExtensionsFromAdblock => setting_row(
                p,
                app,
                r,
                tr(
                    app,
                    "Butuh blokir ekstra? Pasang AdGuard AdBlocker",
                    "Need extra blocking? Install AdGuard AdBlocker",
                ),
                tr(app, "Buka Ekstensi", "Open Extensions"),
                hover,
                c,
            ),
            Hit::AdblockAllowEmpty => setting_row(
                p,
                app,
                r,
                tr(app, "Belum ada situs dikecualikan", "No whitelisted sites"),
                tr(app, "Atur dari panel RAM", "Manage from RAM panel"),
                false,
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
            Hit::AdblockRulesEmpty => setting_row(
                p,
                app,
                r,
                tr(
                    app,
                    "Belum ada elemen yang di-Zap",
                    "No zapped elements yet",
                ),
                tr(
                    app,
                    "Gunakan Zap Elemen di panel RAM",
                    "Use Zap Element in RAM panel",
                ),
                false,
                c,
            ),
            Hit::AdblockRuleDelete(i) => {
                let label = app
                    .adblock_rules
                    .get(i)
                    .map(|(dom, sel)| {
                        let short_sel = if sel.chars().count() > 36 {
                            let mut s: String = sel.chars().take(36).collect();
                            s.push_str("...");
                            s
                        } else {
                            sel.clone()
                        };
                        format!("{dom} — {short_sel}")
                    })
                    .unwrap_or_default();
                setting_row(
                    p,
                    app,
                    r,
                    &label,
                    tr(app, "klik untuk hapus", "click to remove"),
                    hover,
                    c,
                );
            }
            Hit::AdblockRulesClearAll => {
                let right = format!("{} {}", app.adblock_rules.len(), tr(app, "aturan", "rules"));
                setting_row(
                    p,
                    app,
                    r,
                    tr(app, "Hapus semua aturan Zap", "Clear all Zap rules"),
                    &right,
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
                    tr(app, "Periksa Pembaruan", "Check for Updates"),
                    &status,
                    hover,
                    c,
                );
            }
            Hit::AutoUpdateCheck => setting_toggle(
                p,
                app,
                r,
                tr(
                    app,
                    "Cek pembaruan otomatis saat dibuka",
                    "Auto-check updates on startup (opt-in)",
                ),
                app.auto_update_check,
                hover,
                c,
            ),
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
pub(super) fn draw_firstrun(p: &mut Painter, app: &App, lay: &Layout, c: &Colors) {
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

#[allow(clippy::too_many_arguments)]
fn layout_wrapped_chips(
    hits: &mut Vec<(Hit, RECT)>,
    in_l: i32,
    in_r: i32,
    y: i32,
    chip_h: i32,
    gap: i32,
    bottom_pad: i32,
    min_w: i32,
    items: &[(Hit, i32)],
    scale_fn: &dyn Fn(i32) -> i32,
) -> i32 {
    let mut x = in_l;
    let mut cur_y = y;
    for (hit, w_logis) in items {
        let wdt = scale_fn(*w_logis).min((in_r - in_l).max(min_w));
        if x > in_l && x + wdt > in_r {
            x = in_l;
            cur_y += chip_h + gap;
        }
        hits.push((*hit, rect(x, cur_y, x + wdt, cur_y + chip_h)));
        x += wdt + gap;
    }
    cur_y + chip_h + bottom_pad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapped_chips_keep_all_zoom_options_visible_at_150pct_dpi_narrow_window() {
        let scale = |v: i32| ((v as f32) * 1.5).round() as i32;
        let items: Vec<(Hit, i32)> = (0..10)
            .map(|i| (Hit::ZoomChoice(i), if i < 4 { 60 } else { 66 }))
            .collect();
        // Narrow Settings card inner width (410 logical px at 150% DPI = 615 physical px)
        let in_l = scale(40);
        let in_r = in_l + scale(410);
        let mut hits = Vec::new();
        let next_y = layout_wrapped_chips(
            &mut hits,
            in_l,
            in_r,
            scale(100),
            scale(32),
            scale(8),
            scale(12),
            scale(48),
            &items,
            &scale,
        );
        // All 10 zoom chips must remain present (none dropped via break) and wrap onto multiple rows.
        assert_eq!(hits.len(), 10);
        assert!(hits.iter().all(|(_, r)| r.left >= in_l && r.right <= in_r));
        assert!(hits[9].1.top > hits[0].1.top);
        assert!(next_y > hits[9].1.bottom);
    }
}
