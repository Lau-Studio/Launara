//! Impor playlist publik Spotify (ambil metadata judul/artis dari embed page,
//! lalu cocokkan otomatis ke katalog YouTube Music tanpa menyentuh DRM Spotify).

use super::innertube;
use super::json::parse;
use super::{Playlist, PlaylistOrigin, Track, TrackSource};

pub fn extract_spotify_playlist_id(url: &str) -> Option<String> {
    let s = url.trim();
    if let Some(rest) = s.strip_prefix("spotify:playlist:") {
        let id = rest.split([':', '?', '&']).next().unwrap_or(rest).trim();
        return if id.is_empty() {
            None
        } else {
            Some(id.to_string())
        };
    }
    if let Some(idx) = s.find("open.spotify.com/playlist/") {
        let rest = &s[idx + "open.spotify.com/playlist/".len()..];
        let id = rest.split(['?', '/', '&']).next().unwrap_or(rest).trim();
        if !id.is_empty() {
            return Some(id.to_string());
        }
    }
    None
}

pub fn parse_spotify_embed_html(html: &str) -> Result<(String, Vec<(String, String)>), String> {
    let marker = r#"id="__NEXT_DATA__""#;
    let start_tag = html
        .find(marker)
        .ok_or_else(|| "Metadata embed Spotify tidak ditemukan".to_string())?;
    let after_marker = &html[start_tag..];
    let gt = after_marker
        .find('>')
        .ok_or_else(|| "Tag __NEXT_DATA__ rusak".to_string())?;
    let json_start = &after_marker[gt + 1..];
    let end_tag = json_start
        .find("</script>")
        .ok_or_else(|| "Penutup __NEXT_DATA__ tidak ditemukan".to_string())?;
    let json_str = &json_start[..end_tag];
    let val = parse(json_str)?;

    let entity = val
        .get("props")
        .and_then(|p| p.get("pageProps"))
        .and_then(|p| p.get("state"))
        .and_then(|s| s.get("data"))
        .and_then(|d| d.get("entity"))
        .ok_or_else(|| "Data playlist Spotify tidak ditemukan di halaman embed".to_string())?;

    let name = entity
        .get("name")
        .or_else(|| entity.get("title"))
        .and_then(|n| n.as_str())
        .unwrap_or("Playlist Spotify")
        .to_string();

    let mut pairs = Vec::new();
    if let Some(arr) = entity.get("trackList").and_then(|t| t.as_array()) {
        for item in arr {
            let title = item
                .get("title")
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .trim();
            let sub = item
                .get("subtitle")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .trim();
            if !title.is_empty() {
                pairs.push((title.to_string(), sub.to_string()));
            }
        }
    }
    if pairs.is_empty() {
        return Err("Playlist Spotify kosong atau tidak publik".into());
    }
    Ok((name, pairs))
}

pub fn import_spotify_playlist(url: &str) -> Result<Playlist, String> {
    let id = extract_spotify_playlist_id(url)
        .ok_or_else(|| "URL playlist Spotify tidak valid".to_string())?;
    let path = format!("/embed/playlist/{id}");
    let html = innertube::winhttp_request(
        "GET",
        "open.spotify.com",
        &path,
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        &["Accept: text/html"],
        None,
        3 * 1024 * 1024,
    )?;
    let (title, raw_tracks) = parse_spotify_embed_html(&html)?;

    let mut matched: Vec<Track> = Vec::new();
    for (t_title, t_artist) in raw_tracks.into_iter().take(25) {
        let query = format!("{t_title} {t_artist}");
        if let Ok(found) = innertube::search_ytm(&query) {
            if let Some(mut first) = found.into_iter().next() {
                first.source = TrackSource::SpotifyMatched;
                if !matched.iter().any(|x| x.id == first.id) {
                    matched.push(first);
                }
            }
        }
    }
    if matched.is_empty() {
        return Err("Tidak ada lagu Spotify yang berhasil dicocokkan ke YTM".into());
    }
    Ok(Playlist {
        id: format!("sp_{id}"),
        title,
        origin: PlaylistOrigin::Spotify(id),
        tracks: matched,
        updated_at: crate::store::now_unix(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_spotify_ids() {
        assert_eq!(
            extract_spotify_playlist_id(
                "https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M?si=abc"
            ),
            Some("37i9dQZF1DXcBWIGoYBM5M".into())
        );
        assert_eq!(
            extract_spotify_playlist_id("spotify:playlist:12345abc"),
            Some("12345abc".into())
        );
        assert_eq!(extract_spotify_playlist_id("https://example.com"), None);
    }

    #[test]
    fn parse_embed_extracts_tracks() {
        let html = r#"<html><body><script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"state":{"data":{"entity":{"name":"Malam Santai","trackList":[{"title":"Hujan","subtitle":"Raka"},{"title":"Senja","subtitle":"Awan"}]}}}}}}</script></body></html>"#;
        let (name, tracks) = parse_spotify_embed_html(html).expect("ok");
        assert_eq!(name, "Malam Santai");
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0], ("Hujan".into(), "Raka".into()));
    }
}
