//! BYOK (Bring Your Own Key) AI langsung untuk Panel AI Launara.
//!
//! - Kunci API disimpan aman di Windows Credential Manager (`CredWriteW` /
//!   `CredReadW` / `CredDeleteW`), TIDAK pernah ditulis ke `config.txt` atau `data.txt`.
//! - Permintaan HTTPS dikirim langsung lewat WinHTTP native Windows di thread
//!   latar sehingga UI tidak pernah macet.

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Networking::WinHttp::{
    WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ADDREQ_FLAG_ADD,
    WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
    CRED_TYPE_GENERIC,
};

const CRED_TARGET: &str = "Launara/AI/ByokApiKey";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByokProvider {
    OpenAi,
    DeepSeek,
    OpenRouter,
    Gemini,
}

impl ByokProvider {
    pub fn from_code(s: &str) -> Self {
        match s {
            "deepseek" => Self::DeepSeek,
            "openrouter" => Self::OpenRouter,
            "gemini" => Self::Gemini,
            _ => Self::OpenAi,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::OpenAi => "openai",
            Self::DeepSeek => "deepseek",
            Self::OpenRouter => "openrouter",
            Self::Gemini => "gemini",
        }
    }

    pub fn default_model(self) -> &'static str {
        match self {
            Self::OpenAi => "gpt-4o-mini",
            Self::DeepSeek => "deepseek-chat",
            Self::OpenRouter => "openai/gpt-4o-mini",
            Self::Gemini => "gemini-2.5-flash",
        }
    }

    fn host_and_path(self, model: &str) -> (&'static str, String) {
        let safe_model: String = model
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | ':'))
            .collect();
        match self {
            Self::OpenAi => ("api.openai.com", "/v1/chat/completions".to_string()),
            Self::DeepSeek => ("api.deepseek.com", "/chat/completions".to_string()),
            Self::OpenRouter => ("openrouter.ai", "/api/v1/chat/completions".to_string()),
            Self::Gemini => (
                "generativelanguage.googleapis.com",
                format!("/v1beta/models/{safe_model}:generateContent"),
            ),
        }
    }
}

/// Simpan kunci API ke Windows Credential Manager.
pub fn save_api_key(key: &str) -> Result<(), String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("Kunci API kosong".to_string());
    }
    let mut target_w: Vec<u16> = CRED_TARGET.encode_utf16().chain(Some(0)).collect();
    let mut user_w: Vec<u16> = "launara-byok".encode_utf16().chain(Some(0)).collect();
    let mut bytes = key.as_bytes().to_vec();
    let cred = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target_w.as_mut_ptr()),
        UserName: PWSTR(user_w.as_mut_ptr()),
        CredentialBlobSize: bytes.len() as u32,
        CredentialBlob: bytes.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    unsafe { CredWriteW(&cred, 0) }.map_err(|e| format!("CredWriteW gagal: {e:?}"))
}

/// Baca kunci API dari Windows Credential Manager.
pub fn load_api_key() -> Option<String> {
    let target_w: Vec<u16> = CRED_TARGET.encode_utf16().chain(Some(0)).collect();
    let mut ptr: *mut CREDENTIALW = std::ptr::null_mut();
    unsafe {
        if CredReadW(
            PCWSTR(target_w.as_ptr()),
            CRED_TYPE_GENERIC,
            Some(0),
            &mut ptr,
        )
        .is_err()
            || ptr.is_null()
        {
            return None;
        }
        let cred = &*ptr;
        let out = if !cred.CredentialBlob.is_null() && cred.CredentialBlobSize > 0 {
            let slice =
                std::slice::from_raw_parts(cred.CredentialBlob, cred.CredentialBlobSize as usize);
            String::from_utf8(slice.to_vec()).ok()
        } else {
            None
        };
        CredFree(ptr as *const core::ffi::c_void);
        out.filter(|s| !s.trim().is_empty())
    }
}

/// Cek apakah kunci API tersimpan di Windows Credential Manager.
pub fn has_api_key() -> bool {
    load_api_key().is_some()
}

/// Hapus kunci API dari Windows Credential Manager.
pub fn delete_api_key() -> bool {
    let target_w: Vec<u16> = CRED_TARGET.encode_utf16().chain(Some(0)).collect();
    unsafe { CredDeleteW(PCWSTR(target_w.as_ptr()), CRED_TYPE_GENERIC, Some(0)).is_ok() }
}

/// Escape string untuk nilai JSON.
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Susun payload JSON untuk provider BYOK.
pub fn build_request_body(provider: ByokProvider, model: &str, prompt: &str) -> String {
    let p = json_escape(prompt);
    match provider {
        ByokProvider::Gemini => {
            format!(r#"{{"contents":[{{"parts":[{{"text":"{p}"}}]}}]}}"#)
        }
        _ => {
            let m = json_escape(model);
            format!(r#"{{"model":"{m}","messages":[{{"role":"user","content":"{p}"}}]}}"#)
        }
    }
}

/// Ekstrak teks balasan dari JSON respons OpenAI-compatible atau Gemini.
pub fn extract_reply(provider: ByokProvider, json: &str) -> Result<String, String> {
    let key = match provider {
        ByokProvider::Gemini => "\"text\"",
        _ => "\"content\"",
    };
    if let Some(s) = find_json_string_field(json, key) {
        return Ok(s);
    }
    if let Some(err) = find_json_string_field(json, "\"message\"") {
        return Err(err);
    }
    Err("Respons API tidak dikenali.".to_string())
}

fn find_json_string_field(json: &str, key: &str) -> Option<String> {
    let mut rest = json;
    while let Some(pos) = rest.find(key) {
        rest = &rest[pos + key.len()..];
        let trimmed = rest.trim_start();
        let Some(after_colon) = trimmed.strip_prefix(':') else {
            continue;
        };
        let after_colon = after_colon.trim_start();
        if let Some(after_quote) = after_colon.strip_prefix('"') {
            return decode_json_str(after_quote);
        }
    }
    None
}

fn decode_json_str(s: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000C}'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    let mut look_hex = chars.clone();
                    let mut hex = String::with_capacity(4);
                    for _ in 0..4 {
                        if let Some(hc) = look_hex.next() {
                            if hc.is_ascii_hexdigit() {
                                hex.push(hc);
                            } else {
                                break;
                            }
                        }
                    }
                    if hex.len() != 4 {
                        out.push('u');
                        continue;
                    }
                    chars = look_hex;
                    if let Ok(code) = u32::from_str_radix(&hex, 16) {
                        if (0xD800..0xDC00).contains(&code) {
                            let mut it = chars.clone();
                            if it.next() == Some('\\') && it.next() == Some('u') {
                                let mut hex2 = String::with_capacity(4);
                                for _ in 0..4 {
                                    if let Some(c2) = it.next() {
                                        if c2.is_ascii_hexdigit() {
                                            hex2.push(c2);
                                        } else {
                                            break;
                                        }
                                    }
                                }
                                if hex2.len() == 4 {
                                    if let Ok(low) = u32::from_str_radix(&hex2, 16) {
                                        if (0xDC00..0xE000).contains(&low) {
                                            let cp =
                                                0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                                            if let Some(c) = char::from_u32(cp) {
                                                out.push(c);
                                                chars = it;
                                                continue;
                                            }
                                        }
                                    }
                                }
                            }
                            out.push('\u{FFFD}');
                        } else if (0xDC00..0xE000).contains(&code) {
                            out.push('\u{FFFD}');
                        } else if let Some(c) = char::from_u32(code) {
                            out.push(c);
                        }
                    }
                }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

/// Kirim prompt ke API BYOK secara sinkron via WinHTTP (panggil dari background thread).
pub fn send_chat(
    provider: ByokProvider,
    model: &str,
    api_key: &str,
    prompt: &str,
) -> Result<String, String> {
    let model = if model.trim().is_empty() {
        provider.default_model()
    } else {
        model.trim()
    };
    let clean_key: String = api_key
        .chars()
        .filter(|&c| c != '\r' && c != '\n')
        .collect();
    let (host, path) = provider.host_and_path(model);
    let body = build_request_body(provider, model, prompt);
    let body_bytes = body.as_bytes();

    let agent_w: Vec<u16> = "Launara/2.0".encode_utf16().chain(Some(0)).collect();
    let host_w: Vec<u16> = host.encode_utf16().chain(Some(0)).collect();
    let path_w: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
    let verb_w: Vec<u16> = "POST".encode_utf16().chain(Some(0)).collect();

    unsafe {
        let session = WinHttpOpen(
            PCWSTR(agent_w.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHttpOpen gagal".to_string());
        }
        let _ = windows::Win32::Networking::WinHttp::WinHttpSetTimeouts(
            session, 8_000, 8_000, 15_000, 45_000,
        );
        let connect = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), 443, 0);
        if connect.is_null() {
            let _ = WinHttpCloseHandle(session);
            return Err(format!("Gagal terhubung ke {host}"));
        }
        let req = WinHttpOpenRequest(
            connect,
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            let _ = WinHttpCloseHandle(connect);
            let _ = WinHttpCloseHandle(session);
            return Err("WinHttpOpenRequest gagal".to_string());
        }

        let headers = match provider {
            ByokProvider::Gemini => {
                format!("Content-Type: application/json\r\nx-goog-api-key: {clean_key}\r\n")
            }
            _ => format!("Content-Type: application/json\r\nAuthorization: Bearer {clean_key}\r\n"),
        };
        let headers_w: Vec<u16> = headers.encode_utf16().collect();
        let _ = WinHttpAddRequestHeaders(req, &headers_w, WINHTTP_ADDREQ_FLAG_ADD);

        let send_ok = WinHttpSendRequest(
            req,
            None,
            Some(body_bytes.as_ptr() as *const core::ffi::c_void),
            body_bytes.len() as u32,
            body_bytes.len() as u32,
            0,
        )
        .is_ok();
        let recv_ok = send_ok && WinHttpReceiveResponse(req, std::ptr::null_mut()).is_ok();
        if !recv_ok {
            let _ = WinHttpCloseHandle(req);
            let _ = WinHttpCloseHandle(connect);
            let _ = WinHttpCloseHandle(session);
            return Err("Permintaan ke API AI gagal (cek koneksi atau kunci API)".to_string());
        }
        let mut status: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut core::ffi::c_void),
            &mut status_len,
            std::ptr::null_mut(),
        );

        let mut resp = Vec::new();
        loop {
            let mut avail = 0u32;
            if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 {
                break;
            }
            let mut chunk = vec![0u8; avail as usize];
            let mut read = 0u32;
            if WinHttpReadData(
                req,
                chunk.as_mut_ptr() as *mut core::ffi::c_void,
                avail,
                &mut read,
            )
            .is_err()
                || read == 0
            {
                break;
            }
            resp.extend_from_slice(&chunk[..read as usize]);
            if resp.len() > 512 * 1024 {
                break;
            }
        }
        let _ = WinHttpCloseHandle(req);
        let _ = WinHttpCloseHandle(connect);
        let _ = WinHttpCloseHandle(session);

        let text = String::from_utf8_lossy(&resp);
        if status > 0 && !(200..300).contains(&status) {
            if let Some(err) = find_json_string_field(&text, "\"message\"") {
                return Err(format!("HTTP {status}: {err}"));
            }
            return Err(format!("API AI mengembalikan HTTP {status}"));
        }
        extract_reply(provider, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_and_parse_openai_reply() {
        let body = build_request_body(ByokProvider::OpenAi, "gpt-4o-mini", "Halo\n\"Launara\"");
        assert!(body.contains("gpt-4o-mini"));
        assert!(body.contains("Halo\\n\\\"Launara\\\""));
        let sample =
            r#"{"choices":[{"message":{"role":"assistant","content":"Halo juga!\nSiap bantu."}}]}"#;
        assert_eq!(
            extract_reply(ByokProvider::OpenAi, sample).unwrap(),
            "Halo juga!\nSiap bantu."
        );
    }

    #[test]
    fn build_and_parse_gemini_reply() {
        let body = build_request_body(ByokProvider::Gemini, "gemini-2.5-flash", "Ringkas");
        assert!(body.contains("\"contents\""));
        let sample = r#"{"candidates":[{"content":{"parts":[{"text":"Ringkasan singkat."}]}}]}"#;
        assert_eq!(
            extract_reply(ByokProvider::Gemini, sample).unwrap(),
            "Ringkasan singkat."
        );
    }

    #[test]
    fn parse_api_error_message() {
        let err = r#"{"error":{"message":"Incorrect API key provided"}}"#;
        assert_eq!(
            extract_reply(ByokProvider::OpenAi, err).unwrap_err(),
            "Incorrect API key provided"
        );
        let emoji_reply = r#"{"choices":[{"message":{"content":"Siap \uD83D\uDE80 selesai!"}}]}"#;
        assert_eq!(
            extract_reply(ByokProvider::OpenAi, emoji_reply).unwrap(),
            "Siap 🚀 selesai!"
        );
        // Truncated \u escape before closing quote must not swallow the closing quote.
        let trunc_u = r#"{"error":{"code":"\u12","message":"Invalid token"}}"#;
        assert_eq!(
            extract_reply(ByokProvider::OpenAi, trunc_u).unwrap_err(),
            "Invalid token"
        );
    }
}
