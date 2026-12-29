//! IPC Single-Instance, isolasi profil `--data-dir` / Portable, & parsing argumen URL `%1`.

use std::path::{Path, PathBuf};

/// Penanda `COPYDATASTRUCT.dwData` untuk meneruskan URL `%1` ke instance Launara aktif.
pub const COPYDATA_OPEN_URLS: usize = 0x4C41_554E; // "LAUN"

/// Ambil folder data kustom dari argumen `--data-dir <path>` atau `--data-dir=<path>`.
pub fn parse_data_dir_arg(args: &[String]) -> Option<PathBuf> {
    let mut iter = args.iter().skip(1);
    while let Some(raw) = iter.next() {
        let s = raw.trim().trim_matches('"');
        if let Some(val) = s.strip_prefix("--data-dir=") {
            let trimmed = val.trim().trim_matches('"');
            if !trimmed.is_empty() {
                return Some(PathBuf::from(trimmed));
            }
        } else if s == "--data-dir" {
            if let Some(next) = iter.next() {
                let trimmed = next.trim().trim_matches('"');
                if !trimmed.is_empty() {
                    return Some(PathBuf::from(trimmed));
                }
            }
        }
    }
    None
}

/// Hash FNV-1a 64-bit deterministik (tanpa dependensi eksternal) untuk nama mutex/kelas
/// terisolasi pada Mode Portable atau `--data-dir`.
fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Kembalikan `(mutex_name, window_class_name)` untuk single-instance.
/// - Install normal (`%APPDATA%\Launara`): pakai nama standar agar kompatibel 100% dengan Default Browser `%1`.
/// - Mode Portable / `--data-dir` / `LAUNARA_DATA_DIR`: pakai hash jalur folder data agar bisa jalan
///   bersamaan dengan Launara harian tanpa bentrok jendela maupun data.
pub fn single_instance_names(data_dir: Option<&Path>, isolated: bool) -> (String, String) {
    if isolated {
        if let Some(dir) = data_dir {
            let norm = dir
                .to_string_lossy()
                .replace('/', "\\")
                .trim_end_matches('\\')
                .to_ascii_lowercase();
            let h = fnv1a_64(norm.as_bytes());
            return (
                format!("Local\\LaunaraSingleInstance_{h:016x}"),
                format!("LaunaraMainWindow_{h:016x}"),
            );
        }
    }
    (
        "Local\\LaunaraSingleInstance".to_string(),
        "LaunaraMainWindow".to_string(),
    )
}

/// Ambil daftar URL/berkas valid dari argumen baris perintah (`%1` saat klik link).
pub fn parse_startup_urls(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip_next = false;
    for raw in args.iter().skip(1) {
        if skip_next {
            skip_next = false;
            continue;
        }
        let s = raw.trim().trim_matches('"');
        if s == "--data-dir" {
            skip_next = true;
            continue;
        }
        if s.is_empty() || s.starts_with("--") {
            continue;
        }
        let low = s.to_ascii_lowercase();
        if low.starts_with("http://")
            || low.starts_with("https://")
            || low.starts_with("file://")
            || low.starts_with("about:")
            || low.starts_with("launara://")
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
            "--data-dir".into(),
            "E:\\Workspace\\Launara-DevProfile".into(),
            "https://example.com/a".into(),
            "http://localhost:8080".into(),
            "launara://home".into(),
        ];
        assert_eq!(
            parse_data_dir_arg(&args),
            Some(PathBuf::from("E:\\Workspace\\Launara-DevProfile"))
        );
        assert_eq!(
            parse_startup_urls(&args),
            vec![
                "https://example.com/a",
                "http://localhost:8080",
                "launara://home"
            ]
        );
        assert_eq!(
            decode_copydata_urls(b"https://a.com\n\nhttps://b.com\n"),
            vec!["https://a.com", "https://b.com"]
        );
    }

    #[test]
    fn single_instance_isolation_separates_portable_and_custom_dirs() {
        let (m_def, c_def) = single_instance_names(
            Some(Path::new("C:\\Users\\A\\AppData\\Roaming\\Launara")),
            false,
        );
        assert_eq!(m_def, "Local\\LaunaraSingleInstance");
        assert_eq!(c_def, "LaunaraMainWindow");

        let (m_dev, c_dev) =
            single_instance_names(Some(Path::new("E:\\Workspace\\Launara-Dev")), true);
        let (m_dev2, c_dev2) =
            single_instance_names(Some(Path::new("e:/workspace/launara-dev/")), true);
        assert_ne!(m_dev, m_def);
        assert_ne!(c_dev, c_def);
        assert_eq!(m_dev, m_dev2);
        assert_eq!(c_dev, c_dev2);
    }
}
