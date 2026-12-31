//! Persistensi lokal Launara Pet (`pet.dat`).
//! Format teks key=value polos (tanpa serde, zero telemetry).
//! Tidak pernah dibaca/ditulis dalam mode InPrivate.

use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PetReminder {
    pub id: u64,
    pub title: String,
    pub trigger_unix: u64,
    pub fired: bool,
    pub created_unix: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PetPattern {
    pub focus_sessions: u32,
    pub reminders_completed: u32,
    pub last_greet_day: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PetData {
    /// Posisi relatif Pet terhadap jendela utama (0.04..=0.96).
    pub dock_rel_x: f32,
    pub dock_rel_y: f32,
    /// Skala ukuran Pet (0.70..=2.00, bawaan 1.30).
    pub pet_scale: f32,
    /// Karakter Pet aktif: 0 = Chibi Sora (+ Folder Skin Custom), 1 = Chibi Ren,
    /// 2 = Kai (Skater), 3 = Sera (Angel), 4 = Noel (Vampire).
    pub skin: u8,
    /// Catatan cepat lokal (Scratchpad), tidak pernah disimpan di InPrivate.
    pub note: String,
    /// Snippet papan klip yang di-pin (tetap tersimpan lintas sesi, diblokir di InPrivate).
    pub pinned_clips: Vec<String>,
    /// Daftar ID Ruang yang memarkir Pet di Edge-Peek.
    pub peek_spaces: Vec<usize>,
    pub next_reminder_id: u64,
    pub reminders: Vec<PetReminder>,
    pub pattern: PetPattern,
}

impl Default for PetData {
    fn default() -> Self {
        Self {
            dock_rel_x: 0.88,
            dock_rel_y: 0.99,
            pet_scale: 1.30,
            skin: 0,
            note: String::new(),
            pinned_clips: Vec::new(),
            peek_spaces: Vec::new(),
            next_reminder_id: 1,
            reminders: Vec::new(),
            pattern: PetPattern::default(),
        }
    }
}

fn sanitize_field(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\n' | '\r' | '\t' | '|' => ' ',
            _ => c,
        })
        .collect::<String>()
        .trim()
        .chars()
        .take(120)
        .collect()
}

fn escape_multiline(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for ch in s.chars().filter(|&c| c != '\r').take(max_chars) {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out
}

fn unescape_multiline(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if out.chars().count() >= max_chars {
            break;
        }
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn parse_pet_data(content: &str) -> PetData {
    let mut data = PetData::default();
    let mut max_id = 0u64;
    for line in content.lines() {
        let line_no_cr = line.strip_suffix('\r').unwrap_or(line);
        let trimmed = line_no_cr.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k_raw, v_raw)) = line_no_cr.split_once('=') else {
            continue;
        };
        let k = k_raw.trim();
        let v = v_raw.trim();
        match k {
            "dock_x" => {
                if let Ok(n) = v.parse::<f32>() {
                    if n.is_finite() {
                        data.dock_rel_x = n.clamp(0.05, 0.95);
                    }
                }
            }
            "dock_y" => {
                if let Ok(n) = v.parse::<f32>() {
                    if n.is_finite() {
                        data.dock_rel_y = n.clamp(0.12, 0.995);
                    }
                }
            }
            "scale" => {
                if let Ok(n) = v.parse::<f32>() {
                    if n.is_finite() {
                        data.pet_scale = n.clamp(0.70, 2.00);
                    }
                }
            }
            "skin" => {
                if let Ok(n) = v.parse::<u8>() {
                    data.skin = n.min(4);
                }
            }
            "note" => {
                data.note = unescape_multiline(v_raw, 800);
            }
            "pin_clip" => {
                let s = unescape_multiline(v_raw, 500);
                if !s.is_empty() && data.pinned_clips.len() < 10 && !data.pinned_clips.contains(&s)
                {
                    data.pinned_clips.push(s);
                }
            }
            "peek_spaces" => {
                data.peek_spaces = v
                    .split(',')
                    .filter_map(|p| p.trim().parse::<usize>().ok())
                    .take(16)
                    .collect();
            }
            "next_id" => {
                if let Ok(n) = v.parse::<u64>() {
                    data.next_reminder_id = n.max(1);
                }
            }
            "focus_sessions" => {
                if let Ok(n) = v.parse::<u32>() {
                    data.pattern.focus_sessions = n;
                }
            }
            "reminders_done" => {
                if let Ok(n) = v.parse::<u32>() {
                    data.pattern.reminders_completed = n;
                }
            }
            "last_greet_day" => {
                if let Ok(n) = v.parse::<u32>() {
                    data.pattern.last_greet_day = n;
                }
            }
            "reminder" => {
                let parts: Vec<&str> = v.splitn(5, '|').collect();
                if parts.len() == 5 {
                    if let (Ok(id), Ok(trigger_unix), Ok(fired), Ok(created_unix)) = (
                        parts[0].parse::<u64>(),
                        parts[1].parse::<u64>(),
                        parts[2].parse::<u8>(),
                        parts[3].parse::<u64>(),
                    ) {
                        let title = sanitize_field(parts[4]);
                        if !title.is_empty() && data.reminders.len() < 32 {
                            max_id = max_id.max(id);
                            data.reminders.push(PetReminder {
                                id,
                                title,
                                trigger_unix,
                                fired: fired != 0,
                                created_unix,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if data.next_reminder_id <= max_id {
        data.next_reminder_id = max_id + 1;
    }
    data
}

pub fn render_pet_data(data: &PetData) -> String {
    let mut out = String::with_capacity(512);
    out.push_str("# Launara Pet local state (zero telemetry)\n");
    let escaped_note = escape_multiline(&data.note, 800);
    let peek_str = data
        .peek_spaces
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    out.push_str(&format!(
        "dock_x={:.4}\ndock_y={:.4}\nscale={:.2}\nskin={}\nnote={}\npeek_spaces={}\nnext_id={}\nfocus_sessions={}\nreminders_done={}\nlast_greet_day={}\n",
        data.dock_rel_x.clamp(0.05, 0.95),
        data.dock_rel_y.clamp(0.12, 0.995),
        data.pet_scale.clamp(0.70, 2.00),
        data.skin.min(4),
        escaped_note,
        peek_str,
        data.next_reminder_id,
        data.pattern.focus_sessions,
        data.pattern.reminders_completed,
        data.pattern.last_greet_day,
    ));
    for pc in data.pinned_clips.iter().take(10) {
        let esc_pc = escape_multiline(pc, 500);
        if !esc_pc.is_empty() {
            out.push_str(&format!("pin_clip={esc_pc}\n"));
        }
    }
    for r in &data.reminders {
        let title = sanitize_field(&r.title);
        if title.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "reminder={}|{}|{}|{}|{}\n",
            r.id,
            r.trigger_unix,
            if r.fired { 1 } else { 0 },
            r.created_unix,
            title
        ));
    }
    out
}

pub fn load_pet_data(data_dir: &Path) -> PetData {
    let path = data_dir.join("pet.dat");
    match std::fs::read_to_string(&path) {
        Ok(text) => parse_pet_data(&text),
        Err(_) => PetData::default(),
    }
}

pub fn save_pet_data(data_dir: &Path, data: &PetData) -> bool {
    let path = data_dir.join("pet.dat");
    let tmp = data_dir.join("pet.dat.tmp");
    let body = render_pet_data(data);
    if std::fs::write(&tmp, body.as_bytes()).is_err() {
        return false;
    }
    if std::fs::rename(&tmp, &path).is_err() {
        let _ = std::fs::copy(&tmp, &path);
        let _ = std::fs::remove_file(&tmp);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pet_data_roundtrip() {
        let mut d = PetData {
            dock_rel_x: 0.25,
            dock_rel_y: 0.72,
            ..Default::default()
        };
        d.pattern.focus_sessions = 4;
        d.pattern.reminders_completed = 9;
        d.pattern.last_greet_day = 20261231;
        d.reminders.push(PetReminder {
            id: 3,
            title: "Istirahat mata | minum air".to_string(),
            trigger_unix: 1_800_000_000,
            fired: false,
            created_unix: 1_799_999_100,
        });
        d.next_reminder_id = 4;

        let text = render_pet_data(&d);
        let parsed = parse_pet_data(&text);
        assert!((parsed.dock_rel_x - 0.25).abs() < 0.001);
        assert!((parsed.dock_rel_y - 0.72).abs() < 0.001);
        assert_eq!(parsed.pattern.focus_sessions, 4);
        assert_eq!(parsed.pattern.reminders_completed, 9);
        assert_eq!(parsed.reminders.len(), 1);
        assert_eq!(parsed.reminders[0].title, "Istirahat mata   minum air");
        assert_eq!(parsed.next_reminder_id, 4);
    }

    #[test]
    fn pet_data_clamps_invalid_dock() {
        let parsed = parse_pet_data("dock_x=99.0\ndock_y=-5.0\ndock_x=NaN\n");
        assert!((parsed.dock_rel_x - 0.95).abs() < 0.001);
        assert!((parsed.dock_rel_y - 0.12).abs() < 0.001);
    }
}
