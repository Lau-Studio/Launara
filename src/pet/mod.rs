//! Launara Pet — companion ringan sinkron tema (<2 MB RAM, 0% CPU saat diam/tenang)
//! dengan fisika pijakan tepi UI (lantai bawah, garis pembatas Spaces, tepi chrome),
//! animasi 60 FPS berbasis `dt`, skala ukuran fleksibel, interaksi acak hidup,
//! Radial Frosted-Glass Arc Menu, pengingat/timer lokal, & riwayat clipboard lokal.

pub mod render;
pub mod store;
pub mod ui_html;

use std::f32::consts::PI;
use std::time::Instant;

pub const PET_BASE_SPRITE_DIP: f32 = 112.0;
pub const RADIAL_SPAN_DEG: f32 = 220.0;
pub const RADIAL_START_DEG: f32 = -200.0;
pub const RADIAL_COUNT: usize = 6;

/// Sudut awal & bentang busur radial adaptif:
/// - Normal (`0`): tapal kuda 220° di atas & kedua sisi (`-200°..+20°`).
/// - Tepi kanan (`1`): busur sabit 170° membuka ke KIRI (dalam layar, tanpa loncat!).
/// - Tepi kiri (`-1`): busur sabit 170° membuka ke KANAN (dalam layar, tanpa loncat!).
pub fn radial_arc_span(edge_peek: i8) -> (f32, f32) {
    match edge_peek {
        1 => (-255.0, 170.0),
        -1 => (-85.0, 170.0),
        _ => (RADIAL_START_DEG, RADIAL_SPAN_DEG),
    }
}

const MAX_CLIPBOARD_ITEMS: usize = 20;

/// Garis pijakan UI tempat Pet bisa berdiri, berjalan, melompat, dan mendarat
/// (dalam koordinat DIP lokal area klien jendela utama).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PetLedge {
    /// 0 = lantai bawah jendela, 1 = garis pembatas "Spaces" di sidebar, 2 = tepi bawah toolbar/chrome.
    pub id: u8,
    pub min_x: f32,
    pub max_x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PetMood {
    Idle,
    Walking,
    Hopping,
    Falling,
    Dragging,
    Sleeping,
    Vibing,
    Alert,
    Calm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadialAction {
    EdgePeek = 0,
    Clipboard = 1,
    Timer = 2,
    Music = 3,
    Calm = 4,
    More = 5,
}

impl RadialAction {
    pub fn from_index(idx: usize) -> Option<Self> {
        match idx {
            0 => Some(Self::EdgePeek),
            1 => Some(Self::Clipboard),
            2 => Some(Self::Timer),
            3 => Some(Self::Music),
            4 => Some(Self::Calm),
            5 => Some(Self::More),
            _ => None,
        }
    }

    pub fn label(self, id_lang: bool, calm_on: bool, music_playing: bool) -> &'static str {
        match self {
            Self::EdgePeek => {
                if id_lang {
                    "Pinggirkan"
                } else {
                    "Edge Peek"
                }
            }
            Self::Clipboard => {
                if id_lang {
                    "Klip & Catatan"
                } else {
                    "Clip & Notes"
                }
            }
            Self::Timer => {
                if id_lang {
                    "Fokus & Timer"
                } else {
                    "Focus & Timer"
                }
            }
            Self::Music => {
                if music_playing {
                    if id_lang {
                        "Jeda Musik"
                    } else {
                        "Pause Music"
                    }
                } else if id_lang {
                    "Musik"
                } else {
                    "Music"
                }
            }
            Self::Calm => {
                if calm_on {
                    if id_lang {
                        "Aktifkan"
                    } else {
                        "Wake Up"
                    }
                } else if id_lang {
                    "Tenang"
                } else {
                    "Calm Mode"
                }
            }
            Self::More => {
                if id_lang {
                    "Lainnya"
                } else {
                    "More"
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipItem {
    pub text: String,
    pub preview: String,
    pub copied_unix: u64,
    pub pinned: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BubbleAction {
    None,
    SleepIdleTabs,
    MuteTab(usize),
    OpenDownloads,
    OpenUrl(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SmartClipKind {
    Plain,
    Url(String),
    HexColor(String),
    MathResult(String),
}

pub fn detect_smart_clip(text: &str) -> SmartClipKind {
    let t = text.trim();
    if t.is_empty() || t.len() > 260 {
        return SmartClipKind::Plain;
    }
    if (t.starts_with("https://") || t.starts_with("http://")) && !t.contains(char::is_whitespace) {
        return SmartClipKind::Url(t.to_string());
    }
    if t.len() == 7 && t.starts_with('#') && t[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        return SmartClipKind::HexColor(t.to_ascii_uppercase());
    }
    if let Some(val) = eval_simple_math(t) {
        return SmartClipKind::MathResult(val);
    }
    SmartClipKind::Plain
}

fn eval_simple_math(expr: &str) -> Option<String> {
    let clean: String = expr.chars().filter(|c| !c.is_whitespace()).collect();
    if clean.len() < 3 || clean.len() > 36 {
        return None;
    }
    let bytes = clean.as_bytes();
    let mut op_pos = None;
    let mut op_ch = b' ';
    for (i, &b) in bytes.iter().enumerate() {
        if i == 0 && b == b'-' {
            continue;
        }
        if matches!(b, b'+' | b'-' | b'*' | b'/') {
            if op_pos.is_some() {
                return None;
            }
            op_pos = Some(i);
            op_ch = b;
        }
    }
    let pos = op_pos?;
    let a: f64 = clean[..pos].parse().ok()?;
    let b: f64 = clean[pos + 1..].parse().ok()?;
    if !a.is_finite() || !b.is_finite() {
        return None;
    }
    let res = match op_ch {
        b'+' => a + b,
        b'-' => a - b,
        b'*' => a * b,
        b'/' => {
            if b.abs() < 1e-12 {
                return None;
            }
            a / b
        }
        _ => return None,
    };
    if !res.is_finite() || res.abs() >= 1e15 {
        return None;
    }
    if (res - res.round()).abs() < 1e-9 && res.abs() < 9_007_199_254_740_992.0 {
        Some(format!("{}", res.round() as i64))
    } else {
        let s = format!("{res:.4}");
        Some(s.trim_end_matches('0').trim_end_matches('.').to_string())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PetBubble {
    pub text: String,
    pub until_unix: u64,
    pub urgent: bool,
    pub action: BubbleAction,
}

#[derive(Clone, Copy, Debug)]
pub struct PetParticle {
    pub kind: char,
    pub ox: f32,
    pub oy: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
}

/// Metrik kanvas jendela Pet dinamis berdasarkan `pet_scale` agar sprite besar
/// dan Radial Arc Menu tidak pernah terpotong.
#[derive(Clone, Copy, Debug)]
pub struct PetMetrics {
    pub win_w: f32,
    pub win_h: f32,
    pub center_x: f32,
    pub center_y: f32,
    /// Pusat vertikal busur radial (di sekitar dada atas/bahu agar melingkari kepala tanpa menutupi ikon).
    pub arc_y: f32,
    pub feet_y: f32,
    pub sprite_size: f32,
    pub body_r: f32,
    pub radial_inner: f32,
    pub radial_outer: f32,
}

pub fn pet_metrics(pet_scale: f32) -> PetMetrics {
    let sc = pet_scale.clamp(0.70, 2.00);
    let sprite_size = PET_BASE_SPRITE_DIP * sc;
    // Busur ramping melingkari kepala & bahu (poros di 62% tinggi badan) -> 0 tabrakan kepala, tetap mungil!
    let radial_inner = (sprite_size * 0.42).max(38.0);
    let radial_thickness = 28.0;
    let radial_outer = radial_inner + radial_thickness;
    let win_w = (radial_outer * 2.0 + 36.0).max(220.0);
    let center_x = win_w * 0.5;
    let arc_y = radial_outer + 34.0;
    let feet_y = arc_y + sprite_size * 0.62;
    let center_y = feet_y - sprite_size * 0.50;
    let win_h = (feet_y + 18.0).max(arc_y + radial_outer + 12.0);
    PetMetrics {
        win_w,
        win_h,
        center_x,
        center_y,
        arc_y,
        feet_y,
        sprite_size,
        body_r: (sprite_size * 0.36).max(28.0),
        radial_inner,
        radial_outer,
    }
}

pub struct PetState {
    pub enabled: bool,
    pub calm_mode: bool,
    pub dnd_hidden: bool,
    pub menu_open: bool,
    pub menu_anim: f32,
    pub hover_wedge: Option<usize>,
    pub hover_pet: bool,
    pub mood: PetMood,
    /// Posisi kaki Pet dalam DIP klien jendela utama (diinisialisasi saat sync pertama).
    pub pos_x: f32,
    pub pos_y: f32,
    pub pos_initialized: bool,
    pub vx: f32,
    pub vy: f32,
    pub current_ledge_id: u8,
    pub walk_target_x: f32,
    pub facing_left: bool,
    /// Fase animasi kontinu (bernapas, langkah jalan, goyang musik).
    pub anim_phase: f32,
    pub breath_phase: f32,
    /// Deformasi elastis organik (`>0` memipih saat mendarat, `<0` memanjang saat loncat).
    pub squash: f32,
    /// Kemiringan halus tubuh dalam derajat (saat jalan atau diayun ketika diseret).
    pub tilt_deg: f32,
    pub dragging: bool,
    pub drag_moved: bool,
    pub drag_start_time: Option<Instant>,
    pub drag_start_cursor: (i32, i32),
    pub drag_start_pos: (f32, f32),
    pub drag_last_cursor_x: i32,
    pub drag_vel_x: f32,
    pub user_dropped: bool,
    /// Deteksi elus kepala (gerak kursor bolak-balik di atas Pet).
    pub pat_last_x: f32,
    pub pat_last_dir: i8,
    pub pat_flips: u8,
    pub pat_last_ms: Option<Instant>,
    pub happy_until: Option<Instant>,
    /// Pose mengetik laptop mini sementara saat pengguna mengetik di Address Bar.
    pub typing_until: Option<Instant>,
    pub idle_alt_pose: bool,
    pub music_note_tick: u32,
    pub music_emit_accum: f32,
    /// Edge-Peek: `0` = bebas, `-1` = mengintip di tepi kiri, `1` = mengintip di tepi kanan.
    pub edge_peek: i8,
    /// Progres geser halus Edge-Peek (`0.0` = keluar penuh, `1.0` = kepala mengintip di tepi).
    pub peek_slide: f32,
    /// Override bangun malam sementara (jika user mengklik/mengelus Pet pukul 22:00-06:00).
    pub night_awake_until_unix: u64,
    /// Debounce simpan `pet.dat` setelah `Ctrl+Scroll` resize.
    pub scale_save_due: Option<Instant>,
    /// Pomodoro fokus (25m/5m) + ring progres.
    pub pomodoro_end_unix: u64,
    pub pomodoro_total_secs: u64,
    /// Quick AI BYOK ("Tanya Pet") — tidak pernah dipakai di InPrivate/Burn.
    pub ai_loading: bool,
    pub ai_reply: String,
    pub nap_until_unix: u64,
    pub next_action_unix: u64,
    pub last_whisper_unix: u64,
    pub last_frame: Instant,
    pub rng_state: u64,
    pub particles: Vec<PetParticle>,
    pub bubble: Option<PetBubble>,
    pub clipboard: Vec<ClipItem>,
    pub data: store::PetData,
    pub dirty: bool,
    pub active_popover_tab: u8,
}

impl PetState {
    pub fn new(enabled: bool, calm_mode: bool, data: store::PetData) -> Self {
        let now_seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;
        let mut clipboard = Vec::new();
        for pc in &data.pinned_clips {
            clipboard.push(ClipItem {
                text: pc.clone(),
                preview: make_clip_preview(pc),
                copied_unix: 0,
                pinned: true,
            });
        }
        let mut st = Self {
            enabled,
            calm_mode,
            dnd_hidden: false,
            menu_open: false,
            menu_anim: 0.0,
            hover_wedge: None,
            hover_pet: false,
            mood: if calm_mode {
                PetMood::Calm
            } else {
                PetMood::Idle
            },
            pos_x: 0.0,
            pos_y: 0.0,
            pos_initialized: false,
            vx: 0.0,
            vy: 0.0,
            current_ledge_id: 0,
            walk_target_x: 0.0,
            facing_left: false,
            anim_phase: 0.0,
            breath_phase: 0.0,
            squash: 0.0,
            tilt_deg: 0.0,
            dragging: false,
            drag_moved: false,
            drag_start_time: None,
            drag_start_cursor: (0, 0),
            drag_start_pos: (0.0, 0.0),
            drag_last_cursor_x: 0,
            drag_vel_x: 0.0,
            user_dropped: false,
            pat_last_x: 0.0,
            pat_last_dir: 0,
            pat_flips: 0,
            pat_last_ms: None,
            happy_until: None,
            typing_until: None,
            idle_alt_pose: false,
            music_note_tick: 0,
            music_emit_accum: 0.0,
            edge_peek: 0,
            peek_slide: 0.0,
            night_awake_until_unix: 0,
            scale_save_due: None,
            pomodoro_end_unix: 0,
            pomodoro_total_secs: 0,
            ai_loading: false,
            ai_reply: String::new(),
            nap_until_unix: 0,
            next_action_unix: 0,
            last_whisper_unix: 0,
            last_frame: Instant::now(),
            rng_state: now_seed,
            particles: Vec::new(),
            bubble: None,
            clipboard,
            data,
            dirty: false,
            active_popover_tab: 0,
        };
        st.sync_base_mood(false, current_local_hour());
        st
    }

    pub fn next_rand(&mut self) -> u64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x | 1;
        x
    }

    pub fn rand_f32(&mut self) -> f32 {
        ((self.next_rand() >> 11) as f32) / ((1u64 << 53) as f32)
    }

    pub fn metrics(&self) -> PetMetrics {
        pet_metrics(self.data.pet_scale)
    }

    pub fn set_scale(&mut self, scale: f32) -> bool {
        let clamped = scale.clamp(0.70, 2.00);
        if (clamped - self.data.pet_scale).abs() > 0.005 {
            self.data.pet_scale = clamped;
            true
        } else {
            false
        }
    }

    pub fn spawn_particle(&mut self, kind: char, ox: f32, oy: f32) {
        if self.particles.len() >= 10 {
            self.particles.remove(0);
        }
        let vy = -24.0 - self.rand_f32() * 14.0;
        self.particles.push(PetParticle {
            kind,
            ox,
            oy,
            vy,
            life: 0.0,
            max_life: 1.25,
        });
    }

    /// Catat gerakan kursor di atas badan Pet untuk interaksi elus kepala (`♥`).
    pub fn on_pet_hover_move(&mut self, lx: f32, now_unix: u64, id_lang: bool) -> bool {
        if self.calm_mode || self.dragging || self.menu_open {
            return false;
        }
        let now = Instant::now();
        if self
            .pat_last_ms
            .is_some_and(|t| now.duration_since(t).as_millis() > 750)
        {
            self.pat_flips = 0;
            self.pat_last_dir = 0;
        }
        let dx = lx - self.pat_last_x;
        if dx.abs() > 7.0 {
            let dir = if dx > 0.0 { 1 } else { -1 };
            if self.pat_last_dir != 0 && dir != self.pat_last_dir {
                self.pat_flips = self.pat_flips.saturating_add(1);
                self.pat_last_ms = Some(now);
            }
            self.pat_last_dir = dir;
            self.pat_last_x = lx;
            if self.pat_flips >= 4 {
                self.pat_flips = 0;
                self.nap_until_unix = 0;
                self.night_awake_until_unix = now_unix + 1800;
                self.happy_until = Some(now + std::time::Duration::from_secs(2));
                self.squash = -0.14;
                self.spawn_particle('♥', -12.0, -34.0);
                self.spawn_particle('♥', 14.0, -40.0);
                self.show_bubble(
                    if id_lang {
                        "Hehe, makasih~".to_string()
                    } else {
                        "Hehe, thank you~".to_string()
                    },
                    now_unix + 3,
                    false,
                );
                return true;
            }
        }
        false
    }

    /// Sinkronkan posisi awal dari `dock_rel_x/y` dan jaga Pet tetap di dalam pijakan valid.
    pub fn ensure_positioned(&mut self, client_w: f32, client_h: f32, ledges: &[PetLedge]) {
        if client_w < 200.0 || client_h < 200.0 || ledges.is_empty() {
            return;
        }
        if !self.pos_initialized {
            let x = (client_w * self.data.dock_rel_x).clamp(32.0, client_w - 32.0);
            let y = (client_h * self.data.dock_rel_y).clamp(64.0, client_h - 2.0);
            if let Some(l) = find_nearest_ledge(x, y, ledges) {
                self.current_ledge_id = l.id;
                self.pos_x = x.clamp(l.min_x, l.max_x);
                self.pos_y = l.y;
            } else {
                self.current_ledge_id = ledges[0].id;
                self.pos_x = x.clamp(ledges[0].min_x, ledges[0].max_x);
                self.pos_y = ledges[0].y;
            }
            self.pos_initialized = true;
            return;
        }
        // Saat jendela di-resize, jaga Pet tetap menempel rapi di pijakan aktifnya.
        if !self.dragging && self.mood != PetMood::Falling && self.mood != PetMood::Hopping {
            if let Some(l) = ledges
                .iter()
                .find(|l| l.id == self.current_ledge_id)
                .or_else(|| ledges.first())
            {
                self.current_ledge_id = l.id;
                if self.edge_peek == 0 {
                    self.pos_x = self.pos_x.clamp(l.min_x, l.max_x);
                } else {
                    let inset = (self.metrics().sprite_size * 0.23).max(20.0);
                    self.pos_x = if self.edge_peek > 0 {
                        (client_w - inset).max(36.0)
                    } else {
                        inset.min(client_w - 36.0)
                    };
                }
                self.pos_y = l.y;
            }
        }
    }

    pub fn on_double_click(&mut self, now_unix: u64, id_lang: bool) {
        if self.calm_mode {
            return;
        }
        self.nap_until_unix = 0;
        self.night_awake_until_unix = now_unix + 1800;
        self.edge_peek = 0;
        self.happy_until = Some(Instant::now() + std::time::Duration::from_secs(2));
        self.vx = 0.0;
        self.vy = -195.0;
        self.mood = PetMood::Hopping;
        self.squash = -0.18;
        self.last_frame = Instant::now();
        self.spawn_particle('♥', -12.0, -38.0);
        self.spawn_particle('♥', 14.0, -44.0);
        self.show_bubble(
            if id_lang {
                "Siap menemani~".to_string()
            } else {
                "Right here with you~".to_string()
            },
            now_unix + 3,
            false,
        );
    }

    pub fn start_pomodoro(&mut self, mins: u64, now_unix: u64, id_lang: bool) {
        let secs = mins.clamp(1, 180) * 60;
        self.pomodoro_total_secs = secs;
        self.pomodoro_end_unix = now_unix.saturating_add(secs);
        self.show_bubble(
            if id_lang {
                format!("🍅 Fokus {}m dimulai! Semangat~", mins)
            } else {
                format!("🍅 {}m focus started! You got this~", mins)
            },
            now_unix + 4,
            false,
        );
    }

    pub fn stop_pomodoro(&mut self) {
        self.pomodoro_end_unix = 0;
        self.pomodoro_total_secs = 0;
    }

    pub fn pomodoro_progress(&self, now_unix: u64) -> Option<f32> {
        if self.pomodoro_end_unix == 0 || self.pomodoro_total_secs == 0 {
            return None;
        }
        let rem = self.pomodoro_end_unix.saturating_sub(now_unix);
        let done = self.pomodoro_total_secs.saturating_sub(rem);
        Some((done as f32 / self.pomodoro_total_secs as f32).clamp(0.0, 1.0))
    }

    /// Lepas Pet setelah diseret: aktifkan gravitasi + lemparan horizontal (`throw_vx`).
    pub fn release_drop(&mut self, ledges: &[PetLedge], throw_vx: f32) {
        if ledges.is_empty() {
            return;
        }
        self.user_dropped = true;
        let tvx = throw_vx.clamp(-460.0, 460.0);
        if tvx.abs() < 45.0 {
            if let Some(l) = find_landing_ledge(self.pos_x, self.pos_y, ledges) {
                if (l.y - self.pos_y).abs() <= 14.0 {
                    self.current_ledge_id = l.id;
                    self.pos_x = self.pos_x.clamp(l.min_x, l.max_x);
                    self.pos_y = l.y;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.squash = 0.18;
                    self.mood = PetMood::Idle;
                    self.dirty = true;
                    return;
                }
            }
        }
        self.mood = PetMood::Falling;
        self.vy = if tvx.abs() > 120.0 { -110.0 } else { 40.0 };
        self.vx = tvx;
        self.facing_left = tvx < -20.0;
        self.last_frame = Instant::now();
    }

    /// Pindahkan Pet melompat ke pijakan tertentu (`0` = lantai bawah, `1` = garis Spaces, `2` = chrome atas).
    pub fn hop_to_ledge(&mut self, target_id: u8, ledges: &[PetLedge]) -> bool {
        let Some(target) = ledges.iter().find(|l| l.id == target_id) else {
            return false;
        };
        let tx = (target.min_x + target.max_x) * 0.5;
        let dx = tx - self.pos_x;
        let dy = target.y - self.pos_y;
        let flight_t = 0.52f32;
        let gravity = 1150.0f32;
        self.vx = dx / flight_t;
        self.vy = (dy - 0.5 * gravity * flight_t * flight_t) / flight_t;
        // Pastikan selalu ada lengkungan naik agar terlihat seperti lompatan anggun.
        if self.vy > -220.0 {
            self.vy = -260.0;
        }
        self.facing_left = dx < -2.0;
        self.current_ledge_id = target.id;
        self.mood = PetMood::Hopping;
        self.squash = -0.18;
        self.nap_until_unix = 0;
        self.last_frame = Instant::now();
        true
    }

    /// Sinkronkan mood dasar dari ritme circadian, Launara Music, dan Calm Mode.
    pub fn sync_base_mood(&mut self, music_playing: bool, local_hour: u8) {
        if self.dragging {
            self.mood = PetMood::Dragging;
            return;
        }
        if matches!(self.mood, PetMood::Falling | PetMood::Hopping) {
            return;
        }
        if self.bubble.as_ref().is_some_and(|b| b.urgent) {
            self.mood = PetMood::Alert;
            self.vx = 0.0;
            return;
        }
        if self.calm_mode {
            self.mood = PetMood::Calm;
            self.vx = 0.0;
            return;
        }
        if music_playing {
            self.mood = PetMood::Vibing;
            self.vx = 0.0;
            return;
        }
        if circadian_is_night(local_hour) && crate::store::now_unix() >= self.night_awake_until_unix
        {
            self.mood = PetMood::Sleeping;
            self.vx = 0.0;
            return;
        }
        // Kembalikan Calm, Vibing, Alert, atau Sleeping (bukan nap siang) ke Idle saat kondisi berakhir.
        if matches!(self.mood, PetMood::Calm | PetMood::Vibing | PetMood::Alert)
            || (self.mood == PetMood::Sleeping && self.nap_until_unix == 0)
            || (self.mood == PetMood::Walking && self.menu_open)
        {
            self.mood = PetMood::Idle;
            self.vx = 0.0;
        }
    }

    /// Timer 60 FPS HANYA aktif saat benar-benar bergerak/beranimasi/menu terbuka; 0% CPU saat `Idle` diam!
    pub fn needs_anim_timer(&self, reduced_motion: bool) -> bool {
        if !self.enabled || self.dnd_hidden {
            return false;
        }
        // Saat menu radial terbuka, pantau klik luar agar langsung menutup saat klik di mana saja.
        if self.menu_open {
            return true;
        }
        let target_anim = if self.menu_open { 1.0 } else { 0.0 };
        if (self.menu_anim - target_anim).abs() > 0.015 {
            return true;
        }
        let target_peek = if self.edge_peek != 0 && !self.hover_pet && !self.menu_open {
            1.0
        } else {
            0.0
        };
        if (self.peek_slide - target_peek).abs() > 0.015 {
            return true;
        }
        if self.dragging {
            return false;
        }
        if !self.particles.is_empty() || self.squash.abs() > 0.008 || self.tilt_deg.abs() > 0.15 {
            return true;
        }
        if matches!(self.mood, PetMood::Falling | PetMood::Hopping) {
            return true;
        }
        if reduced_motion || self.calm_mode {
            return false;
        }
        // Sera (skin 3) melayang & mengepakkan sayap halus saat Idle (mati total di Calm Mode / Edge-Peek).
        if self.data.skin == 3 && self.mood == PetMood::Idle && self.edge_peek == 0 {
            return true;
        }
        matches!(
            self.mood,
            PetMood::Walking | PetMood::Vibing | PetMood::Alert
        )
    }

    pub fn record_clipboard(
        &mut self,
        text: &str,
        now_unix: u64,
        is_private: bool,
        is_burn_tab: bool,
    ) -> bool {
        if is_private || is_burn_tab {
            return false;
        }
        let trimmed = text.trim();
        if trimmed.is_empty() || trimmed.len() > 16_384 {
            return false;
        }
        if self.clipboard.first().is_some_and(|c| c.text == trimmed) {
            return false;
        }
        let was_pinned = self
            .clipboard
            .iter()
            .find(|c| c.text == trimmed)
            .is_some_and(|c| c.pinned);
        self.clipboard.retain(|c| c.text != trimmed);
        let preview = make_clip_preview(trimmed);
        self.clipboard.insert(
            0,
            ClipItem {
                text: trimmed.to_string(),
                preview,
                copied_unix: now_unix,
                pinned: was_pinned,
            },
        );
        // Pertahankan item yang di-pin saat memangkas batas 20 item.
        while self.clipboard.len() > MAX_CLIPBOARD_ITEMS {
            if let Some(pos) = self.clipboard.iter().rposition(|c| !c.pinned) {
                self.clipboard.remove(pos);
            } else {
                self.clipboard.pop();
            }
        }
        true
    }

    pub fn toggle_pin_clipboard(&mut self, idx: usize) -> bool {
        if let Some(item) = self.clipboard.get_mut(idx) {
            item.pinned = !item.pinned;
            self.sync_pinned_to_data();
            true
        } else {
            false
        }
    }

    fn sync_pinned_to_data(&mut self) {
        self.data.pinned_clips = self
            .clipboard
            .iter()
            .filter(|c| c.pinned)
            .map(|c| c.text.clone())
            .take(10)
            .collect();
        self.dirty = true;
    }

    pub fn clear_clipboard(&mut self) {
        self.clipboard.retain(|c| c.pinned);
    }

    pub fn clear_all_clipboard(&mut self) {
        self.clipboard.clear();
        if !self.data.pinned_clips.is_empty() {
            self.data.pinned_clips.clear();
            self.dirty = true;
        }
    }

    pub fn add_reminder(&mut self, title: &str, delay_secs: u64, now_unix: u64) -> Option<u64> {
        let clean = title.trim();
        if clean.is_empty() || delay_secs == 0 {
            return None;
        }
        if self.data.reminders.len() >= 32 {
            self.data.reminders.retain(|r| !r.fired);
            if self.data.reminders.len() >= 32 {
                return None;
            }
        }
        let id = self.data.next_reminder_id;
        self.data.next_reminder_id += 1;
        self.data.reminders.push(store::PetReminder {
            id,
            title: clean.chars().take(100).collect(),
            trigger_unix: now_unix.saturating_add(delay_secs),
            fired: false,
            created_unix: now_unix,
        });
        self.dirty = true;
        Some(id)
    }

    pub fn remove_reminder(&mut self, id: u64) -> bool {
        let before = self.data.reminders.len();
        self.data.reminders.retain(|r| r.id != id);
        if self.data.reminders.len() != before {
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn check_reminders(&mut self, now_unix: u64) -> Vec<String> {
        let mut fired_titles = Vec::new();
        for r in &mut self.data.reminders {
            if !r.fired && r.trigger_unix <= now_unix {
                r.fired = true;
                fired_titles.push(r.title.clone());
            }
        }
        if !fired_titles.is_empty() {
            self.data.pattern.reminders_completed = self
                .data
                .pattern
                .reminders_completed
                .saturating_add(fired_titles.len() as u32);
            self.dirty = true;
            let text = if fired_titles.len() == 1 {
                format!("⏰ {}", fired_titles[0])
            } else {
                format!("⏰ {} (+{})", fired_titles[0], fired_titles.len() - 1)
            };
            self.show_bubble(text, now_unix + 12, true);
        }
        fired_titles
    }

    pub fn show_bubble(&mut self, text: String, until_unix: u64, urgent: bool) {
        self.show_action_bubble(text, until_unix, urgent, BubbleAction::None);
    }

    pub fn show_action_bubble(
        &mut self,
        text: String,
        until_unix: u64,
        urgent: bool,
        action: BubbleAction,
    ) {
        if self.calm_mode && !urgent {
            return;
        }
        self.bubble = Some(PetBubble {
            text,
            until_unix,
            urgent,
            action,
        });
    }

    /// Penjadwal perilaku otonom & interaksi acak (dipanggil setiap ~2 detik dari timer utama).
    pub fn tick_1s(
        &mut self,
        now_unix: u64,
        music_playing: bool,
        local_hour: u8,
        ledges: &[PetLedge],
        open_tabs: usize,
        id_lang: bool,
    ) -> bool {
        let mut changed = false;
        if let Some(b) = &self.bubble {
            if now_unix >= b.until_unix {
                self.bubble = None;
                changed = true;
            }
        }
        let fired = self.check_reminders(now_unix);
        if !fired.is_empty() {
            changed = true;
        }
        // Cek Pomodoro selesai -> catat focus_sessions + pengingat mata 20-20-20!
        if self.pomodoro_end_unix > 0 && now_unix >= self.pomodoro_end_unix {
            self.pomodoro_end_unix = 0;
            self.pomodoro_total_secs = 0;
            self.data.pattern.focus_sessions = self.data.pattern.focus_sessions.saturating_add(1);
            self.dirty = true;
            self.show_bubble(
                if id_lang {
                    "🎉 Fokus selesai! Istirahat mata 20-20-20 ya.".to_string()
                } else {
                    "🎉 Focus done! Take a 20-20-20 eye break.".to_string()
                },
                now_unix + 12,
                true,
            );
            changed = true;
        }
        // Sapaan harian personal 1x/hari tanpa spam.
        let today = current_local_ymd();
        if !self.calm_mode
            && today > 0
            && self.data.pattern.last_greet_day != today
            && self.bubble.is_none()
        {
            self.data.pattern.last_greet_day = today;
            self.dirty = true;
            let greet = if (5..11).contains(&local_hour) {
                if id_lang {
                    "Selamat pagi! Siap mulai hari?"
                } else {
                    "Good morning! Ready to start?"
                }
            } else if (11..15).contains(&local_hour) {
                if id_lang {
                    "Selamat siang~ Jangan lupa minum air."
                } else {
                    "Good afternoon~ Stay hydrated."
                }
            } else if (15..19).contains(&local_hour) {
                if id_lang {
                    "Selamat sore! Masih semangat?"
                } else {
                    "Good evening! Still going strong?"
                }
            } else {
                if id_lang {
                    "Malam yang tenang~ Jangan begadang ya."
                } else {
                    "Quiet night~ Don't stay up too late."
                }
            };
            self.show_bubble(greet.to_string(), now_unix + 6, false);
            changed = true;
        }
        if self.happy_until.is_some_and(|t| Instant::now() >= t) {
            self.happy_until = None;
            changed = true;
        }
        if self.typing_until.is_some_and(|t| Instant::now() >= t) {
            self.typing_until = None;
            changed = true;
        }
        // Pergantian pose idle santai <-> main konsol genggam tiap ~16 detik (aman untuk timer 2s ganjil/genap).
        if self.mood == PetMood::Idle
            && !self.calm_mode
            && self.edge_peek == 0
            && !self.menu_open
            && (now_unix % 16) < 2
        {
            self.idle_alt_pose = !self.idle_alt_pose;
            changed = true;
        }
        let sleeping_night =
            circadian_is_night(local_hour) && now_unix >= self.night_awake_until_unix;
        if self.nap_until_unix > 0 && now_unix >= self.nap_until_unix {
            self.nap_until_unix = 0;
            if self.mood == PetMood::Sleeping && !sleeping_night {
                self.mood = PetMood::Idle;
                self.squash = -0.10;
                changed = true;
            }
        }

        // Perilaku acak TENANG & tidak mengganggu (interval 25-60 detik, berhenti saat Edge-Peek).
        if !self.calm_mode
            && self.edge_peek == 0
            && !self.menu_open
            && !self.dragging
            && !music_playing
            && !sleeping_night
            && self.nap_until_unix == 0
            && !matches!(
                self.mood,
                PetMood::Falling | PetMood::Hopping | PetMood::Walking | PetMood::Alert
            )
            && now_unix >= self.next_action_unix
        {
            let delay = 25 + (self.next_rand() % 36);
            self.next_action_unix = now_unix + delay;
            let roll = self.next_rand() % 100;
            if roll < 52 {
                // 52%: Jalan mulus menyusuri pijakan saat ini.
                if let Some(ledge) = ledges
                    .iter()
                    .find(|l| l.id == self.current_ledge_id)
                    .or_else(|| ledges.first())
                {
                    let span = (ledge.max_x - ledge.min_x).max(0.0);
                    if span > 40.0 {
                        let pick = ledge.min_x + self.rand_f32() * span;
                        let target = if (pick - self.pos_x).abs() < 36.0 {
                            if self.pos_x - ledge.min_x > ledge.max_x - self.pos_x {
                                ledge.min_x + 12.0
                            } else {
                                ledge.max_x - 12.0
                            }
                        } else {
                            pick
                        };
                        self.walk_target_x = target.clamp(ledge.min_x, ledge.max_x);
                        self.facing_left = self.walk_target_x < self.pos_x;
                        self.mood = PetMood::Walking;
                        self.last_frame = Instant::now();
                        changed = true;
                    }
                }
            } else if roll < 70 && ledges.len() > 1 {
                // 18%: Lompat anggun pindah pijakan (mis. ke garis pembatas Spaces atau kembali ke lantai bawah!).
                let others: Vec<u8> = ledges
                    .iter()
                    .map(|l| l.id)
                    .filter(|&id| id != self.current_ledge_id)
                    .collect();
                if !others.is_empty() {
                    let chosen = others[(self.next_rand() as usize) % others.len()];
                    if self.hop_to_ledge(chosen, ledges) {
                        self.spawn_particle('✦', 0.0, -24.0);
                        changed = true;
                    }
                }
            } else if roll < 82 {
                // 12%: Lompat kecil ceria di tempat.
                self.vx = 0.0;
                self.vy = -210.0;
                self.mood = PetMood::Hopping;
                self.squash = -0.16;
                self.spawn_particle('✦', 8.0, -34.0);
                self.last_frame = Instant::now();
                changed = true;
            } else if roll < 92 {
                // 10%: Duduk santai / tidur sebentar (8-14 detik).
                self.nap_until_unix = now_unix + 8 + (self.next_rand() % 7);
                self.mood = PetMood::Sleeping;
                self.vx = 0.0;
                self.spawn_particle('z', 14.0, -36.0);
                changed = true;
            } else if now_unix.saturating_sub(self.last_whisper_unix) >= 35 {
                // 8%: Bisikan/interaksi kontekstual ringan.
                self.last_whisper_unix = now_unix;
                let msg = random_whisper(self.next_rand(), open_tabs, local_hour, id_lang);
                self.show_bubble(msg.to_string(), now_unix + 5, false);
                changed = true;
            }
        }

        let prev_mood = self.mood;
        self.sync_base_mood(music_playing, local_hour);
        if self.mood != prev_mood {
            changed = true;
        }
        changed
    }

    /// Langkah fisika & animasi halus 60 FPS berbasis `dt` nyata.
    pub fn step_anim(
        &mut self,
        reduced_motion: bool,
        client_w: f32,
        client_h: f32,
        ledges: &[PetLedge],
    ) {
        let now = Instant::now();
        let dt = now
            .duration_since(self.last_frame)
            .as_secs_f32()
            .clamp(0.004, 0.05);
        self.last_frame = now;

        // 1. Animasi bukaan/tutupan Radial Frosted-Glass Arc Menu.
        let target_anim = if self.menu_open { 1.0 } else { 0.0 };
        if reduced_motion {
            self.menu_anim = target_anim;
        } else if (self.menu_anim - target_anim).abs() > 0.005 {
            let k = 1.0 - (-18.0 * dt).exp();
            self.menu_anim += (target_anim - self.menu_anim) * k;
            if (self.menu_anim - target_anim).abs() <= 0.015 {
                self.menu_anim = target_anim;
            }
        }

        // 1b. Animasi geser halus kepala mengintip Edge-Peek (`0.0` keluar <-> `1.0` mengintip dari tepi).
        let target_peek = if self.edge_peek != 0 && !self.hover_pet && !self.menu_open {
            1.0
        } else {
            0.0
        };
        if reduced_motion {
            self.peek_slide = target_peek;
        } else if (self.peek_slide - target_peek).abs() > 0.005 {
            let k = 1.0 - (-14.0 * dt).exp();
            self.peek_slide += (target_peek - self.peek_slide) * k;
            if (self.peek_slide - target_peek).abs() <= 0.015 {
                self.peek_slide = target_peek;
            }
        }

        // 2. Pulihkan squash-and-stretch & kemiringan tubuh secara elastis.
        let decay = (-12.0 * dt).exp();
        self.squash *= decay;
        if self.squash.abs() < 0.005 {
            self.squash = 0.0;
        }
        if !self.dragging {
            let target_tilt = if self.edge_peek != 0 && self.peek_slide > 0.05 {
                0.0
            } else if self.mood == PetMood::Walking {
                if self.facing_left {
                    -2.8
                } else {
                    2.8
                }
            } else if self.mood == PetMood::Vibing {
                (self.anim_phase).sin() * 1.4
            } else {
                0.0
            };
            self.tilt_deg += (target_tilt - self.tilt_deg) * (1.0 - (-10.0 * dt).exp());
            if target_tilt == 0.0 && self.tilt_deg.abs() < 0.1 {
                self.tilt_deg = 0.0;
            }
        }

        // 3. Fase napas & gerakan halus (walk sinkron jarak tempuh; musik joget kecil ritmis!).
        self.breath_phase = (self.breath_phase + dt * 2.4) % (PI * 2.0);
        if self.mood == PetMood::Walking {
            // Kai (skin 2) siklus kayuh skateboard lebih panjang agar meluncur tenang sebelum kayuh lagi.
            let stride = if self.data.skin == 2 { 0.042 } else { 0.095 };
            self.anim_phase = (self.anim_phase + self.vx.abs() * dt * stride) % (PI * 2.0);
        } else if self.mood == PetMood::Idle
            && self.data.skin == 3
            && !self.calm_mode
            && self.edge_peek == 0
        {
            self.anim_phase = (self.anim_phase + dt * 3.1) % (PI * 2.0);
        } else if self.mood == PetMood::Vibing {
            self.anim_phase = (self.anim_phase + dt * 3.2) % (PI * 2.0);
            // Pancarkan partikel not musik tenang (`♪`, `♫`, `♩`) tiap ~0.95 detik!
            self.music_emit_accum += dt;
            if self.music_emit_accum >= 0.95 {
                self.music_emit_accum = 0.0;
                self.music_note_tick = self.music_note_tick.wrapping_add(1);
                let notes = ['♪', '♫', '♩'];
                let ch = notes[(self.music_note_tick as usize) % notes.len()];
                let side = if (self.music_note_tick & 1) == 0 {
                    -1.0f32
                } else {
                    1.0f32
                };
                let spread = 24.0 + (self.music_note_tick % 3) as f32 * 7.0;
                self.spawn_particle(
                    ch,
                    side * spread,
                    -36.0 - (self.music_note_tick % 2) as f32 * 8.0,
                );
            }
        } else if self.mood == PetMood::Alert {
            self.anim_phase = (self.anim_phase + dt * 8.0) % (PI * 2.0);
            self.music_emit_accum = 0.0;
        } else {
            self.anim_phase = (self.anim_phase + dt * 5.2) % (PI * 2.0);
            self.music_emit_accum = 0.0;
        }

        // 4. Update partikel melayang (`♥`, `♪`, `✦`, `z`).
        for p in &mut self.particles {
            p.life += dt;
            p.oy += p.vy * dt;
            p.ox += (p.life * 4.0).sin() * 6.0 * dt;
        }
        self.particles.retain(|p| p.life < p.max_life);

        // 5. Fisika jalan mulus / lompat / jatuh ke pijakan UI.
        match self.mood {
            PetMood::Walking => {
                if let Some(ledge) = ledges
                    .iter()
                    .find(|l| l.id == self.current_ledge_id)
                    .or_else(|| ledges.first())
                {
                    let target_x = self.walk_target_x.clamp(ledge.min_x, ledge.max_x);
                    let diff = target_x - self.pos_x;
                    if diff.abs() <= 3.0 {
                        self.pos_x = target_x;
                        self.pos_y = ledge.y;
                        self.vx = 0.0;
                        self.mood = PetMood::Idle;
                        self.sync_rel_dock(client_w, client_h);
                    } else {
                        let desired_speed = (diff.abs() * 2.2).clamp(24.0, 66.0) * diff.signum();
                        self.vx += (desired_speed - self.vx) * (1.0 - (-9.0 * dt).exp());
                        self.pos_x = (self.pos_x + self.vx * dt).clamp(ledge.min_x, ledge.max_x);
                        self.pos_y = ledge.y;
                        self.facing_left = self.vx < -0.5;
                    }
                } else {
                    self.mood = PetMood::Idle;
                }
            }
            PetMood::Hopping | PetMood::Falling => {
                let prev_y = self.pos_y;
                self.vy += 1150.0 * dt;
                self.pos_x += self.vx * dt;
                // Pantulan lembut di dinding kiri/kanan jendela saat dilempar!
                let min_wall = 28.0;
                let max_wall = (client_w - 28.0).max(28.0);
                if self.pos_x < min_wall {
                    self.pos_x = min_wall;
                    self.vx = self.vx.abs() * 0.52;
                    self.facing_left = false;
                    self.squash = 0.14;
                } else if self.pos_x > max_wall {
                    self.pos_x = max_wall;
                    self.vx = -self.vx.abs() * 0.52;
                    self.facing_left = true;
                    self.squash = 0.14;
                }
                self.pos_y += self.vy * dt;

                // Deteksi mendarat di pijakan saat sedang turun (`vy > 0`).
                if self.vy > 0.0 {
                    let mut landed: Option<PetLedge> = None;
                    for l in ledges {
                        if self.pos_x >= l.min_x - 8.0
                            && self.pos_x <= l.max_x + 8.0
                            && prev_y <= l.y + 8.0
                            && self.pos_y >= l.y
                            && landed.is_none_or(|cur| l.y < cur.y)
                        {
                            landed = Some(*l);
                        }
                    }
                    // Pengaman lantai bawah mutlak.
                    if landed.is_none() && self.pos_y >= client_h - 4.0 {
                        landed = ledges.first().copied();
                    }
                    if let Some(l) = landed {
                        self.current_ledge_id = l.id;
                        self.pos_x = self.pos_x.clamp(l.min_x, l.max_x);
                        self.pos_y = l.y;
                        self.vx = 0.0;
                        self.vy = 0.0;
                        self.squash = 0.20;
                        self.mood = PetMood::Idle;
                        self.sync_rel_dock(client_w, client_h);
                        // Hanya tulis pet.dat bila pengguna yang menjatuhkan/memindahkannya (hindari write-amplification SSD).
                        if self.user_dropped {
                            self.dirty = true;
                            self.user_dropped = false;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn sync_rel_dock(&mut self, client_w: f32, client_h: f32) {
        if client_w > 100.0 && client_h > 100.0 {
            self.data.dock_rel_x = (self.pos_x / client_w).clamp(0.05, 0.95);
            self.data.dock_rel_y = (self.pos_y / client_h).clamp(0.12, 0.995);
        }
    }
}

fn find_nearest_ledge(x: f32, y: f32, ledges: &[PetLedge]) -> Option<PetLedge> {
    ledges
        .iter()
        .filter(|l| x >= l.min_x - 16.0 && x <= l.max_x + 16.0)
        .min_by(|a, b| {
            (a.y - y)
                .abs()
                .partial_cmp(&(b.y - y).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .copied()
}

fn find_landing_ledge(x: f32, y: f32, ledges: &[PetLedge]) -> Option<PetLedge> {
    ledges
        .iter()
        .filter(|l| x >= l.min_x - 12.0 && x <= l.max_x + 12.0 && l.y >= y - 12.0)
        .min_by(|a, b| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal))
        .copied()
}

fn random_whisper(seed: u64, open_tabs: usize, local_hour: u8, id_lang: bool) -> &'static str {
    if open_tabs >= 12 {
        return if id_lang {
            "Tab-mu ramai sekali hari ini~"
        } else {
            "So many tabs open today~"
        };
    }
    if (6..11).contains(&local_hour) && seed.is_multiple_of(4) {
        return if id_lang {
            "Selamat pagi. Mau mulai dari mana?"
        } else {
            "Good morning. Where shall we start?"
        };
    }
    let pool_id = [
        "Aku jaga sudut ini.",
        "Jangan lupa istirahatkan mata.",
        "Klik aku kalau butuh pengingat.",
        "Scroll di tubuhku untuk ubah ukuran~",
        "Sunyi sekali di sini...",
        "Seret aku ke garis Spaces kalau mau!",
    ];
    let pool_en = [
        "I'll guard this corner.",
        "Remember to rest your eyes.",
        "Click me if you need a timer.",
        "Scroll over me to resize~",
        "So quiet in here...",
        "Drag me onto the Spaces line!",
    ];
    let idx = (seed as usize) % pool_id.len();
    if id_lang {
        pool_id[idx]
    } else {
        pool_en[idx]
    }
}

pub fn make_clip_preview(text: &str) -> String {
    let collapsed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out: String = collapsed.chars().take(72).collect();
    if collapsed.chars().count() > 72 {
        out.push('…');
    }
    out
}

pub fn circadian_is_night(local_hour: u8) -> bool {
    !(6..22).contains(&local_hour)
}

pub fn current_local_hour() -> u8 {
    current_local_time_parts().3
}

pub fn current_local_ymd() -> u32 {
    let (y, m, d, _) = current_local_time_parts();
    (y as u32) * 10000 + (m as u32) * 100 + (d as u32)
}

fn current_local_time_parts() -> (u16, u16, u16, u8) {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
    }
    let mut st = SystemTime {
        year: 2026,
        month: 1,
        day_of_week: 0,
        day: 1,
        hour: 12,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe {
        GetLocalTime(&mut st);
    }
    (st.year, st.month, st.day, (st.hour as u8).min(23))
}

/// Hit-test segmen Radial Frosted-Glass Arc Menu (0..6) dalam koordinat DIP lokal jendela Pet.
pub fn hit_test_radial(lx: f32, ly: f32, m: PetMetrics, edge_peek: i8) -> Option<usize> {
    let dx = lx - m.center_x;
    let dy = ly - m.arc_y;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < m.radial_inner - 4.0 || dist > m.radial_outer + 4.0 {
        return None;
    }
    let (start_deg, span_deg) = radial_arc_span(edge_peek);
    let mut deg = dy.atan2(dx).to_degrees();
    while deg < start_deg {
        deg += 360.0;
    }
    while deg >= start_deg + 360.0 {
        deg -= 360.0;
    }
    let rel = deg - start_deg;
    if !(0.0..=span_deg).contains(&rel) {
        return None;
    }
    let seg = ((rel / span_deg) * (RADIAL_COUNT as f32)).floor() as isize;
    if (0..RADIAL_COUNT as isize).contains(&seg) {
        Some(seg as usize)
    } else {
        Some(RADIAL_COUNT - 1)
    }
}

/// Offset horizontal halus saat mengintip di tepi layar (DIP lokal).
pub fn peek_offset_x(edge_peek: i8, peek_slide: f32, m: PetMetrics) -> f32 {
    (edge_peek as f32) * (m.sprite_size * 0.02) * peek_slide
}

/// Posisi kotak gelembung notifikasi `(left, top, right, bottom)` yang bergeser ke dalam
/// saat Pet berada di tepi kanan/kiri agar teks tidak terpotong di pinggir layar.
pub fn bubble_rect_dip(m: PetMetrics, edge_peek: i8, dock_rel_x: f32) -> (f32, f32, f32, f32) {
    let box_w = 216.0f32.min((m.win_w - 16.0).max(120.0));
    let box_h = 46.0;
    let top = (m.feet_y - m.sprite_size - box_h - 14.0).max(8.0);
    let raw_left = if edge_peek > 0 || dock_rel_x > 0.78 {
        m.center_x - box_w * 0.80
    } else if edge_peek < 0 || dock_rel_x < 0.22 {
        m.center_x - box_w * 0.20
    } else {
        m.center_x - box_w * 0.5
    };
    let max_left = (m.win_w - box_w - 8.0).max(8.0);
    let left = raw_left.clamp(8.0, max_left);
    (left, top, left + box_w, top + box_h)
}

/// Hit-test gelembung notifikasi Pet dalam koordinat DIP lokal jendela Pet.
pub fn hit_test_bubble(lx: f32, ly: f32, m: PetMetrics, edge_peek: i8, dock_rel_x: f32) -> bool {
    let (l, t, r, b) = bubble_rect_dip(m, edge_peek, dock_rel_x);
    lx >= l && lx <= r && ly >= t && ly <= b
}

/// Hit-test badan Pet dalam koordinat DIP lokal jendela Pet (mengikuti geseran Edge-Peek).
pub fn hit_test_pet_body(lx: f32, ly: f32, m: PetMetrics, edge_peek: i8, peek_slide: f32) -> bool {
    let cx = m.center_x + peek_offset_x(edge_peek, peek_slide, m);
    let dx = lx - cx;
    let dy = ly - m.center_y;
    dx.abs() <= m.body_r * 0.85 && dy.abs() <= m.body_r * 1.15
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_peek_hit_test_and_bubble_clamp_stay_aligned() {
        let m = pet_metrics(1.30);
        let ox = peek_offset_x(1, 1.0, m);
        assert!(ox > 1.0);
        assert!(hit_test_pet_body(m.center_x + ox, m.center_y, m, 1, 1.0));
        let (l_r, _, r_r, _) = bubble_rect_dip(m, 1, 0.95);
        let (l_l, _, r_l, _) = bubble_rect_dip(m, -1, 0.05);
        assert!(l_r >= 8.0 && r_r <= m.win_w - 8.0);
        assert!(l_l >= 8.0 && r_l <= m.win_w - 8.0);
        let m_wide = pet_metrics(1.80);
        let (l_wr, _, _, _) = bubble_rect_dip(m_wide, 1, 0.95);
        let (l_wl, _, _, _) = bubble_rect_dip(m_wide, -1, 0.05);
        assert!(l_wr <= l_wl);
    }

    #[test]
    fn radial_hit_test_covers_all_six_wedges() {
        let m = pet_metrics(1.30);
        let mid_r = (m.radial_inner + m.radial_outer) * 0.5;
        for edge in [0i8, 1, -1] {
            let (start_deg, span_deg) = radial_arc_span(edge);
            let step = span_deg / RADIAL_COUNT as f32;
            for i in 0..RADIAL_COUNT {
                let deg = start_deg + (i as f32 + 0.5) * step;
                let rad = deg.to_radians();
                let lx = m.center_x + rad.cos() * mid_r;
                let ly = m.arc_y + rad.sin() * mid_r;
                assert_eq!(
                    hit_test_radial(lx, ly, m, edge),
                    Some(i),
                    "edge {edge} wedge {i} at {deg} deg"
                );
            }
            assert_eq!(hit_test_radial(m.center_x, m.arc_y, m, edge), None);
        }
    }

    #[test]
    fn clipboard_blocked_in_private_and_burn_tab() {
        let mut pet = PetState::new(true, false, store::PetData::default());
        assert!(!pet.record_clipboard("rahasia-private", 100, true, false));
        assert!(!pet.record_clipboard("rahasia-burn", 101, false, true));
        assert!(pet.clipboard.is_empty());

        assert!(pet.record_clipboard("normal-text", 102, false, false));
        assert_eq!(pet.clipboard.len(), 1);
        assert_eq!(pet.clipboard[0].text, "normal-text");
        assert!(!pet.record_clipboard("normal-text", 103, false, false));
        assert_eq!(pet.clipboard.len(), 1);
    }

    #[test]
    fn calm_and_reduced_motion_disable_idle_timer() {
        let mut pet = PetState::new(true, true, store::PetData::default());
        pet.sync_base_mood(false, 14);
        assert_eq!(pet.mood, PetMood::Calm);
        assert!(!pet.needs_anim_timer(false));

        pet.calm_mode = false;
        pet.sync_base_mood(false, 14);
        assert!(!pet.needs_anim_timer(true));
    }

    #[test]
    fn circadian_night_puts_pet_to_sleep() {
        let mut pet = PetState::new(true, false, store::PetData::default());
        pet.sync_base_mood(false, 23);
        assert_eq!(pet.mood, PetMood::Sleeping);
        pet.sync_base_mood(false, 10);
        assert_eq!(pet.mood, PetMood::Idle);
    }

    #[test]
    fn reminder_fires_and_sets_urgent_bubble() {
        let mut pet = PetState::new(true, true, store::PetData::default());
        let id = pet.add_reminder("Minum air", 60, 1000).unwrap();
        assert_eq!(id, 1);
        assert!(pet.check_reminders(1059).is_empty());
        let fired = pet.check_reminders(1060);
        assert_eq!(fired, vec!["Minum air".to_string()]);
        assert!(pet.bubble.as_ref().is_some_and(|b| b.urgent));
    }

    #[test]
    fn drop_lands_on_spaces_divider_ledge() {
        let ledges = vec![
            PetLedge {
                id: 0,
                min_x: 260.0,
                max_x: 1200.0,
                y: 800.0,
            },
            PetLedge {
                id: 1,
                min_x: 50.0,
                max_x: 240.0,
                y: 520.0,
            },
        ];
        let mut pet = PetState::new(true, false, store::PetData::default());
        pet.pos_initialized = true;
        pet.pos_x = 140.0;
        pet.pos_y = 512.0;
        pet.release_drop(&ledges, 0.0);
        assert_eq!(pet.current_ledge_id, 1);
        assert!((pet.pos_y - 520.0).abs() < 0.01);
    }

    #[test]
    fn sync_base_mood_resets_calm_vibing_alert_to_idle() {
        let mut pet = PetState::new(true, true, store::PetData::default());
        assert_eq!(pet.mood, PetMood::Calm);
        pet.calm_mode = false;
        pet.sync_base_mood(false, 14);
        assert_eq!(pet.mood, PetMood::Idle);
        // Idle diam harus 0% CPU (tidak butuh timer 60 FPS).
        assert!(!pet.needs_anim_timer(false));

        pet.sync_base_mood(true, 14);
        assert_eq!(pet.mood, PetMood::Vibing);
        pet.sync_base_mood(false, 14);
        assert_eq!(pet.mood, PetMood::Idle);
    }

    #[test]
    fn smart_clip_detects_url_hex_and_math() {
        assert_eq!(
            detect_smart_clip("https://github.com/Lau-Studio/Launara"),
            SmartClipKind::Url("https://github.com/Lau-Studio/Launara".to_string())
        );
        assert_eq!(
            detect_smart_clip("#4cc9f0"),
            SmartClipKind::HexColor("#4CC9F0".to_string())
        );
        assert_eq!(
            detect_smart_clip("145000 * 0.11"),
            SmartClipKind::MathResult("15950".to_string())
        );
        assert_eq!(detect_smart_clip("hello world"), SmartClipKind::Plain);
    }
}
