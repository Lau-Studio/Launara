//! Klien YouTube Music Innertube multi-client berbasis WinHTTP murni.
//!
//! Mendukung:
//! - Pencarian lagu (`search_ytm`)
//! - Pilihan cepat beranda (`home_picks`)
//! - Resolusi URL stream audio multi-client (`ANDROID_VR` -> `IOS` -> `WEB_REMIX`)
//! - Auto-Radio / Up Next (`fetch_radio_up_next`)
//! - Impor playlist publik YTM (`fetch_ytm_playlist`)

use super::json::{escape_str, parse, JsonVal};
use super::{deterministic_accent, Playlist, PlaylistOrigin, ResolvedStream, Track, TrackSource};

#[derive(Clone, Copy, Debug)]
pub struct InnertubeClientProfile {
    pub name: &'static str,
    pub client_version: &'static str,
    pub user_agent: &'static str,
    pub host: &'static str,
    pub client_id_hdr: &'static str,
    pub extra_client_json: &'static str,
    pub send_origin: bool,
}

pub const CLIENT_PROFILES: [InnertubeClientProfile; 3] = [
    InnertubeClientProfile {
        name: "ANDROID_VR",
        client_version: "1.60.19",
        user_agent: "com.google.android.apps.youtube.vr.oculus/1.60.19 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip",
        host: "www.youtube.com",
        client_id_hdr: "28",
        extra_client_json: r#","deviceMake":"Oculus","deviceModel":"Quest 3","osName":"Android","osVersion":"12L","androidSdkVersion":32"#,
        send_origin: false,
    },
    InnertubeClientProfile {
        name: "IOS",
        client_version: "20.10.4",
        user_agent: "com.google.ios.youtube/20.10.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)",
        host: "www.youtube.com",
        client_id_hdr: "5",
        extra_client_json: r#","deviceMake":"Apple","deviceModel":"iPhone16,2","osName":"iPhone","osVersion":"18.3.2.22D82""#,
        send_origin: false,
    },
    InnertubeClientProfile {
        name: "WEB_REMIX",
        client_version: "1.20241127.01.00",
        user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        host: "music.youtube.com",
        client_id_hdr: "67",
        extra_client_json: "",
        send_origin: true,
    },
];

/// Helper HTTPS GET / POST menggunakan WinHTTP (sinkron, dipanggil dari worker thread).
#[cfg(windows)]
pub(crate) fn winhttp_request(
    method: &str,
    host: &str,
    path: &str,
    user_agent: &str,
    extra_headers: &[&str],
    body: Option<&str>,
    max_bytes: usize,
) -> Result<String, String> {
    use windows::core::PCWSTR;
    use windows::Win32::Networking::WinHttp::{
        WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen,
        WinHttpOpenRequest, WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData,
        WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ADDREQ_FLAG_ADD, WINHTTP_FLAG_SECURE,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    };

    let ua_w: Vec<u16> = user_agent.encode_utf16().chain(Some(0)).collect();
    let host_w: Vec<u16> = host.encode_utf16().chain(Some(0)).collect();
    let method_w: Vec<u16> = method.encode_utf16().chain(Some(0)).collect();
    let path_w: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
    let body_bytes = body.map(|s| s.as_bytes()).unwrap_or(&[]);

    unsafe {
        let session = WinHttpOpen(
            PCWSTR(ua_w.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHttpOpen gagal".into());
        }
        let _ = WinHttpSetTimeouts(session, 8_000, 8_000, 12_000, 20_000);
        let conn = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), 443, 0);
        if conn.is_null() {
            let _ = WinHttpCloseHandle(session);
            return Err("WinHttpConnect gagal".into());
        }
        let req = WinHttpOpenRequest(
            conn,
            PCWSTR(method_w.as_ptr()),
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
        for hdr in extra_headers {
            let hw: Vec<u16> = format!("{hdr}\r\n").encode_utf16().collect();
            let _ = WinHttpAddRequestHeaders(req, &hw, WINHTTP_ADDREQ_FLAG_ADD);
        }
        let opt_ptr = if body_bytes.is_empty() {
            None
        } else {
            Some(body_bytes.as_ptr() as *const _)
        };
        let len = body_bytes.len() as u32;
        let ok = WinHttpSendRequest(req, None, opt_ptr, len, len, 0).is_ok()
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
            return Err(if status > 0 {
                format!("HTTP {status} dari {host}")
            } else {
                format!("Gagal menghubungi {host}")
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
                return Err("Respons melebihi batas ukuran aman".into());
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
        String::from_utf8(out).map_err(|_| "Respons bukan UTF-8 valid".into())
    }
}

#[cfg(not(windows))]
pub(crate) fn winhttp_request(
    _method: &str,
    _host: &str,
    _path: &str,
    _user_agent: &str,
    _extra_headers: &[&str],
    _body: Option<&str>,
    _max_bytes: usize,
) -> Result<String, String> {
    Err("WinHTTP hanya tersedia di Windows".into())
}

fn post_innertube(
    profile: InnertubeClientProfile,
    path: &str,
    payload: &str,
) -> Result<JsonVal, String> {
    let hdr_origin = format!("Origin: https://{}", profile.host);
    let hdr_client = format!("X-YouTube-Client-Name: {}", profile.client_id_hdr);
    let hdr_ver = format!("X-YouTube-Client-Version: {}", profile.client_version);
    let mut headers = vec![
        "Content-Type: application/json",
        "Accept: application/json",
        hdr_client.as_str(),
        hdr_ver.as_str(),
    ];
    if profile.send_origin {
        headers.push(hdr_origin.as_str());
    }
    let raw = winhttp_request(
        "POST",
        profile.host,
        path,
        profile.user_agent,
        &headers,
        Some(payload),
        4 * 1024 * 1024,
    )?;
    parse(&raw)
}

pub fn parse_duration_sec(s: &str) -> u32 {
    let mut total: u32 = 0;
    for part in s.trim().split(':') {
        let Ok(n) = part.trim().parse::<u32>() else {
            return 0;
        };
        total = total.saturating_mul(60).saturating_add(n);
    }
    total
}

fn runs_text(val: Option<&JsonVal>) -> String {
    let Some(v) = val else {
        return String::new();
    };
    if let Some(s) = v.get("simpleText").and_then(|x| x.as_str()) {
        return s.to_string();
    }
    if let Some(runs) = v.get("runs").and_then(|x| x.as_array()) {
        let mut out = String::new();
        for r in runs {
            if let Some(t) = r.get("text").and_then(|x| x.as_str()) {
                out.push_str(t);
            }
        }
        return out;
    }
    String::new()
}

fn pick_thumbnail(val: Option<&JsonVal>) -> String {
    let Some(arr) = val
        .and_then(|v| v.get("musicThumbnailRenderer").or(Some(v)))
        .and_then(|v| v.get("thumbnail"))
        .and_then(|v| v.get("thumbnails"))
        .and_then(|v| v.as_array())
    else {
        return String::new();
    };
    arr.last()
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .unwrap_or("")
        .to_string()
}

fn parse_responsive_item(item: &JsonVal) -> Option<Track> {
    let video_id = item
        .get("playlistItemData")
        .and_then(|p| p.get("videoId"))
        .and_then(|v| v.as_str())
        .or_else(|| {
            item.get("overlay")
                .and_then(|o| o.get("musicItemThumbnailOverlayRenderer"))
                .and_then(|o| o.get("content"))
                .and_then(|o| o.get("musicPlayButtonRenderer"))
                .and_then(|o| o.get("playNavigationEndpoint"))
                .and_then(|o| o.get("watchEndpoint"))
                .and_then(|o| o.get("videoId"))
                .and_then(|v| v.as_str())
        })?;
    if video_id.is_empty() {
        return None;
    }
    let cols = item.get("flexColumns").and_then(|c| c.as_array())?;
    let title = runs_text(
        cols.first()
            .and_then(|c| c.get("musicResponsiveListItemFlexColumnRenderer"))
            .and_then(|c| c.get("text")),
    );
    if title.is_empty() {
        return None;
    }
    let meta = runs_text(
        cols.get(1)
            .and_then(|c| c.get("musicResponsiveListItemFlexColumnRenderer"))
            .and_then(|c| c.get("text")),
    );
    let mut artist = String::new();
    let mut album = String::new();
    let mut duration_sec = 0u32;
    for part in meta.split(" • ").map(str::trim).filter(|s| !s.is_empty()) {
        if part.eq_ignore_ascii_case("song")
            || part.eq_ignore_ascii_case("video")
            || part.eq_ignore_ascii_case("single")
            || part.ends_with("plays")
            || part.ends_with("views")
        {
            continue;
        }
        if part.contains(':') && part.chars().all(|c| c.is_ascii_digit() || c == ':') {
            duration_sec = parse_duration_sec(part);
        } else if artist.is_empty() {
            artist = part.to_string();
        } else if album.is_empty() {
            album = part.to_string();
        }
    }
    if duration_sec == 0 {
        if let Some(fixed) = item.get("fixedColumns").and_then(|f| f.get_index(0)) {
            let txt = runs_text(
                fixed
                    .get("musicResponsiveListItemFixedColumnRenderer")
                    .and_then(|f| f.get("text")),
            );
            duration_sec = parse_duration_sec(&txt);
        }
    }
    let thumb_url = pick_thumbnail(item.get("thumbnail"));
    Some(Track {
        id: video_id.to_string(),
        title,
        artist: if artist.is_empty() {
            "YouTube Music".into()
        } else {
            artist
        },
        album,
        duration_sec,
        thumb_url,
        source: TrackSource::Ytm,
        accent_rgb: deterministic_accent(video_id),
    })
}

fn collect_responsive_items(node: &JsonVal, out: &mut Vec<Track>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    match node {
        JsonVal::Obj(entries) => {
            for (k, v) in entries {
                if k == "musicResponsiveListItemRenderer" {
                    if let Some(t) = parse_responsive_item(v) {
                        if !out.iter().any(|x| x.id == t.id) {
                            out.push(t);
                            if out.len() >= limit {
                                return;
                            }
                        }
                    }
                } else {
                    collect_responsive_items(v, out, limit);
                }
            }
        }
        JsonVal::Arr(arr) => {
            for v in arr {
                collect_responsive_items(v, out, limit);
                if out.len() >= limit {
                    return;
                }
            }
        }
        _ => {}
    }
}

fn collect_panel_videos(node: &JsonVal, out: &mut Vec<Track>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    match node {
        JsonVal::Obj(entries) => {
            for (k, v) in entries {
                if k == "playlistPanelVideoRenderer" {
                    let vid = v.get("videoId").and_then(|x| x.as_str()).unwrap_or("");
                    let title = runs_text(v.get("title"));
                    let artist = runs_text(v.get("shortBylineText"));
                    let dur_txt = runs_text(v.get("lengthText"));
                    let thumb_url = pick_thumbnail(Some(v));
                    if !vid.is_empty() && !title.is_empty() && !out.iter().any(|x| x.id == vid) {
                        out.push(Track {
                            id: vid.to_string(),
                            title,
                            artist: if artist.is_empty() {
                                "YouTube Music".into()
                            } else {
                                artist
                            },
                            album: String::new(),
                            duration_sec: parse_duration_sec(&dur_txt),
                            thumb_url,
                            source: TrackSource::Ytm,
                            accent_rgb: deterministic_accent(vid),
                        });
                        if out.len() >= limit {
                            return;
                        }
                    }
                } else {
                    collect_panel_videos(v, out, limit);
                }
            }
        }
        JsonVal::Arr(arr) => {
            for v in arr {
                collect_panel_videos(v, out, limit);
                if out.len() >= limit {
                    return;
                }
            }
        }
        _ => {}
    }
}

pub fn parse_search_json(val: &JsonVal, limit: usize) -> Vec<Track> {
    let mut out = Vec::new();
    collect_responsive_items(val, &mut out, limit);
    out
}

fn collect_suggestions(node: &JsonVal, out: &mut Vec<String>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    match node {
        JsonVal::Obj(entries) => {
            for (k, v) in entries {
                if k == "searchSuggestionRenderer" {
                    let txt = runs_text(v.get("suggestion")).trim().to_string();
                    if !txt.is_empty() && !out.iter().any(|x| x.eq_ignore_ascii_case(&txt)) {
                        out.push(txt);
                        if out.len() >= limit {
                            return;
                        }
                    }
                } else {
                    collect_suggestions(v, out, limit);
                }
            }
        }
        JsonVal::Arr(arr) => {
            for v in arr {
                collect_suggestions(v, out, limit);
                if out.len() >= limit {
                    return;
                }
            }
        }
        _ => {}
    }
}

pub fn parse_suggestions_json(val: &JsonVal, limit: usize) -> Vec<String> {
    let mut out = Vec::new();
    collect_suggestions(val, &mut out, limit);
    out
}

pub fn fetch_search_suggestions(input: &str) -> Result<Vec<String>, String> {
    let q = input.trim();
    if q.chars().count() < 2 {
        return Ok(Vec::new());
    }
    let profile = CLIENT_PROFILES[2]; // WEB_REMIX
    let payload = format!(
        r#"{{"context":{{"client":{{"clientName":"{}","clientVersion":"{}","hl":"en","gl":"US"}}}},"input":"{}"}}"#,
        profile.name,
        profile.client_version,
        escape_str(q)
    );
    let val = post_innertube(
        profile,
        "/youtubei/v1/music/get_search_suggestions?prettyPrint=false",
        &payload,
    )?;
    Ok(parse_suggestions_json(&val, 6))
}

pub fn search_ytm(query: &str) -> Result<Vec<Track>, String> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let profile = CLIENT_PROFILES[2]; // WEB_REMIX
    let payload = format!(
        r#"{{"context":{{"client":{{"clientName":"{}","clientVersion":"{}","hl":"en","gl":"US"}}}},"query":"{}","params":"EgWKAQIIAWoKEAMQBBAJEAoQBQ%3D%3D"}}"#,
        profile.name,
        profile.client_version,
        escape_str(q)
    );
    let val = post_innertube(profile, "/youtubei/v1/search?prettyPrint=false", &payload)?;
    Ok(parse_search_json(&val, 24))
}

/// Ambil Quick Picks cerdas:
/// - Jika ada riwayat/lagu disukai (`seed`), gunakan graf rekomendasi radio YTM (`RDAMVM<id>`)
///   dan campur dengan pencarian artis bila hasil radio kurang dari 4 lagu.
/// - Jika belum ada riwayat, cari lagu chill/akustik berdurasi normal (bukan mix 3 jam).
pub fn smart_home_picks(seed: Option<&Track>) -> Result<(String, Vec<Track>), String> {
    if let Some(t) = seed {
        let mut tracks = fetch_radio_up_next(&t.id).unwrap_or_default();
        if tracks.len() < 4 && !t.artist.trim().is_empty() && t.artist != "YouTube Music" {
            if let Ok(by_artist) = search_ytm(&t.artist) {
                for cand in by_artist {
                    if cand.id != t.id && !tracks.iter().any(|x| x.id == cand.id) {
                        tracks.push(cand);
                    }
                }
            }
        }
        let filtered: Vec<Track> = tracks
            .iter()
            .filter(|x| x.duration_sec == 0 || x.duration_sec <= 900)
            .cloned()
            .collect();
        let chosen = if filtered.len() >= 4 {
            filtered
        } else {
            tracks
        };
        if !chosen.is_empty() {
            let label = if t.artist.trim().is_empty() || t.artist == "YouTube Music" {
                t.title.clone()
            } else {
                t.artist.clone()
            };
            return Ok((label, super::smart_rank_tracks("", chosen)));
        }
    }
    let raw = search_ytm("indie acoustic chill song")?;
    let filtered: Vec<Track> = raw
        .iter()
        .filter(|x| x.duration_sec == 0 || x.duration_sec <= 900)
        .cloned()
        .collect();
    let chosen = if filtered.len() >= 4 { filtered } else { raw };
    Ok((String::new(), super::smart_rank_tracks("", chosen)))
}

/// Pilih format audio terbaik dari respons `player` (prioritas: itag 251 Opus, 140 M4A, lalu audio bitrate tertinggi).
#[allow(dead_code)]
pub fn pick_best_audio_format(
    video_id: &str,
    client_used: &str,
    val: &JsonVal,
) -> Option<ResolvedStream> {
    let formats = val
        .get("streamingData")
        .and_then(|s| s.get("adaptiveFormats"))
        .and_then(|a| a.as_array())?;

    let mut best: Option<(u32, ResolvedStream)> = None;
    for f in formats {
        let url = match f.get("url").and_then(|u| u.as_str()) {
            Some(u) if !u.is_empty() => u,
            _ => continue,
        };
        let mime = f.get("mimeType").and_then(|m| m.as_str()).unwrap_or("");
        if !mime.starts_with("audio/") {
            continue;
        }
        let itag = f.get("itag").and_then(|i| i.as_u64()).unwrap_or(0);
        let bitrate = f.get("bitrate").and_then(|b| b.as_u64()).unwrap_or(0) as u32;
        let bonus: u32 = match itag {
            251 => 1_000_000,
            140 => 900_000,
            250 => 700_000,
            _ => 0,
        };
        let score = bonus + bitrate;
        if best.as_ref().is_none_or(|(bs, _)| score > *bs) {
            best = Some((
                score,
                ResolvedStream {
                    video_id: video_id.to_string(),
                    url: url.to_string(),
                    mime_type: mime.split(';').next().unwrap_or(mime).to_string(),
                    bitrate,
                    client_used: client_used.to_string(),
                },
            ));
        }
    }
    best.map(|(_, r)| r)
}

#[allow(dead_code)]
pub fn resolve_stream(video_id: &str) -> Result<ResolvedStream, String> {
    let mut errs = Vec::new();
    for profile in CLIENT_PROFILES {
        let payload = format!(
            r#"{{"context":{{"client":{{"clientName":"{}","clientVersion":"{}"{},"hl":"en","gl":"US"}}}},"videoId":"{}","contentCheckOk":true,"racyCheckOk":true}}"#,
            profile.name,
            profile.client_version,
            profile.extra_client_json,
            escape_str(video_id)
        );
        match post_innertube(profile, "/youtubei/v1/player?prettyPrint=false", &payload) {
            Ok(val) => {
                if let Some(stream) = pick_best_audio_format(video_id, profile.name, &val) {
                    return Ok(stream);
                }
                let reason = val
                    .get("playabilityStatus")
                    .and_then(|p| p.get("reason").or_else(|| p.get("status")))
                    .and_then(|s| s.as_str())
                    .unwrap_or("no direct audio URL");
                errs.push(format!("{}: {reason}", profile.name));
            }
            Err(e) => {
                errs.push(format!("{}: {e}", profile.name));
            }
        }
    }
    Err(if errs.is_empty() {
        "Tidak ada stream audio yang dapat diputar".into()
    } else {
        errs.join(" | ")
    })
}

pub fn fetch_radio_up_next(video_id: &str) -> Result<Vec<Track>, String> {
    let profile = CLIENT_PROFILES[2];
    let payload = format!(
        r#"{{"context":{{"client":{{"clientName":"{}","clientVersion":"{}","hl":"en","gl":"US"}}}},"videoId":"{}","playlistId":"RDAMVM{}"}}"#,
        profile.name,
        profile.client_version,
        escape_str(video_id),
        escape_str(video_id)
    );
    let val = post_innertube(profile, "/youtubei/v1/next?prettyPrint=false", &payload)?;
    let mut out = Vec::new();
    collect_panel_videos(&val, &mut out, 16);
    out.retain(|t| t.id != video_id);
    Ok(out)
}

pub fn extract_ytm_playlist_id(url_or_id: &str) -> Option<String> {
    let s = url_or_id.trim();
    if s.is_empty() {
        return None;
    }
    if let Some(idx) = s.find("list=") {
        let rest = &s[idx + 5..];
        let id = rest.split('&').next().unwrap_or(rest).trim();
        if !id.is_empty() {
            return Some(id.to_string());
        }
    }
    if !s.contains('/') && !s.contains(' ') && s.len() >= 10 {
        return Some(s.to_string());
    }
    None
}

pub fn fetch_ytm_playlist(url_or_id: &str) -> Result<Playlist, String> {
    let id = extract_ytm_playlist_id(url_or_id)
        .ok_or_else(|| "URL/ID playlist YTM tidak valid".to_string())?;
    let browse_id = if id.starts_with("VL") {
        id.clone()
    } else {
        format!("VL{id}")
    };
    let profile = CLIENT_PROFILES[2];
    let payload = format!(
        r#"{{"context":{{"client":{{"clientName":"{}","clientVersion":"{}","hl":"en","gl":"US"}}}},"browseId":"{}"}}"#,
        profile.name,
        profile.client_version,
        escape_str(&browse_id)
    );
    let val = post_innertube(profile, "/youtubei/v1/browse?prettyPrint=false", &payload)?;
    let title = runs_text(
        val.get("header")
            .and_then(|h| {
                h.get("musicDetailHeaderRenderer")
                    .or_else(|| h.get("musicResponsiveHeaderRenderer"))
            })
            .and_then(|h| h.get("title")),
    );
    let tracks = parse_search_json(&val, 40);
    if tracks.is_empty() {
        return Err("Playlist YTM kosong atau bersifat privat".into());
    }
    Ok(Playlist {
        id: format!("ytm_{id}"),
        title: if title.is_empty() {
            "Playlist YTM".into()
        } else {
            title
        },
        origin: PlaylistOrigin::Ytm(id),
        tracks,
        updated_at: crate::store::now_unix(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_and_playlist_id() {
        assert_eq!(parse_duration_sec("3:45"), 225);
        assert_eq!(parse_duration_sec("1:02:05"), 3725);
        assert_eq!(parse_duration_sec("invalid"), 0);
        assert_eq!(
            extract_ytm_playlist_id("https://music.youtube.com/playlist?list=PLabc123456&si=xyz"),
            Some("PLabc123456".into())
        );
        assert_eq!(
            extract_ytm_playlist_id("PLdirect12345"),
            Some("PLdirect12345".into())
        );
    }

    #[test]
    fn pick_best_audio_prefers_opus_251() {
        let json = r#"{
            "streamingData": {
                "adaptiveFormats": [
                    {"itag": 140, "mimeType": "audio/mp4; codecs=\"mp4a.40.2\"", "bitrate": 129000, "url": "https://example.com/140"},
                    {"itag": 251, "mimeType": "audio/webm; codecs=\"opus\"", "bitrate": 145000, "url": "https://example.com/251"},
                    {"itag": 18, "mimeType": "video/mp4", "bitrate": 500000, "url": "https://example.com/18"}
                ]
            }
        }"#;
        let val = parse(json).expect("valid");
        let chosen = pick_best_audio_format("vid1", "ANDROID_VR", &val).expect("chosen");
        assert_eq!(chosen.url, "https://example.com/251");
        assert_eq!(chosen.mime_type, "audio/webm");
    }

    #[test]
    fn parse_search_extracts_track() {
        let json = r#"{
            "contents": [{
                "musicResponsiveListItemRenderer": {
                    "playlistItemData": {"videoId": "abc123"},
                    "flexColumns": [
                        {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Midnight Lamp"}]}}},
                        {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Song • Sena • Neon • 3:20"}]}}}
                    ],
                    "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [{"url": "https://i.ytimg.com/thumb.jpg"}]}}}
                }
            }]
        }"#;
        let val = parse(json).expect("valid");
        let tracks = parse_search_json(&val, 10);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].id, "abc123");
        assert_eq!(tracks[0].title, "Midnight Lamp");
        assert_eq!(tracks[0].artist, "Sena");
        assert_eq!(tracks[0].album, "Neon");
        assert_eq!(tracks[0].duration_sec, 200);
    }

    #[test]
    fn parse_suggestions_extracts_queries() {
        let json = r#"{
            "contents": [{
                "searchSuggestionsSectionRenderer": {
                    "contents": [
                        {"searchSuggestionRenderer": {"suggestion": {"runs": [{"text": "banda nei"}, {"text": "ra sampai jadi debu"}]}}},
                        {"searchSuggestionRenderer": {"suggestion": {"runs": [{"text": "Banda Neira"}]}}},
                        {"searchSuggestionRenderer": {"suggestion": {"runs": [{"text": "banda neira"}]}}}
                    ]
                }
            }]
        }"#;
        let val = parse(json).expect("valid");
        let list = parse_suggestions_json(&val, 6);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0], "banda neira sampai jadi debu");
        assert_eq!(list[1], "Banda Neira");
    }
}
