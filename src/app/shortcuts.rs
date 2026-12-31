//! Pintasan keyboard, akselerator browser, zoom, dan saran alamat.

use super::*;

/// Ctrl+T/W/L/R, Alt+panah, dan fokus keyboard chrome
/// (F6/Tab berputar, Enter/Space mengaktifkan, Esc menutup
/// permukaan). Mengembalikan true bila ditangani.
pub(super) fn handle_shortcut(app: &mut App, vk: usize) -> bool {
    unsafe {
        let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
        let shift = GetKeyState(VK_SHIFT.0 as i32) < 0;
        let alt = GetKeyState(VK_MENU.0 as i32) < 0;
        let focus = GetFocus();
        // Esc menutup fullscreen browser / HTML / Pengaturan / fokus chrome.
        if vk == VK_ESCAPE.0 as usize && app.is_fullscreen() {
            app.exit_all_fullscreen();
            return true;
        }
        if vk == VK_ESCAPE.0 as usize && focus == app.hwnd {
            if crate::webview::is_zap_picker_armed() {
                app.cancel_element_picker();
                return true;
            }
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
pub(super) fn handle_accelerator(app: &mut App, vk: usize, mods: isize) {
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

pub(super) fn dispatch_browser_shortcut(
    app: &mut App,
    ctrl: bool,
    shift: bool,
    alt: bool,
    vk: u16,
) -> bool {
    unsafe {
        match (ctrl, alt, vk) {
            (false, false, 0x74) => {
                // F5: muat ulang tab aktif (termasuk retry halaman error & beranda).
                app.reload_active();
                true
            }
            (false, false, 0x7A) => {
                // F11: toggle fullscreen browser (atau keluar dari HTML fullscreen).
                if app.is_fullscreen() {
                    app.exit_all_fullscreen();
                } else {
                    app.browser_fullscreen = true;
                    app.apply_fullscreen_window();
                }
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
            (false, false, 0x1B) if !shift && webview::is_zap_picker_armed() => {
                // Esc saat Zap Mode aktif: batalkan Element Picker dari WebView2/iframe.
                app.cancel_element_picker();
                true
            }
            (false, false, 0x1B) if !shift && app.is_fullscreen() => {
                // Esc saat fullscreen browser/HTML aktif dari dalam WebView2/iframe.
                app.exit_all_fullscreen();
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
            (true, false, 0x53) if shift => {
                // Ctrl+Shift+S: toggle Split View (2 tab berdampingan).
                app.toggle_split_view();
                true
            }
            (true, false, 0x50) if shift => {
                // Ctrl+Shift+P: buka/tutup Command Palette.
                app.show_command_palette();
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
            (true, false, 0x48) if !shift => {
                // Ctrl+H: buka/tutup panel Riwayat & Jejak.
                if app.panel_open && app.panel_tab == PanelTab::Jejak {
                    app.hide_panel();
                } else {
                    app.show_panel(PanelTab::Jejak);
                }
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
            (true, false, 0x54) if shift => {
                // Ctrl+Shift+T: buka kembali tab tertutup terakhir.
                app.reopen_closed_tab();
                true
            }
            (true, false, 0x54) => {
                // Ctrl+T
                app.refresh_edit_font();
                let home = app.home_url();
                app.new_tab(&home, Origin::Manual, 0);
                true
            }
            (true, false, 0xBB | 0x6B) => {
                // Ctrl++ / Ctrl+Numpad+
                app.adjust_zoom(1);
                true
            }
            (true, false, 0xBD | 0x6D) => {
                // Ctrl+- / Ctrl+Numpad-
                app.adjust_zoom(-1);
                true
            }
            (true, false, 0x30 | 0x60) => {
                // Ctrl+0 / Ctrl+Numpad0
                app.adjust_zoom(0);
                true
            }
            (true, false, 0xBC) => {
                // Ctrl+, : panel Pengaturan.
                app.settings_open = !app.settings_open;
                app.ruang_menu_open = false;
                app.layout_children();
                app.invalidate();
                true
            }
            (true, false, 0x4B) if shift => {
                // Ctrl+Shift+K: kapsul bukti dari teks terpilih.
                app.buat_kapsul();
                true
            }
            (true, false, 0x42) if shift => {
                // Ctrl+Shift+B: toggle mode FullScreen (sembunyikan penuh rel kiri 46px + sidebar).
                let next = !app.zen_mode;
                app.set_zen_mode(next);
                true
            }
            (true, false, 0x42) => {
                // Ctrl+B: buka/tutup sidebar kiri (keluar FullScreen bila sedang aktif).
                if app.zen_mode {
                    app.sidebar_open = true;
                    app.set_zen_mode(false);
                } else {
                    app.sidebar_open = !app.sidebar_open;
                    app.ruang_menu_open = false;
                    app.sync_peek_timer();
                    app.sync_peek();
                    app.layout_children();
                    app.invalidate();
                }
                true
            }
            (true, false, 0x44) => {
                // Ctrl+D: bookmark halaman tab aktif.
                app.add_current_bookmark();
                true
            }
            (true, false, 0x46) => {
                // Ctrl+F: cari di halaman.
                app.open_find();
                true
            }
            (true, false, 0x4A) => {
                // Ctrl+J: panel samping buka/tutup
                app.toggle_panel();
                true
            }
            (true, false, 0x41) if shift => {
                // Ctrl+Shift+A: Panel AI
                if app.panel_open && app.panel_tab == PanelTab::Ai {
                    app.hide_panel();
                } else {
                    app.show_panel(PanelTab::Ai);
                }
                true
            }
            (true, false, 0x4E) if shift => {
                // Ctrl+Shift+N: Jendela Privat (InPrivate) baru
                app.launch_private_window();
                true
            }
            (true, false, 0x57) => {
                // Ctrl+W
                app.close_tab(app.active);
                true
            }
            (true, false, 0x4C) => {
                // Ctrl+L: fokus address bar dan pilih semua teks (keluar FullScreen bila aktif).
                if app.zen_mode {
                    app.set_zen_mode(false);
                }
                let _ = SetFocus(Some(app.edit));
                SendMessageW(app.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
                true
            }
            (true, false, 0x52) => {
                // Ctrl+R
                app.reload_active();
                true
            }
            (false, true, v) if v == VK_LEFT.0 => {
                if let Some(tab) = app.tabs.get_mut(app.active) {
                    tab.showing_error = false;
                }
                if let Some(view) = app.active_view() {
                    view.go_back();
                }
                true
            }
            (false, true, v) if v == VK_RIGHT.0 => {
                if let Some(tab) = app.tabs.get_mut(app.active) {
                    tab.showing_error = false;
                }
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
        ZOOM_STEPS[ZOOM_STEPS.len() - 1]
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
pub(super) extern "system" fn oauth_popup_proc(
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
    let q = query.trim().to_lowercase();
    if q.is_empty() || limit == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for b in bookmarks {
        if out.len() >= limit {
            break;
        }
        if (b.url.to_lowercase().contains(&q) || b.title.to_lowercase().contains(&q))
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
        if (h.url.to_lowercase().contains(&q) || h.title.to_lowercase().contains(&q))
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
