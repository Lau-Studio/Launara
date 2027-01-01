//! Integrasi Win32 untuk Launara Pet (`pet_hwnd`), fisika pijakan tepi UI nyata
//! (lantai bawah & garis Spaces), Edge-Peek per Ruang, Drop Zone (`WM_DROPFILES`),
//! Clickable Action Bubbles & Browser Sentinels (Audio, RAM, Unduhan, Baterai),
//! Smart Local Clipboard 0ms (DWORD check aman), Pomodoro, & Quick AI BYOK.

use windows::core::w;
use windows::Win32::Foundation::{HGLOBAL, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW,
};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
    VK_LBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetWindowLongPtrW, GetWindowRect,
    IsIconic, IsWindow, IsWindowVisible, KillTimer, LoadCursorW, SetCursor, SetTimer,
    SetWindowLongPtrW, ShowWindow, GWLP_USERDATA, IDC_ARROW, IDC_HAND, SW_HIDE, SW_SHOWNOACTIVATE,
    WM_DROPFILES, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_RBUTTONUP, WM_SETCURSOR, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};

use crate::music::PlaybackState;
use crate::pet::{self, BubbleAction, PetLedge, RadialAction, SmartClipKind};

use super::*;

const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_CAPTURECHANGED: u32 = 0x0215;
const WM_CANCELMODE: u32 = 0x001F;
const MK_CONTROL_MASK: usize = 0x0008;
pub(super) const PET_ANIM_TIMER_ID: usize = 7;

/// Cek apakah clipboard saat ini ditandai sensitif/rahasia oleh password manager.
/// Untuk `CanIncludeInClipboardHistory`, baca nilai `DWORD` (0 = blokir, 1 = izinkan!).
fn clipboard_is_excluded(hwnd: HWND) -> bool {
    unsafe {
        for name in [
            w!("ExcludeClipboardContentFromMonitorProcessing"),
            w!("Clipboard Viewer Ignore"),
        ] {
            let fmt = RegisterClipboardFormatW(name);
            if fmt != 0 && IsClipboardFormatAvailable(fmt).is_ok() {
                return true;
            }
        }
        let hist_fmt = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
        if hist_fmt != 0 && IsClipboardFormatAvailable(hist_fmt).is_ok() {
            // Fail-closed jika clipboard sedang dikunci saat penanda sensitif ada.
            if OpenClipboard(Some(hwnd)).is_err() {
                return true;
            }
            let mut blocked = true;
            if let Ok(handle) = GetClipboardData(hist_fmt) {
                let hmem = HGLOBAL(handle.0);
                let sz = GlobalSize(hmem);
                let ptr = GlobalLock(hmem) as *const u8;
                if !ptr.is_null() {
                    if sz >= 4 {
                        blocked = *(ptr as *const u32) == 0;
                    } else if sz >= 1 {
                        blocked = *ptr == 0;
                    }
                    let _ = GlobalUnlock(hmem);
                }
            }
            let _ = CloseClipboard();
            if blocked {
                return true;
            }
        }
        false
    }
}

/// Cek status baterai Windows via kernel32 (`0` crate baru): mengembalikan `Some(pct)` jika
/// laptop sedang memakai baterai (tidak dicas).
fn battery_percent_discharging() -> Option<u8> {
    #[repr(C)]
    struct SystemPowerStatus {
        ac_line_status: u8,
        battery_flag: u8,
        battery_life_percent: u8,
        system_status_flag: u8,
        battery_life_time: u32,
        battery_full_life_time: u32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemPowerStatus(lp_status: *mut SystemPowerStatus) -> i32;
    }
    let mut s = SystemPowerStatus {
        ac_line_status: 1,
        battery_flag: 0,
        battery_life_percent: 255,
        system_status_flag: 0,
        battery_life_time: 0,
        battery_full_life_time: 0,
    };
    unsafe {
        if GetSystemPowerStatus(&mut s) != 0
            && s.ac_line_status == 0
            && s.battery_life_percent <= 100
        {
            return Some(s.battery_life_percent);
        }
    }
    None
}

impl App {
    pub(super) fn pet_is_music_playing(&self) -> bool {
        self.music.state == PlaybackState::Playing
    }

    pub(super) fn pet_save_if_dirty(&mut self) {
        if self.pet.dirty && !self.is_private {
            if let Some(dir) = launara_data_dir() {
                let _ = std::fs::create_dir_all(&dir);
                if pet::store::save_pet_data(&dir, &self.pet.data) {
                    self.pet.dirty = false;
                }
            }
        }
    }

    pub(super) fn pet_invalidate_ledges(&mut self) {
        self.pet_ledges_cache.clear();
    }

    /// Terapkan memori Edge-Peek per Ruang saat pengguna berpindah Ruang (Spaces).
    pub(super) fn pet_on_space_changed(&mut self) {
        let want_peek = self.pet.data.peek_spaces.contains(&self.active_ruang);
        let new_peek = if want_peek { 1 } else { 0 };
        if self.pet.edge_peek != new_peek {
            self.pet.edge_peek = new_peek;
            if new_peek != 0 {
                let scale = (self.dpi as f32 / 96.0).max(0.5);
                let cw = (self.client_w as f32 / scale).max(320.0);
                let ledges = self.pet_ledges();
                let inset = (self.pet.metrics().sprite_size * 0.23).max(20.0);
                if let Some(floor) = ledges.first() {
                    self.pet.current_ledge_id = floor.id;
                    self.pet.pos_x = (cw - inset).max(floor.min_x);
                    self.pet.pos_y = floor.y;
                }
                self.pet.vx = 0.0;
                self.pet.vy = 0.0;
                self.pet.mood = pet::PetMood::Idle;
                self.pet.facing_left = true;
            }
            self.pet_sync_and_paint();
        }
    }

    /// BongoCat mini-tap event-driven saat mengetik di address bar (0% CPU saat diam).
    pub(super) fn pet_on_key_tap(&mut self) {
        if !self.pet.enabled || self.pet.calm_mode || self.pet.dnd_hidden || self.pet.menu_open {
            return;
        }
        if self.pet.mood == pet::PetMood::Idle && self.pet.edge_peek == 0 {
            let was_typing = self.pet.typing_until.is_some();
            self.pet.typing_until = Some(Instant::now() + std::time::Duration::from_secs(3));
            if !was_typing || self.pet.squash.abs() < 0.02 {
                self.pet.squash = 0.05;
                self.pet_sync_and_paint();
            }
        }
    }

    pub(super) fn pet_toggle_edge_peek(&mut self) {
        if self.pet.edge_peek != 0 {
            self.pet.edge_peek = 0;
            self.pet
                .data
                .peek_spaces
                .retain(|&id| id != self.active_ruang);
        } else {
            let scale = (self.dpi as f32 / 96.0).max(0.5);
            let cw = (self.client_w as f32 / scale).max(320.0);
            let ledges = self.pet_ledges();
            let inset = (self.pet.metrics().sprite_size * 0.23).max(20.0);
            if let Some(floor) = ledges.first() {
                self.pet.current_ledge_id = floor.id;
                self.pet.pos_x = (cw - inset).max(floor.min_x);
                self.pet.pos_y = floor.y;
            }
            self.pet.edge_peek = 1;
            self.pet.vx = 0.0;
            self.pet.vy = 0.0;
            self.pet.mood = pet::PetMood::Idle;
            self.pet.facing_left = true;
            if !self.pet.data.peek_spaces.contains(&self.active_ruang) {
                self.pet.data.peek_spaces.push(self.active_ruang);
            }
        }
        self.pet.dirty = true;
        self.pet_save_if_dirty();
        self.pet_sync_and_paint();
    }

    pub(super) fn pet_ledges(&mut self) -> Vec<PetLedge> {
        if !self.pet_ledges_cache.is_empty() {
            return self.pet_ledges_cache.clone();
        }
        let scale = (self.dpi as f32 / 96.0).max(0.5);
        let cw = (self.client_w as f32 / scale).max(320.0);
        let ch = (self.client_h as f32 / scale).max(240.0);
        let lay = ui::layout(self);
        let mut ledges = Vec::with_capacity(2);

        let floor_min_x = (lay.rail_rect.right as f32 / scale + 18.0).min(cw - 40.0);
        ledges.push(PetLedge {
            id: 0,
            min_x: floor_min_x,
            max_x: (cw - 20.0).max(floor_min_x + 20.0),
            y: ch - 2.0,
        });

        if let (Some(sb), Some(rh)) = (lay.sidebar_rect, lay.sidebar_ruang_header) {
            let min_x = sb.left as f32 / scale + 26.0;
            let max_x = sb.right as f32 / scale - 26.0;
            let y = (rh.top as f32 / scale) - 6.0;
            if max_x - min_x >= 44.0 && y > 80.0 && y < ch - 24.0 {
                ledges.push(PetLedge {
                    id: 1,
                    min_x,
                    max_x,
                    y,
                });
            }
        }

        self.pet_ledges_cache = ledges.clone();
        ledges
    }

    pub(super) fn pet_window_pos(&self) -> (i32, i32) {
        let scale = (self.dpi as f32 / 96.0).max(0.5);
        let m = self.pet.metrics();
        let mut origin = POINT { x: 0, y: 0 };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut origin);
        }
        let foot_screen_x = origin.x as f32 + self.pet.pos_x * scale;
        let foot_screen_y = origin.y as f32 + self.pet.pos_y * scale;
        let mut px = (foot_screen_x - m.center_x * scale).round() as i32;
        let mut py = (foot_screen_y - m.feet_y * scale).round() as i32;

        // Clamp monitor HANYA saat tidak Edge-Peek (saat Edge-Peek busur sudah membuka ke dalam layar,
        // jadi Pet tidak pernah loncat ke tengah seperti bug!).
        if self.pet.edge_peek == 0 && (self.pet.menu_open || self.pet.menu_anim > 0.05) {
            unsafe {
                let hmon = MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST);
                let mut mi = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if GetMonitorInfoW(hmon, &mut mi).as_bool() {
                    let w = (m.win_w * scale).round() as i32;
                    let rw = mi.rcWork;
                    px = px.clamp(rw.left, (rw.right - w).max(rw.left));
                    py = py.max(rw.top);
                }
            }
        }
        (px, py)
    }

    pub(super) fn pet_ensure_window(&mut self) -> Option<HWND> {
        if let Some(h) = self.pet_hwnd {
            if unsafe { IsWindow(Some(h)).as_bool() } {
                return Some(h);
            }
            self.pet_hwnd = None;
        }
        let m = self.pet.metrics();
        let h = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("LaunaraPetWindow"),
                w!("LaunaraPet"),
                WS_POPUP,
                0,
                0,
                self.scale(m.win_w as i32),
                self.scale(m.win_h as i32),
                Some(self.hwnd),
                None,
                None,
                None,
            )
            .ok()?
        };
        unsafe {
            SetWindowLongPtrW(h, GWLP_USERDATA, self as *mut App as isize);
            // Aktifkan Magic Pocket / Drop Zone: seret file lokal ke Pet -> buka tab!
            DragAcceptFiles(h, true);
        }
        self.pet_hwnd = Some(h);
        Some(h)
    }

    pub(super) fn pet_sync_timer(&mut self) {
        let want = self.pet.needs_anim_timer(self.reduced_motion);
        if want && !self.pet_anim_active {
            self.pet.last_frame = Instant::now();
            unsafe {
                let _ = SetTimer(Some(self.hwnd), PET_ANIM_TIMER_ID, 16, None);
            }
            self.pet_anim_active = true;
        } else if !want && self.pet_anim_active {
            unsafe {
                let _ = KillTimer(Some(self.hwnd), PET_ANIM_TIMER_ID);
            }
            self.pet_anim_active = false;
        }
    }

    pub(super) fn pet_sync_and_paint(&mut self) {
        let iconic = unsafe { IsIconic(self.hwnd).as_bool() };
        self.pet.dnd_hidden = self.is_fullscreen() || self.firstrun_open || iconic;
        if !self.pet.enabled || self.pet.dnd_hidden {
            if let Some(h) = self.pet_hwnd {
                unsafe {
                    if IsWindowVisible(h).as_bool() {
                        let _ = ShowWindow(h, SW_HIDE);
                    }
                }
            }
            self.pet_sync_timer();
            return;
        }
        let scale = (self.dpi as f32 / 96.0).max(0.5);
        let cw = (self.client_w as f32 / scale).max(320.0);
        let ch = (self.client_h as f32 / scale).max(240.0);
        let ledges = self.pet_ledges();
        self.pet.ensure_positioned(cw, ch, &ledges);

        let Some(h) = self.pet_ensure_window() else {
            return;
        };
        if self.pet_renderer.is_none() {
            self.pet_renderer = pet::render::PetRenderer::new();
        }
        let (px, py) = self.pet_window_pos();
        let colors = self.active_colors();
        let shape = theme::style(self.theme).shape;
        let id_lang = !self.language.is_en();
        let music_playing = self.pet_is_music_playing();
        let Some(renderer) = self.pet_renderer.as_mut() else {
            return;
        };
        if let Some(dir) = launara_data_dir() {
            renderer.set_user_data_dir(&dir);
        }
        unsafe {
            if !IsWindowVisible(h).as_bool() {
                let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            }
        }
        renderer.paint(
            h,
            px,
            py,
            scale,
            &self.pet,
            &colors,
            shape,
            id_lang,
            music_playing,
        );
        self.pet_sync_timer();
    }

    pub(super) fn on_pet_anim_timer(&mut self) {
        if self.pet.menu_open && !self.pet.dragging {
            let btn_down = unsafe {
                (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000) != 0
            };
            if btn_down {
                let mut cur = POINT::default();
                if unsafe { GetCursorPos(&mut cur).is_ok() } {
                    let (px, py) = self.pet_window_pos();
                    let scale = (self.dpi as f32 / 96.0).max(0.5);
                    let lx = (cur.x - px) as f32 / scale;
                    let ly = (cur.y - py) as f32 / scale;
                    let m = self.pet.metrics();
                    let inside = pet::hit_test_radial(lx, ly, m, self.pet.edge_peek).is_some()
                        || pet::hit_test_pet_body(
                            lx,
                            ly,
                            m,
                            self.pet.edge_peek,
                            self.pet.peek_slide,
                        );
                    if !inside {
                        self.pet.menu_open = false;
                        self.pet.hover_wedge = None;
                    }
                }
            }
        }
        let scale = (self.dpi as f32 / 96.0).max(0.5);
        let cw = (self.client_w as f32 / scale).max(320.0);
        let ch = (self.client_h as f32 / scale).max(240.0);
        let ledges = self.pet_ledges();
        self.pet.step_anim(self.reduced_motion, cw, ch, &ledges);
        self.pet_sync_and_paint();
        self.pet_save_if_dirty();
    }

    pub(super) fn on_pet_tick_1s(&mut self) {
        if !self.pet.enabled {
            return;
        }
        let now = store::now_unix();
        let id_lang = !self.language.is_en();
        let mut extra_changed = false;

        // 0. Debounced save setelah Ctrl+Scroll resize.
        if let Some(due) = self.pet.scale_save_due {
            if Instant::now() >= due {
                self.pet.scale_save_due = None;
                self.pet.dirty = true;
                self.pet_save_if_dirty();
            }
        }

        // 1. Terima hasil Quick AI BYOK dari background thread.
        while let Ok(reply) = self.pet_ai_rx.try_recv() {
            self.pet.ai_loading = false;
            self.pet.ai_reply = reply;
            self.pet.spawn_particle('✦', 0.0, -38.0);
            extra_changed = true;
            if self.popover_mode == 6 && self.pet.active_popover_tab == 1 {
                self.refresh_pet_popover_if_open();
            }
        }

        // 2. Sentinel Unduhan Selesai (Clickable -> buka folder unduhan!).
        let dl_now = webview::has_active_downloads();
        if self.pet_was_downloading && !dl_now && !self.pet.calm_mode {
            self.pet.vx = 0.0;
            self.pet.vy = -180.0;
            self.pet.mood = pet::PetMood::Hopping;
            self.pet.squash = -0.15;
            self.pet.spawn_particle('✦', 0.0, -36.0);
            self.pet.show_action_bubble(
                self.tr(
                    "✅ Unduhan selesai! Klik untuk buka",
                    "✅ Download done! Click to open",
                )
                .to_string(),
                now + 7,
                false,
                BubbleAction::OpenDownloads,
            );
            extra_changed = true;
        }
        self.pet_was_downloading = dl_now;

        // 3. Sentinel Audio Tab Background (Clickable -> 1-klik bisukan tab!).
        if !self.pet.calm_mode && self.pet.bubble.is_none() {
            if let Some((_, t)) = self
                .tabs
                .iter()
                .enumerate()
                .find(|(i, t)| *i != self.active && t.playing_audio && !t.muted)
            {
                if t.id != self.pet_last_audio_tab_id {
                    self.pet_last_audio_tab_id = t.id;
                    let short: String = t.title.chars().take(22).collect();
                    let msg = if id_lang {
                        format!("🔊 '{short}' bersuara · Klik untuk bisukan")
                    } else {
                        format!("🔊 '{short}' playing · Click to mute")
                    };
                    self.pet
                        .show_action_bubble(msg, now + 7, false, BubbleAction::MuteTab(t.id));
                    extra_changed = true;
                }
            }
        }

        // 4. Sentinel Hemat RAM / Tab Menumpuk (Clickable -> 1-klik tidurkan tab nganggur!).
        if !self.pet.calm_mode
            && self.pet.bubble.is_none()
            && now.saturating_sub(self.pet_ram_nudge_unix) >= 300
        {
            let idle_awake = (0..self.tabs.len())
                .filter(|&i| {
                    self.tabs[i].state == TabState::Awake && !self.is_tab_sleep_protected(i)
                })
                .count();
            if idle_awake >= 10 {
                self.pet_ram_nudge_unix = now;
                let msg = if id_lang {
                    format!("💤 {idle_awake} tab nganggur · Klik untuk tidurkan")
                } else {
                    format!("💤 {idle_awake} idle tabs · Click to sleep them")
                };
                self.pet
                    .show_action_bubble(msg, now + 8, false, BubbleAction::SleepIdleTabs);
                extra_changed = true;
            }
        }

        // 5. Sentinel Baterai Rendah (<20% saat tidak dicas, 1x per sesi).
        if !self.pet_battery_warned && !self.pet.calm_mode && self.pet.bubble.is_none() {
            if let Some(pct) = battery_percent_discharging() {
                if pct <= 20 {
                    self.pet_battery_warned = true;
                    let msg = if id_lang {
                        format!("🔋 Baterai {pct}% · Klik untuk tidurkan tab")
                    } else {
                        format!("🔋 Battery {pct}% · Click to sleep tabs")
                    };
                    self.pet
                        .show_action_bubble(msg, now + 8, false, BubbleAction::SleepIdleTabs);
                    extra_changed = true;
                }
            }
        }

        // 6. Reaksi Lagu Launara Music berganti.
        if self.pet_is_music_playing() {
            if let Some(cur) = &self.music.current {
                if cur.id != self.pet_last_music_id {
                    self.pet_last_music_id = cur.id.clone();
                    if !self.pet.calm_mode {
                        let short: String = cur.title.chars().take(34).collect();
                        self.pet.show_bubble(format!("♪ {short}"), now + 4, false);
                        extra_changed = true;
                    }
                }
            }
        }

        // 7. Cursor Awareness ringan saat idle (cek posisi kursor sekali tiap tick 2 detik).
        if self.pet.mood == pet::PetMood::Idle && !self.pet.calm_mode && !self.pet.menu_open {
            let mut cur = POINT::default();
            let mut origin = POINT { x: 0, y: 0 };
            unsafe {
                if GetCursorPos(&mut cur).is_ok()
                    && ClientToScreen(self.hwnd, &mut origin).as_bool()
                {
                    let scale = (self.dpi as f32 / 96.0).max(0.5);
                    let cx = (cur.x - origin.x) as f32 / scale;
                    let cy = (cur.y - origin.y) as f32 / scale;
                    let dx = cx - self.pet.pos_x;
                    let dy = cy - (self.pet.pos_y - self.pet.metrics().sprite_size * 0.5);
                    if (dx * dx + dy * dy).sqrt() < 160.0 {
                        let want_left = dx < -8.0;
                        if want_left != self.pet.facing_left {
                            self.pet.facing_left = want_left;
                            extra_changed = true;
                        }
                    }
                }
            }
        }

        let music_playing = self.pet_is_music_playing();
        let local_hour = pet::current_local_hour();
        let ledges = self.pet_ledges();
        let open_tabs = self.tabs.len();
        let changed = self
            .pet
            .tick_1s(now, music_playing, local_hour, &ledges, open_tabs, id_lang);
        if changed || extra_changed || self.pet.pomodoro_end_unix > 0 {
            self.pet_sync_and_paint();
        }
        // Update sisa waktu Pomodoro via JS ringan (JANGAN panggil set_html agar input pengingat tidak terhapus!).
        if self.popover_mode == 6
            && self.pet.active_popover_tab == 0
            && self.pet.pomodoro_end_unix > now
        {
            if let Some(pv) = &self.ext_popover_view {
                let rem = pet::ui_html::format_remaining(self.pet.pomodoro_end_unix, now, id_lang);
                pv.run_script(&format!(
                    "window.__petPomo && window.__petPomo('{}');",
                    rem.replace('\'', "")
                ));
            }
        }
        self.pet_save_if_dirty();
    }

    pub(super) fn on_pet_bubble_click(&mut self) {
        let Some(b) = self.pet.bubble.take() else {
            return;
        };
        match b.action {
            BubbleAction::None => {}
            BubbleAction::SleepIdleTabs => {
                let mut count = 0usize;
                for i in 0..self.tabs.len() {
                    if self.tabs[i].state == TabState::Awake && !self.is_tab_sleep_protected(i) {
                        self.sleep_tab(i);
                        count += 1;
                    }
                }
                let msg = if self.language.is_en() {
                    format!("Put {count} idle tabs to sleep")
                } else {
                    format!("{count} tab nganggur ditidurkan")
                };
                self.toast(msg);
            }
            BubbleAction::MuteTab(tab_id) => {
                if let Some(idx) = self.tabs.iter().position(|t| t.id == tab_id) {
                    self.toggle_mute_tab(idx);
                }
            }
            BubbleAction::OpenDownloads => {
                let dir = if !self.download_dir.trim().is_empty() {
                    std::path::PathBuf::from(&self.download_dir)
                } else {
                    std::env::var_os("USERPROFILE")
                        .map(|p| std::path::PathBuf::from(p).join("Downloads"))
                        .unwrap_or_else(|| std::path::PathBuf::from("."))
                };
                let wide: Vec<u16> = dir
                    .to_string_lossy()
                    .encode_utf16()
                    .chain(Some(0))
                    .collect();
                unsafe {
                    ShellExecuteW(
                        Some(self.hwnd),
                        w!("open"),
                        PCWSTR(wide.as_ptr()),
                        PCWSTR::null(),
                        PCWSTR::null(),
                        SW_SHOW,
                    );
                }
            }
            BubbleAction::OpenUrl(url) => {
                self.new_tab(&url, Origin::Tautan, 0);
            }
        }
        self.pet_sync_and_paint();
    }

    pub(super) fn on_pet_drop_files(&mut self, hdrop: HDROP) {
        unsafe {
            let count = DragQueryFileW(hdrop, 0xFFFF_FFFF, None);
            let mut opened = 0usize;
            for i in 0..count.min(4) {
                let len = DragQueryFileW(hdrop, i, None);
                if len == 0 {
                    continue;
                }
                let mut buf = vec![0u16; (len + 1) as usize];
                let got = DragQueryFileW(hdrop, i, Some(&mut buf));
                if got > 0 {
                    let path = String::from_utf16_lossy(&buf[..got as usize]);
                    let encoded = path
                        .replace('\\', "/")
                        .replace('%', "%25")
                        .replace('#', "%23")
                        .replace('?', "%3F");
                    let url = if let Some(unc) = encoded.strip_prefix("//") {
                        format!("file://{unc}")
                    } else {
                        format!("file:///{encoded}")
                    };
                    self.new_tab(&url, Origin::Manual, 0);
                    opened += 1;
                }
            }
            DragFinish(hdrop);
            if opened > 0 {
                self.pet.squash = -0.16;
                self.pet.spawn_particle('✦', 0.0, -36.0);
                self.pet.show_bubble(
                    if self.language.is_en() {
                        format!("Opened {opened} file(s)~")
                    } else {
                        format!("{opened} file dibuka~")
                    },
                    store::now_unix() + 4,
                    false,
                );
                self.pet_sync_and_paint();
            }
        }
    }

    pub(super) fn on_clipboard_update(&mut self) {
        if !self.pet.enabled {
            return;
        }
        let active_burn = self.tabs.get(self.active).is_some_and(|t| t.burn);
        if self.is_private || active_burn || clipboard_is_excluded(self.hwnd) {
            return;
        }
        let Some(text) = self.clipboard_get() else {
            return;
        };
        let now = store::now_unix();
        if self
            .pet
            .record_clipboard(&text, now, self.is_private, active_burn)
        {
            if !self.pet.calm_mode && !self.pet.menu_open {
                self.pet.spawn_particle('✦', 0.0, -34.0);
                // Smart Clipboard 0ms: kalkulator & URL langsung tampil di gelembung klik-aksi!
                match pet::detect_smart_clip(&text) {
                    SmartClipKind::MathResult(val) => {
                        self.pet.show_bubble(format!("= {val}"), now + 5, false);
                    }
                    SmartClipKind::Url(url) => {
                        let msg = self
                            .tr(
                                "↗ Tautan disalin · Klik untuk buka",
                                "↗ Link copied · Click to open",
                            )
                            .to_string();
                        self.pet.show_action_bubble(
                            msg,
                            now + 5,
                            false,
                            BubbleAction::OpenUrl(url),
                        );
                    }
                    _ => {}
                }
                self.pet_sync_and_paint();
            }
            if self.popover_mode == 6 && self.pet.active_popover_tab == 1 {
                self.refresh_pet_popover_if_open();
            }
        }
    }

    pub(super) fn close_pet_window(&mut self) {
        if self.pet_anim_active {
            unsafe {
                let _ = KillTimer(Some(self.hwnd), PET_ANIM_TIMER_ID);
            }
            self.pet_anim_active = false;
        }
        self.pet_save_if_dirty();
        if let Some(h) = self.pet_hwnd.take() {
            unsafe {
                if IsWindow(Some(h)).as_bool() {
                    let _ = DestroyWindow(h);
                }
            }
        }
        self.pet_renderer = None;
    }

    pub(super) fn show_pet_popover(&mut self, tab: u8) {
        self.pet.active_popover_tab = tab.min(2);
        let (px, py) = self.pet_window_pos();
        let m = self.pet.metrics();
        let mut wr = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.hwnd, &mut wr);
        }
        let pop_w = self.scale(356);
        let pop_h = self.scale(434);
        let pet_cx = px + self.scale(m.center_x as i32);
        let pet_top = py + self.scale((m.feet_y - m.sprite_size) as i32);
        let x = (pet_cx - pop_w / 2).clamp(wr.left + 12, (wr.right - pop_w - 12).max(wr.left + 12));
        let y = (pet_top - pop_h - 8).clamp(wr.top + 48, (wr.bottom - pop_h - 12).max(wr.top + 48));
        let html = pet::ui_html::render_pet_popover_html(self);
        self.popover_mode = 6;
        self.show_themed_popover(POINT { x, y }, pop_w, pop_h, &html);
    }

    pub(super) fn refresh_pet_popover_if_open(&mut self) {
        if self.popover_mode != 6 {
            return;
        }
        if let Some(h) = self.ext_popover_hwnd {
            if unsafe { IsWindowVisible(h).as_bool() } {
                let html = pet::ui_html::render_pet_popover_html(self);
                if let Some(pv) = &self.ext_popover_view {
                    pv.set_html(&html);
                }
            }
        }
    }

    pub(super) fn on_pet_radial_action(&mut self, action: RadialAction) {
        self.pet.menu_open = false;
        self.pet.hover_wedge = None;
        match action {
            RadialAction::EdgePeek => {
                self.pet_toggle_edge_peek();
                return;
            }
            RadialAction::Clipboard => {
                self.show_pet_popover(1);
            }
            RadialAction::Timer => {
                self.show_pet_popover(0);
            }
            RadialAction::Music => {
                self.music_toggle_play();
                let playing = self.pet_is_music_playing();
                self.pet.sync_base_mood(playing, pet::current_local_hour());
            }
            RadialAction::Calm => {
                self.pet.calm_mode = !self.pet.calm_mode;
                self.pet
                    .sync_base_mood(self.pet_is_music_playing(), pet::current_local_hour());
                if !self.is_private {
                    self.save_config();
                }
                let msg = if self.pet.calm_mode {
                    self.tr("Mode Tenang Pet aktif", "Pet Calm Mode on")
                } else {
                    self.tr("Mode Tenang Pet mati", "Pet Calm Mode off")
                };
                self.toast(msg.to_string());
            }
            RadialAction::More => {
                self.show_pet_popover(2);
            }
        }
        self.pet_sync_and_paint();
    }

    pub(super) fn on_pet_msg(&mut self, msg: &str) {
        if let Some(tab_s) = msg.strip_prefix("pet:tab:") {
            if let Ok(t) = tab_s.parse::<u8>() {
                self.pet.active_popover_tab = t.min(2);
                self.refresh_pet_popover_if_open();
            }
            return;
        }
        if msg == "pet:peek:toggle" {
            self.pet_toggle_edge_peek();
            self.refresh_pet_popover_if_open();
            return;
        }
        if msg == "pet:open_skin_dir" {
            if let Some(dir) = launara_data_dir() {
                let pdir = dir.join("pet");
                let _ = std::fs::create_dir_all(&pdir);
                let wide: Vec<u16> = pdir
                    .to_string_lossy()
                    .encode_utf16()
                    .chain(Some(0))
                    .collect();
                unsafe {
                    ShellExecuteW(
                        Some(self.hwnd),
                        w!("open"),
                        PCWSTR(wide.as_ptr()),
                        PCWSTR::null(),
                        PCWSTR::null(),
                        SW_SHOW,
                    );
                }
            }
            return;
        }
        if let Some(skin_s) = msg.strip_prefix("pet:skin:") {
            if let Ok(sk) = skin_s.parse::<u8>() {
                let sk = sk.min(4);
                if self.pet.data.skin != sk {
                    self.pet.data.skin = sk;
                    self.pet.dirty = true;
                    self.pet.squash = -0.15;
                    self.pet.spawn_particle('✦', 0.0, -34.0);
                    self.pet_save_if_dirty();
                    self.pet_sync_and_paint();
                    self.refresh_pet_popover_if_open();
                }
            }
            return;
        }
        if let Some(sc_s) = msg.strip_prefix("pet:scale:") {
            if let Ok(sc) = sc_s.parse::<f32>() {
                if self.pet.set_scale(sc) {
                    self.pet_invalidate_ledges();
                    self.pet_sync_and_paint();
                }
            }
            return;
        }
        if let Some(sc_s) = msg.strip_prefix("pet:scale_commit:") {
            if let Ok(sc) = sc_s.parse::<f32>() {
                let _ = self.pet.set_scale(sc);
                self.pet.dirty = true;
                self.pet_invalidate_ledges();
                self.pet_save_if_dirty();
                self.pet_sync_and_paint();
            }
            return;
        }
        if let Some(lid_s) = msg.strip_prefix("pet:ledge:") {
            if let Ok(lid) = lid_s.parse::<u8>() {
                let ledges = self.pet_ledges();
                self.pet.edge_peek = 0;
                self.pet.user_dropped = true;
                if self.pet.hop_to_ledge(lid, &ledges) {
                    self.pet.spawn_particle('✦', 0.0, -28.0);
                    self.pet_sync_and_paint();
                } else {
                    self.pet.user_dropped = false;
                    self.toast(
                        self.tr(
                            "Pijakan tidak terlihat (buka sidebar untuk Garis Spaces)",
                            "Ledge not visible (open sidebar for Spaces Line)",
                        )
                        .to_string(),
                    );
                }
            }
            return;
        }
        if let Some(pomo_s) = msg.strip_prefix("pet:pomo:") {
            if pomo_s == "stop" {
                self.pet.stop_pomodoro();
            } else if let Ok(mins) = pomo_s.parse::<u64>() {
                self.pet
                    .start_pomodoro(mins, store::now_unix(), !self.language.is_en());
            }
            self.pet_sync_and_paint();
            self.refresh_pet_popover_if_open();
            return;
        }
        if let Some(note_s) = msg.strip_prefix("pet:note:") {
            if !self.is_private {
                self.pet.data.note = note_s.chars().take(800).collect();
                self.pet.dirty = true;
                self.pet_save_if_dirty();
            }
            return;
        }
        if msg == "pet:ai:summarize" {
            let active_burn = self.tabs.get(self.active).is_some_and(|tb| tb.burn);
            if self.is_private || active_burn || self.pet.ai_loading {
                return;
            }
            let Some(clip) = self.pet.clipboard.first().map(|c| c.text.clone()) else {
                self.pet.ai_reply = self
                    .tr("Papan klip kosong.", "Clipboard is empty.")
                    .to_string();
                self.refresh_pet_popover_if_open();
                return;
            };
            let Some(api_key) = crate::ai_byok::load_api_key() else {
                return;
            };
            let provider = self.byok_provider;
            let model = self.byok_model.clone();
            let id_lang = !self.language.is_en();
            let prompt = if id_lang {
                format!(
                    "Ringkas teks berikut secara sangat singkat (maks 3 poin) dalam Bahasa Indonesia:\n\n{}",
                    clip.chars().take(2000).collect::<String>()
                )
            } else {
                format!(
                    "Summarize the following text concisely (max 3 bullet points):\n\n{}",
                    clip.chars().take(2000).collect::<String>()
                )
            };
            self.pet.ai_loading = true;
            self.refresh_pet_popover_if_open();
            let tx = self.pet_ai_tx.clone();
            std::thread::spawn(move || {
                let res = match crate::ai_byok::send_chat(provider, &model, &api_key, &prompt) {
                    Ok(ans) => ans.chars().take(700).collect(),
                    Err(e) => format!("Error: {e}"),
                };
                let _ = tx.send(res);
            });
            return;
        }
        if let Some(rest) = msg.strip_prefix("pet:timer:add:") {
            if let Some((mins_s, title)) = rest.split_once(':') {
                if let Ok(mins) = mins_s.parse::<u64>() {
                    let mins = mins.clamp(1, 1440);
                    let now = store::now_unix();
                    if self.pet.add_reminder(title, mins * 60, now).is_some() {
                        self.pet.show_bubble(
                            format!("⏱ {} ({}m)", title.trim(), mins),
                            now + 5,
                            false,
                        );
                        self.pet_save_if_dirty();
                        self.pet_sync_and_paint();
                        self.refresh_pet_popover_if_open();
                    }
                }
            }
            return;
        }
        if let Some(id_s) = msg.strip_prefix("pet:timer:del:") {
            if let Ok(id) = id_s.parse::<u64>() {
                if self.pet.remove_reminder(id) {
                    self.pet_save_if_dirty();
                    self.refresh_pet_popover_if_open();
                }
            }
            return;
        }
        if let Some(idx_s) = msg.strip_prefix("pet:clip:pin:") {
            if let Ok(idx) = idx_s.parse::<usize>() {
                if self.pet.toggle_pin_clipboard(idx) {
                    self.pet_save_if_dirty();
                    self.refresh_pet_popover_if_open();
                }
            }
            return;
        }
        if let Some(idx_s) = msg.strip_prefix("pet:clip:open:") {
            if let Ok(idx) = idx_s.parse::<usize>() {
                if let Some(item) = self.pet.clipboard.get(idx).cloned() {
                    if let SmartClipKind::Url(url) = pet::detect_smart_clip(&item.text) {
                        self.hide_extensions_popover();
                        self.new_tab(&url, Origin::Tautan, 0);
                    }
                }
            }
            return;
        }
        if let Some(val) = msg.strip_prefix("pet:clip:copy_val:") {
            if self.clipboard_set(val) {
                self.toast(format!("= {val}"));
            }
            return;
        }
        if let Some(idx_s) = msg.strip_prefix("pet:clip:copy:") {
            if let Ok(idx) = idx_s.parse::<usize>() {
                if let Some(item) = self.pet.clipboard.get(idx).cloned() {
                    if self.clipboard_set(&item.text) {
                        self.toast(
                            self.tr("Disalin dari Papan Klip Pet", "Copied from Pet Clipboard")
                                .to_string(),
                        );
                    }
                }
            }
            return;
        }
        if msg == "pet:clip:clear" {
            self.pet.clear_clipboard();
            self.refresh_pet_popover_if_open();
            return;
        }
        if msg == "pet:calm:toggle" {
            self.pet.calm_mode = !self.pet.calm_mode;
            self.pet
                .sync_base_mood(self.pet_is_music_playing(), pet::current_local_hour());
            if !self.is_private {
                self.save_config();
            }
            self.pet_sync_and_paint();
            self.refresh_pet_popover_if_open();
            return;
        }
        if msg == "pet:hide" {
            self.pet.enabled = false;
            self.pet.menu_open = false;
            self.hide_extensions_popover();
            if !self.is_private {
                self.save_config();
            }
            self.pet_sync_and_paint();
            self.toast(
                self.tr(
                    "Pet disembunyikan · aktifkan lagi di Pengaturan > Tampilan",
                    "Pet hidden · re-enable in Settings > Appearance",
                )
                .to_string(),
            );
        }
    }
}

pub(super) extern "system" fn pet_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let app = &mut *ptr;
        let scale = (app.dpi as f32 / 96.0).max(0.5);
        let m = app.pet.metrics();
        let lx = (lparam.0 & 0xFFFF) as i16 as f32 / scale;
        let ly = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32 / scale;

        match msg {
            WM_DROPFILES => {
                app.on_pet_drop_files(HDROP(wparam.0 as *mut core::ffi::c_void));
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                if app.pet.dragging {
                    let mut cur = POINT::default();
                    let _ = GetCursorPos(&mut cur);
                    let dx = cur.x - app.pet.drag_start_cursor.0;
                    let dy = cur.y - app.pet.drag_start_cursor.1;
                    let step_dx = cur.x - app.pet.drag_last_cursor_x;
                    app.pet.drag_last_cursor_x = cur.x;
                    app.pet.drag_vel_x =
                        app.pet.drag_vel_x * 0.60 + (step_dx as f32 / scale) * 24.0;
                    if dx.abs() > 4 || dy.abs() > 4 {
                        app.pet.drag_moved = true;
                        app.pet.edge_peek = 0;
                        app.pet.menu_open = false;
                        app.pet.mood = pet::PetMood::Dragging;
                    }
                    if app.pet.drag_moved {
                        let cw = (app.client_w as f32 / scale).max(320.0);
                        let ch = (app.client_h as f32 / scale).max(240.0);
                        app.pet.pos_x =
                            (app.pet.drag_start_pos.0 + dx as f32 / scale).clamp(24.0, cw - 24.0);
                        app.pet.pos_y =
                            (app.pet.drag_start_pos.1 + dy as f32 / scale).clamp(80.0, ch - 3.0);
                        app.pet.tilt_deg =
                            (app.pet.tilt_deg * 0.72 + (step_dx as f32 * 0.85)).clamp(-16.0, 16.0);
                        app.pet_sync_and_paint();
                    }
                    return LRESULT(0);
                }
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                let new_wedge = if app.pet.menu_open {
                    pet::hit_test_radial(lx, ly, m, app.pet.edge_peek)
                } else {
                    None
                };
                let new_pet =
                    pet::hit_test_pet_body(lx, ly, m, app.pet.edge_peek, app.pet.peek_slide);
                let mut need_paint =
                    new_wedge != app.pet.hover_wedge || new_pet != app.pet.hover_pet;
                app.pet.hover_wedge = new_wedge;
                app.pet.hover_pet = new_pet;
                if new_pet {
                    let id_lang = !app.language.is_en();
                    if app.pet.on_pet_hover_move(lx, store::now_unix(), id_lang) {
                        need_paint = true;
                    }
                }
                if need_paint {
                    app.pet_sync_and_paint();
                }
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                // Hanya resize dengan Ctrl+Scroll di atas Pet agar tidak membajak scroll halaman web!
                let ctrl = (wparam.0 & MK_CONTROL_MASK) != 0;
                if ctrl && app.pet.hover_pet {
                    let delta = ((wparam.0 >> 16) & 0xFFFF) as i16;
                    let step = if delta > 0 { 0.10 } else { -0.10 };
                    let next = app.pet.data.pet_scale + step;
                    if app.pet.set_scale(next) {
                        app.pet.squash = if delta > 0 { -0.10 } else { 0.10 };
                        app.pet.scale_save_due =
                            Some(Instant::now() + std::time::Duration::from_millis(650));
                        app.pet_invalidate_ledges();
                        app.pet_sync_and_paint();
                    }
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                if app.pet.hover_wedge.is_some() || app.pet.hover_pet {
                    app.pet.hover_wedge = None;
                    app.pet.hover_pet = false;
                    app.pet_sync_and_paint();
                }
                LRESULT(0)
            }
            WM_LBUTTONDBLCLK => {
                if pet::hit_test_pet_body(lx, ly, m, app.pet.edge_peek, app.pet.peek_slide) {
                    app.pet.menu_open = false;
                    app.pet.dragging = false;
                    app.pet.drag_start_time = None;
                    app.pet
                        .on_double_click(store::now_unix(), !app.language.is_en());
                    app.pet_sync_and_paint();
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                // Klik pada gelembung notifikasi menjalankan aksi 1-klik (Mute / Tidurkan Tab / Buka Unduhan)!
                if !app.pet.menu_open
                    && app.pet.bubble.is_some()
                    && pet::hit_test_bubble(lx, ly, m, app.pet.edge_peek, app.pet.data.dock_rel_x)
                {
                    app.on_pet_bubble_click();
                    return LRESULT(0);
                }
                if app.pet.menu_open {
                    if let Some(idx) = pet::hit_test_radial(lx, ly, m, app.pet.edge_peek) {
                        if let Some(action) = RadialAction::from_index(idx) {
                            app.on_pet_radial_action(action);
                            return LRESULT(0);
                        }
                    }
                }
                if pet::hit_test_pet_body(lx, ly, m, app.pet.edge_peek, app.pet.peek_slide) {
                    let mut cur = POINT::default();
                    let _ = GetCursorPos(&mut cur);
                    app.pet.dragging = true;
                    app.pet.drag_moved = false;
                    app.pet.drag_start_time = Some(Instant::now());
                    app.pet.drag_vel_x = 0.0;
                    app.pet.drag_start_cursor = (cur.x, cur.y);
                    app.pet.drag_last_cursor_x = cur.x;
                    app.pet.drag_start_pos = (app.pet.pos_x, app.pet.pos_y);
                    app.pet.nap_until_unix = 0;
                    // Bangunkan Pet malam hari jika pengguna mengkliknya.
                    app.pet.night_awake_until_unix = store::now_unix() + 1800;
                    SetCapture(hwnd);
                    return LRESULT(0);
                }
                if app.pet.menu_open {
                    app.pet.menu_open = false;
                    app.pet.hover_wedge = None;
                    app.pet_sync_and_paint();
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                if app.pet.dragging {
                    let _ = ReleaseCapture();
                    app.pet.dragging = false;
                    let moved = app.pet.drag_moved;
                    let vel_x = app.pet.drag_vel_x;
                    let held_ms = app
                        .pet
                        .drag_start_time
                        .take()
                        .map(|t| t.elapsed().as_millis())
                        .unwrap_or(0);
                    app.pet.drag_moved = false;
                    app.pet.drag_vel_x = 0.0;
                    if moved {
                        let cw = (app.client_w as f32 / scale).max(320.0);
                        let inset = (app.pet.metrics().sprite_size * 0.23).max(20.0);
                        let ledges = app.pet_ledges();
                        // Seret ke tepi kanan/kiri ekstrem (<36 DIP dari dinding) -> langsung parkir Edge-Peek!
                        if app.pet.pos_x >= cw - 36.0 {
                            app.pet.edge_peek = 1;
                            app.pet.pos_x = (cw - inset).max(36.0);
                            app.pet.facing_left = true;
                        } else if app.pet.pos_x <= 36.0 {
                            app.pet.edge_peek = -1;
                            app.pet.pos_x = inset.min(cw - 36.0);
                            app.pet.facing_left = false;
                        } else {
                            app.pet.edge_peek = 0;
                        }
                        if app.pet.edge_peek != 0 {
                            if let Some(floor) = ledges.first() {
                                app.pet.current_ledge_id = floor.id;
                                app.pet.pos_y = floor.y;
                            }
                            app.pet.vx = 0.0;
                            app.pet.vy = 0.0;
                            app.pet.mood = pet::PetMood::Idle;
                            app.pet.dirty = true;
                        } else {
                            app.pet.release_drop(&ledges, vel_x);
                        }
                        app.pet_save_if_dirty();
                    } else if held_ms < 220 {
                        app.pet.menu_open = !app.pet.menu_open;
                        app.pet.squash = -0.10;
                        if app.reduced_motion {
                            app.pet.menu_anim = if app.pet.menu_open { 1.0 } else { 0.0 };
                        }
                        app.pet
                            .sync_base_mood(app.pet_is_music_playing(), pet::current_local_hour());
                    } else {
                        app.pet
                            .sync_base_mood(app.pet_is_music_playing(), pet::current_local_hour());
                    }
                    app.pet_sync_and_paint();
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED | WM_CANCELMODE => {
                if app.pet.dragging {
                    app.pet.dragging = false;
                    app.pet.drag_moved = false;
                    app.pet.drag_vel_x = 0.0;
                    let ledges = app.pet_ledges();
                    app.pet.release_drop(&ledges, 0.0);
                    app.pet_sync_and_paint();
                }
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                if pet::hit_test_pet_body(lx, ly, m, app.pet.edge_peek, app.pet.peek_slide) {
                    app.pet.menu_open = false;
                    app.show_pet_popover(0);
                    app.pet_sync_and_paint();
                }
                LRESULT(0)
            }
            WM_SETCURSOR => {
                let over_bubble = !app.pet.menu_open && app.pet.bubble.is_some();
                let over = app.pet.hover_pet || app.pet.hover_wedge.is_some() || over_bubble;
                let id = if over { IDC_HAND } else { IDC_ARROW };
                if let Ok(c) = LoadCursorW(None, id) {
                    SetCursor(Some(c));
                    return LRESULT(1);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}
