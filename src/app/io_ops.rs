//! Operasi I/O: import/export, dialog folder, private window, dan auto-updater.

use super::*;

impl App {
    pub(super) fn open_path_shell(path: &str, select_in_folder: bool) {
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

    /// Buka proses Launara baru dalam mode Privat (InPrivate), mempertahankan
    /// isolasi `--data-dir` bila sedang dipakai agar tidak menyentuh `%APPDATA%\Launara`.
    pub(super) fn launch_private_window(&mut self) {
        if let Ok(exe) = std::env::current_exe() {
            let mut cmd = std::process::Command::new(exe);
            if let Some(dir) = custom_data_dir() {
                cmd.arg("--data-dir").arg(dir);
            }
            let _ = cmd.arg("--private").spawn();
        }
    }

    /// Ekspor seluruh Kapsul & Klaim ruang aktif ke berkas Markdown di Downloads.
    pub(super) fn export_notes_markdown(&mut self) {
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
    pub(super) fn import_bookmarks_edge_chrome(&mut self) {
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
    pub(super) fn export_bookmarks_html(&mut self) {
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
    pub(super) fn import_passwords_csv(&mut self) {
        use windows::Win32::UI::Controls::Dialogs::{
            GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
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
            Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
            ..Default::default()
        };
        if !unsafe { GetOpenFileNameW(&mut ofn).as_bool() } {
            return;
        }
        let end = file_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(file_buf.len());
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
    pub(super) fn choose_download_dir(&mut self) {
        use windows::Win32::System::Com::CoTaskMemFree;
        use windows::Win32::UI::Shell::{
            SHBrowseForFolderW, SHGetPathFromIDListW, BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS,
            BROWSEINFOW,
        };
        let title_w: Vec<u16> = self
            .tr(
                "Pilih folder unduhan Launara",
                "Choose Launara download folder",
            )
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
    pub(super) fn import_bookmarks_html(&mut self) {
        use windows::Win32::UI::Controls::Dialogs::{
            GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
        };
        let mut file_buf = vec![0u16; 520];
        let filter: Vec<u16> =
            "HTML Bookmarks (*.html;*.htm)\0*.html;*.htm\0All Files (*.*)\0*.*\0\0"
                .encode_utf16()
                .collect();
        let mut ofn = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: self.hwnd,
            lpstrFilter: PCWSTR(filter.as_ptr()),
            lpstrFile: windows::core::PWSTR(file_buf.as_mut_ptr()),
            nMaxFile: file_buf.len() as u32,
            Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
            ..Default::default()
        };
        let ok = unsafe { GetOpenFileNameW(&mut ofn).as_bool() };
        if !ok {
            return;
        }
        let end = file_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(file_buf.len());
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
            return format!("{} {tag}", self.tr("Klik untuk pasang", "Click to install"));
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

    pub(super) fn trigger_update_check(&mut self) {
        if self.update_checking {
            return;
        }
        if let Some((tag, setup_url, sha_url)) = self.update_available.clone() {
            self.update_checking = true;
            self.update_note = Some(format!(
                "{} {tag}...",
                self.tr(
                    "Mengunduh & verifikasi SHA-256",
                    "Downloading & verifying SHA-256"
                )
            ));
            self.invalidate();
            let hwnd_val = self.hwnd.0 as usize;
            std::thread::spawn(move || {
                let res =
                    crate::updater::download_and_verify_update(&setup_url, sha_url.as_deref());
                match res {
                    Ok(path) => match std::process::Command::new(&path).arg("--update").spawn() {
                        Ok(_) => unsafe {
                            let _ = PostMessageW(
                                Some(HWND(hwnd_val as *mut core::ffi::c_void)),
                                WM_CLOSE,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        },
                        Err(e) => {
                            if let Ok(mut slot) = UPDATE_RESULT.lock() {
                                *slot = Some(crate::updater::UpdateOutcome::Error(format!(
                                    "Gagal menjalankan installer update: {e}"
                                )));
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
                    },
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

    /// Cek pembaruan secara senyap di latar belakang (hanya saat opt-in aktif).
    /// Hanya memberi tahu pengguna bila versi baru benar-benar tersedia.
    pub(super) fn trigger_update_check_silent(&mut self) {
        if self.update_checking || self.update_available.is_some() {
            return;
        }
        self.update_checking = true;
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
                    WPARAM(1),
                    LPARAM(0),
                );
            }
        });
    }
}
