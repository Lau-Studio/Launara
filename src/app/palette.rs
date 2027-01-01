//! Command Palette (`Ctrl+Shift+P`) — pencarian perintah cepat, lompat tab,
//! pindah Ruang, dan ganti tema tanpa menyentuh menu.

use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteItem {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub category: String,
    pub shortcut: String,
}

fn esc_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn hex(c: u32) -> String {
    format!("#{:06x}", c & 0x00ff_ffff)
}

/// Filter item palette berdasarkan kueri kata kunci (case-insensitive Unicode, multi-token).
#[cfg(test)]
pub fn filter_palette_items<'a>(items: &'a [PaletteItem], query: &str) -> Vec<&'a PaletteItem> {
    let tokens: Vec<String> = query.split_whitespace().map(|t| t.to_lowercase()).collect();
    if tokens.is_empty() {
        return items.iter().collect();
    }
    items
        .iter()
        .filter(|it| {
            let hay = format!(
                "{} {} {} {}",
                it.title, it.subtitle, it.category, it.shortcut
            )
            .to_lowercase();
            tokens.iter().all(|tok| hay.contains(tok))
        })
        .collect()
}

pub fn build_palette_items(app: &App) -> Vec<PaletteItem> {
    let en = app.language.is_en();
    let t = |id: &str, en_s: &str| if en { en_s } else { id }.to_string();
    let mut out = Vec::new();

    // 1. Perintah aksi cepat
    let actions: &[(&str, &str, &str, &str)] = &[
        ("act:new_tab", "Tab Baru", "New Tab", "Ctrl+T"),
        (
            "act:burn_tab",
            "Burn Tab Baru (Tanpa Jejak)",
            "New Burn Tab (Ephemeral)",
            "Ctrl+Shift+U",
        ),
        (
            "act:private",
            "Jendela Privat Baru",
            "New Private Window",
            "Ctrl+Shift+N",
        ),
        (
            "act:reopen_tab",
            "Buka Kembali Tab Tertutup",
            "Reopen Closed Tab",
            "Ctrl+Shift+T",
        ),
        (
            "act:kapsul",
            "Tangkap Kapsul Bukti",
            "Capture Evidence Capsule",
            "Ctrl+Shift+K",
        ),
        (
            "act:toggle_sidebar",
            "Tampilkan / Sembunyikan Sidebar",
            "Toggle Sidebar",
            "Ctrl+B",
        ),
        (
            "act:split_toggle",
            "Split View (2 Tab Berdampingan)",
            "Toggle Split View (Side-by-Side)",
            "Ctrl+Shift+S",
        ),
        (
            "act:split_swap",
            "Tukar Panel Kiri & Kanan Split View",
            "Swap Split View Panes",
            "",
        ),
        (
            "act:split_close",
            "Tutup Split View",
            "Close Split View",
            "",
        ),
        (
            "act:fullscreen",
            "Mode FullScreen",
            "Toggle FullScreen Mode",
            "Ctrl+Shift+B",
        ),
        (
            "act:reader",
            "Mode Baca (Reader Mode)",
            "Toggle Reader Mode",
            "Alt+R",
        ),
        (
            "act:pip",
            "Picture-in-Picture Video",
            "Toggle Picture-in-Picture",
            "Alt+P",
        ),
        ("act:settings", "Buka Pengaturan", "Open Settings", "Ctrl+,"),
        (
            "act:report_bug",
            "Laporkan Bug / Diagnostik",
            "Report Bug / Diagnostics",
            "",
        ),
        (
            "act:panel_ext",
            "Panel Ekstensi",
            "Toggle Extensions Panel",
            "Ctrl+Shift+E",
        ),
        (
            "act:panel_ai",
            "Panel AI",
            "Toggle AI Panel",
            "Ctrl+Shift+A",
        ),
        (
            "act:panel_kapsul",
            "Catatan & Kapsul Bukti",
            "Open Notes & Evidence Capsules",
            "",
        ),
        (
            "act:panel_history",
            "Riwayat Web & Jejak",
            "Open Web History & Trail",
            "Ctrl+H",
        ),
        (
            "act:panel_downloads",
            "Manajer Unduhan",
            "Open Downloads",
            "",
        ),
        (
            "act:panel_hemat",
            "Monitor RAM & Mode Hemat",
            "Open RAM Monitor & Memory Saver",
            "",
        ),
        (
            "act:force_dark",
            "Toggle Paksa Mode Gelap",
            "Toggle Force Dark Mode",
            "",
        ),
        (
            "act:autogroup",
            "Kelompokkan Tab per Domain",
            "Auto-Group Tabs by Domain",
            "",
        ),
        (
            "act:sleep_others",
            "Tidurkan Tab Tidak Aktif",
            "Sleep Inactive Tabs",
            "",
        ),
        (
            "act:zap_element",
            "Mode Zap: Sembunyikan Elemen Iklan",
            "Zap Mode: Hide Ad / Popup Element",
            "",
        ),
        (
            "act:check_updates",
            "Periksa Pembaruan (GitHub Releases)",
            "Check for Updates (GitHub Releases)",
            "",
        ),
        ("act:print", "Cetak Halaman", "Print Page", "Ctrl+P"),
        ("act:reload", "Muat Ulang Halaman", "Reload Page", "Ctrl+R"),
        (
            "act:zoom_in",
            "Perbesar Halaman (Zoom In)",
            "Zoom In",
            "Ctrl++",
        ),
        (
            "act:zoom_out",
            "Perkecil Halaman (Zoom Out)",
            "Zoom Out",
            "Ctrl+-",
        ),
        (
            "act:zoom_reset",
            "Reset Zoom Bawaan",
            "Reset Default Zoom",
            "Ctrl+0",
        ),
    ];
    let cat_cmd = t("Perintah", "Command");
    for &(id, id_lbl, en_lbl, sc) in actions {
        out.push(PaletteItem {
            id: id.to_string(),
            title: t(id_lbl, en_lbl),
            subtitle: String::new(),
            category: cat_cmd.clone(),
            shortcut: sc.to_string(),
        });
    }

    // 2. Tab terbuka (ruang aktif didahulukan)
    let cat_tab = t("Tab", "Tab");
    for (idx, tab) in app.tabs.iter().enumerate() {
        let ruang_name = app
            .ruangs
            .iter()
            .find(|r| r.id == tab.ruang)
            .map(|r| r.name.as_str())
            .unwrap_or("");
        let title = if tab.title.trim().is_empty() {
            tab.url.clone()
        } else {
            tab.title.clone()
        };
        let sub = if tab.ruang == app.active_ruang {
            tab.url.clone()
        } else {
            format!("[{ruang_name}] {}", tab.url)
        };
        let badge = if idx == app.active {
            t("Aktif", "Active")
        } else if app.split_index() == Some(idx) {
            t("Split", "Split")
        } else {
            String::new()
        };
        out.push(PaletteItem {
            id: format!("tab:{idx}"),
            title,
            subtitle: sub,
            category: cat_tab.clone(),
            shortcut: badge,
        });
    }

    // 3. Ruang (Workspaces)
    let cat_space = t("Ruang", "Space");
    for r in &app.ruangs {
        let count = app.tabs.iter().filter(|tb| tb.ruang == r.id).count();
        out.push(PaletteItem {
            id: format!("ruang:{}", r.id),
            title: format!("{} {}", t("Pindah ke Ruang:", "Switch to Space:"), r.name),
            subtitle: format!("{count} tab"),
            category: cat_space.clone(),
            shortcut: if r.id == app.active_ruang {
                t("Aktif", "Active")
            } else {
                String::new()
            },
        });
    }

    // 4. Tema warna
    let cat_theme = t("Tema", "Theme");
    for (i, th) in theme::THEMES.iter().enumerate() {
        out.push(PaletteItem {
            id: format!("theme:{i}"),
            title: format!("{} {}", t("Tema:", "Theme:"), th.name),
            subtitle: String::new(),
            category: cat_theme.clone(),
            shortcut: if i == app.theme {
                t("Aktif", "Active")
            } else {
                String::new()
            },
        });
    }

    // 5. Launara Music
    let cat_music = t("Musik", "Music");
    out.push(PaletteItem {
        id: "act:panel_music".into(),
        title: t("Buka Side Panel Musik", "Open Music Side Panel"),
        subtitle: t(
            "Cari YTM, playlist, lirik, EQ",
            "Search YTM, playlists, lyrics, EQ",
        ),
        category: cat_music.clone(),
        shortcut: String::new(),
    });
    out.push(PaletteItem {
        id: "act:music_full".into(),
        title: t(
            "Buka Launara Music (Tab Penuh)",
            "Open Launara Music (Full Tab)",
        ),
        subtitle: "launara://music".into(),
        category: cat_music.clone(),
        shortcut: String::new(),
    });
    out.push(PaletteItem {
        id: "act:music_toggle".into(),
        title: t("Musik: Play / Pause", "Music: Play / Pause"),
        subtitle: String::new(),
        category: cat_music.clone(),
        shortcut: String::new(),
    });
    out.push(PaletteItem {
        id: "act:music_next".into(),
        title: t("Musik: Lagu Berikutnya", "Music: Next Track"),
        subtitle: String::new(),
        category: cat_music.clone(),
        shortcut: String::new(),
    });
    out.push(PaletteItem {
        id: "act:music_island".into(),
        title: t("Musik: Buka Dynamic Island", "Music: Open Dynamic Island"),
        subtitle: String::new(),
        category: cat_music,
        shortcut: String::new(),
    });

    out
}

pub fn render_command_palette_html(app: &App) -> String {
    let c = app.active_colors();
    let en = app.language.is_en();
    let placeholder = if en {
        "Type a command, tab, space, or theme..."
    } else {
        "Ketik perintah, tab, ruang, atau tema..."
    };
    let empty_msg = if en {
        "No matching commands"
    } else {
        "Tidak ada perintah yang cocok"
    };
    let hint = if en {
        "↑↓ navigate · Enter run · Esc close"
    } else {
        "↑↓ navigasi · Enter jalankan · Esc tutup"
    };

    let items = build_palette_items(app);
    let mut rows_html = String::new();
    for (idx, it) in items.iter().enumerate() {
        let search_blob = esc_html(
            &format!(
                "{} {} {} {}",
                it.title, it.subtitle, it.category, it.shortcut
            )
            .to_lowercase(),
        );
        let sub_html = if it.subtitle.is_empty() {
            String::new()
        } else {
            format!("<div class=\"sub\">{}</div>", esc_html(&it.subtitle))
        };
        let sc_html = if it.shortcut.is_empty() {
            String::new()
        } else {
            format!("<span class=\"kbd\">{}</span>", esc_html(&it.shortcut))
        };
        rows_html.push_str(&format!(
            "<div class=\"item{}\" data-id=\"{}\" data-q=\"{}\">\
               <span class=\"cat\">{}</span>\
               <div class=\"meta\"><div class=\"ttl\">{}</div>{}</div>\
               {}\
             </div>",
            if idx == 0 { " sel" } else { "" },
            esc_html(&it.id),
            search_blob,
            esc_html(&it.category),
            esc_html(&it.title),
            sub_html,
            sc_html
        ));
    }

    format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><style>
*{{box-sizing:border-box;margin:0;padding:0}}
html,body{{width:100%;height:100%;overflow:hidden;background:{bar};color:{text};font-family:"Segoe UI Variable Text","Segoe UI",system-ui,sans-serif;font-size:13px;user-select:none}}
.wrap{{display:flex;flex-direction:column;width:100%;height:100%;border:1px solid {hover};border-radius:10px;overflow:hidden;background:{bar}}}
.top{{display:flex;align-items:center;gap:8px;padding:10px 14px;border-bottom:1px solid {hover};background:{page}}}
.top .ico{{color:{accent};font-weight:700;font-size:14px}}
.top input{{flex:1;background:transparent;border:none;outline:none;color:{text};font-size:14px;font-family:inherit}}
.top input::placeholder{{color:{dim}}}
.list{{flex:1;overflow-y:auto;padding:6px}}
.list::-webkit-scrollbar{{width:6px}}
.list::-webkit-scrollbar-thumb{{background:{hover};border-radius:3px}}
.item{{display:flex;align-items:center;gap:10px;padding:8px 10px;border-radius:7px;cursor:pointer}}
.item:hover{{background:{field}}}
.item.sel{{background:{hover}}}
.cat{{flex:0 0 auto;font-size:10.5px;font-weight:600;padding:2px 7px;border-radius:999px;background:{field};color:{accent};border:1px solid {hover}}}
.meta{{flex:1;min-width:0}}
.ttl{{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-weight:500;color:{text}}}
.sub{{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-size:11px;color:{dim};margin-top:1px}}
.kbd{{flex:0 0 auto;font-size:11px;color:{dim};background:{page};border:1px solid {hover};border-radius:5px;padding:2px 6px}}
.empty{{display:none;padding:28px 16px;text-align:center;color:{dim}}}
.foot{{display:flex;justify-content:space-between;align-items:center;padding:6px 12px;border-top:1px solid {hover};font-size:11px;color:{dim};background:{page}}}
</style></head><body>
<div class="wrap">
  <div class="top">
    <span class="ico">&gt;</span>
    <input id="q" type="text" autocomplete="off" spellcheck="false" placeholder="{placeholder}" autofocus />
  </div>
  <div class="list" id="list">{rows_html}<div class="empty" id="empty">{empty_msg}</div></div>
  <div class="foot"><span>Launara Command Palette</span><span>{hint}</span></div>
</div>
<script>
(function(){{
  const q = document.getElementById('q');
  const list = document.getElementById('list');
  const empty = document.getElementById('empty');
  const all = Array.from(list.querySelectorAll('.item'));
  let visible = all.slice();
  let sel = 0;

  function renderSel(){{
    all.forEach(el => el.classList.remove('sel'));
    if (visible.length > 0) {{
      sel = Math.max(0, Math.min(sel, visible.length - 1));
      visible[sel].classList.add('sel');
      visible[sel].scrollIntoView({{ block: 'nearest' }});
    }}
  }}

  function applyFilter(){{
    const toks = q.value.trim().toLowerCase().split(/\s+/).filter(Boolean);
    visible = [];
    for (const el of all) {{
      const hay = el.getAttribute('data-q') || '';
      const ok = toks.every(t => hay.includes(t));
      el.style.display = ok ? 'flex' : 'none';
      if (ok) visible.push(el);
    }}
    empty.style.display = visible.length === 0 ? 'block' : 'none';
    sel = 0;
    renderSel();
  }}

  function runSelected(){{
    const raw = (q.value || '').trim();
    if (raw.toLowerCase().startsWith('play ') && raw.length > 5) {{
      if (window.chrome && window.chrome.webview) {{
        window.chrome.webview.postMessage('cmd:music:quickplay:' + raw.slice(5).trim());
      }}
      return;
    }}
    if (visible.length === 0) return;
    const id = visible[sel].getAttribute('data-id');
    if (id && window.chrome && window.chrome.webview) {{
      window.chrome.webview.postMessage('cmd:' + id);
    }}
  }}

  all.forEach(el => {{
    el.addEventListener('click', () => {{
      const id = el.getAttribute('data-id');
      if (id && window.chrome && window.chrome.webview) {{
        window.chrome.webview.postMessage('cmd:' + id);
      }}
    }});
  }});

  q.addEventListener('input', applyFilter);
  document.addEventListener('keydown', (e) => {{
    if (e.key === 'Escape') {{
      e.preventDefault();
      if (window.chrome && window.chrome.webview) {{
        window.chrome.webview.postMessage('cmd:close');
      }}
    }} else if (e.key === 'ArrowDown') {{
      e.preventDefault();
      if (visible.length > 0) {{ sel = (sel + 1) % visible.length; renderSel(); }}
    }} else if (e.key === 'ArrowUp') {{
      e.preventDefault();
      if (visible.length > 0) {{ sel = (sel - 1 + visible.length) % visible.length; renderSel(); }}
    }} else if (e.key === 'Enter') {{
      e.preventDefault();
      runSelected();
    }}
  }});
  setTimeout(() => q.focus(), 10);
}})();
</script></body></html>"#,
        bar = hex(c.bar),
        page = hex(c.page),
        field = hex(c.field),
        hover = hex(c.hover),
        text = hex(c.text),
        dim = hex(c.dim),
        accent = hex(c.accent),
        placeholder = esc_html(placeholder),
        rows_html = rows_html,
        empty_msg = esc_html(empty_msg),
        hint = esc_html(hint),
    )
}

impl App {
    /// Buka atau tutup Command Palette (`Ctrl+Shift+P`) di tengah atas jendela utama.
    pub(super) fn show_command_palette(&mut self) {
        if self.popover_mode == 4 {
            if let Some(h) = self.ext_popover_hwnd {
                if unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(h).as_bool() }
                {
                    self.hide_extensions_popover();
                    return;
                }
            }
        }
        let mut wr = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.hwnd, &mut wr);
        }
        let pop_w = self.scale(560).min((wr.right - wr.left - 24).max(320));
        let pop_h = self.scale(430).min((wr.bottom - wr.top - 48).max(260));
        let px = wr.left + ((wr.right - wr.left) - pop_w) / 2;
        let py = wr.top + self.scale(72);
        let html = render_command_palette_html(self);
        self.popover_mode = 4;
        self.show_themed_popover(POINT { x: px, y: py }, pop_w, pop_h, &html);
    }

    /// Jalankan perintah dari Command Palette.
    pub(super) fn execute_palette_cmd(&mut self, cmd: &str) {
        if let Some(idx) = cmd
            .strip_prefix("tab:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if let Some(tab) = self.tabs.get(idx) {
                let ruang = tab.ruang;
                if ruang != self.active_ruang {
                    self.switch_ruang(ruang);
                }
                self.switch_tab(idx);
            }
            return;
        }
        if let Some(id) = cmd
            .strip_prefix("ruang:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            self.switch_ruang(id);
            return;
        }
        if let Some(idx) = cmd
            .strip_prefix("theme:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if idx < theme::THEMES.len() {
                self.set_theme(idx);
            }
            return;
        }
        if let Some(q) = cmd.strip_prefix("music:quickplay:") {
            self.music_quick_play(q);
            return;
        }
        match cmd {
            "act:panel_music" => {
                if self.panel_open && self.panel_tab == PanelTab::Musik {
                    self.hide_panel();
                } else {
                    self.show_panel(PanelTab::Musik);
                    self.music_ensure_home_loaded();
                }
            }
            "act:music_full" => self.open_music_full_tab(),
            "act:music_toggle" => self.music_toggle_play(),
            "act:music_next" => self.music_next(),
            "act:music_island" => self.show_music_island_popover(),
            "act:new_tab" => {
                let home = self.home_url();
                self.new_tab(&home, Origin::Manual, 0);
            }
            "act:burn_tab" => self.new_burn_tab(),
            "act:private" => self.launch_private_window(),
            "act:reopen_tab" => self.reopen_closed_tab(),
            "act:kapsul" => self.buat_kapsul(),
            "act:toggle_sidebar" => {
                self.sidebar_open = !self.sidebar_open;
                self.sync_peek_timer();
                self.sync_peek();
                self.layout_children();
                self.invalidate();
            }
            "act:split_toggle" => self.toggle_split_view(),
            "act:split_swap" => self.swap_split_panes(),
            "act:split_close" => self.close_split_view(),
            "act:fullscreen" => {
                let next = !self.zen_mode;
                self.set_zen_mode(next);
            }
            "act:reader" => {
                if let Some(v) = self.active_view() {
                    v.run_script_fire_and_forget(webview::READER_MODE_JS);
                }
            }
            "act:pip" => {
                if let Some(v) = self.active_view() {
                    v.run_script_fire_and_forget(webview::PIP_TOGGLE_JS);
                }
            }
            "act:report_bug" => self.show_bug_report_popover(None),
            "act:settings" => {
                self.settings_open = !self.settings_open;
                self.ruang_menu_open = false;
                self.layout_children();
                self.invalidate();
            }
            "act:panel_ext" => {
                if self.panel_open && self.panel_tab == PanelTab::Ekstensi {
                    self.hide_panel();
                } else {
                    self.show_panel(PanelTab::Ekstensi);
                }
            }
            "act:panel_ai" => {
                if self.panel_open && self.panel_tab == PanelTab::Ai {
                    self.hide_panel();
                } else {
                    self.show_panel(PanelTab::Ai);
                }
            }
            "act:panel_kapsul" => self.show_panel(PanelTab::Kapsul),
            "act:panel_history" => self.show_panel(PanelTab::Jejak),
            "act:panel_downloads" => self.show_panel(PanelTab::Unduhan),
            "act:panel_hemat" => self.show_panel(PanelTab::Hemat),
            "act:force_dark" => {
                self.force_dark = !self.force_dark;
                self.sync_webview_themes();
                self.save_config();
                self.invalidate();
            }
            "act:autogroup" => self.auto_group_tabs_by_domain(),
            "act:sleep_others" => self.sleep_others(),
            "act:zap_element" => self.start_element_picker(),
            "act:check_updates" => self.trigger_update_check(),
            "act:print" => {
                if let Some(v) = self.active_view() {
                    v.show_print_ui();
                }
            }
            "act:reload" => self.reload_active(),
            "act:zoom_in" => self.adjust_zoom(1),
            "act:zoom_out" => self.adjust_zoom(-1),
            "act:zoom_reset" => self.adjust_zoom(0),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_filter_matches_multi_token_case_insensitive() {
        let items = vec![
            PaletteItem {
                id: "act:fullscreen".into(),
                title: "Toggle FullScreen Mode".into(),
                subtitle: String::new(),
                category: "Command".into(),
                shortcut: "Ctrl+Shift+B".into(),
            },
            PaletteItem {
                id: "theme:2".into(),
                title: "Theme: Apollo".into(),
                subtitle: String::new(),
                category: "Theme".into(),
                shortcut: String::new(),
            },
        ];
        let hits = filter_palette_items(&items, "full shift");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, "act:fullscreen");

        let hits2 = filter_palette_items(&items, "apollo");
        assert_eq!(hits2.len(), 1);
        assert_eq!(hits2[0].id, "theme:2");

        let unicode_items = vec![PaletteItem {
            id: "tab:0".into(),
            title: "Übersicht — Документация".into(),
            subtitle: "https://example.org".into(),
            category: "Tab".into(),
            shortcut: String::new(),
        }];
        assert_eq!(filter_palette_items(&unicode_items, "über док").len(), 1);
    }

    #[test]
    fn palette_escape_html_prevents_xss() {
        let escaped = esc_html("<script>alert(\"x\")</script>");
        assert!(!escaped.contains('<'));
        assert!(!escaped.contains('>'));
        assert!(escaped.contains("&lt;script&gt;"));
    }
}
