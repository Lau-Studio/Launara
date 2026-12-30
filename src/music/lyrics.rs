//! Pengambil lirik sinkron (LRC) lazy dari LRCLIB.
//! Hanya dipanggil ketika pengguna membuka tab Lirik.

use super::innertube;
use super::json::parse;
use super::LyricLine;

pub fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn parse_lrc(lrc: &str) -> Vec<LyricLine> {
    let mut out = Vec::new();
    for line in lrc.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('[') {
            continue;
        }
        let Some(end_bracket) = trimmed.find(']') else {
            continue;
        };
        let ts = &trimmed[1..end_bracket];
        let text = trimmed[end_bracket + 1..].trim();
        if text.is_empty() {
            continue;
        }
        let mut parts = ts.split(':');
        let Some(min_s) = parts.next() else { continue };
        let Some(sec_s) = parts.next() else { continue };
        let Ok(mins) = min_s.trim().parse::<u32>() else {
            continue;
        };
        let sec_int = sec_s.split('.').next().unwrap_or(sec_s);
        let Ok(secs) = sec_int.trim().parse::<u32>() else {
            continue;
        };
        out.push(LyricLine {
            time_sec: mins.saturating_mul(60).saturating_add(secs),
            text: text.to_string(),
        });
    }
    out.sort_by_key(|l| l.time_sec);
    out
}

pub fn fetch_lyrics(title: &str, artist: &str) -> Result<Vec<LyricLine>, String> {
    let path = format!(
        "/api/get?track_name={}&artist_name={}",
        percent_encode(title),
        percent_encode(artist)
    );
    let raw = innertube::winhttp_request(
        "GET",
        "lrclib.net",
        &path,
        "Launara-Music/2.2",
        &["Accept: application/json"],
        None,
        512 * 1024,
    )?;
    let val = parse(&raw)?;
    if let Some(synced) = val.get("syncedLyrics").and_then(|s| s.as_str()) {
        let parsed = parse_lrc(synced);
        if !parsed.is_empty() {
            return Ok(parsed);
        }
    }
    if let Some(plain) = val.get("plainLyrics").and_then(|s| s.as_str()) {
        let lines: Vec<LyricLine> = plain
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .enumerate()
            .map(|(i, s)| LyricLine {
                time_sec: (i as u32) * 4,
                text: s.to_string(),
            })
            .collect();
        if !lines.is_empty() {
            return Ok(lines);
        }
    }
    Err("Lirik belum tersedia untuk lagu ini".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_and_parse_lrc() {
        assert_eq!(
            percent_encode("Lampu Kota & Hujan"),
            "Lampu%20Kota%20%26%20Hujan"
        );
        let lrc = "[00:12.45] Baris pertama\n[01:05.00] Baris kedua\n[bad] skip\n";
        let lines = parse_lrc(lrc);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].time_sec, 12);
        assert_eq!(lines[0].text, "Baris pertama");
        assert_eq!(lines[1].time_sec, 65);
    }
}
