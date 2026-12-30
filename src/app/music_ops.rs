//! Logika runtime Launara Music: worker background WinHTTP, host audio WebView2
//! tersembunyi, Smart Auto-Pause lintas tab, Sleep Timer, Quick Play `Ctrl+Shift+P`,
//! dan popover Dynamic Island v2.

use super::*;
use crate::music::{self, MusicJobResult, PlaybackState, RepeatMode};

pub(super) const WM_MUSIC_READY: u32 = WM_APP + 24;

fn js_str(s: &str) -> String {
    format!("\"{}\"", music::json::escape_str(s))
}

impl App {
    pub(super) fn ensure_music_audio_view(&mut self) {
        if self.music_audio_view.is_some() || self.creating {
            return;
        }
        let Some(env) = self.ensure_env() else {
            return;
        };
        self.creating = true;
        let made = webview::create_panel_view(&env, self.hwnd);
        if let Ok(view) = &made {
            view.set_bounds(RECT {
                left: -400,
                top: -400,
                right: -80,
                bottom: -220,
            });
            view.set_visible(true);
            view.add_init_script_sync(music::audio_host::render_ytm_bridge_js());
        }
        self.creating = false;
        if let Ok(view) = made {
            self.music_audio_ready = false;
            self.music_audio_view = Some(view);
        }
    }

    fn music_configure_js(&self, cur: &music::Track) -> String {
        let should_play = matches!(
            self.music.state,
            PlaybackState::Loading | PlaybackState::Playing
        );
        format!(
            "window.__lm && window.__lm.configure({},{},{},{},{},{},{});",
            js_str(&cur.id),
            js_str(&cur.title),
            js_str(&cur.artist),
            js_str(&cur.thumb_url),
            self.music.volume,
            js_str(self.music.eq_preset.code()),
            if should_play { "true" } else { "false" }
        )
    }

    fn music_push_state_js(&self) {
        let code = match self.music.state {
            PlaybackState::Playing => "playing",
            PlaybackState::Loading => "loading",
            _ => "paused",
        };
        let js = format!("window.__lmUiState && window.__lmUiState('{}');", code);
        self.music_exec_ui_js(&js);
    }

    fn music_exec_ui_js(&self, js: &str) {
        if self.panel_open && self.panel_tab == PanelTab::Musik {
            if let Some(pv) = &self.panel_view {
                pv.run_script(js);
            }
        }
        if self.popover_mode == 5 {
            if let Some(pv) = &self.ext_popover_view {
                pv.run_script(js);
            }
        }
        for tab in &self.tabs {
            if tab.url == music::MUSIC_URL {
                if let Some(v) = &tab.view {
                    v.run_script_fire_and_forget(js);
                }
            }
        }
    }

    pub(super) fn music_save_if_dirty(&mut self) {
        if !self.music.dirty || self.is_private {
            return;
        }
        if let Some(dir) = launara_data_dir() {
            let _ = music::store::save_atomic(&dir, &self.music);
            self.music.dirty = false;
        }
    }

    fn spawn_music_job<F>(&self, job: F)
    where
        F: FnOnce() -> MusicJobResult + Send + 'static,
    {
        let tx = self.music_tx.clone();
        let hwnd_raw = self.hwnd.0 as isize;
        std::thread::spawn(move || {
            let res = job();
            let _ = tx.send(res);
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(hwnd_raw as *mut core::ffi::c_void)),
                    WM_MUSIC_READY,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        });
    }

    pub(super) fn music_refresh_views(&self) {
        if self.panel_open && self.panel_tab == PanelTab::Musik {
            self.refresh_panel_ui();
        }
        if self.popover_mode == 5 {
            if let Some(h) = self.ext_popover_hwnd {
                if unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(h).as_bool() }
                {
                    if let Some(pv) = &self.ext_popover_view {
                        pv.set_html(&music::ui_html::render_island_popover_html(self));
                    }
                }
            }
        }
        let music_html = if self
            .tabs
            .iter()
            .any(|t| t.url == music::MUSIC_URL && t.view.is_some())
        {
            Some(music::ui_html::render_music_html(self, true))
        } else {
            None
        };
        if let Some(html) = music_html {
            for tab in &self.tabs {
                if tab.url == music::MUSIC_URL {
                    if let Some(v) = &tab.view {
                        v.navigate_to_string(&html);
                    }
                }
            }
        }
    }

    fn music_push_tick_js(&self, pos: u32, dur: u32) {
        let js = format!("window.__lmUiTick && window.__lmUiTick({pos},{dur});");
        if self.panel_open && self.panel_tab == PanelTab::Musik {
            if let Some(pv) = &self.panel_view {
                pv.run_script(&js);
            }
        }
        if self.popover_mode == 5 {
            if let Some(pv) = &self.ext_popover_view {
                pv.run_script(&js);
            }
        }
        for tab in &self.tabs {
            if tab.url == music::MUSIC_URL {
                if let Some(v) = &tab.view {
                    v.run_script_fire_and_forget(&js);
                }
            }
        }
    }

    pub(super) fn music_start_track(&mut self, track: music::Track) {
        self.music_start_track_at(track, 0);
    }

    pub(super) fn music_start_track_at(&mut self, track: music::Track, start_pos: u32) {
        if !music::is_valid_video_id(&track.id) {
            self.music.state = PlaybackState::Error("ID lagu YouTube Music tidak valid".into());
            self.music_refresh_views();
            self.invalidate();
            return;
        }
        self.ensure_music_audio_view();
        let vid = track.id.clone();
        let title = track.title.clone();
        let artist = track.artist.clone();
        let thumb = track.thumb_url.clone();
        let had_current = self.music.current.is_some();
        self.music.play_track(track);
        self.music.position_sec = start_pos;
        self.music.paused_at_unix = None;
        self.music.current_mime = "audio/ytm".into();
        self.music.current_client = "YTM".into();
        self.music.status_toast = Some("Memuat audio bebas iklan…".into());
        if self.music.active_nav == "lirik" {
            self.music_fetch_lyrics_if_needed();
        }
        if let Some(av) = &self.music_audio_view {
            if self.music_audio_ready {
                let js = format!(
                    "window.__lm && window.__lm.playTrack({},{},{},{},{},{});",
                    js_str(&vid),
                    js_str(&title),
                    js_str(&artist),
                    js_str(&thumb),
                    self.music.volume,
                    js_str(self.music.eq_preset.code())
                );
                av.run_script(&js);
                if start_pos > 3 {
                    av.run_script(&format!("window.__lm && window.__lm.seek({start_pos});"));
                }
            } else {
                av.navigate(&format!("https://music.youtube.com/watch?v={vid}"));
            }
        } else {
            self.music.state = PlaybackState::Error("Host audio WebView2 gagal dibuat".into());
            self.music.status_toast = None;
        }
        self.music_save_if_dirty();
        if !had_current {
            self.layout_children();
        }
        self.music_refresh_views();
        self.invalidate();
    }

    pub(super) fn music_stop_and_free_ram(&mut self) {
        if let Some(av) = self.music_audio_view.take() {
            av.close();
        }
        self.music_audio_ready = false;
        self.music.paused_at_unix = None;
        self.music.paused_by_tab_audio = false;
        self.music.state = PlaybackState::Paused;
        self.music.status_toast = None;
        self.music_refresh_views();
        self.invalidate();
    }

    pub(super) fn music_check_idle_sleep(&mut self) {
        if self.music_audio_view.is_none() || self.music.state != PlaybackState::Paused {
            return;
        }
        let Some(since) = self.music.paused_at_unix else {
            return;
        };
        if store::now_unix().saturating_sub(since) >= 60 {
            if let Some(av) = self.music_audio_view.take() {
                av.close();
            }
            self.music_audio_ready = false;
            self.music.paused_at_unix = None;
            self.music.paused_by_tab_audio = false;
            self.music.status_toast = None;
            self.music_push_state_js();
            self.invalidate();
        }
    }

    pub(super) fn music_ensure_home_loaded(&mut self) {
        if self.music.home_loading || !self.music.home_tracks.is_empty() {
            return;
        }
        self.music.home_loading = true;
        let seed = self.music.smart_seed_track();
        self.spawn_music_job(move || {
            MusicJobResult::HomeDone(music::innertube::smart_home_picks(seed.as_ref()))
        });
    }

    pub(super) fn music_fetch_lyrics_if_needed(&mut self) {
        let Some(cur) = self.music.current.clone() else {
            return;
        };
        if self.music.lyrics_loading || self.music.lyrics_for_id == cur.id {
            return;
        }
        self.music.lyrics_loading = true;
        self.music.lyrics_for_id = cur.id.clone();
        let id = cur.id;
        let title = cur.title;
        let artist = cur.artist;
        self.spawn_music_job(move || {
            let res = music::lyrics::fetch_lyrics(&title, &artist);
            MusicJobResult::LyricsReady(id, res)
        });
    }

    pub(super) fn music_quick_play(&mut self, query: &str) {
        let q = query.trim().to_string();
        if q.is_empty() {
            return;
        }
        self.music.search_query = q.clone();
        self.music.search_loading = true;
        self.music.search_error = None;
        self.music.status_toast = Some(format!("Mencari & memutar \"{q}\"…"));
        self.music_quickplay_pending = true;
        self.music_refresh_views();
        self.spawn_music_job(move || {
            let res = music::innertube::search_ytm(&q);
            MusicJobResult::SearchDone(q, res)
        });
    }

    pub(super) fn open_music_full_tab(&mut self) {
        if self.popover_mode == 5 {
            self.hide_extensions_popover();
        }
        if let Some(idx) = self.tabs.iter().position(|t| t.url == music::MUSIC_URL) {
            let ruang = self.tabs[idx].ruang;
            if ruang != self.active_ruang {
                self.switch_ruang(ruang);
            }
            self.switch_tab(idx);
            self.music_ensure_home_loaded();
            return;
        }
        self.music_ensure_home_loaded();
        self.new_tab(music::MUSIC_URL, Origin::Manual, 0);
    }

    pub(super) fn show_music_island_popover(&mut self) {
        if self.popover_mode == 5 {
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
        let pop_w = self.scale(372).min((wr.right - wr.left - 24).max(280));
        let pop_h = self.scale(152);
        let px = wr.left + ((wr.right - wr.left) - pop_w) / 2;
        let py = wr.top + self.scale(48);
        let html = music::ui_html::render_island_popover_html(self);
        self.popover_mode = 5;
        self.show_themed_popover(POINT { x: px, y: py }, pop_w, pop_h, &html);
    }

    pub(super) fn music_toggle_play(&mut self) {
        if self.music.current.is_none() {
            if let Some(first) = self
                .music
                .queue
                .first()
                .or_else(|| self.music.home_tracks.first())
                .cloned()
            {
                self.music_start_track(first);
            } else {
                self.show_panel(PanelTab::Musik);
                self.music_ensure_home_loaded();
            }
            return;
        }
        match self.music.state {
            PlaybackState::Playing => {
                if let Some(av) = &self.music_audio_view {
                    av.run_script("window.__lm && window.__lm.pause();");
                }
                self.music.state = PlaybackState::Paused;
                self.music.paused_at_unix = Some(store::now_unix());
                self.music.paused_by_tab_audio = false;
                self.music.dirty = true;
                self.music_save_if_dirty();
            }
            PlaybackState::Paused | PlaybackState::Stopped => {
                if self.music_audio_view.is_none() || self.music.state == PlaybackState::Stopped {
                    if let Some(cur) = self.music.current.clone() {
                        let resume_pos = self.music.position_sec;
                        self.music_start_track_at(cur, resume_pos);
                        return;
                    }
                }
                if let Some(av) = &self.music_audio_view {
                    av.run_script("window.__lm && window.__lm.resume();");
                }
                self.music.state = PlaybackState::Playing;
                self.music.paused_at_unix = None;
                self.music.paused_by_tab_audio = false;
            }
            PlaybackState::Loading => {
                if let Some(av) = &self.music_audio_view {
                    av.run_script("window.__lm && window.__lm.pause();");
                }
                self.music.state = PlaybackState::Paused;
                self.music.paused_at_unix = Some(store::now_unix());
                self.music.status_toast = None;
                self.music.paused_by_tab_audio = false;
            }
            PlaybackState::Error(_) => {
                if let Some(cur) = self.music.current.clone() {
                    self.music_start_track(cur);
                    return;
                }
            }
        }
        self.music_refresh_views();
        self.invalidate();
    }

    pub(super) fn music_next(&mut self) {
        if let Some(next) = self.music.next_track() {
            self.music_start_track(next);
        } else if self.music.auto_radio {
            if let Some(cur) = self.music.current.clone() {
                let vid = cur.id;
                self.music.status_toast = Some("Auto-Radio mengambil lagu senada…".into());
                self.music_refresh_views();
                self.spawn_music_job(move || {
                    MusicJobResult::RadioReady(
                        vid.clone(),
                        music::innertube::fetch_radio_up_next(&vid),
                    )
                });
            }
        } else {
            self.music.state = PlaybackState::Paused;
            self.music_refresh_views();
            self.invalidate();
        }
    }

    pub(super) fn music_prev(&mut self) {
        if self.music.position_sec > 3 {
            self.music.position_sec = 0;
            if let Some(av) = &self.music_audio_view {
                av.run_script("window.__lm && window.__lm.seek(0);");
            }
            self.music_push_tick_js(
                0,
                self.music
                    .current
                    .as_ref()
                    .map(|t| t.duration_sec)
                    .unwrap_or(0),
            );
            return;
        }
        if let Some(prev) = self.music.prev_track() {
            self.music_start_track(prev);
        }
    }

    pub(super) fn on_music_ready(&mut self) {
        let jobs: Vec<MusicJobResult> = self.music_rx.try_iter().collect();
        if jobs.is_empty() {
            return;
        }
        let mut need_refresh = false;
        let mut need_invalidate = false;
        for job in jobs {
            match job {
                MusicJobResult::SuggestDone(q, items) => {
                    if self.music.search_suggest_query == q {
                        let arr = items
                            .iter()
                            .map(|s| js_str(s))
                            .collect::<Vec<_>>()
                            .join(",");
                        let js = format!("window.__lmUiSuggest && window.__lmUiSuggest([{arr}]);");
                        self.music_exec_ui_js(&js);
                    }
                }
                MusicJobResult::HomeDone(res) => {
                    self.music.home_loading = false;
                    if let Ok((seed_label, tracks)) = res {
                        self.music.home_seed_label = seed_label;
                        self.music.home_tracks = tracks;
                    }
                    if self.music.active_nav == "beranda" {
                        need_refresh = true;
                    }
                }
                MusicJobResult::SearchDone(q, res) => {
                    if self.music.search_query == q {
                        self.music.search_loading = false;
                        match res {
                            Ok(tracks) => {
                                self.music.search_error = None;
                                let ranked = music::smart_rank_tracks(&q, tracks);
                                let first = ranked.first().cloned();
                                self.music.search_results = ranked;
                                if self.music_quickplay_pending {
                                    self.music_quickplay_pending = false;
                                    if let Some(t) = first {
                                        self.music_start_track(t);
                                        continue;
                                    }
                                }
                            }
                            Err(e) => {
                                self.music_quickplay_pending = false;
                                self.music.search_error = Some(e);
                            }
                        }
                        need_refresh = true;
                        need_invalidate = true;
                    }
                }
                MusicJobResult::RadioReady(_vid, res) => {
                    if let Ok(tracks) = res {
                        let mut first_new = None;
                        for t in tracks {
                            if self.music.add_to_queue(t.clone()) && first_new.is_none() {
                                first_new = Some(t);
                            }
                        }
                        if let Some(next) = first_new {
                            self.music_start_track(next);
                            continue;
                        }
                    }
                    need_refresh = true;
                    need_invalidate = true;
                }
                MusicJobResult::LyricsReady(vid, res) => {
                    if self.music.lyrics_for_id == vid {
                        self.music.lyrics_loading = false;
                        self.music.lyrics = res.unwrap_or_default();
                        if self.music.active_nav == "lirik" {
                            need_refresh = true;
                        }
                    }
                }
                MusicJobResult::ImportDone(res) => {
                    self.music.import_busy = false;
                    match res {
                        Ok(pl) => {
                            let cnt = pl.tracks.len();
                            let name = pl.title.clone();
                            self.music.playlists.insert(0, pl);
                            self.music.dirty = true;
                            self.music.import_msg =
                                Some(format!("Berhasil impor \"{name}\" ({cnt} lagu)"));
                            self.music.status_toast = self.music.import_msg.clone();
                            self.music.active_nav = "perpustakaan".into();
                        }
                        Err(e) => {
                            self.music.import_msg = Some(e.clone());
                            self.music.status_toast = Some(e);
                        }
                    }
                    need_refresh = true;
                    need_invalidate = true;
                }
            }
        }
        self.music_save_if_dirty();
        if need_refresh {
            self.music_refresh_views();
        }
        if need_invalidate {
            self.invalidate();
        }
    }

    pub(super) fn on_music_msg(&mut self, msg: &str) {
        if let Some(rest) = msg.strip_prefix("music:audio:") {
            let cur_id = self
                .music
                .current
                .as_ref()
                .map(|t| t.id.as_str())
                .unwrap_or("");
            if rest == "ready" {
                self.music_audio_ready = true;
                if let Some(cur) = self.music.current.clone() {
                    let js = self.music_configure_js(&cur);
                    if let Some(av) = &self.music_audio_view {
                        av.run_script(&js);
                        if self.music.position_sec > 3 {
                            av.run_script(&format!(
                                "window.__lm && window.__lm.seek({});",
                                self.music.position_sec
                            ));
                        }
                    }
                }
                return;
            }
            if let Some(tick) = rest.strip_prefix("tick:") {
                let mut it = tick.split(':');
                let vid = it.next().unwrap_or("");
                if !vid.is_empty() && vid != cur_id {
                    return;
                }
                let pos = it.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
                let dur = it.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
                self.music.position_sec = pos;
                if dur > 0 {
                    if let Some(cur) = self.music.current.as_mut() {
                        if cur.duration_sec == 0 {
                            cur.duration_sec = dur;
                        }
                    }
                }
                let eff_dur = dur.max(
                    self.music
                        .current
                        .as_ref()
                        .map(|t| t.duration_sec)
                        .unwrap_or(0),
                );
                self.music_push_tick_js(pos, eff_dur);
                return;
            }
            if let Some(vid) = rest.strip_prefix("ended:") {
                if !vid.is_empty() && vid != cur_id {
                    return;
                }
                if self.music.sleep_at_end_of_track {
                    self.music.sleep_at_end_of_track = false;
                    self.music.sleep_preset = "off";
                    self.music.state = PlaybackState::Paused;
                    self.music.status_toast = Some("Sleep Timer: berhenti di akhir lagu".into());
                    self.music_refresh_views();
                    self.invalidate();
                } else {
                    self.music_next();
                }
                return;
            }
            if let Some(st_rest) = rest.strip_prefix("state:") {
                let (vid, st) = match st_rest.split_once(':') {
                    Some((v, s)) => (v, s),
                    None => ("", st_rest),
                };
                if !vid.is_empty() && vid != cur_id {
                    return;
                }
                let prev_state = self.music.state.clone();
                if st == "playing" {
                    self.music.state = PlaybackState::Playing;
                    self.music.paused_at_unix = None;
                    self.music.status_toast = None;
                } else if st == "paused" && self.music.state == PlaybackState::Playing {
                    self.music.state = PlaybackState::Paused;
                    self.music.paused_at_unix = Some(store::now_unix());
                }
                if self.music.state != prev_state {
                    self.music_push_state_js();
                    self.invalidate();
                }
                return;
            }
            if let Some(err_rest) = rest.strip_prefix("error:") {
                let (vid, err) = match err_rest.split_once(':') {
                    Some((v, e)) => (v, e),
                    None => ("", err_rest),
                };
                if !vid.is_empty() && vid != cur_id {
                    return;
                }
                self.music.state = PlaybackState::Error(format!("Audio gagal: {err}"));
                self.music.status_toast = None;
                self.music_refresh_views();
                self.invalidate();
                return;
            }
            return;
        }

        if let Some(nav) = msg.strip_prefix("music:nav:") {
            self.music.active_nav = nav.to_string();
            if nav == "beranda" {
                self.music_ensure_home_loaded();
            } else if nav == "lirik" {
                self.music_fetch_lyrics_if_needed();
            }
            self.music_refresh_views();
            return;
        }
        if msg == "music:home:refresh" {
            self.music.home_tracks.clear();
            self.music.home_loading = false;
            self.music_ensure_home_loaded();
            self.music_refresh_views();
            return;
        }
        if let Some(q) = msg.strip_prefix("music:suggest:") {
            let q = q.trim().to_string();
            self.music.search_suggest_query = q.clone();
            if q.chars().count() < 2 {
                self.music_exec_ui_js("window.__lmUiSuggest && window.__lmUiSuggest([]);");
                return;
            }
            self.spawn_music_job(move || {
                let items = music::innertube::fetch_search_suggestions(&q).unwrap_or_default();
                MusicJobResult::SuggestDone(q, items)
            });
            return;
        }
        if let Some(q) = msg.strip_prefix("music:search:") {
            let q = q.trim().to_string();
            self.music.active_nav = "cari".into();
            self.music.search_query = q.clone();
            self.music.search_suggest_query.clear();
            self.music_quickplay_pending = false;
            if q.is_empty() {
                self.music.search_results.clear();
                self.music.search_loading = false;
                self.music.search_error = None;
                self.music_refresh_views();
                return;
            }
            self.music.push_recent_search(&q);
            self.music_save_if_dirty();
            self.music.search_loading = true;
            self.music.search_error = None;
            self.music_refresh_views();
            self.spawn_music_job(move || {
                MusicJobResult::SearchDone(q.clone(), music::innertube::search_ytm(&q))
            });
            return;
        }
        if let Some(id) = msg.strip_prefix("music:play:") {
            if let Some(t) = self.music.find_track(id) {
                self.music_start_track(t);
            }
            return;
        }
        if msg == "music:toggle" {
            self.music_toggle_play();
            return;
        }
        if msg == "music:stop" {
            self.music.current = None;
            self.music.position_sec = 0;
            self.music.dirty = true;
            self.music_save_if_dirty();
            self.music_stop_and_free_ram();
            self.layout_children();
            return;
        }
        if msg == "music:play" {
            if self.music.state != PlaybackState::Playing {
                self.music_toggle_play();
            }
            return;
        }
        if msg == "music:pause" {
            if matches!(
                self.music.state,
                PlaybackState::Playing | PlaybackState::Loading
            ) {
                self.music_toggle_play();
            }
            return;
        }
        if msg == "music:next" {
            self.music_next();
            return;
        }
        if msg == "music:prev" {
            self.music_prev();
            return;
        }
        if msg == "music:shuffle" {
            self.music.shuffle = !self.music.shuffle;
            self.music_refresh_views();
            return;
        }
        if msg == "music:repeat" {
            self.music.repeat = match self.music.repeat {
                RepeatMode::Off => RepeatMode::All,
                RepeatMode::All => RepeatMode::One,
                RepeatMode::One => RepeatMode::Off,
            };
            self.music_refresh_views();
            return;
        }
        if let Some(sec_s) = msg.strip_prefix("music:seek:") {
            if let Ok(sec) = sec_s.trim().parse::<u32>() {
                self.music.position_sec = sec;
                if let Some(av) = &self.music_audio_view {
                    av.run_script(&format!("window.__lm && window.__lm.seek({sec});"));
                }
                let dur = self
                    .music
                    .current
                    .as_ref()
                    .map(|t| t.duration_sec)
                    .unwrap_or(0);
                self.music_push_tick_js(sec, dur);
            }
            return;
        }
        if let Some(vol_s) = msg.strip_prefix("music:vol:") {
            if let Ok(v) = vol_s.trim().parse::<u8>() {
                self.music.volume = v.min(100);
                self.music.dirty = true;
                if let Some(av) = &self.music_audio_view {
                    av.run_script(&format!(
                        "window.__lm && window.__lm.setVol({});",
                        self.music.volume
                    ));
                }
            }
            return;
        }
        if let Some(id) = msg.strip_prefix("music:like:") {
            self.music.toggle_like(id);
            self.music_save_if_dirty();
            self.music_refresh_views();
            return;
        }
        if let Some(id) = msg.strip_prefix("music:queue:add:") {
            if let Some(t) = self.music.find_track(id) {
                if self.music.add_to_queue(t) {
                    self.music.status_toast = Some("Ditambahkan ke antrean".into());
                }
                self.music_refresh_views();
            }
            return;
        }
        if let Some(id) = msg.strip_prefix("music:queue:del:") {
            self.music.remove_from_queue(id);
            self.music_refresh_views();
            return;
        }
        if let Some(pid) = msg.strip_prefix("music:pl:play:") {
            if let Some(pl) = self.music.playlists.iter().find(|p| p.id == pid).cloned() {
                if let Some(first) = pl.tracks.first().cloned() {
                    self.music.queue = pl.tracks;
                    self.music.active_nav = "antrean".into();
                    self.music_start_track(first);
                }
            }
            return;
        }
        if let Some(pid) = msg.strip_prefix("music:pl:del:") {
            self.music.playlists.retain(|p| p.id != pid);
            self.music.dirty = true;
            self.music_save_if_dirty();
            self.music_refresh_views();
            return;
        }
        if let Some(url) = msg.strip_prefix("music:import:") {
            let url = url.trim().to_string();
            if url.is_empty() || self.music.import_busy {
                return;
            }
            self.music.import_busy = true;
            self.music.import_msg = Some("Mengimpor & mencocokkan playlist…".into());
            self.music.status_toast = self.music.import_msg.clone();
            self.music_refresh_views();
            self.spawn_music_job(move || {
                let res = if url.contains("spotify") {
                    music::spotify_import::import_spotify_playlist(&url)
                } else {
                    music::innertube::fetch_ytm_playlist(&url)
                };
                MusicJobResult::ImportDone(res)
            });
            return;
        }
        if let Some(_id) = msg.strip_prefix("music:lyrics:") {
            self.music.lyrics_for_id.clear();
            self.music.lyrics_loading = false;
            self.music_fetch_lyrics_if_needed();
            self.music_refresh_views();
            return;
        }
        if let Some(preset) = msg.strip_prefix("music:eq:") {
            self.music.eq_preset = music::EqPreset::from_code(preset);
            self.music.dirty = true;
            if let Some(av) = &self.music_audio_view {
                av.run_script(&format!(
                    "window.__lm && window.__lm.setEq({});",
                    js_str(self.music.eq_preset.code())
                ));
            }
            self.music_save_if_dirty();
            self.music_refresh_views();
            return;
        }
        if let Some(spec) = msg.strip_prefix("music:sleep:") {
            let now = store::now_unix();
            self.music.set_sleep_timer(spec, now);
            self.music_refresh_views();
            return;
        }
        if let Some(val) = msg.strip_prefix("music:radio:") {
            self.music.auto_radio = val == "on";
            self.music.dirty = true;
            self.music_save_if_dirty();
            self.music_refresh_views();
            return;
        }
        if let Some(val) = msg.strip_prefix("music:smartpause:") {
            self.music.smart_auto_pause = val == "on";
            if !self.music.smart_auto_pause {
                self.music.paused_by_tab_audio = false;
            }
            self.music.dirty = true;
            self.music_save_if_dirty();
            self.music_refresh_views();
            return;
        }
        if msg == "music:view:full" {
            self.open_music_full_tab();
            return;
        }
        if msg == "music:view:panel" {
            if self.popover_mode == 5 {
                self.hide_extensions_popover();
            }
            self.show_panel(PanelTab::Musik);
            self.music_ensure_home_loaded();
        }
    }

    /// Smart Auto-Pause: otomatis pause Launara Music bila tab browser lain
    /// mulai memutar audio/video, dan lanjut lagi ketika tab lain berhenti.
    pub(super) fn music_check_smart_auto_pause(&mut self) {
        if !self.music.smart_auto_pause {
            return;
        }
        let other_audible = self
            .tabs
            .iter()
            .any(|t| t.url != music::MUSIC_URL && t.playing_audio && !t.muted);
        if other_audible && self.music.state == PlaybackState::Playing {
            if let Some(av) = &self.music_audio_view {
                av.run_script("window.__lm && window.__lm.pause();");
            }
            self.music.state = PlaybackState::Paused;
            self.music.paused_by_tab_audio = true;
            self.music_push_state_js();
            self.invalidate();
        } else if !other_audible
            && self.music.paused_by_tab_audio
            && self.music.state == PlaybackState::Paused
        {
            if let Some(av) = &self.music_audio_view {
                av.run_script("window.__lm && window.__lm.resume();");
            }
            self.music.state = PlaybackState::Playing;
            self.music.paused_by_tab_audio = false;
            self.music_push_state_js();
            self.invalidate();
        }
    }

    pub(super) fn music_check_sleep_timer(&mut self) {
        if self.music.check_sleep_timer(store::now_unix()) {
            if let Some(av) = &self.music_audio_view {
                av.run_script("window.__lm && window.__lm.pause();");
            }
            self.music.state = PlaybackState::Paused;
            self.music.status_toast = Some("Sleep Timer selesai — musik dijeda".into());
            self.music_refresh_views();
            self.invalidate();
        }
    }
}
