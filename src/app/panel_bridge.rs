//! Jembatan pesan JS -> Rust dari panel samping & popover WebView2.

use super::*;

impl App {
    /// Tangani pesan aksi dari panel samping HTML/CSS modern.
    pub(super) fn on_panel_msg(&mut self, msg: &str) {
        if msg.starts_with("music:") {
            self.on_music_msg(msg);
            return;
        }
        if msg.starts_with("pet:") {
            self.on_pet_msg(msg);
            return;
        }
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
        if let Some(id) = msg
            .strip_prefix("kapsul:open:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if let Some(k) = self.kapsuls.iter().find(|k| k.id == id) {
                let (url, parent) = (k.url.clone(), k.tab_id);
                if !url.is_empty() && url != "about:blank" {
                    self.new_tab(&url, Origin::Kapsul, parent);
                }
            }
            return;
        }
        if let Some(id) = msg
            .strip_prefix("kapsul:copy:")
            .and_then(|s| s.parse::<usize>().ok())
        {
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
        if let Some(id) = msg
            .strip_prefix("kapsul:del:")
            .and_then(|s| s.parse::<usize>().ok())
        {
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
        if let Some(id) = msg
            .strip_prefix("klaim:del:")
            .and_then(|s| s.parse::<usize>().ok())
        {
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
        if let Some(idx) = msg
            .strip_prefix("jejak:switch:")
            .and_then(|s| s.parse::<usize>().ok())
        {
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
            self.toast(
                self.tr("Memeriksa pantauan...", "Checking watches...")
                    .to_string(),
            );
            return;
        }
        if let Some(id) = msg
            .strip_prefix("pantau:check:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if !self.pantau_queue.contains(&id) {
                self.pantau_queue.push(id);
                self.pantau_next();
            }
            return;
        }
        if let Some(id) = msg
            .strip_prefix("pantau:open:")
            .and_then(|s| s.parse::<usize>().ok())
        {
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
        if let Some(id) = msg
            .strip_prefix("pantau:del:")
            .and_then(|s| s.parse::<usize>().ok())
        {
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
        if let Some(id) = msg
            .strip_prefix("prompt:copy:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if let Some(pr) = self.prompts.iter().find(|p| p.id == id) {
                let body = pr.body().to_string();
                if self.clipboard_set(&body) {
                    self.toast(self.tr("Prompt disalin", "Prompt copied").to_string());
                }
            }
            return;
        }
        if let Some(id) = msg
            .strip_prefix("prompt:use:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if let Some(pr) = self.prompts.iter().find(|p| p.id == id) {
                let body = pr.body().to_string();
                self.mulai_kirim_ke_ai(body);
            }
            return;
        }
        if let Some(id) = msg
            .strip_prefix("prompt:del:")
            .and_then(|s| s.parse::<usize>().ok())
        {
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
        if let Some(rest) = msg.strip_prefix("site:color:") {
            if let Some((tid_str, hex)) = rest.split_once(':') {
                if let (Ok(tid), Ok(rgb)) = (tid_str.parse::<usize>(), u32::from_str_radix(hex, 16))
                {
                    let mut active_changed = false;
                    for (idx, t) in self.tabs.iter_mut().enumerate() {
                        if t.id == tid {
                            if t.site_color != Some(rgb) {
                                t.site_color = Some(rgb);
                                if idx == self.active {
                                    active_changed = true;
                                }
                            }
                            break;
                        }
                    }
                    if active_changed && crate::theme::is_adaptive(self.theme) {
                        self.refresh_edit_brush();
                        self.apply_dwm();
                        self.pet_sync_and_paint();
                        if self.panel_open {
                            self.refresh_panel_ui();
                        }
                        unsafe {
                            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(
                                Some(self.content_host),
                                None,
                                false,
                            );
                        }
                        self.invalidate();
                    }
                }
            }
            return;
        }
        if let Some(payload) = msg.strip_prefix("peek:hover:") {
            let (url, lbl) = payload.split_once('\t').unwrap_or((payload, ""));
            if self.link_peek_delay_ms > 0
                && !self.settings_open
                && !self.firstrun_open
                && self.link_peek_hwnd.is_none()
                && !self.is_link_peek_in_cooldown()
            {
                self.open_link_peek(url, lbl);
            }
            return;
        }
        if let Some(url) = msg.strip_prefix("peek:ctx:") {
            self.open_link_peek(url, "");
            return;
        }
        if msg == "peek:meta_ready" {
            self.apply_link_peek_meta();
            return;
        }
        if msg == "peek:close" {
            self.close_link_peek();
            return;
        }
        if msg == "peek:pin" {
            self.link_peek_pinned = !self.link_peek_pinned;
            self.invalidate_link_peek();
            return;
        }
        if msg == "peek:toggle_read" {
            self.toggle_link_peek_reader();
            return;
        }
        if msg == "peek:open_tab" {
            let ctx = self.link_peek_context();
            let url = self.link_peek_effective_url();
            let from_burn = self.tabs.get(self.active).map(|t| t.burn).unwrap_or(false);
            let parent_id = if from_burn {
                0
            } else {
                self.tabs.get(self.active).map(|t| t.id).unwrap_or(0)
            };
            self.close_link_peek();
            if let Some(dup_idx) = ctx.dup_tab_idx {
                if let Some(ruang) = self.tabs.get(dup_idx).map(|t| t.ruang) {
                    if ruang != self.active_ruang {
                        self.switch_ruang(ruang);
                    }
                    self.switch_tab(dup_idx);
                    return;
                }
            }
            if webview::is_peekable_url(&url) {
                self.new_tab(&url, Origin::Tautan, parent_id);
                if from_burn {
                    if let Some(t) = self.tabs.get_mut(self.active) {
                        t.burn = true;
                    }
                }
            }
            return;
        }
        if msg == "peek:open_bg" {
            let url = self.link_peek_effective_url();
            let prev_id = self.tabs.get(self.active).map(|t| t.id);
            let from_burn = self.tabs.get(self.active).map(|t| t.burn).unwrap_or(false);
            let parent_id = if from_burn { 0 } else { prev_id.unwrap_or(0) };
            self.close_link_peek();
            if webview::is_peekable_url(&url) {
                self.new_tab(&url, Origin::Tautan, parent_id);
                if from_burn {
                    if let Some(t) = self.tabs.get_mut(self.active) {
                        t.burn = true;
                    }
                }
                if let Some(pid) = prev_id {
                    if let Some(pidx) = self.tabs.iter().position(|t| t.id == pid) {
                        self.switch_tab(pidx);
                    }
                }
                self.toast(
                    self.tr("Dibuka di tab latar", "Opened in background tab")
                        .to_string(),
                );
            }
            return;
        }
        if msg == "peek:burn" {
            let url = self.link_peek_effective_url();
            self.close_link_peek();
            if webview::is_peekable_url(&url) {
                self.new_tab(&url, Origin::Tautan, 0);
                if let Some(t) = self.tabs.get_mut(self.active) {
                    t.burn = true;
                }
                self.toast(
                    self.tr(
                        "Dibuka di Burn Tab sementara",
                        "Opened in temporary Burn Tab",
                    )
                    .to_string(),
                );
                self.invalidate_chrome();
            }
            return;
        }
        if msg == "peek:split" {
            let url = self.link_peek_effective_url();
            let left_id = self.tabs.get(self.active).map(|t| t.id);
            let from_burn = self.tabs.get(self.active).map(|t| t.burn).unwrap_or(false);
            self.close_link_peek();
            if webview::is_peekable_url(&url) {
                let parent_id = if from_burn { 0 } else { left_id.unwrap_or(0) };
                self.new_tab(&url, Origin::Tautan, parent_id);
                if from_burn {
                    if let Some(t) = self.tabs.get_mut(self.active) {
                        t.burn = true;
                    }
                }
                let right_id = self.tabs.get(self.active).map(|t| t.id);
                if let (Some(lid), Some(rid)) = (left_id, right_id) {
                    if lid != rid {
                        if let Some(lidx) = self.tabs.iter().position(|t| t.id == lid) {
                            self.active = lidx;
                            self.split_tab_id = Some(rid);
                            self.sync_active();
                        }
                    }
                }
            }
            return;
        }
        if msg == "peek:copy" {
            let url = self.link_peek_copy_url();
            if !url.is_empty() && self.clipboard_set(&url) {
                self.link_peek_copied_until = Some(Instant::now() + Duration::from_millis(1200));
                self.invalidate_link_peek();
                self.toast(self.tr("Tautan disalin", "Link copied").to_string());
            }
            return;
        }
        if msg == "hemat:zap_start" {
            self.hide_panel();
            self.start_element_picker();
            return;
        }
        if let Some(payload) = msg.strip_prefix("adblock:zap:") {
            if let Some((dom_raw, sel_raw)) = payload.split_once('\t') {
                let dom = dom_raw.trim().to_ascii_lowercase();
                if !dom.is_empty() {
                    if let Some(sel) = settings::sanitize_css_selector(sel_raw) {
                        if !self
                            .adblock_rules
                            .iter()
                            .any(|(d, s)| d == &dom && s == &sel)
                        {
                            self.adblock_rules.push((dom, sel.clone()));
                            let active_is_burn =
                                self.tabs.get(self.active).map(|t| t.burn).unwrap_or(false);
                            if !self.is_private && !active_is_burn {
                                self.save_adblock_rules();
                            }
                        }
                        self.toast(format!(
                            "{} {sel}",
                            self.tr("Disembunyikan di situs ini:", "Hidden on this site:")
                        ));
                        if self.panel_open && self.panel_tab == PanelTab::Hemat {
                            self.refresh_panel_ui();
                        }
                    }
                }
            }
            return;
        }
        if let Some(dom) = msg.strip_prefix("hemat:zap_clear:") {
            let before = self.adblock_rules.len();
            self.adblock_rules
                .retain(|(d, _)| !d.eq_ignore_ascii_case(dom));
            if self.adblock_rules.len() != before {
                self.save_adblock_rules();
                self.toast(
                    self.tr("Aturan Zap direset", "Zap rules cleared")
                        .to_string(),
                );
                self.reload_active();
            }
            self.refresh_panel_ui();
            return;
        }
        if msg == "jejak:clear_history" {
            self.global_history.clear();
            self.dirty = true;
            self.refresh_panel_ui();
            return;
        }
        if let Some(url) = msg.strip_prefix("jejak:del_history:") {
            let before = self.global_history.len();
            self.global_history.retain(|h| h.url != url);
            if self.global_history.len() != before {
                self.dirty = true;
            }
            self.refresh_panel_ui();
            return;
        }
        if let Some(id) = msg
            .strip_prefix("dl:pause:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            webview::pause_download(id);
            if let Some(d) = self.downloads.iter_mut().find(|d| d.id == id) {
                d.paused = true;
            }
            self.refresh_panel_ui();
            return;
        }
        if let Some(id) = msg
            .strip_prefix("dl:resume:")
            .and_then(|s| s.parse::<usize>().ok())
        {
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
        if let Some(id) = msg
            .strip_prefix("dl:cancel:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            webview::cancel_download(id);
            return;
        }
        if let Some(id) = msg
            .strip_prefix("dl:open:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if let Some(d) = self.downloads.iter().find(|d| d.id == id) {
                Self::open_path_shell(&d.path, false);
            }
            return;
        }
        if let Some(id) = msg
            .strip_prefix("dl:folder:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if let Some(d) = self.downloads.iter().find(|d| d.id == id) {
                Self::open_path_shell(&d.path, true);
            }
            return;
        }
        if msg == "dl:clear" {
            self.downloads.retain(|d| d.state == 0);
            self.dirty = true;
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
            self.toast(self.tr("Kunci API dihapus", "API key deleted").to_string());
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
            self.hide_extensions_popover();
            self.new_tab("https://chromewebstore.google.com/", Origin::Manual, 0);
            return;
        }
        if msg == "ext:manage" {
            self.hide_extensions_popover();
            self.show_panel(PanelTab::Ekstensi);
            return;
        }
        if msg == "ext:close_popover" {
            self.hide_extensions_popover();
            return;
        }
        if let Some(id) = msg.strip_prefix("ext:pin:") {
            self.toggle_pin_extension(id);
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
            self.hide_extensions_popover();
            self.open_extension_page(id, false);
            return;
        }
        if let Some(id) = msg.strip_prefix("ext:options:") {
            self.hide_extensions_popover();
            self.open_extension_page(id, true);
            return;
        }
        if let Some(id) = msg.strip_prefix("ext:remove:") {
            self.remove_extension(id);
            return;
        }
        // --- Command Palette (`Ctrl+Shift+P`) ---
        if msg == "cmd:close" {
            self.hide_extensions_popover();
            return;
        }
        if let Some(cmd) = msg.strip_prefix("cmd:") {
            self.hide_extensions_popover();
            self.execute_palette_cmd(cmd);
            return;
        }
        if let Some(action) = msg.strip_prefix("bug:") {
            match action {
                "github" => {
                    self.hide_extensions_popover();
                    self.open_bug_report_github();
                }
                "copy" => {
                    self.copy_bug_report_diag();
                }
                "close" => {
                    self.pending_bug_diag = None;
                    self.pending_bug_incident = false;
                    self.hide_extensions_popover();
                }
                _ => {}
            }
            return;
        }
        // --- Menu Cepat (`...`) sinkron tema ---
        if let Some(action) = msg.strip_prefix("qm:") {
            self.hide_extensions_popover();
            match action {
                "palette" => self.show_command_palette(),
                "split" => self.toggle_split_view(),
                "burn" => self.new_burn_tab(),
                "private" => self.launch_private_window(),
                "reopen" => self.reopen_closed_tab(),
                "history" => self.show_panel(PanelTab::Jejak),
                "kapsul" => self.buat_kapsul(),
                "ai" => {
                    if self.panel_open && self.panel_tab == PanelTab::Ai {
                        self.hide_panel();
                    } else {
                        self.show_panel(PanelTab::Ai);
                    }
                }
                "reader" => {
                    if let Some(v) = self.active_view() {
                        v.run_script_fire_and_forget(webview::READER_MODE_JS);
                    }
                }
                "pip" => {
                    if let Some(v) = self.active_view() {
                        v.run_script_fire_and_forget(webview::PIP_TOGGLE_JS);
                    }
                }
                "fullscreen" => {
                    let next = !self.zen_mode;
                    self.set_zen_mode(next);
                }
                "print" => {
                    if let Some(v) = self.active_view() {
                        v.show_print_ui();
                    }
                }
                "extensions" => {
                    if self.panel_open && self.panel_tab == PanelTab::Ekstensi {
                        self.panel_open = false;
                        self.layout_children();
                        self.invalidate();
                    } else {
                        self.show_panel(PanelTab::Ekstensi);
                    }
                }
                "report_bug" => self.show_bug_report_popover(None),
                "settings" => {
                    self.settings_open = !self.settings_open;
                    self.layout_children();
                    self.invalidate();
                }
                rest if rest.starts_with("group:") => {
                    if let Ok(ci) = rest[6..].parse::<u8>() {
                        if let Some(t) = self.tabs.get_mut(self.active) {
                            t.group_color = ci.min(5);
                            self.dirty = true;
                            self.invalidate_chrome();
                        }
                    }
                }
                _ => {}
            }
            return;
        }
        // --- Menu Klik Kanan Tab sinkron tema ---
        if let Some(action) = msg.strip_prefix("tm:") {
            self.hide_extensions_popover();
            if action == "burn" {
                self.new_burn_tab();
                return;
            }
            let parts: Vec<&str> = action.split(':').collect();
            if parts.len() >= 2 {
                if let Ok(idx) = parts[1].parse::<usize>() {
                    match parts[0] {
                        "pin" => self.toggle_pin_tab(idx),
                        "split" => self.open_tab_in_split(idx),
                        "dup" => self.duplicate_tab(idx),
                        "mute" => self.toggle_mute_tab(idx),
                        "sleep" => self.sleep_single_tab(idx),
                        "close_others" => self.close_other_tabs(idx),
                        "close" => self.close_tab(idx),
                        "group" if parts.len() >= 3 => {
                            if let Ok(ci) = parts[2].parse::<u8>() {
                                if let Some(t) = self.tabs.get_mut(idx) {
                                    t.group_color = ci.min(5);
                                    self.dirty = true;
                                    self.invalidate_chrome();
                                }
                            }
                        }
                        "newfolder" => self.create_folder_for_tab(idx),
                        "tofolder" if parts.len() >= 3 => {
                            if let Ok(fid) = parts[2].parse::<usize>() {
                                self.assign_tab_to_folder(idx, fid);
                            }
                        }
                        "move" if parts.len() >= 3 => {
                            if let Ok(rid) = parts[2].parse::<usize>() {
                                self.move_tab_to_ruang(idx, rid);
                            }
                        }
                        _ => {}
                    }
                }
            }
            return;
        }
        // --- Menu Klik Kanan Folder Tab sinkron tema ---
        if let Some(action) = msg.strip_prefix("fm:") {
            self.hide_extensions_popover();
            let parts: Vec<&str> = action.split(':').collect();
            if parts.len() >= 2 {
                if let Ok(fid) = parts[1].parse::<usize>() {
                    match parts[0] {
                        "newtab" => self.new_tab_in_folder_home(fid),
                        "toggle" => self.toggle_folder(fid),
                        "rename" => self.start_rename_folder(fid),
                        "sleep" => self.sleep_folder_tabs(fid),
                        "mute" => self.toggle_mute_folder(fid),
                        "move" if parts.len() >= 3 => {
                            if let Ok(rid) = parts[2].parse::<usize>() {
                                self.move_folder_to_ruang(fid, rid);
                            }
                        }
                        "color" if parts.len() >= 3 => {
                            if let Ok(ci) = parts[2].parse::<u8>() {
                                self.set_folder_color(fid, ci);
                            }
                        }
                        "icon" if parts.len() >= 3 => {
                            if let Ok(ii) = parts[2].parse::<u8>() {
                                self.set_folder_icon(fid, ii);
                            }
                        }
                        "delete" => self.delete_folder(fid),
                        "closeall" => self.close_folder_tabs(fid),
                        _ => {}
                    }
                }
            }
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
        if msg == "hemat:trim_ram" {
            let (before, after) = self.trim_ram_now();
            if let (Some(b), Some(a)) = (before, after) {
                if b > a {
                    self.toast(hemat::savings_text(b, a));
                } else {
                    self.toast(
                        self.tr("RAM sudah paling ringkas", "RAM already trimmed")
                            .to_string(),
                    );
                }
            }
            return;
        }
        if msg == "hemat:discard_sleeping" {
            let before = self.ram_bytes;
            let mut count = 0usize;
            for i in 0..self.tabs.len() {
                if self.is_tab_sleep_protected(i) {
                    continue;
                }
                if self.tabs[i].state == TabState::Sleeping {
                    self.discard_tab(i);
                    count += 1;
                }
            }
            if count > 0 {
                if let Some(b) = before {
                    self.pending_savings = Some((
                        b,
                        std::time::Instant::now() + std::time::Duration::from_secs(2),
                    ));
                }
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
            .strip_prefix("hemat:sleep_tab:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if idx < self.tabs.len() && !self.is_tab_sleep_protected(idx) {
                self.sleep_tab(idx);
                self.invalidate_chrome();
                self.refresh_panel_ui();
            }
            return;
        }
        if let Some(idx) = msg
            .strip_prefix("hemat:discard_tab:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if idx < self.tabs.len() && !self.is_tab_sleep_protected(idx) {
                let before = self.ram_bytes;
                self.discard_tab(idx);
                if let Some(b) = before {
                    self.pending_savings = Some((
                        b,
                        std::time::Instant::now() + std::time::Duration::from_secs(2),
                    ));
                }
                self.invalidate_chrome();
                self.refresh_panel_ui();
            }
            return;
        }
        if let Some(idx) = msg
            .strip_prefix("hemat:close_tab:")
            .and_then(|s| s.parse::<usize>().ok())
        {
            if self.tabs.len() > 1 && idx < self.tabs.len() {
                self.close_tab(idx);
                self.refresh_panel_ui();
            }
            return;
        }
        if let Some(raw) = msg.strip_prefix("hemat:awake_add:") {
            if let Some(domain) = settings::normalize_domain(raw) {
                if !self.awake.iter().any(|d| d.eq_ignore_ascii_case(&domain)) {
                    self.awake.push(domain.clone());
                    self.dirty = true;
                    self.toast(format!(
                        "{} {domain}",
                        self.tr("Anti-tidur:", "Never sleep:")
                    ));
                }
            }
            self.invalidate_chrome();
            self.refresh_panel_ui();
            return;
        }
        if let Some(dom) = msg.strip_prefix("hemat:awake_del:") {
            let before = self.awake.len();
            self.awake.retain(|d| !d.eq_ignore_ascii_case(dom));
            if self.awake.len() != before {
                self.dirty = true;
            }
            self.invalidate_chrome();
            self.refresh_panel_ui();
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
}
