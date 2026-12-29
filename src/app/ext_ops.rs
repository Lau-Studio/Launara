//! Manajemen ekstensi browser (Chrome Web Store CRX3 & folder unpacked).

use super::*;

impl App {
    pub(super) fn install_extension_cws(&mut self, input: String) {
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
    pub(super) fn load_extension_unpacked(&mut self) {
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
    pub(super) fn finish_install_extension(&mut self, mut rec: crate::extensions::ExtensionRecord) {
        let mut reg_err: Option<String> = None;
        let data_dir = launara_data_dir();
        let ext_folder = rec.resolved_path(data_dir.as_deref());
        let mut seen_profiles = std::collections::HashSet::new();
        // Daftarkan pada semua profil Ruang yang saat ini punya controller hidup.
        for t in &self.tabs {
            let Some(ref view) = t.view else {
                continue;
            };
            let prof = webview::profile_name_for_ruang(t.ruang, self.is_private);
            if !seen_profiles.insert(prof) {
                continue;
            }
            match view.add_browser_extension(&ext_folder) {
                Ok((wv_id, _)) => {
                    if !wv_id.is_empty() {
                        rec.wv_id = wv_id;
                    }
                }
                Err(e) => {
                    if reg_err.is_none() {
                        reg_err = Some(e);
                    }
                }
            }
        }
        if !rec.wv_id.is_empty() {
            self.removed_ext_wv_ids
                .retain(|id| !id.eq_ignore_ascii_case(&rec.wv_id));
        }
        // Tandai hanya profil Ruang yang hidup; Ruang tidur/discard akan sinkron saat bangun.
        self.ext_synced_profiles = seen_profiles;
        if let Some(existing) = self.extensions.iter_mut().find(|e| e.id == rec.id) {
            *existing = rec.clone();
        } else {
            self.extensions.push(rec.clone());
        }
        if let Some(dir) = data_dir {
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
        self.invalidate_chrome();
        self.refresh_panel_ui();
        self.refresh_ext_popover();
    }

    /// Aktifkan/matikan ekstensi yang terpasang di semua profil Ruang (hidup maupun tidur).
    pub(super) fn toggle_extension(&mut self, id: &str) {
        let Some(pos) = self.extensions.iter().position(|e| e.id == id) else {
            return;
        };
        let next = !self.extensions[pos].enabled;
        self.extensions[pos].enabled = next;
        let wv_id = self.extensions[pos].wv_id.clone();
        let data_dir = launara_data_dir();
        let ext_folder = self.extensions[pos].resolved_path(data_dir.as_deref());
        let mut seen_profiles = std::collections::HashSet::new();
        if !wv_id.is_empty() {
            for t in &self.tabs {
                let Some(ref v) = t.view else {
                    continue;
                };
                let prof = webview::profile_name_for_ruang(t.ruang, self.is_private);
                if seen_profiles.insert(prof) {
                    v.set_browser_extension_enabled(&wv_id, next);
                }
            }
        } else if next {
            for t in &self.tabs {
                let Some(ref v) = t.view else {
                    continue;
                };
                let prof = webview::profile_name_for_ruang(t.ruang, self.is_private);
                if seen_profiles.insert(prof) {
                    if let Ok((new_id, _)) = v.add_browser_extension(&ext_folder) {
                        if !new_id.is_empty() {
                            self.extensions[pos].wv_id = new_id;
                        }
                    }
                }
            }
        }
        self.ext_synced_profiles = seen_profiles;
        if let Some(dir) = data_dir {
            crate::extensions::save_registry(&dir, &self.extensions);
        }
        self.refresh_panel_ui();
        self.refresh_ext_popover();
    }

    /// Sematkan / lepas sematan ekstensi ke toolbar atas & rel ikon kiri.
    pub(super) fn toggle_pin_extension(&mut self, id: &str) {
        let Some(ext) = self.extensions.iter_mut().find(|e| e.id == id) else {
            return;
        };
        ext.pinned = !ext.pinned;
        if let Some(dir) = launara_data_dir() {
            crate::extensions::save_registry(&dir, &self.extensions);
        }
        self.invalidate_chrome();
        self.refresh_panel_ui();
        self.refresh_ext_popover();
    }
    /// atau halaman opsi (tab penuh) milik ekstensi (`chrome-extension://<wv_id>/...`).
    pub(super) fn open_extension_page(&mut self, id: &str, options: bool) {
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
        // Tutup popup ekstensi sebelumnya bila masih valid agar tidak menumpuk.
        if let Some(old) = self.ext_popup_hwnd.take() {
            unsafe {
                if windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(old)).as_bool() {
                    let _ = DestroyWindow(old);
                }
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
        let px =
            pt.x.clamp(wr.left + 8, (wr.right - pw - 8).max(wr.left + 8));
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
            if let Ok(view) =
                webview::attach_url_popup_window(&env, popup_hwnd, &u, Some(&prof), self.is_private)
            {
                view.set_default_bg(theme::colors(self.theme).bar);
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

    /// Hapus ekstensi dari WebView2 (lintas Ruang hidup & tidur), registry, dan folder CWS.
    pub(super) fn remove_extension(&mut self, id: &str) {
        let Some(pos) = self.extensions.iter().position(|e| e.id == id) else {
            return;
        };
        let rec = self.extensions.remove(pos);
        let mut seen_profiles = std::collections::HashSet::new();
        if !rec.wv_id.is_empty() {
            for t in &self.tabs {
                let Some(ref v) = t.view else {
                    continue;
                };
                let prof = webview::profile_name_for_ruang(t.ruang, self.is_private);
                if seen_profiles.insert(prof) {
                    v.remove_browser_extension(&rec.wv_id);
                }
            }
            if !self
                .removed_ext_wv_ids
                .iter()
                .any(|x| x.eq_ignore_ascii_case(&rec.wv_id))
            {
                self.removed_ext_wv_ids.push(rec.wv_id.clone());
            }
        }
        self.ext_synced_profiles = seen_profiles;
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
        self.invalidate_chrome();
        self.refresh_panel_ui();
        self.refresh_ext_popover();
    }
}
