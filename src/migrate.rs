//! Migrasi lintas browser (100% clean-room):
//! - Deteksi otomatis 13 browser Windows (Chromium JSON + Gecko places.sqlite).
//! - Baca riwayat SQLite via `winsqlite3.dll` (tanpa crate eksternal).
//! - Ekspor bookmark ke format standar Netscape Bookmark HTML.
//! - Impor sandi CSV (Chrome/Edge/Firefox) ke Windows Credential Manager.
//! - Deteksi Mode Portable (`<exe_dir>/data/` atau `<exe_dir>/portable.txt`).

use std::path::{Path, PathBuf};

use crate::store::Bookmark;

/// Satu entri riwayat hasil impor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedHistory {
    pub url: String,
    pub title: String,
    pub unix_secs: u64,
}

/// Satu kredensial hasil parsing CSV sandi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PasswordEntry {
    pub name: String,
    pub url: String,
    pub username: String,
    pub password: String,
}

/// Deteksi direktori data Launara:
/// - Bila `<exe_dir>/data` sudah ada (direktori) atau `<exe_dir>/portable.txt` ada,
///   pakai `<exe_dir>/data` (Mode Portable, tidak menyentuh `%APPDATA%`).
/// - Selain itu pakai `%APPDATA%\Launara`.
pub fn resolve_data_dir(exe_dir: Option<&Path>, appdata: Option<&Path>) -> Option<PathBuf> {
    if let Some(ed) = exe_dir {
        let local_data = ed.join("data");
        if local_data.is_dir() || ed.join("portable.txt").is_file() {
            return Some(local_data);
        }
    }
    appdata.map(|a| a.join("Launara"))
}

/// Daftar 13 browser populer di Windows untuk impor otomatis.
fn chromium_profile_dirs(local: &Path, roaming: &Path) -> Vec<(&'static str, PathBuf)> {
    vec![
        ("Chrome", local.join("Google\\Chrome\\User Data\\Default")),
        ("Edge", local.join("Microsoft\\Edge\\User Data\\Default")),
        ("Brave", local.join("BraveSoftware\\Brave-Browser\\User Data\\Default")),
        ("Vivaldi", local.join("Vivaldi\\User Data\\Default")),
        ("Opera", roaming.join("Opera Software\\Opera Stable")),
        ("Opera GX", roaming.join("Opera Software\\Opera GX Stable")),
        ("Arc", local.join("Packages\\TheBrowserCompany.Arc_ttt1ap7aakyb4\\LocalCache\\Local\\Arc\\User Data\\Default")),
        ("Chromium", local.join("Chromium\\User Data\\Default")),
    ]
}

fn gecko_profile_roots(roaming: &Path) -> Vec<(&'static str, PathBuf)> {
    vec![
        ("Firefox", roaming.join("Mozilla\\Firefox\\Profiles")),
        ("LibreWolf", roaming.join("librewolf\\Profiles")),
        ("Waterfox", roaming.join("Waterfox\\Profiles")),
        ("Zen", roaming.join("zen\\Profiles")),
        ("Floorp", roaming.join("Floorp\\Profiles")),
    ]
}

/// Kumpulkan semua bookmark & riwayat dari hingga 13 browser terpasang.
pub fn import_all_browsers() -> (Vec<Bookmark>, Vec<ImportedHistory>, Vec<String>) {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    let roaming = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();

    let mut bookmarks = Vec::new();
    let mut history = Vec::new();
    let mut sources = Vec::new();

    for (name, dir) in chromium_profile_dirs(&local, &roaming) {
        let mut hit = false;
        let bm_path = dir.join("Bookmarks");
        if let Ok(content) = std::fs::read_to_string(&bm_path) {
            let parsed = crate::store::parse_chromium_bookmarks_json(&content);
            if !parsed.is_empty() {
                bookmarks.extend(parsed);
                hit = true;
            }
        }
        let hist_path = dir.join("History");
        if hist_path.is_file() {
            let rows = read_chromium_history_sqlite(&hist_path, 300);
            if !rows.is_empty() {
                history.extend(rows);
                hit = true;
            }
        }
        if hit {
            sources.push(name.to_string());
        }
    }

    for (name, root) in gecko_profile_roots(&roaming) {
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        let mut hit = false;
        for entry in entries.flatten() {
            let p = entry.path().join("places.sqlite");
            if p.is_file() {
                let (bms, hists) = read_gecko_places_sqlite(&p, 300);
                if !bms.is_empty() || !hists.is_empty() {
                    bookmarks.extend(bms);
                    history.extend(hists);
                    hit = true;
                }
            }
        }
        if hit {
            sources.push(name.to_string());
        }
    }

    (bookmarks, history, sources)
}

/// Ekspor daftar bookmark ke format Netscape Bookmark HTML standar.
pub fn export_bookmarks_html(bookmarks: &[Bookmark]) -> String {
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let mut out = String::from(
        "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
         <!-- Exported by Launara Browser -->\n\
         <META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
         <TITLE>Bookmarks</TITLE>\n\
         <H1>Bookmarks</H1>\n\
         <DL><p>\n",
    );
    for b in bookmarks {
        out.push_str(&format!(
            "    <DT><A HREF=\"{}\">{}</A>\n",
            esc(&b.url),
            esc(&b.title)
        ));
    }
    out.push_str("</DL><p>\n");
    out
}

/// Parse satu baris CSV dengan dukungan tanda kutip ganda `""`.
fn parse_csv_row(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(ch);
            }
        } else if ch == '"' {
            in_quotes = true;
        } else if ch == ',' {
            fields.push(std::mem::take(&mut cur));
        } else if ch != '\r' {
            cur.push(ch);
        }
    }
    fields.push(cur);
    fields
}

/// Parse CSV sandi standar (Chrome, Edge, Brave, Firefox: `name,url,username,password`).
pub fn parse_password_csv(content: &str) -> Vec<PasswordEntry> {
    let mut lines = content.lines();
    let Some(header_line) = lines.next() else {
        return Vec::new();
    };
    let headers: Vec<String> = parse_csv_row(header_line)
        .into_iter()
        .map(|h| h.trim().trim_start_matches('\u{feff}').to_ascii_lowercase())
        .collect();
    let idx_name = headers.iter().position(|h| h == "name" || h == "title");
    let idx_url = headers.iter().position(|h| h == "url" || h == "origin");
    let idx_user = headers.iter().position(|h| h == "username" || h == "login");
    let idx_pass = headers.iter().position(|h| h == "password");
    let (Some(iu), Some(iusr), Some(ip)) = (idx_url, idx_user, idx_pass) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let cols = parse_csv_row(line);
        let url = cols.get(iu).cloned().unwrap_or_default().trim().to_string();
        let username = cols
            .get(iusr)
            .cloned()
            .unwrap_or_default()
            .trim()
            .to_string();
        let password = cols.get(ip).cloned().unwrap_or_default();
        if url.is_empty() || password.is_empty() {
            continue;
        }
        let name = idx_name
            .and_then(|i| cols.get(i))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| crate::settings::host_of(&url).unwrap_or_else(|| url.clone()));
        out.push(PasswordEntry {
            name,
            url,
            username,
            password,
        });
    }
    out
}

/// Simpan satu entri sandi hasil impor ke Windows Credential Manager
/// dengan target `Launara:web:<host>` agar terenkripsi oleh OS.
#[cfg(windows)]
pub fn save_password_credential(entry: &PasswordEntry) -> bool {
    use windows::core::PWSTR;
    use windows::Win32::Security::Credentials::{
        CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
    };
    let host = crate::settings::host_of(&entry.url).unwrap_or_else(|| entry.name.clone());
    let mut target: Vec<u16> = format!("Launara:web:{host}")
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let mut user: Vec<u16> = entry.username.encode_utf16().chain(Some(0)).collect();
    let mut blob = entry.password.as_bytes().to_vec();
    let cred = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target.as_mut_ptr()),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        UserName: PWSTR(user.as_mut_ptr()),
        ..Default::default()
    };
    unsafe { CredWriteW(&cred, 0).is_ok() }
}

// ---------------------------------------------------------------------------
// Pembaca SQLite dinamis via `winsqlite3.dll` (bawaan Windows 10/11)
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod sqlite_win {
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    use std::path::Path;
    use windows::core::w;
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    type FnOpenV2 =
        unsafe extern "C" fn(*const c_char, *mut *mut c_void, c_int, *const c_char) -> c_int;
    type FnClose = unsafe extern "C" fn(*mut c_void) -> c_int;
    type FnPrepareV2 = unsafe extern "C" fn(
        *mut c_void,
        *const c_char,
        c_int,
        *mut *mut c_void,
        *mut *const c_char,
    ) -> c_int;
    type FnStep = unsafe extern "C" fn(*mut c_void) -> c_int;
    type FnFinalize = unsafe extern "C" fn(*mut c_void) -> c_int;
    type FnColText = unsafe extern "C" fn(*mut c_void, c_int) -> *const c_char;
    type FnColInt64 = unsafe extern "C" fn(*mut c_void, c_int) -> i64;

    const SQLITE_OK: c_int = 0;
    const SQLITE_ROW: c_int = 100;
    const SQLITE_OPEN_READONLY: c_int = 1;

    pub fn query_rows(db_path: &Path, sql: &str) -> Vec<(String, String, i64)> {
        let mut out = Vec::new();
        // Salin ke %TEMP% dulu agar aman walau browser asal sedang terbuka & mengunci file.
        let tmp = std::env::temp_dir().join(format!(
            "launara-import-{}.sqlite",
            crate::store::now_unix()
        ));
        if std::fs::copy(db_path, &tmp).is_err() {
            return out;
        }
        unsafe {
            if let Ok(lib) = LoadLibraryW(w!("winsqlite3.dll")) {
                let open_p = GetProcAddress(lib, windows::core::s!("sqlite3_open_v2"));
                let close_p = GetProcAddress(lib, windows::core::s!("sqlite3_close"));
                let prep_p = GetProcAddress(lib, windows::core::s!("sqlite3_prepare_v2"));
                let step_p = GetProcAddress(lib, windows::core::s!("sqlite3_step"));
                let fin_p = GetProcAddress(lib, windows::core::s!("sqlite3_finalize"));
                let txt_p = GetProcAddress(lib, windows::core::s!("sqlite3_column_text"));
                let i64_p = GetProcAddress(lib, windows::core::s!("sqlite3_column_int64"));
                if let (
                    Some(open_p),
                    Some(close_p),
                    Some(prep_p),
                    Some(step_p),
                    Some(fin_p),
                    Some(txt_p),
                    Some(i64_p),
                ) = (open_p, close_p, prep_p, step_p, fin_p, txt_p, i64_p)
                {
                    let open: FnOpenV2 = std::mem::transmute(open_p);
                    let close: FnClose = std::mem::transmute(close_p);
                    let prep: FnPrepareV2 = std::mem::transmute(prep_p);
                    let step: FnStep = std::mem::transmute(step_p);
                    let fin: FnFinalize = std::mem::transmute(fin_p);
                    let col_txt: FnColText = std::mem::transmute(txt_p);
                    let col_i64: FnColInt64 = std::mem::transmute(i64_p);

                    if let (Ok(cpath), Ok(csql)) = (
                        CString::new(tmp.to_string_lossy().as_bytes()),
                        CString::new(sql),
                    ) {
                        let mut db: *mut c_void = std::ptr::null_mut();
                        if open(
                            cpath.as_ptr(),
                            &mut db,
                            SQLITE_OPEN_READONLY,
                            std::ptr::null(),
                        ) == SQLITE_OK
                            && !db.is_null()
                        {
                            let mut stmt: *mut c_void = std::ptr::null_mut();
                            if prep(db, csql.as_ptr(), -1, &mut stmt, std::ptr::null_mut())
                                == SQLITE_OK
                                && !stmt.is_null()
                            {
                                while step(stmt) == SQLITE_ROW {
                                    let p0 = col_txt(stmt, 0);
                                    let p1 = col_txt(stmt, 1);
                                    let s0 = if p0.is_null() {
                                        String::new()
                                    } else {
                                        CStr::from_ptr(p0).to_string_lossy().into_owned()
                                    };
                                    let s1 = if p1.is_null() {
                                        String::new()
                                    } else {
                                        CStr::from_ptr(p1).to_string_lossy().into_owned()
                                    };
                                    let v2 = col_i64(stmt, 2);
                                    out.push((s0, s1, v2));
                                }
                                fin(stmt);
                            }
                            close(db);
                        }
                    }
                }
                let _ = FreeLibrary(lib);
            }
        }
        let _ = std::fs::remove_file(&tmp);
        out
    }
}

fn read_chromium_history_sqlite(path: &Path, limit: usize) -> Vec<ImportedHistory> {
    #[cfg(windows)]
    {
        let sql = format!(
            "SELECT url, title, last_visit_time FROM urls WHERE url LIKE 'http%' ORDER BY last_visit_time DESC LIMIT {limit}"
        );
        sqlite_win::query_rows(path, &sql)
            .into_iter()
            .map(|(url, title, webkit_us)| {
                // Chromium epoch: mikrodetik sejak 1601-01-01 (selisih 11644473600 detik dari Unix).
                let unix_secs = ((webkit_us / 1_000_000) - 11_644_473_600).max(0) as u64;
                ImportedHistory {
                    url,
                    title,
                    unix_secs,
                }
            })
            .collect()
    }
    #[cfg(not(windows))]
    {
        let _ = (path, limit);
        Vec::new()
    }
}

fn read_gecko_places_sqlite(path: &Path, limit: usize) -> (Vec<Bookmark>, Vec<ImportedHistory>) {
    #[cfg(windows)]
    {
        let bm_sql = "SELECT p.url, COALESCE(b.title, p.title, p.url), 0 FROM moz_bookmarks b JOIN moz_places p ON b.fk = p.id WHERE b.type = 1 AND p.url LIKE 'http%' LIMIT 500";
        let bms = sqlite_win::query_rows(path, bm_sql)
            .into_iter()
            .map(|(url, title, _)| Bookmark { title, url })
            .collect();
        let h_sql = format!(
            "SELECT url, COALESCE(title, url), COALESCE(last_visit_date, 0) FROM moz_places WHERE url LIKE 'http%' AND visit_count > 0 ORDER BY last_visit_date DESC LIMIT {limit}"
        );
        let hists = sqlite_win::query_rows(path, &h_sql)
            .into_iter()
            .map(|(url, title, us)| ImportedHistory {
                url,
                title,
                unix_secs: (us / 1_000_000).max(0) as u64,
            })
            .collect();
        (bms, hists)
    }
    #[cfg(not(windows))]
    {
        let _ = (path, limit);
        (Vec::new(), Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_bookmark_html_valid() {
        let bms = vec![Bookmark {
            title: "Rust & Docs".into(),
            url: "https://doc.rust-lang.org/".into(),
        }];
        let html = export_bookmarks_html(&bms);
        assert!(html.contains("NETSCAPE-Bookmark-file-1"));
        assert!(html.contains("https://doc.rust-lang.org/"));
        assert!(html.contains("Rust &amp; Docs"));
    }

    #[test]
    fn parse_password_csv_quoted() {
        let csv = "name,url,username,password\n\
                   \"GitHub, Inc\",https://github.com,user@example.com,\"p@ss\"\"word,1\"\n\
                   empty,https://x.com,u,\n";
        let rows = parse_password_csv(csv);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "GitHub, Inc");
        assert_eq!(rows[0].username, "user@example.com");
        assert_eq!(rows[0].password, "p@ss\"word,1");
    }

    #[test]
    fn portable_dir_detection() {
        let appdata = PathBuf::from("C:\\Users\\Test\\AppData\\Roaming");
        // Tanpa folder data/ maupun portable.txt -> jatuh ke %APPDATA%\Launara.
        let dir = resolve_data_dir(Some(Path::new("C:\\NoSuchDir\\Launara")), Some(&appdata));
        assert_eq!(dir, Some(appdata.join("Launara")));
    }
}
