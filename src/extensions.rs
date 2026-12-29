//! Ekosistem Ekstensi Launara (Fase 6 — 100% clean-room, tanpa crate luar).
//!
//! Mendukung:
//! - Unduh & ekstrak paket **CRX3 / CRX2** langsung dari Chrome Web Store
//!   melalui WinHTTP (input ID 32 karakter atau tautan lengkap CWS).
//! - Muat ekstensi **Unpacked (Developer)** dari folder lokal berisi `manifest.json`.
//! - Parser `manifest.json` MV2/MV3 clean-room lengkap dengan resolusi `__MSG_*__`
//!   dari `_locales/en/messages.json`.
//! - Registry lokal atomik (`<data_dir>/extensions/registry.txt`).
//! - Jembatan pencocokan pola `content_scripts` untuk fallback user-script.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    SHBrowseForFolderW, SHGetPathFromIDListW, BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS, BROWSEINFOW,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MAX_CRX_BYTES: usize = 50 * 1024 * 1024; // 50 MB safety cap

/// Asal pemasangan ekstensi.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExtensionSource {
    /// Diunduh dari Chrome Web Store (file disimpan di `<data_dir>/extensions/<id>`).
    Cws,
    /// Dimuat dari folder lokal developer (tidak dihapus saat uninstall).
    Unpacked,
}

impl ExtensionSource {
    pub fn as_str(self) -> &'static str {
        match self {
            ExtensionSource::Cws => "cws",
            ExtensionSource::Unpacked => "unpacked",
        }
    }

    pub fn from_str(s: &str) -> Self {
        if s == "unpacked" {
            ExtensionSource::Unpacked
        } else {
            ExtensionSource::Cws
        }
    }
}

/// Metadata satu ekstensi yang terpasang di Launara.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionRecord {
    /// ID stabil di Launara (CWS 32-char ID atau `unpacked-<hash>`).
    pub id: String,
    /// ID runtime dari WebView2/Chromium (`AddBrowserExtension`) untuk `chrome-extension://<wv_id>/...`.
    pub wv_id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    /// Folder absolut yang berisi `manifest.json`.
    pub path: String,
    pub enabled: bool,
    /// Path relatif halaman popup (`action.default_popup` / `browser_action.default_popup`).
    pub popup: String,
    /// Path relatif halaman opsi (`options_ui.page` / `options_page`).
    pub options: String,
    pub source: ExtensionSource,
    /// Jika true, ikon ekstensi ditampilkan di toolbar atas / rel kiri untuk 1-klik buka popup.
    pub pinned: bool,
}

impl ExtensionRecord {
    /// Folder efektif tempat `manifest.json` ekstensi berada.
    /// Pada Mode Portable (mis. huruf drive USB berubah), ekstensi CWS otomatis
    /// jatuh kembali ke `<data_dir>/extensions/<id>` bila `self.path` lama tidak ditemukan.
    pub fn resolved_path(&self, data_dir: Option<&Path>) -> PathBuf {
        let p = PathBuf::from(&self.path);
        if p.exists() {
            return p;
        }
        if self.source == ExtensionSource::Cws && is_valid_cws_id(&self.id) {
            if let Some(dir) = data_dir {
                let candidate = extensions_root(dir).join(&self.id);
                if candidate.exists() {
                    return candidate;
                }
            }
        }
        p
    }

    /// URL `chrome-extension://` untuk membuka popup ekstensi, bila ada.
    pub fn popup_url(&self) -> Option<String> {
        let host = if !self.wv_id.is_empty() {
            &self.wv_id
        } else {
            return None;
        };
        if self.popup.is_empty() {
            None
        } else {
            let p = self.popup.trim_start_matches('/');
            Some(format!("chrome-extension://{host}/{p}"))
        }
    }

    /// URL `chrome-extension://` untuk membuka halaman opsi ekstensi, bila ada.
    pub fn options_url(&self) -> Option<String> {
        let host = if !self.wv_id.is_empty() {
            &self.wv_id
        } else {
            return None;
        };
        if self.options.is_empty() {
            None
        } else {
            let p = self.options.trim_start_matches('/');
            Some(format!("chrome-extension://{host}/{p}"))
        }
    }
}

/// Ringkasan hasil baca `manifest.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestInfo {
    pub name: String,
    pub version: String,
    pub description: String,
    pub manifest_version: u32,
    pub popup: String,
    pub options: String,
}

/// Ekstrak ID ekstensi Chrome Web Store 32 karakter (`a..=p`) dari input mentah atau URL CWS.
pub fn parse_cws_id(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if is_valid_cws_id(trimmed) {
        return Some(trimmed.to_ascii_lowercase());
    }
    // Cek segmen path URL (chromewebstore.google.com/detail/<slug>/<id> atau chrome.google.com/webstore/detail/...)
    let without_query = trimmed.split(['?', '#']).next().unwrap_or(trimmed);
    for seg in without_query.split('/').rev() {
        let s = seg.trim();
        if is_valid_cws_id(s) {
            return Some(s.to_ascii_lowercase());
        }
    }
    None
}

fn is_valid_cws_id(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| matches!(b, b'a'..=b'p' | b'A'..=b'P'))
}

/// Lepas header biner CRX3 atau CRX2 dan kembalikan irisan payload ZIP di dalamnya.
pub fn strip_crx_header(bytes: &[u8]) -> Result<&[u8], String> {
    if bytes.len() < 16 {
        return Err("File CRX terlalu pendek".to_string());
    }
    if &bytes[0..4] != b"Cr24" {
        // Jika pengguna/server langsung mengembalikan ZIP murni, terima langsung.
        if bytes.starts_with(b"PK\x03\x04") {
            return Ok(bytes);
        }
        return Err("Header CRX tidak valid (bukan Cr24)".to_string());
    }
    let version = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    let offset = match version {
        3 => {
            let header_len =
                u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
            12usize
                .checked_add(header_len)
                .ok_or_else(|| "Panjang header CRX3 meluap".to_string())?
        }
        2 => {
            let pubkey_len =
                u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
            let sig_len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
            16usize
                .checked_add(pubkey_len)
                .and_then(|v| v.checked_add(sig_len))
                .ok_or_else(|| "Panjang header CRX2 meluap".to_string())?
        }
        other => return Err(format!("Versi CRX tidak didukung: {other}")),
    };
    if offset >= bytes.len() {
        return Err("Offset payload ZIP di luar ukuran file CRX".to_string());
    }
    let payload = &bytes[offset..];
    if !payload.starts_with(b"PK\x03\x04") && !payload.starts_with(b"PK\x05\x06") {
        return Err("Payload di dalam CRX bukan arsip ZIP yang valid".to_string());
    }
    Ok(payload)
}

/// Unduh berkas `.crx` dari endpoint resmi pembaruan Chrome Web Store via WinHTTP.
pub fn download_cws_crx(cws_id: &str) -> Result<Vec<u8>, String> {
    let path = format!(
        "/service/update2/crx?response=redirect&prodversion=131.0.0.0&acceptformat=crx3&x=id%3D{cws_id}%26uc"
    );
    let host_w: Vec<u16> = "clients2.google.com\0".encode_utf16().collect();
    let path_w: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let ua_w: Vec<u16> = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36\0"
        .encode_utf16()
        .collect();
    let verb_w: Vec<u16> = "GET\0".encode_utf16().collect();

    unsafe {
        let session = WinHttpOpen(
            PCWSTR(ua_w.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHttpOpen gagal".to_string());
        }
        let _ = WinHttpSetTimeouts(session, 8_000, 8_000, 15_000, 30_000);
        let connect = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), 443, 0);
        if connect.is_null() {
            let _ = WinHttpCloseHandle(session);
            return Err("Gagal terhubung ke clients2.google.com".to_string());
        }
        let request = WinHttpOpenRequest(
            connect,
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if request.is_null() {
            let _ = WinHttpCloseHandle(connect);
            let _ = WinHttpCloseHandle(session);
            return Err("WinHttpOpenRequest gagal".to_string());
        }

        let res = (|| -> Result<Vec<u8>, String> {
            WinHttpSendRequest(request, None, None, 0, 0, 0)
                .map_err(|e| format!("Gagal mengirim permintaan CWS: {e}"))?;
            WinHttpReceiveResponse(request, std::ptr::null_mut())
                .map_err(|e| format!("Tidak ada respons dari CWS: {e}"))?;

            let mut status: u32 = 0;
            let mut status_len = std::mem::size_of::<u32>() as u32;
            let _ = WinHttpQueryHeaders(
                request,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(),
                Some(&mut status as *mut u32 as *mut _),
                &mut status_len,
                std::ptr::null_mut(),
            );
            if status == 204 {
                return Err(
                    "Ekstensi tidak ditemukan atau tidak tersedia untuk diunduh (HTTP 204)"
                        .to_string(),
                );
            }
            if status != 200 {
                return Err(format!("Server CWS mengembalikan HTTP {status}"));
            }

            let mut body = Vec::new();
            loop {
                let mut avail: u32 = 0;
                if WinHttpQueryDataAvailable(request, &mut avail).is_err() || avail == 0 {
                    break;
                }
                let to_read = (avail as usize).min(65536);
                if body.len() + to_read > MAX_CRX_BYTES {
                    return Err("Ukuran paket ekstensi melebihi batas 50 MB".to_string());
                }
                let start = body.len();
                body.resize(start + to_read, 0);
                let mut read: u32 = 0;
                WinHttpReadData(
                    request,
                    body[start..].as_mut_ptr() as *mut _,
                    to_read as u32,
                    &mut read,
                )
                .map_err(|e| format!("Gagal membaca data CRX: {e}"))?;
                body.truncate(start + read as usize);
                if read == 0 {
                    break;
                }
            }
            if body.is_empty() {
                return Err("Respons CRX kosong".to_string());
            }
            Ok(body)
        })();

        let _ = WinHttpCloseHandle(request);
        let _ = WinHttpCloseHandle(connect);
        let _ = WinHttpCloseHandle(session);
        res
    }
}

/// Ekstrak payload ZIP ke `dest_dir` menggunakan `tar.exe` bawaan Windows 10/11
/// (fallback ke PowerShell `Expand-Archive` bila perlu).
pub fn extract_zip_to_dir(zip_bytes: &[u8], dest_dir: &Path) -> Result<(), String> {
    if dest_dir.exists() {
        let _ = std::fs::remove_dir_all(dest_dir);
    }
    std::fs::create_dir_all(dest_dir).map_err(|e| format!("Gagal membuat folder ekstensi: {e}"))?;

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_zip = dest_dir.parent().unwrap_or(dest_dir).join(format!(
        "._tmp_{}_{}.zip",
        std::process::id(),
        nanos
    ));
    std::fs::write(&tmp_zip, zip_bytes)
        .map_err(|e| format!("Gagal menulis arsip sementara: {e}"))?;

    let tar_ok = std::process::Command::new("tar.exe")
        .args(["-xf"])
        .arg(&tmp_zip)
        .arg("-C")
        .arg(dest_dir)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if !tar_ok {
        let ps_cmd = format!(
            "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
            tmp_zip.to_string_lossy().replace('\'', "''"),
            dest_dir.to_string_lossy().replace('\'', "''"),
        );
        let ps_ok = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps_cmd])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ps_ok {
            let _ = std::fs::remove_file(&tmp_zip);
            return Err(
                "Gagal mengekstrak arsip ekstensi (tar & Expand-Archive gagal)".to_string(),
            );
        }
    }
    let _ = std::fs::remove_file(&tmp_zip);

    if !dest_dir.join("manifest.json").exists() {
        return Err("Ekstensi tidak memiliki manifest.json setelah diekstrak".to_string());
    }
    Ok(())
}

/// Unduh, ekstrak, dan parse ekstensi dari Chrome Web Store ke `<data_dir>/extensions/<id>/`.
pub fn install_from_cws(data_dir: &Path, input: &str) -> Result<ExtensionRecord, String> {
    let cws_id = parse_cws_id(input).ok_or_else(|| {
        "Masukkan URL Chrome Web Store atau ID ekstensi 32 huruf yang valid".to_string()
    })?;
    let crx = download_cws_crx(&cws_id)?;
    let zip_payload = strip_crx_header(&crx)?;
    let dest = extensions_root(data_dir).join(&cws_id);
    extract_zip_to_dir(zip_payload, &dest)?;
    let info = parse_manifest(&dest)?;
    Ok(ExtensionRecord {
        id: cws_id,
        wv_id: String::new(),
        name: info.name,
        version: info.version,
        description: info.description,
        path: dest.to_string_lossy().to_string(),
        enabled: true,
        popup: info.popup,
        options: info.options,
        source: ExtensionSource::Cws,
        pinned: false,
    })
}

/// Muat ekstensi developer unpacked dari folder lokal berisi `manifest.json`.
pub fn load_unpacked_dir(folder: &Path) -> Result<ExtensionRecord, String> {
    if !folder.join("manifest.json").exists() {
        return Err("Folder yang dipilih tidak berisi manifest.json".to_string());
    }
    let info = parse_manifest(folder)?;
    let canonical = folder
        .canonicalize()
        .unwrap_or_else(|_| folder.to_path_buf());
    // Hapus prefix UNC `\\?\` bila ada agar WebView2 AddBrowserExtension menerima path normal.
    let path_str = canonical.to_string_lossy().to_string();
    let clean_path = path_str
        .strip_prefix(r"\\?\")
        .unwrap_or(&path_str)
        .to_string();
    let id = format!(
        "unpacked-{:016x}",
        fnv1a_64(clean_path.to_ascii_lowercase().as_bytes())
    );
    Ok(ExtensionRecord {
        id,
        wv_id: String::new(),
        name: info.name,
        version: info.version,
        description: info.description,
        path: clean_path,
        enabled: true,
        popup: info.popup,
        options: info.options,
        source: ExtensionSource::Unpacked,
        pinned: false,
    })
}

/// Parse `manifest.json` di dalam folder ekstensi (MV2 & MV3) lengkap dengan
/// resolusi string lokalisasi `__MSG_<key>__`.
pub fn parse_manifest(ext_dir: &Path) -> Result<ManifestInfo, String> {
    let raw = std::fs::read_to_string(ext_dir.join("manifest.json"))
        .map_err(|e| format!("Gagal membaca manifest.json: {e}"))?;
    let mut info = parse_manifest_json(&raw)?;
    if info.name.contains("__MSG_") || info.description.contains("__MSG_") {
        let locales = load_locale_messages(ext_dir);
        info.name = resolve_i18n(&info.name, &locales);
        info.description = resolve_i18n(&info.description, &locales);
    }
    if info.name.trim().is_empty() {
        info.name = ext_dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Extension")
            .to_string();
    }
    Ok(info)
}

/// Parse string JSON `manifest.json` secara mandiri (tanpa `serde`).
pub fn parse_manifest_json(raw: &str) -> Result<ManifestInfo, String> {
    let text = raw.trim_start_matches('\u{feff}');
    let name = json_top_string(text, "name").unwrap_or_default();
    let version = json_top_string(text, "version").unwrap_or_else(|| "0.0".to_string());
    let description = json_top_string(text, "description").unwrap_or_default();
    let manifest_version = json_top_u32(text, "manifest_version").unwrap_or(3);

    let popup = json_top_object(text, "action")
        .and_then(|obj| json_top_string(obj, "default_popup"))
        .or_else(|| {
            json_top_object(text, "browser_action")
                .and_then(|obj| json_top_string(obj, "default_popup"))
        })
        .unwrap_or_default();

    let options = json_top_object(text, "options_ui")
        .and_then(|obj| json_top_string(obj, "page"))
        .or_else(|| json_top_string(text, "options_page"))
        .unwrap_or_default();

    Ok(ManifestInfo {
        name,
        version,
        description,
        manifest_version,
        popup,
        options,
    })
}

fn load_locale_messages(ext_dir: &Path) -> Vec<(String, String)> {
    let locales_dir = ext_dir.join("_locales");
    let candidates = [
        locales_dir.join("en").join("messages.json"),
        locales_dir.join("en_US").join("messages.json"),
        locales_dir.join("en_GB").join("messages.json"),
    ];
    let msg_path = candidates.into_iter().find(|p| p.exists()).or_else(|| {
        std::fs::read_dir(&locales_dir)
            .ok()?
            .flatten()
            .map(|e| e.path().join("messages.json"))
            .find(|p| p.exists())
    });
    let Some(path) = msg_path else {
        return Vec::new();
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let text = raw.trim_start_matches('\u{feff}');
    parse_locale_messages_json(text)
}

fn parse_locale_messages_json(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut depth = 0i32;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                depth -= 1;
                i += 1;
            }
            b'"' if depth == 1 => {
                if let Some((key, next)) = read_json_string(text, i) {
                    i = skip_ws(bytes, next);
                    if i < bytes.len() && bytes[i] == b':' {
                        i = skip_ws(bytes, i + 1);
                        if i < bytes.len() && bytes[i] == b'{' {
                            if let Some((obj, after)) = read_balanced_object(text, i) {
                                if let Some(msg) = json_top_string(obj, "message") {
                                    out.push((key.to_ascii_lowercase(), msg));
                                }
                                i = after;
                                continue;
                            }
                        }
                    }
                } else {
                    i += 1;
                }
            }
            b'"' => {
                if let Some((_, next)) = read_json_string(text, i) {
                    i = next;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    out
}

fn resolve_i18n(s: &str, messages: &[(String, String)]) -> String {
    let mut out = s.to_string();
    for _ in 0..32 {
        let Some(start) = out.find("__MSG_") else {
            break;
        };
        let rest = &out[start + 6..];
        let Some(end) = rest.find("__") else {
            break;
        };
        let key = rest[..end].to_ascii_lowercase();
        if let Some((_, val)) = messages.iter().find(|(k, _)| *k == key) {
            out.replace_range(start..start + 6 + end + 2, val);
        } else {
            break;
        }
    }
    out
}

/// Direktori akar tempat ekstensi CWS & registry disimpan (`<data_dir>/extensions`).
pub fn extensions_root(data_dir: &Path) -> PathBuf {
    data_dir.join("extensions")
}

/// Muat daftar ekstensi tersimpan dari `<data_dir>/extensions/registry.txt`.
pub fn load_registry(data_dir: &Path) -> Vec<ExtensionRecord> {
    let path = extensions_root(data_dir).join("registry.txt");
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    decode_registry(&raw)
}

/// Simpan daftar ekstensi secara atomik ke `<data_dir>/extensions/registry.txt`.
pub fn save_registry(data_dir: &Path, list: &[ExtensionRecord]) {
    let root = extensions_root(data_dir);
    let _ = std::fs::create_dir_all(&root);
    let target = root.join("registry.txt");
    let tmp = root.join("registry.txt.tmp");
    let encoded = encode_registry(list);
    if std::fs::write(&tmp, encoded).is_ok() {
        let _ = std::fs::rename(&tmp, &target).or_else(|_| {
            let _ = std::fs::remove_file(&target);
            std::fs::rename(&tmp, &target)
        });
    }
}

pub fn encode_registry(list: &[ExtensionRecord]) -> String {
    let mut out = String::new();
    for r in list {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            clean_field(&r.id),
            clean_field(&r.wv_id),
            clean_field(&r.name),
            clean_field(&r.version),
            clean_field(&r.description),
            clean_field(&r.path),
            if r.enabled { "1" } else { "0" },
            clean_field(&r.popup),
            clean_field(&r.options),
            r.source.as_str(),
            if r.pinned { "1" } else { "0" },
        ));
    }
    out
}

pub fn decode_registry(raw: &str) -> Vec<ExtensionRecord> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 10 {
            continue;
        }
        out.push(ExtensionRecord {
            id: cols[0].to_string(),
            wv_id: cols[1].to_string(),
            name: cols[2].to_string(),
            version: cols[3].to_string(),
            description: cols[4].to_string(),
            path: cols[5].to_string(),
            enabled: cols[6] == "1",
            popup: cols[7].to_string(),
            options: cols[8].to_string(),
            source: ExtensionSource::from_str(cols[9]),
            pinned: cols.get(10).copied() == Some("1"),
        });
    }
    out
}

/// Hapus folder ekstensi yang dikelola Launara (khusus sumber CWS di dalam `<data_dir>/extensions`).
pub fn remove_extension_files(data_dir: &Path, rec: &ExtensionRecord) {
    if rec.source != ExtensionSource::Cws {
        return;
    }
    let root = extensions_root(data_dir);
    if is_valid_cws_id(&rec.id) {
        let managed = root.join(&rec.id);
        if managed.exists() {
            let _ = std::fs::remove_dir_all(&managed);
        }
    }
    let target = PathBuf::from(&rec.path);
    let root_norm = root
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase();
    let target_norm = target
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase();
    if !root_norm.is_empty()
        && target_norm.len() > root_norm.len() + 1
        && target_norm.starts_with(&root_norm)
        && target_norm.as_bytes().get(root_norm.len()) == Some(&b'\\')
        && target.exists()
    {
        let _ = std::fs::remove_dir_all(&target);
    }
}

/// Cocokkan pola URL match pattern ekstensi Chromium (`<all_urls>`, `*://*.example.com/*`, dll.).
#[allow(dead_code)]
pub fn match_url_pattern(pattern: &str, url: &str) -> bool {
    let pat = pattern.trim();
    if pat == "<all_urls>" {
        return url.starts_with("http://") || url.starts_with("https://");
    }
    let Some((p_scheme, p_rest)) = pat.split_once("://") else {
        return false;
    };
    let Some((u_scheme, u_rest)) = url.split_once("://") else {
        return false;
    };
    if p_scheme != "*" && !p_scheme.eq_ignore_ascii_case(u_scheme) {
        return false;
    }
    let (p_host, p_path) = match p_rest.split_once('/') {
        Some((h, p)) => (h, format!("/{p}")),
        None => (p_rest, "/".to_string()),
    };
    let (u_host_port, u_path) = match u_rest.split_once('/') {
        Some((h, p)) => (h, format!("/{p}")),
        None => (u_rest, "/".to_string()),
    };
    let u_host = u_host_port.split(':').next().unwrap_or(u_host_port);
    let host_ok = if p_host == "*" {
        true
    } else if let Some(suffix) = p_host.strip_prefix("*.") {
        u_host.eq_ignore_ascii_case(suffix)
            || (u_host.len() > suffix.len()
                && u_host
                    .as_bytes()
                    .get(u_host.len() - suffix.len() - 1)
                    .copied()
                    == Some(b'.')
                && u_host[u_host.len() - suffix.len()..].eq_ignore_ascii_case(suffix))
    } else {
        u_host.eq_ignore_ascii_case(p_host)
    };
    if !host_ok {
        return false;
    }
    wildcard_match(&p_path, &u_path)
}

#[allow(dead_code)]
fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p = pattern.as_bytes();
    let t = text.as_bytes();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_p, mut star_t) = (None, 0usize);
    while ti < t.len() {
        if pi < p.len() && p[pi] == t[ti] {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star_p = Some(pi);
            pi += 1;
            star_t = ti;
        } else if let Some(sp) = star_p {
            pi = sp + 1;
            star_t += 1;
            ti = star_t;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

/// Dialog pemilih folder native Windows (`SHBrowseForFolderW`) untuk "Load Unpacked".
pub fn pick_unpacked_folder(owner: HWND, title: &str) -> Option<PathBuf> {
    let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let bi = BROWSEINFOW {
        hwndOwner: owner,
        lpszTitle: PCWSTR(title_w.as_ptr()),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
        ..Default::default()
    };
    unsafe {
        let pidl = SHBrowseForFolderW(&bi);
        if pidl.is_null() {
            return None;
        }
        let mut buf = [0u16; 260];
        let ok = SHGetPathFromIDListW(pidl, &mut buf).as_bool();
        CoTaskMemFree(Some(pidl as *const _));
        if !ok {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let s = String::from_utf16_lossy(&buf[..end]);
        if s.is_empty() {
            None
        } else {
            Some(PathBuf::from(s))
        }
    }
}

fn clean_field(s: &str) -> String {
    s.replace(['\t', '\r', '\n'], " ")
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

// --- Minimal clean-room JSON reader helpers ---

fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\r' | b'\n') {
        i += 1;
    }
    i
}

fn parse_hex4_bytes(slice: &[u8]) -> Option<u16> {
    if slice.len() != 4 {
        return None;
    }
    let mut val = 0u16;
    for &c in slice {
        let d = match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => return None,
        };
        val = (val << 4) | (d as u16);
    }
    Some(val)
}

fn read_json_string(s: &str, start: usize) -> Option<(String, usize)> {
    let b = s.as_bytes();
    if b.get(start) != Some(&b'"') {
        return None;
    }
    let mut i = start + 1;
    let mut out = String::new();
    while i < b.len() {
        match b[i] {
            b'"' => return Some((out, i + 1)),
            b'\\' => {
                i += 1;
                if i >= b.len() {
                    return None;
                }
                match b[i] {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        if let Some(code) = b.get(i + 1..i + 5).and_then(parse_hex4_bytes) {
                            if (0xD800..=0xDBFF).contains(&code) {
                                if b.get(i + 5..i + 7) == Some(b"\\u") {
                                    if let Some(low) =
                                        b.get(i + 7..i + 11).and_then(parse_hex4_bytes)
                                    {
                                        if (0xDC00..=0xDFFF).contains(&low) {
                                            let cp = 0x10000
                                                + (((code as u32 - 0xD800) << 10)
                                                    | (low as u32 - 0xDC00));
                                            if let Some(ch) = char::from_u32(cp) {
                                                out.push(ch);
                                            }
                                            i += 11;
                                            continue;
                                        }
                                    }
                                }
                                out.push('\u{FFFD}');
                            } else if (0xDC00..=0xDFFF).contains(&code) {
                                out.push('\u{FFFD}');
                            } else if let Some(ch) = char::from_u32(code as u32) {
                                out.push(ch);
                            }
                            i += 5;
                            continue;
                        }
                        out.push('u');
                    }
                    _ => {
                        let ch = s[i..].chars().next()?;
                        out.push(ch);
                        i += ch.len_utf8();
                        continue;
                    }
                }
                i += 1;
            }
            _ => {
                let ch = s[i..].chars().next()?;
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    None
}

fn read_balanced_object(s: &str, start: usize) -> Option<(&str, usize)> {
    let b = s.as_bytes();
    if b.get(start) != Some(&b'{') {
        return None;
    }
    let mut i = start;
    let mut depth = 0i32;
    while i < b.len() {
        match b[i] {
            b'"' => {
                let (_, next) = read_json_string(s, i)?;
                i = next;
            }
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                depth -= 1;
                i += 1;
                if depth == 0 {
                    return Some((&s[start..i], i));
                }
            }
            _ => i += 1,
        }
    }
    None
}

fn json_top_value_pos(s: &str, target_key: &str) -> Option<usize> {
    let b = s.as_bytes();
    let mut i = 0usize;
    let mut depth = 0i32;
    while i < b.len() {
        match b[i] {
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                depth -= 1;
                i += 1;
            }
            b'"' if depth == 1 => {
                let (key, next) = read_json_string(s, i)?;
                let colon = skip_ws(b, next);
                if b.get(colon) == Some(&b':') {
                    let val = skip_ws(b, colon + 1);
                    if key == target_key {
                        return Some(val);
                    }
                    i = val;
                    continue;
                }
                i = next;
            }
            b'"' => {
                let (_, next) = read_json_string(s, i)?;
                i = next;
            }
            _ => i += 1,
        }
    }
    None
}

fn json_top_string(s: &str, key: &str) -> Option<String> {
    let pos = json_top_value_pos(s, key)?;
    read_json_string(s, pos).map(|(v, _)| v)
}

fn json_top_u32(s: &str, key: &str) -> Option<u32> {
    let pos = json_top_value_pos(s, key)?;
    let b = s.as_bytes();
    let mut end = pos;
    while end < b.len() && b[end].is_ascii_digit() {
        end += 1;
    }
    s[pos..end].parse::<u32>().ok()
}

fn json_top_object<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let pos = json_top_value_pos(s, key)?;
    read_balanced_object(s, pos).map(|(obj, _)| obj)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cws_id_accepts_raw_and_urls() {
        let id = "cjpalhdlnbpafiamejdnhcphjbkeiagm";
        assert_eq!(parse_cws_id(id).as_deref(), Some(id));
        assert_eq!(
            parse_cws_id("https://chromewebstore.google.com/detail/ublock-origin/cjpalhdlnbpafiamejdnhcphjbkeiagm?hl=en").as_deref(),
            Some(id)
        );
        assert_eq!(
            parse_cws_id("https://chrome.google.com/webstore/detail/ublock/cjpalhdlnbpafiamejdnhcphjbkeiagm/").as_deref(),
            Some(id)
        );
        assert_eq!(parse_cws_id("not-an-extension-id"), None);
        // 'z' is outside Chrome's a..=p base16 alphabet
        assert_eq!(parse_cws_id("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"), None);
    }

    #[test]
    fn strip_crx3_and_crx2_headers() {
        // Synthetic CRX3: "Cr24" + version=3 + header_len=4 + 4 dummy bytes + "PK\x03\x04test"
        let mut crx3 = Vec::new();
        crx3.extend_from_slice(b"Cr24");
        crx3.extend_from_slice(&3u32.to_le_bytes());
        crx3.extend_from_slice(&4u32.to_le_bytes());
        crx3.extend_from_slice(&[0xAA, 0xBB, 0xCC, 0xDD]);
        crx3.extend_from_slice(b"PK\x03\x04test");
        assert_eq!(strip_crx_header(&crx3).unwrap(), b"PK\x03\x04test");

        // Synthetic CRX2: "Cr24" + version=2 + pubkey_len=2 + sig_len=3 + 5 dummy bytes + "PK\x03\x04v2"
        let mut crx2 = Vec::new();
        crx2.extend_from_slice(b"Cr24");
        crx2.extend_from_slice(&2u32.to_le_bytes());
        crx2.extend_from_slice(&2u32.to_le_bytes());
        crx2.extend_from_slice(&3u32.to_le_bytes());
        crx2.extend_from_slice(&[1, 2, 3, 4, 5]);
        crx2.extend_from_slice(b"PK\x03\x04v2");
        assert_eq!(strip_crx_header(&crx2).unwrap(), b"PK\x03\x04v2");

        // Invalid magic rejected
        assert!(strip_crx_header(b"BAD!0000000000000000").is_err());
    }

    #[test]
    fn parse_manifest_mv3_and_mv2_and_i18n() {
        let mv3 = r#"{
            "manifest_version": 3,
            "name": "__MSG_extName__",
            "version": "1.2.3",
            "description": "Fast reader helper",
            "action": { "default_popup": "popup.html" },
            "options_ui": { "page": "options.html" }
        }"#;
        let info3 = parse_manifest_json(mv3).unwrap();
        assert_eq!(info3.manifest_version, 3);
        assert_eq!(info3.version, "1.2.3");
        assert_eq!(info3.popup, "popup.html");
        assert_eq!(info3.options, "options.html");
        let msgs = parse_locale_messages_json(r#"{ "extName": { "message": "Launara Helper" } }"#);
        assert_eq!(resolve_i18n(&info3.name, &msgs), "Launara Helper");

        let mv2 = r#"{
            "manifest_version": 2,
            "name": "Classic Ext",
            "version": "2.0",
            "browser_action": { "default_popup": "ui/pop.html" },
            "options_page": "prefs.html"
        }"#;
        let info2 = parse_manifest_json(mv2).unwrap();
        assert_eq!(info2.manifest_version, 2);
        assert_eq!(info2.popup, "ui/pop.html");
        assert_eq!(info2.options, "prefs.html");
    }

    #[test]
    fn registry_roundtrip_preserves_records() {
        let list = vec![
            ExtensionRecord {
                id: "cjpalhdlnbpafiamejdnhcphjbkeiagm".to_string(),
                wv_id: "cjpalhdlnbpafiamejdnhcphjbkeiagm".to_string(),
                name: "uBlock Origin".to_string(),
                version: "1.61.0".to_string(),
                description: "An efficient blocker".to_string(),
                path: r"C:\Users\Test\AppData\Roaming\Launara\extensions\cjpalhdlnbpafiamejdnhcphjbkeiagm".to_string(),
                enabled: true,
                popup: "popup-fenix.html".to_string(),
                options: "dashboard.html".to_string(),
                source: ExtensionSource::Cws,
                pinned: true,
            },
            ExtensionRecord {
                id: "unpacked-0123456789abcdef".to_string(),
                wv_id: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string(),
                name: "My Dev Ext".to_string(),
                version: "0.1.0".to_string(),
                description: "Local dev".to_string(),
                path: r"E:\dev\my-ext".to_string(),
                enabled: false,
                popup: String::new(),
                options: String::new(),
                source: ExtensionSource::Unpacked,
                pinned: false,
            },
        ];
        let enc = encode_registry(&list);
        let dec = decode_registry(&enc);
        assert_eq!(dec, list);
    }

    #[test]
    fn match_url_pattern_handles_common_rules() {
        assert!(match_url_pattern("<all_urls>", "https://example.com/a/b"));
        assert!(!match_url_pattern("<all_urls>", "launara://home"));
        assert!(match_url_pattern(
            "*://*.github.com/*",
            "https://docs.github.com/en"
        ));
        assert!(match_url_pattern(
            "*://*.github.com/*",
            "https://github.com/Lau-Studio"
        ));
        assert!(!match_url_pattern(
            "*://*.github.com/*",
            "https://notgithub.com/"
        ));
        assert!(match_url_pattern(
            "https://example.com/docs/*",
            "https://example.com/docs/intro"
        ));
        assert!(!match_url_pattern(
            "https://example.com/docs/*",
            "http://example.com/docs/intro"
        ));
    }

    #[test]
    fn json_string_surrogate_emoji_and_invalid_unicode_escape_never_panic() {
        let manifest = r#"{
            "manifest_version": 3,
            "name": "Rocket \uD83D\uDE80",
            "version": "1.0.4",
            "description": "\uD83C\uDF1F Fast & clean",
            "action": { "default_popup": "popup.html" }
        }"#;
        let info = parse_manifest_json(manifest).unwrap();
        assert_eq!(info.name, "Rocket 🚀");
        assert_eq!(info.version, "1.0.4");
        assert_eq!(info.description, "🌟 Fast & clean");
        assert_eq!(info.popup, "popup.html");

        // Malformed \u escape immediately followed by multi-byte UTF-8 must never panic on char boundary.
        let malformed = "{\"name\": \"bad \\u00é\", \"version\": \"2.1\"}";
        let info_bad = parse_manifest_json(malformed).unwrap();
        assert_eq!(info_bad.version, "2.1");
        assert!(info_bad.name.contains("é"));

        // Backslash directly preceding multi-byte UTF-8 ("\\é") must never land on a continuation byte.
        let escaped_utf8 = "{\"name\": \"slash \\é 🚀\", \"version\": \"2.1.1\"}";
        let info_utf8 = parse_manifest_json(escaped_utf8).unwrap();
        assert_eq!(info_utf8.name, "slash é 🚀");
        assert_eq!(info_utf8.version, "2.1.1");
    }

    #[test]
    fn portable_cws_resolved_path_falls_back_to_active_data_dir_and_cleans_safely() {
        let cws_id = "cjpalhdlnbpafiamejdnhcphjbkeiagm";
        let tmp_data =
            std::env::temp_dir().join(format!("launara_ext_portable_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp_data);
        let managed_dir = extensions_root(&tmp_data).join(cws_id);
        std::fs::create_dir_all(&managed_dir).unwrap();
        std::fs::write(managed_dir.join("manifest.json"), "{}").unwrap();

        let rec = ExtensionRecord {
            id: cws_id.to_string(),
            wv_id: cws_id.to_string(),
            name: "uBlock Origin".to_string(),
            version: "1.61.0".to_string(),
            description: String::new(),
            path: r"Z:\OldPortableDrive\Launara\data\extensions\cjpalhdlnbpafiamejdnhcphjbkeiagm"
                .to_string(),
            enabled: true,
            popup: String::new(),
            options: String::new(),
            source: ExtensionSource::Cws,
            pinned: false,
        };
        assert_eq!(rec.resolved_path(Some(&tmp_data)), managed_dir);
        remove_extension_files(&tmp_data, &rec);
        assert!(!managed_dir.exists());
        let _ = std::fs::remove_dir_all(&tmp_data);
    }
}
