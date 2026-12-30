//! Persistensi lokal library Launara Music (`music.dat`) — format baris key=value
//! aman & atomik tanpa dependensi eksternal.

use super::{
    deterministic_accent, EqPreset, MusicState, Playlist, PlaylistOrigin, Track, TrackSource,
};
use std::fs;
use std::path::Path;

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace('\r', "")
}

fn unesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(o) => {
                    out.push('\\');
                    out.push(o);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn encode_track(t: &Track) -> String {
    let src = match t.source {
        TrackSource::Ytm => "ytm",
        TrackSource::SpotifyMatched => "sp",
    };
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:06x}",
        esc(&t.id),
        esc(&t.title),
        esc(&t.artist),
        esc(&t.album),
        t.duration_sec,
        esc(&t.thumb_url),
        src,
        t.accent_rgb & 0xFFFFFF
    )
}

fn decode_track(rest: &str) -> Option<Track> {
    let parts: Vec<&str> = rest.split('\t').collect();
    if parts.len() < 7 {
        return None;
    }
    let id = unesc(parts[0]);
    if id.is_empty() {
        return None;
    }
    let accent_rgb = parts
        .get(7)
        .and_then(|s| u32::from_str_radix(s, 16).ok())
        .unwrap_or_else(|| deterministic_accent(&id));
    Some(Track {
        id,
        title: unesc(parts[1]),
        artist: unesc(parts[2]),
        album: unesc(parts[3]),
        duration_sec: parts[4].parse().unwrap_or(0),
        thumb_url: unesc(parts[5]),
        source: if parts[6] == "sp" {
            TrackSource::SpotifyMatched
        } else {
            TrackSource::Ytm
        },
        accent_rgb,
    })
}

pub fn render(st: &MusicState) -> String {
    let mut out = String::new();
    out.push_str("V=1\n");
    out.push_str(&format!("VOL={}\n", st.volume));
    out.push_str(&format!("EQ={}\n", st.eq_preset.code()));
    out.push_str(&format!("RADIO={}\n", if st.auto_radio { 1 } else { 0 }));
    out.push_str(&format!(
        "SMARTPAUSE={}\n",
        if st.smart_auto_pause { 1 } else { 0 }
    ));
    if let Some(cur) = &st.current {
        out.push_str("CUR=");
        out.push_str(&encode_track(cur));
        out.push('\n');
        out.push_str(&format!("POS={}\n", st.position_sec));
    }
    for s in st.recent_searches.iter().take(8) {
        out.push_str("SRCH=");
        out.push_str(&esc(s));
        out.push('\n');
    }
    for t in &st.liked {
        out.push_str("LIKED=");
        out.push_str(&encode_track(t));
        out.push('\n');
    }
    for t in st.history.iter().take(50) {
        out.push_str("HIST=");
        out.push_str(&encode_track(t));
        out.push('\n');
    }
    for p in &st.playlists {
        let (okind, oid) = match &p.origin {
            PlaylistOrigin::Local => ("local", ""),
            PlaylistOrigin::Ytm(id) => ("ytm", id.as_str()),
            PlaylistOrigin::Spotify(id) => ("spotify", id.as_str()),
        };
        out.push_str(&format!(
            "PL={}\t{}\t{}\t{}\t{}\n",
            esc(&p.id),
            esc(&p.title),
            okind,
            esc(oid),
            p.updated_at
        ));
        for t in &p.tracks {
            out.push_str("PLT=");
            out.push_str(&encode_track(t));
            out.push('\n');
        }
    }
    out
}

pub fn parse(raw: &str) -> MusicState {
    let mut st = MusicState::default();
    for line in raw.lines() {
        if let Some(v) = line.strip_prefix("VOL=") {
            if let Ok(n) = v.trim().parse::<u8>() {
                st.volume = n.min(100);
            }
        } else if let Some(v) = line.strip_prefix("EQ=") {
            st.eq_preset = EqPreset::from_code(v);
        } else if let Some(v) = line.strip_prefix("RADIO=") {
            st.auto_radio = v.trim() != "0";
        } else if let Some(v) = line.strip_prefix("SMARTPAUSE=") {
            st.smart_auto_pause = v.trim() != "0";
        } else if let Some(v) = line.strip_prefix("CUR=") {
            if let Some(t) = decode_track(v) {
                if !st.queue.iter().any(|x| x.id == t.id) {
                    st.queue.push(t.clone());
                }
                st.current = Some(t);
                st.state = super::PlaybackState::Paused;
            }
        } else if let Some(v) = line.strip_prefix("POS=") {
            if let Ok(sec) = v.trim().parse::<u32>() {
                st.position_sec = sec;
            }
        } else if let Some(v) = line.strip_prefix("SRCH=") {
            let q = unesc(v);
            if !q.trim().is_empty() && st.recent_searches.len() < 8 {
                st.recent_searches.push(q);
            }
        } else if let Some(v) = line.strip_prefix("LIKED=") {
            if let Some(t) = decode_track(v) {
                st.liked.push(t);
            }
        } else if let Some(v) = line.strip_prefix("HIST=") {
            if let Some(t) = decode_track(v) {
                st.history.push(t);
            }
        } else if let Some(v) = line.strip_prefix("PL=") {
            let parts: Vec<&str> = v.split('\t').collect();
            if parts.len() >= 5 {
                let origin = match parts[2] {
                    "ytm" => PlaylistOrigin::Ytm(unesc(parts[3])),
                    "spotify" => PlaylistOrigin::Spotify(unesc(parts[3])),
                    _ => PlaylistOrigin::Local,
                };
                st.playlists.push(Playlist {
                    id: unesc(parts[0]),
                    title: unesc(parts[1]),
                    origin,
                    tracks: Vec::new(),
                    updated_at: parts[4].parse().unwrap_or(0),
                });
            }
        } else if let Some(v) = line.strip_prefix("PLT=") {
            if let (Some(last), Some(t)) = (st.playlists.last_mut(), decode_track(v)) {
                last.tracks.push(t);
            }
        }
    }
    st
}

pub fn load(data_dir: &Path) -> MusicState {
    let path = data_dir.join("music.dat");
    fs::read_to_string(path)
        .map(|s| parse(&s))
        .unwrap_or_default()
}

pub fn save_atomic(data_dir: &Path, st: &MusicState) -> Result<(), String> {
    let _ = fs::create_dir_all(data_dir);
    let path = data_dir.join("music.dat");
    let tmp = data_dir.join("music.dat.tmp");
    fs::write(&tmp, render(st)).map_err(|e| format!("gagal tulis music.dat.tmp: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("gagal ganti music.dat: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_music_store() {
        let mut st = MusicState {
            volume: 65,
            eq_preset: EqPreset::Vocal,
            auto_radio: false,
            recent_searches: vec!["Banda Neira".into(), "Sena".into()],
            ..Default::default()
        };
        st.liked.push(Track {
            id: "v1".into(),
            title: "Lagu\tSatu".into(),
            artist: "Artis\\A".into(),
            album: "Album".into(),
            duration_sec: 205,
            thumb_url: "https://example.com/t.jpg".into(),
            source: TrackSource::SpotifyMatched,
            accent_rgb: 0x38bdf8,
        });
        st.current = Some(Track {
            id: "cur_99".into(),
            title: "Lagu Terakhir".into(),
            artist: "Artis B".into(),
            album: "Album B".into(),
            duration_sec: 240,
            thumb_url: "https://example.com/cur.jpg".into(),
            source: TrackSource::Ytm,
            accent_rgb: 0xa78bfa,
        });
        st.position_sec = 142;
        st.playlists.push(Playlist {
            id: "sp_1".into(),
            title: "Playlist Impor".into(),
            origin: PlaylistOrigin::Spotify("1".into()),
            tracks: st.liked.clone(),
            updated_at: 123456,
        });
        let raw = render(&st);
        let loaded = parse(&raw);
        assert_eq!(loaded.volume, 65);
        assert_eq!(loaded.eq_preset, EqPreset::Vocal);
        assert!(!loaded.auto_radio);
        assert_eq!(loaded.liked.len(), 1);
        assert_eq!(loaded.liked[0].title, "Lagu\tSatu");
        assert_eq!(loaded.liked[0].artist, "Artis\\A");
        assert_eq!(loaded.liked[0].source, TrackSource::SpotifyMatched);
        assert_eq!(loaded.playlists.len(), 1);
        assert_eq!(loaded.playlists[0].tracks.len(), 1);
        assert_eq!(loaded.recent_searches, vec!["Banda Neira", "Sena"]);
        assert_eq!(
            loaded.current.as_ref().map(|t| t.id.as_str()),
            Some("cur_99")
        );
        assert_eq!(loaded.position_sec, 142);
        assert_eq!(loaded.state, crate::music::PlaybackState::Paused);
    }

    #[test]
    fn playlist_without_current_does_not_fabricate_last_track() {
        let mut st = MusicState::default();
        st.liked.push(Track {
            id: "v1".into(),
            title: "Liked Only".into(),
            artist: "Artis".into(),
            album: String::new(),
            duration_sec: 180,
            thumb_url: String::new(),
            source: TrackSource::Ytm,
            accent_rgb: 0x38bdf8,
        });
        st.playlists.push(Playlist {
            id: "pl_1".into(),
            title: "My Playlist".into(),
            origin: PlaylistOrigin::Local,
            tracks: st.liked.clone(),
            updated_at: 99,
        });
        let loaded = parse(&render(&st));
        assert!(loaded.current.is_none());
        assert_eq!(loaded.position_sec, 0);
        assert_eq!(loaded.playlists.len(), 1);
    }

    #[test]
    fn corrupt_falls_back_cleanly() {
        let loaded = parse("GARBAGE\nVOL=999\nLIKED=broken\n");
        assert_eq!(loaded.volume, 80);
        assert!(loaded.liked.is_empty());
    }
}
