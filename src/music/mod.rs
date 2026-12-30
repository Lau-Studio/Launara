//! Launara Music — inti state pemutar musik bebas iklan (Metrolist-style).
//!
//! Menggunakan katalog YouTube Music (Innertube), impor playlist publik Spotify
//! (auto-match ke katalog YTM), lirik sinkron lazy (LRCLIB), dan host audio
//! WebView2 tersembunyi tanpa dependensi crate eksternal baru.

pub mod audio_host;
pub mod innertube;
pub mod json;
pub mod lyrics;
pub mod spotify_import;
pub mod store;
pub mod ui_html;

pub const MUSIC_URL: &str = "launara://music";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrackSource {
    Ytm,
    SpotifyMatched,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_sec: u32,
    pub thumb_url: String,
    pub source: TrackSource,
    pub accent_rgb: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaylistOrigin {
    Local,
    Ytm(String),
    Spotify(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Playlist {
    pub id: String,
    pub title: String,
    pub origin: PlaylistOrigin,
    pub tracks: Vec<Track>,
    pub updated_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaybackState {
    Stopped,
    Loading,
    Playing,
    Paused,
    Error(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EqPreset {
    Flat,
    Bass,
    Vocal,
    LateNight,
}

impl EqPreset {
    pub fn code(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Bass => "bass",
            Self::Vocal => "vocal",
            Self::LateNight => "latenight",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "bass" => Self::Bass,
            "vocal" => Self::Vocal,
            "latenight" | "night" => Self::LateNight,
            _ => Self::Flat,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::Bass => "Bass",
            Self::Vocal => "Vocal",
            Self::LateNight => "Late Night",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LyricLine {
    pub time_sec: u32,
    pub text: String,
}

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedStream {
    pub video_id: String,
    pub url: String,
    pub mime_type: String,
    pub bitrate: u32,
    pub client_used: String,
}

#[derive(Debug)]
pub enum MusicJobResult {
    SearchDone(String, Result<Vec<Track>, String>),
    SuggestDone(String, Vec<String>),
    HomeDone(Result<(String, Vec<Track>), String>),
    RadioReady(String, Result<Vec<Track>, String>),
    LyricsReady(String, Result<Vec<LyricLine>, String>),
    ImportDone(Result<Playlist, String>),
}

/// Validasi ID video YouTube agar aman diinterpolasi ke URL `music.youtube.com/watch?v=...`.
pub fn is_valid_video_id(id: &str) -> bool {
    let s = id.trim();
    !s.is_empty()
        && s.len() <= 32
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub struct MusicState {
    pub state: PlaybackState,
    pub current: Option<Track>,
    pub current_mime: String,
    pub current_client: String,
    pub position_sec: u32,
    pub volume: u8,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub eq_preset: EqPreset,
    pub auto_radio: bool,
    pub smart_auto_pause: bool,
    pub paused_by_tab_audio: bool,
    pub sleep_timer_end: Option<u64>,
    pub sleep_at_end_of_track: bool,
    pub sleep_preset: &'static str,
    pub queue: Vec<Track>,
    pub liked: Vec<Track>,
    pub history: Vec<Track>,
    pub playlists: Vec<Playlist>,
    pub home_tracks: Vec<Track>,
    pub home_seed_label: String,
    pub home_loading: bool,
    pub recent_searches: Vec<String>,
    pub search_suggest_query: String,
    pub paused_at_unix: Option<u64>,
    pub search_query: String,
    pub search_results: Vec<Track>,
    pub search_loading: bool,
    pub search_error: Option<String>,
    pub lyrics: Vec<LyricLine>,
    pub lyrics_for_id: String,
    pub lyrics_loading: bool,
    pub active_nav: String,
    pub import_busy: bool,
    pub import_msg: Option<String>,
    pub status_toast: Option<String>,
    pub dirty: bool,
}

impl Default for MusicState {
    fn default() -> Self {
        Self {
            state: PlaybackState::Stopped,
            current: None,
            current_mime: String::new(),
            current_client: String::new(),
            position_sec: 0,
            volume: 80,
            shuffle: false,
            repeat: RepeatMode::Off,
            eq_preset: EqPreset::Flat,
            auto_radio: true,
            smart_auto_pause: true,
            paused_by_tab_audio: false,
            sleep_timer_end: None,
            sleep_at_end_of_track: false,
            sleep_preset: "off",
            queue: Vec::new(),
            liked: Vec::new(),
            history: Vec::new(),
            playlists: Vec::new(),
            home_tracks: Vec::new(),
            home_seed_label: String::new(),
            home_loading: false,
            recent_searches: Vec::new(),
            search_suggest_query: String::new(),
            paused_at_unix: None,
            search_query: String::new(),
            search_results: Vec::new(),
            search_loading: false,
            search_error: None,
            lyrics: Vec::new(),
            lyrics_for_id: String::new(),
            lyrics_loading: false,
            active_nav: "beranda".to_string(),
            import_busy: false,
            import_msg: None,
            status_toast: None,
            dirty: false,
        }
    }
}

/// Warna aksen deterministik dari ID lagu agar UI selalu punya Ambient Album Glow
/// tanpa decoder gambar berat.
pub fn deterministic_accent(seed: &str) -> u32 {
    const PALETTE: [u32; 8] = [
        0x38bdf8, // sky
        0xa78bfa, // violet
        0xf472b6, // pink
        0x2dd4bf, // teal
        0xfb923c, // orange
        0x4ade80, // green
        0x60a5fa, // blue
        0xfbbf24, // amber
    ];
    let mut h: u32 = 2166136261;
    for b in seed.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    PALETTE[(h as usize) % PALETTE.len()]
}

impl MusicState {
    pub fn find_track(&self, id: &str) -> Option<Track> {
        self.current
            .iter()
            .chain(self.queue.iter())
            .chain(self.search_results.iter())
            .chain(self.home_tracks.iter())
            .chain(self.liked.iter())
            .chain(self.history.iter())
            .find(|t| t.id == id)
            .cloned()
            .or_else(|| {
                self.playlists
                    .iter()
                    .flat_map(|p| p.tracks.iter())
                    .find(|t| t.id == id)
                    .cloned()
            })
    }

    pub fn is_liked(&self, id: &str) -> bool {
        self.liked.iter().any(|t| t.id == id)
    }

    pub fn toggle_like(&mut self, id: &str) -> bool {
        if let Some(pos) = self.liked.iter().position(|t| t.id == id) {
            self.liked.remove(pos);
            self.dirty = true;
            false
        } else if let Some(track) = self.find_track(id) {
            self.liked.insert(0, track);
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn play_track(&mut self, track: Track) {
        if !self.queue.iter().any(|t| t.id == track.id) {
            self.queue.push(track.clone());
        }
        self.history.retain(|t| t.id != track.id);
        self.history.insert(0, track.clone());
        if self.history.len() > 50 {
            self.history.truncate(50);
        }
        if self.lyrics_for_id != track.id {
            self.lyrics.clear();
            self.lyrics_for_id.clear();
            self.lyrics_loading = false;
        }
        self.current = Some(track);
        self.position_sec = 0;
        self.paused_by_tab_audio = false;
        self.state = PlaybackState::Loading;
        self.dirty = true;
    }

    pub fn add_to_queue(&mut self, track: Track) -> bool {
        if self.queue.iter().any(|t| t.id == track.id) {
            return false;
        }
        self.queue.push(track);
        true
    }

    pub fn remove_from_queue(&mut self, id: &str) {
        self.queue.retain(|t| t.id != id);
    }

    pub fn next_track(&mut self) -> Option<Track> {
        if self.queue.is_empty() {
            return None;
        }
        let cur_id = self.current.as_ref().map(|t| t.id.as_str()).unwrap_or("");
        let idx = self.queue.iter().position(|t| t.id == cur_id).unwrap_or(0);
        if self.repeat == RepeatMode::One {
            if let Some(t) = self.queue.get(idx).cloned() {
                self.play_track(t.clone());
                return Some(t);
            }
        }
        let next_idx = if self.shuffle && self.queue.len() > 1 {
            let now = crate::store::now_unix() as usize;
            let step = (now.wrapping_add(idx * 7 + 1)) % (self.queue.len() - 1) + 1;
            (idx + step) % self.queue.len()
        } else if idx + 1 < self.queue.len() {
            idx + 1
        } else if self.repeat == RepeatMode::All {
            0
        } else {
            return None;
        };
        let next = self.queue[next_idx].clone();
        self.play_track(next.clone());
        Some(next)
    }

    pub fn prev_track(&mut self) -> Option<Track> {
        if self.queue.is_empty() {
            return None;
        }
        let cur_id = self.current.as_ref().map(|t| t.id.as_str()).unwrap_or("");
        let idx = self.queue.iter().position(|t| t.id == cur_id).unwrap_or(0);
        let prev_idx = (idx + self.queue.len() - 1) % self.queue.len();
        let prev = self.queue[prev_idx].clone();
        self.play_track(prev.clone());
        Some(prev)
    }

    pub fn set_sleep_timer(&mut self, spec: &str, now_unix: u64) {
        self.sleep_at_end_of_track = false;
        match spec.trim().to_ascii_lowercase().as_str() {
            "15" => {
                self.sleep_timer_end = Some(now_unix + 15 * 60);
                self.sleep_preset = "15";
            }
            "30" => {
                self.sleep_timer_end = Some(now_unix + 30 * 60);
                self.sleep_preset = "30";
            }
            "60" => {
                self.sleep_timer_end = Some(now_unix + 60 * 60);
                self.sleep_preset = "60";
            }
            "end" => {
                self.sleep_at_end_of_track = true;
                self.sleep_timer_end = None;
                self.sleep_preset = "end";
            }
            _ => {
                self.sleep_timer_end = None;
                self.sleep_preset = "off";
            }
        }
    }

    pub fn smart_seed_track(&self) -> Option<Track> {
        self.history.first().or_else(|| self.liked.first()).cloned()
    }

    pub fn push_recent_search(&mut self, query: &str) {
        let q = query.trim();
        if q.is_empty() {
            return;
        }
        self.recent_searches.retain(|s| !s.eq_ignore_ascii_case(q));
        self.recent_searches.insert(0, q.to_string());
        if self.recent_searches.len() > 8 {
            self.recent_searches.truncate(8);
        }
        self.dirty = true;
    }

    pub fn local_search_matches(&self, query: &str) -> Vec<Track> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let tokens: Vec<&str> = q.split_whitespace().collect();
        let mut out: Vec<Track> = Vec::new();
        for t in self
            .liked
            .iter()
            .chain(self.history.iter())
            .chain(self.playlists.iter().flat_map(|p| p.tracks.iter()))
        {
            if out.iter().any(|x| x.id == t.id) {
                continue;
            }
            let hay = format!("{} {} {}", t.title, t.artist, t.album).to_ascii_lowercase();
            if tokens.iter().all(|tok| hay.contains(tok)) {
                out.push(t.clone());
                if out.len() >= 5 {
                    break;
                }
            }
        }
        out
    }

    pub fn top_artists(&self, limit: usize) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for t in self.history.iter().chain(self.liked.iter()) {
            let a = t.artist.trim();
            if a.is_empty()
                || a.eq_ignore_ascii_case("YouTube Music")
                || out.iter().any(|x| x.eq_ignore_ascii_case(a))
            {
                continue;
            }
            out.push(a.to_string());
            if out.len() >= limit {
                break;
            }
        }
        out
    }

    pub fn check_sleep_timer(&mut self, now_unix: u64) -> bool {
        if let Some(end) = self.sleep_timer_end {
            if now_unix >= end {
                self.sleep_timer_end = None;
                self.sleep_preset = "off";
                return true;
            }
        }
        false
    }
}

/// Urutkan hasil pencarian/rekomendasi agar lagu asli yang relevan berada di atas
/// dan kompilasi berjam-jam (>15 menit) turun ke bawah.
pub fn smart_rank_tracks(query: &str, mut tracks: Vec<Track>) -> Vec<Track> {
    let q = query.trim().to_ascii_lowercase();
    let tokens: Vec<&str> = q.split_whitespace().collect();
    tracks.sort_by_key(|t| {
        let title_l = t.title.to_ascii_lowercase();
        let artist_l = t.artist.to_ascii_lowercase();
        let mut score: i32 = 0;
        if !q.is_empty() {
            if title_l == q {
                score += 120;
            } else if title_l.starts_with(&q) {
                score += 80;
            } else if title_l.contains(&q) {
                score += 50;
            }
            if artist_l.contains(&q) {
                score += 45;
            }
            for tok in &tokens {
                if title_l.contains(tok) {
                    score += 18;
                }
                if artist_l.contains(tok) {
                    score += 12;
                }
            }
        }
        if (60..=720).contains(&t.duration_sec) {
            score += 25;
        } else if t.duration_sec > 900 {
            score -= 40;
        }
        -score
    });
    tracks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(id: &str) -> Track {
        Track {
            id: id.into(),
            title: format!("Title {id}"),
            artist: "Artist".into(),
            album: "Album".into(),
            duration_sec: 180,
            thumb_url: String::new(),
            source: TrackSource::Ytm,
            accent_rgb: deterministic_accent(id),
        }
    }

    #[test]
    fn queue_next_prev_repeat_and_like() {
        let mut st = MusicState::default();
        st.play_track(sample("a"));
        assert!(st.add_to_queue(sample("b")));
        assert!(!st.add_to_queue(sample("b")));
        assert_eq!(st.next_track().map(|t| t.id), Some("b".into()));
        assert_eq!(st.next_track(), None);
        st.repeat = RepeatMode::All;
        assert_eq!(st.next_track().map(|t| t.id), Some("a".into()));
        assert_eq!(st.prev_track().map(|t| t.id), Some("b".into()));
        assert!(st.toggle_like("a"));
        assert!(st.is_liked("a"));
        assert!(!st.toggle_like("a"));
        assert!(!st.is_liked("a"));
    }

    #[test]
    fn sleep_timer_and_eq_codes() {
        let mut st = MusicState::default();
        st.set_sleep_timer("15", 1000);
        assert_eq!(st.sleep_preset, "15");
        assert!(!st.check_sleep_timer(1500));
        assert!(st.check_sleep_timer(1900));
        assert_eq!(st.sleep_timer_end, None);
        assert_eq!(st.sleep_preset, "off");

        st.set_sleep_timer("30", 2000);
        assert_eq!(st.sleep_preset, "30");
        st.set_sleep_timer("60", 2000);
        assert_eq!(st.sleep_preset, "60");
        st.set_sleep_timer("end", 2000);
        assert!(st.sleep_at_end_of_track);
        assert_eq!(st.sleep_preset, "end");
        assert_eq!(EqPreset::from_code("bass"), EqPreset::Bass);
        assert_eq!(EqPreset::from_code("unknown"), EqPreset::Flat);

        assert!(is_valid_video_id("8qfift1J6c8"));
        assert!(!is_valid_video_id(""));
        assert!(!is_valid_video_id("abc&list=123"));
        assert!(!is_valid_video_id("../evil"));
    }

    #[test]
    fn smart_rank_and_local_search() {
        let long_mix = Track {
            id: "mix1".into(),
            title: "3 Hours Chill Lofi".into(),
            artist: "MixChannel".into(),
            album: String::new(),
            duration_sec: 10800,
            thumb_url: String::new(),
            source: TrackSource::Ytm,
            accent_rgb: 0x38bdf8,
        };
        let real_song = Track {
            id: "song1".into(),
            title: "Chill Night".into(),
            artist: "Sena".into(),
            album: "Neon".into(),
            duration_sec: 215,
            thumb_url: String::new(),
            source: TrackSource::Ytm,
            accent_rgb: 0xa78bfa,
        };
        let ranked = smart_rank_tracks("chill", vec![long_mix, real_song.clone()]);
        assert_eq!(ranked[0].id, "song1");

        let mut st = MusicState::default();
        assert!(st.smart_seed_track().is_none());
        st.play_track(real_song.clone());
        assert_eq!(st.smart_seed_track().map(|t| t.id), Some("song1".into()));
        let local = st.local_search_matches("sena chill");
        assert_eq!(local.len(), 1);
        assert_eq!(local[0].id, "song1");
        st.push_recent_search("Banda Neira");
        st.push_recent_search("banda neira");
        assert_eq!(st.recent_searches.len(), 1);
    }
}
