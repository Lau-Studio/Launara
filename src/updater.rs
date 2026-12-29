//! Auto-Updater GitHub Releases ber-verifikasi SHA-256 (100% clean-room).
//!
//! - Memeriksa rilis terbaru di `Lau-Studio/Launara` via WinHTTP native.
//! - Membandingkan versi SemVer secara murni.
//! - Memverifikasi integritas unduhan `launara-setup.exe` dengan SHA-256
//!   melalui Windows BCrypt (`bcrypt.dll`) sebelum menjalankan `--update`.

use std::path::PathBuf;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag: String,
    pub setup_url: String,
    pub sha256_url: Option<String>,
}

#[derive(Clone, Debug)]
pub enum UpdateOutcome {
    UpToDate(String),
    Available {
        tag: String,
        setup_url: String,
        sha256_url: Option<String>,
    },
    Error(String),
}

/// Parse string SemVer (`"v1.5.0"`, `"1.4.2-rc1"`) -> `(major, minor, patch)`.
pub fn parse_semver(tag: &str) -> Option<(u32, u32, u32)> {
    let core = tag.trim().trim_start_matches(['v', 'V']);
    let core = core.split(['-', '+']).next().unwrap_or(core);
    let mut parts = core.split('.');
    let maj = parts.next()?.parse::<u32>().ok()?;
    let min = parts
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let pat = parts
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    Some((maj, min, pat))
}

/// True bila `latest` secara SemVer lebih baru daripada `current`.
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

/// Ekstrak field string JSON sederhana (tanpa crate serde).
fn extract_json_strings(json: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{key}\"");
    let mut out = Vec::new();
    let mut rest = json;
    while let Some(pos) = rest.find(&needle) {
        let after = &rest[pos + needle.len()..];
        let Some(after_colon) = after.trim_start().strip_prefix(':') else {
            rest = after;
            continue;
        };
        let after_colon = after_colon.trim_start();
        if let Some(after_q) = after_colon.strip_prefix('"') {
            let mut val = String::new();
            let mut esc = false;
            let mut consumed = 0usize;
            for (idx, ch) in after_q.char_indices() {
                consumed = idx + ch.len_utf8();
                if esc {
                    val.push(ch);
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == '"' {
                    break;
                } else {
                    val.push(ch);
                }
            }
            out.push(val);
            rest = &after_q[consumed..];
        } else {
            rest = after_colon;
        }
    }
    out
}

/// Ekstrak informasi rilis terbaru dari JSON GitHub Releases API.
pub fn extract_release_info(json: &str) -> Option<ReleaseInfo> {
    let tag = extract_json_strings(json, "tag_name").into_iter().next()?;
    let urls = extract_json_strings(json, "browser_download_url");
    let setup_url = urls
        .iter()
        .find(|u| u.to_ascii_lowercase().ends_with("launara-setup.exe"))
        .cloned()?;
    let sha256_url = urls
        .iter()
        .find(|u| {
            let low = u.to_ascii_lowercase();
            low.ends_with(".sha256") || low.ends_with("sha256sums.txt")
        })
        .cloned();
    Some(ReleaseInfo {
        tag,
        setup_url,
        sha256_url,
    })
}

/// Parse hash hex 64-karakter pertama dari isi berkas `.sha256` / `SHA256SUMS.txt`.
pub fn parse_sha256_from_text(text: &str) -> Option<String> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    for line in &lines {
        let low = line.to_ascii_lowercase();
        if lines.len() > 1 && !low.contains("launara-setup.exe") {
            continue;
        }
        for tok in line.split_whitespace() {
            if tok.len() == 64 && tok.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Some(tok.to_ascii_lowercase());
            }
        }
    }
    None
}

/// Hitung SHA-256 hex lowercase menggunakan Windows BCrypt (`bcrypt.dll`).
#[cfg(windows)]
pub fn sha256_hex(data: &[u8]) -> Option<String> {
    use windows::Win32::Security::Cryptography::{
        BCryptCloseAlgorithmProvider, BCryptHash, BCryptOpenAlgorithmProvider, BCRYPT_ALG_HANDLE,
        BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS, BCRYPT_SHA256_ALGORITHM,
    };
    unsafe {
        let mut alg = BCRYPT_ALG_HANDLE::default();
        if BCryptOpenAlgorithmProvider(
            &mut alg,
            BCRYPT_SHA256_ALGORITHM,
            None,
            BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS(0),
        )
        .is_err()
        {
            return None;
        }
        let mut digest = [0u8; 32];
        let res = BCryptHash(alg, None, data, &mut digest);
        let _ = BCryptCloseAlgorithmProvider(alg, 0);
        if res.is_err() {
            return None;
        }
        let mut hex = String::with_capacity(64);
        for b in digest {
            hex.push_str(&format!("{b:02x}"));
        }
        Some(hex)
    }
}

/// Verifikasi integritas byte terhadap hash SHA-256 hex yang diharapkan.
#[cfg(windows)]
pub fn verify_sha256(data: &[u8], expected_hex: &str) -> bool {
    sha256_hex(data)
        .map(|actual| actual.eq_ignore_ascii_case(expected_hex.trim()))
        .unwrap_or(false)
}

#[cfg(windows)]
fn parse_https_url(url: &str) -> Option<(String, String)> {
    let rest = url.strip_prefix("https://")?;
    let (host, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    Some((host.to_string(), path.to_string()))
}

#[cfg(windows)]
fn winhttp_get_bytes(url: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    use windows::core::{w, PCWSTR};
    use windows::Win32::Networking::WinHttp::{
        WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen,
        WinHttpOpenRequest, WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData,
        WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ADDREQ_FLAG_ADD, WINHTTP_FLAG_SECURE,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    };
    let (host, path) = parse_https_url(url).ok_or_else(|| "URL harus HTTPS".to_string())?;
    let host_w: Vec<u16> = host.encode_utf16().chain(Some(0)).collect();
    let path_w: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let session = WinHttpOpen(
            w!("Launara-Updater/2.1"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHttpOpen gagal".into());
        }
        let _ = WinHttpSetTimeouts(session, 8_000, 8_000, 15_000, 30_000);
        let conn = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), 443, 0);
        if conn.is_null() {
            let _ = WinHttpCloseHandle(session);
            return Err("WinHttpConnect gagal".into());
        }
        let req = WinHttpOpenRequest(
            conn,
            w!("GET"),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return Err("WinHttpOpenRequest gagal".into());
        }
        if host.eq_ignore_ascii_case("api.github.com") {
            let hdr = w!("Accept: application/vnd.github+json\r\n");
            let _ = WinHttpAddRequestHeaders(req, hdr.as_wide(), WINHTTP_ADDREQ_FLAG_ADD);
        }
        let ok = WinHttpSendRequest(req, None, None, 0, 0, 0).is_ok()
            && WinHttpReceiveResponse(req, std::ptr::null_mut()).is_ok();
        let mut status: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        if ok {
            let _ = WinHttpQueryHeaders(
                req,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(),
                Some(&mut status as *mut u32 as *mut _),
                &mut status_len,
                std::ptr::null_mut(),
            );
        }
        if !ok || !(200..300).contains(&status) {
            let _ = WinHttpCloseHandle(req);
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return Err(if status == 404 {
                "Belum ada rilis publik di GitHub (HTTP 404)".into()
            } else if status > 0 {
                format!("GitHub Releases mengembalikan HTTP {status}")
            } else {
                "Gagal menghubungi GitHub Releases".into()
            });
        }
        let mut out = Vec::new();
        loop {
            let mut avail = 0u32;
            if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 {
                break;
            }
            if out.len() + avail as usize > max_bytes {
                let _ = WinHttpCloseHandle(req);
                let _ = WinHttpCloseHandle(conn);
                let _ = WinHttpCloseHandle(session);
                return Err("Ukuran berkas melebihi batas aman".into());
            }
            let mut chunk = vec![0u8; avail as usize];
            let mut read = 0u32;
            if WinHttpReadData(req, chunk.as_mut_ptr() as *mut _, avail, &mut read).is_err()
                || read == 0
            {
                break;
            }
            out.extend_from_slice(&chunk[..read as usize]);
        }
        let _ = WinHttpCloseHandle(req);
        let _ = WinHttpCloseHandle(conn);
        let _ = WinHttpCloseHandle(session);
        if out.is_empty() {
            return Err("Respons GitHub Releases kosong".into());
        }
        Ok(out)
    }
}

/// Periksa rilis terbaru di GitHub Releases (`Lau-Studio/Launara`).
#[cfg(windows)]
pub fn check_latest_release() -> UpdateOutcome {
    let url = "https://api.github.com/repos/Lau-Studio/Launara/releases/latest";
    let bytes = match winhttp_get_bytes(url, 512 * 1024) {
        Ok(b) => b,
        Err(e) => return UpdateOutcome::Error(e),
    };
    let json = String::from_utf8_lossy(&bytes);
    let Some(info) = extract_release_info(&json) else {
        return UpdateOutcome::UpToDate(format!("v{CURRENT_VERSION}"));
    };
    if is_newer_version(CURRENT_VERSION, &info.tag) {
        UpdateOutcome::Available {
            tag: info.tag,
            setup_url: info.setup_url,
            sha256_url: info.sha256_url,
        }
    } else {
        UpdateOutcome::UpToDate(format!("v{CURRENT_VERSION}"))
    }
}

/// Unduh `launara-setup.exe`, wajib verifikasi SHA-256 (fail-closed), lalu simpan di `%TEMP%`.
#[cfg(windows)]
pub fn download_and_verify_update(
    setup_url: &str,
    sha256_url: Option<&str>,
) -> Result<PathBuf, String> {
    let surl = sha256_url.ok_or_else(|| {
        "Rilis tidak menyertakan berkas SHA256SUMS.txt — pembaruan dibatalkan demi keamanan"
            .to_string()
    })?;
    let sum_bytes = winhttp_get_bytes(surl, 64 * 1024)?;
    let sum_txt = String::from_utf8_lossy(&sum_bytes);
    let expected = parse_sha256_from_text(&sum_txt)
        .ok_or_else(|| "Format berkas SHA-256 tidak valid".to_string())?;
    let exe_bytes = winhttp_get_bytes(setup_url, 64 * 1024 * 1024)?;
    if !verify_sha256(&exe_bytes, &expected) {
        return Err("Verifikasi SHA-256 gagal — unduhan dibatalkan".into());
    }
    let out_path = std::env::temp_dir().join("launara-setup-update.exe");
    std::fs::write(&out_path, &exe_bytes).map_err(|e| format!("Gagal tulis update: {e}"))?;
    Ok(out_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_dan_perbandingan() {
        assert_eq!(parse_semver("v1.5.0"), Some((1, 5, 0)));
        assert_eq!(parse_semver("1.5.2-rc1"), Some((1, 5, 2)));
        assert!(is_newer_version("1.5.0", "v1.5.1"));
        assert!(is_newer_version("1.5.0", "v2.0.0"));
        assert!(!is_newer_version("1.5.0", "v1.5.0"));
        assert!(!is_newer_version("1.5.0", "v1.4.9"));
    }

    #[test]
    fn parse_release_json_dan_sha256_text() {
        let sample = r#"{"tag_name":"v1.6.0","assets":[{"browser_download_url":"https://github.com/Lau-Studio/Launara/releases/download/v1.6.0/launara-setup.exe"},{"browser_download_url":"https://github.com/Lau-Studio/Launara/releases/download/v1.6.0/SHA256SUMS.txt"}]}"#;
        let info = extract_release_info(sample).expect("release info");
        assert_eq!(info.tag, "v1.6.0");
        assert!(info.setup_url.ends_with("launara-setup.exe"));
        assert!(info.sha256_url.unwrap().ends_with("SHA256SUMS.txt"));

        let sum =
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  launara-setup.exe\n";
        assert_eq!(
            parse_sha256_from_text(sum).as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        // Single-hash .sha256 with trailing blank lines must still parse cleanly.
        let single_with_blanks =
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\n\n";
        assert_eq!(
            parse_sha256_from_text(single_with_blanks).as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        // "tag_name" mentioned inside body text before a colon must not hijack actual tag_name.
        let tricky = r#"{"body":"Note \"tag_name\" change","other":"wrong","tag_name":"v2.1.1","assets":[{"browser_download_url":"https://github.com/Lau-Studio/Launara/releases/download/v2.1.1/launara-setup.exe"}]}"#;
        let info2 = extract_release_info(tricky).expect("tricky release info");
        assert_eq!(info2.tag, "v2.1.1");
    }

    #[cfg(windows)]
    #[test]
    fn bcrypt_sha256_nist_vector() {
        assert_eq!(
            sha256_hex(b"abc").as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        assert!(verify_sha256(
            b"abc",
            "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
        ));
        assert!(!verify_sha256(
            b"abcd",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        ));
    }
}
