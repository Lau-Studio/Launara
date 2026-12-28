//! IPC Single-Instance & parsing argumen URL `%1` untuk Default Browser Windows.

/// Penanda `COPYDATASTRUCT.dwData` untuk meneruskan URL `%1` ke instance Launara aktif.
pub const COPYDATA_OPEN_URLS: usize = 0x4C41_554E; // "LAUN"

/// Ambil daftar URL/berkas valid dari argumen baris perintah (`%1` saat klik link).
pub fn parse_startup_urls(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for raw in args.iter().skip(1) {
        let s = raw.trim().trim_matches('"');
        if s.is_empty() || s.starts_with("--") {
            continue;
        }
        let low = s.to_ascii_lowercase();
        if low.starts_with("http://")
            || low.starts_with("https://")
            || low.starts_with("file://")
            || low.starts_with("about:")
        {
            out.push(s.to_string());
            continue;
        }
        let p = std::path::Path::new(s);
        if p.exists() {
            let abs = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
            let mut text = abs.to_string_lossy().replace('\\', "/");
            if let Some(stripped) = text.strip_prefix("//?/") {
                text = stripped.to_string();
            }
            out.push(format!("file:///{text}"));
        } else if s.contains('.') && !s.contains(' ') {
            out.push(format!("https://{s}"));
        }
    }
    out
}

/// Decode payload UTF-8 `WM_COPYDATA` menjadi daftar URL non-kosong.
pub fn decode_copydata_urls(bytes: &[u8]) -> Vec<String> {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Vec::new();
    };
    text.lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_dan_decode_urls() {
        let args = vec![
            "launara.exe".into(),
            "--private".into(),
            "https://example.com/a".into(),
            "http://localhost:8080".into(),
        ];
        assert_eq!(
            parse_startup_urls(&args),
            vec!["https://example.com/a", "http://localhost:8080"]
        );
        assert_eq!(
            decode_copydata_urls(b"https://a.com\n\nhttps://b.com\n"),
            vec!["https://a.com", "https://b.com"]
        );
    }
}
