//! Logika murni Fase 2: Kapsul Bukti (F3), Buku Klaim (F4),
//! Pantau Ubah (F5), Izin Terlihat (F6).
//!
//! Seluruh modul ini std saja, tanpa Win32/WebView2, sehingga
//! teruji di platform mana pun dengan `rustc --test src/bukti.rs`.
//! Catatan persistennya hidup di store.rs (record data.txt).

/// Satu Kapsul Bukti: cuplikan halaman yang tidak berubah setelah
/// dibuat. `quote` kosong berarti kapsul halaman (hanya judul+URL),
/// dinyatakan apa adanya di panel, bukan kutipan karangan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kapsul {
    pub id: usize,
    pub ruang: usize,
    /// Id tab asal (tautan Jejak Tab); 0 bila tab asal tidak dikenal.
    pub tab_id: usize,
    pub quote: String,
    pub url: String,
    pub title: String,
    pub unix: u64,
    // --- Fase 3: Kapsul AI (F10) ---
    /// true = kapsul hasil AI: prompt + hasil tempelan pengguna +
    /// sumber halaman. Hasilnya ditempel/ditulis pengguna sendiri,
    /// bukan tangkapan otomatis dari layanan AI.
    pub ai: bool,
    /// Judul prompt yang dipakai (boleh kosong).
    pub prompt_title: String,
    /// Isi prompt yang dipakai (boleh kosong).
    pub prompt_text: String,
    /// Hasil AI tempelan pengguna (kosong untuk kapsul bukti biasa).
    pub result: String,
}

/// Satu klaim pengguna yang terikat ke kapsul bukti.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Klaim {
    pub id: usize,
    pub ruang: usize,
    pub text: String,
    pub kapsul_ids: Vec<usize>,
}

/// Status bukti klaim. Ini hitungan sumber, bukan penilaian
/// kebenaran: Launara tidak tahu klaimnya benar atau tidak.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimStatus {
    BelumAda,
    Lemah,
    Cukup,
}

impl ClaimStatus {
    pub fn label(self, en: bool) -> &'static str {
        match (self, en) {
            (ClaimStatus::BelumAda, false) => "Belum ada bukti",
            (ClaimStatus::BelumAda, true) => "No evidence yet",
            (ClaimStatus::Lemah, false) => "Lemah",
            (ClaimStatus::Lemah, true) => "Weak",
            (ClaimStatus::Cukup, false) => "Bukti cukup",
            (ClaimStatus::Cukup, true) => "Enough evidence",
        }
    }
}

/// Domain dari URL untuk hitungan keragaman sumber: host huruf
/// kecil tanpa "www." dan tanpa port. None bila URL tidak punya host.
pub fn domain_of(url: &str) -> Option<String> {
    let rest = url.split("://").nth(1)?;
    let host = rest
        .split(['/', '?', '#'])
        .next()?
        .rsplit('@')
        .next()?
        .split(':')
        .next()?
        .trim()
        .to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    if host.is_empty() || !host.contains('.') && host != "localhost" {
        None
    } else {
        Some(host.to_string())
    }
}

/// Status bukti: 0 kapsul = belum ada; 1 kapsul atau semua dari
/// domain yang sama = lemah; 2+ kapsul dari domain berbeda = cukup.
/// Kapsul tertaut yang sudah dihapus tidak dihitung.
pub fn claim_status(klaim: &Klaim, kapsuls: &[Kapsul]) -> ClaimStatus {
    let mut domains: Vec<String> = Vec::new();
    let mut count = 0usize;
    for id in &klaim.kapsul_ids {
        if let Some(k) = kapsuls.iter().find(|k| k.id == *id) {
            count += 1;
            if let Some(d) = domain_of(&k.url) {
                if !domains.contains(&d) {
                    domains.push(d);
                }
            }
        }
    }
    if count == 0 {
        ClaimStatus::BelumAda
    } else if domains.len() >= 2 {
        ClaimStatus::Cukup
    } else {
        ClaimStatus::Lemah
    }
}

/// Tautkan/lepas kapsul pada klaim. Mengembalikan keadaan sesudahnya
/// (true = kini tertaut).
pub fn toggle_link(klaim: &mut Klaim, kapsul_id: usize) -> bool {
    if let Some(pos) = klaim.kapsul_ids.iter().position(|id| *id == kapsul_id) {
        klaim.kapsul_ids.remove(pos);
        false
    } else {
        klaim.kapsul_ids.push(kapsul_id);
        true
    }
}

/// Satu pantauan halaman (Pantau Ubah).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pantau {
    pub id: usize,
    pub ruang: usize,
    pub url: String,
    pub title: String,
    /// Sidik isi terakhir (hash teks terlihat halaman).
    pub hash: u64,
    /// Cuplikan awal isi terakhir, untuk beda sebelum/sesudah.
    pub snippet: String,
    pub created_unix: u64,
    pub last_check_unix: u64,
    /// Berubah dan belum dibaca pengguna.
    pub changed: bool,
    pub prev_snippet: String,
    pub new_snippet: String,
    pub changed_unix: u64,
}

/// Normalisasi teks halaman sebelum di-hash: rapikan whitespace
/// beruntun jadi satu spasi, potong panjangnya. Halaman yang hanya
/// berubah spasi/layout tidak dianggap berubah isinya.
pub fn normalize_text(text: &str, maks: usize) -> String {
    let mut out = String::new();
    let mut count = 0usize;
    let mut last_space = true;
    for ch in text.chars() {
        if ch.is_whitespace() {
            if !last_space {
                out.push(' ');
                count += 1;
                last_space = true;
            }
        } else {
            out.push(ch);
            count += 1;
            last_space = false;
        }
        if count >= maks {
            break;
        }
    }
    out.trim().to_string()
}

/// Hash FNV-1a 64-bit atas teks ternormalisasi. Bukan kriptografi;
/// cukup untuk sidik perubahan isi.
pub fn hash_text(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Cuplikan tampil dari teks ternormalisasi.
pub fn snippet_of(normalized: &str, maks: usize) -> String {
    normalized.chars().take(maks).collect()
}

/// Terapkan hasil cek pantau: isi baru ternormalisasi dibandingkan
/// dengan sidik lama. Mengembalikan true bila berubah (dan pantau
/// ditandai belum dibaca dengan cuplikan lama vs baru).
pub fn apply_check(p: &mut Pantau, raw_text: &str, now: u64) -> bool {
    let norm = normalize_text(raw_text, 200_000);
    let hash = hash_text(&norm);
    p.last_check_unix = now;
    if hash == p.hash {
        return false;
    }
    p.prev_snippet = p.snippet.clone();
    p.new_snippet = snippet_of(&norm, 160);
    p.snippet = p.new_snippet.clone();
    p.hash = hash;
    p.changed = true;
    p.changed_unix = now;
    true
}

/// Satu keputusan izin situs tersimpan (Izin Terlihat).
/// `kind` adalah nilai COREWEBVIEW2_PERMISSION_KIND.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Izin {
    pub domain: String,
    pub kind: i32,
    pub allow: bool,
}

/// Label jenis izin WebView2 (nilai COREWEBVIEW2_PERMISSION_KIND).
pub fn permission_label(kind: i32, en: bool) -> &'static str {
    match (kind, en) {
        (1, false) => "Mikrofon",
        (1, true) => "Microphone",
        (2, false) => "Kamera",
        (2, true) => "Camera",
        (3, false) => "Lokasi",
        (3, true) => "Location",
        (4, false) => "Notifikasi",
        (4, true) => "Notifications",
        (5, false) => "Sensor lain",
        (5, true) => "Other sensors",
        (6, false) => "Baca clipboard",
        (6, true) => "Clipboard read",
        (7, false) => "Unduhan otomatis banyak",
        (7, true) => "Multiple automatic downloads",
        (8, false) => "Baca/tulis berkas",
        (8, true) => "File read/write",
        (9, false) => "Putar otomatis media",
        (9, true) => "Media autoplay",
        (10, false) => "Font lokal",
        (10, true) => "Local fonts",
        (11, false) => "MIDI eksklusif sistem",
        (11, true) => "MIDI system exclusive",
        (12, false) => "Kelola jendela",
        (12, true) => "Window management",
        (_, false) => "Izin lain",
        (_, true) => "Other permission",
    }
}

/// Keputusan tersimpan untuk domain+jenis, bila ada. Domain cocok
/// persis atau subdomain dari domain keputusan.
pub fn permission_decision(izins: &[Izin], domain: &str, kind: i32) -> Option<bool> {
    let domain = domain.trim().to_ascii_lowercase();
    let domain = domain.strip_prefix("www.").unwrap_or(&domain);
    izins
        .iter()
        .find(|i| {
            i.kind == kind
                && (domain == i.domain
                    || domain
                        .strip_suffix(&i.domain)
                        .map(|p| p.ends_with('.'))
                        .unwrap_or(false))
        })
        .map(|i| i.allow)
}

/// Simpan/ubah keputusan izin. Satu record per domain+jenis.
pub fn set_permission(izins: &mut Vec<Izin>, domain: &str, kind: i32, allow: bool) {
    let domain = domain.trim().to_ascii_lowercase();
    let domain = domain.strip_prefix("www.").unwrap_or(&domain).to_string();
    if domain.is_empty() {
        return;
    }
    if let Some(i) = izins
        .iter_mut()
        .find(|i| i.domain == domain && i.kind == kind)
    {
        i.allow = allow;
    } else {
        izins.push(Izin {
            domain,
            kind,
            allow,
        });
    }
}

/// Cabut keputusan izin pada indeks tampil.
pub fn remove_permission(izins: &mut Vec<Izin>, index: usize) -> bool {
    if index < izins.len() {
        izins.remove(index);
        true
    } else {
        false
    }
}

/// Decode hasil ExecuteScript WebView2: nilai JSON. Untuk skrip
/// yang mengembalikan string, hasilnya string JSON berquote dengan
/// escape; "null"/kosong berarti tidak ada nilai. Mengembalikan
/// string aslinya.
pub fn decode_script_string(json: &str) -> String {
    let s = json.trim();
    if s.is_empty() || s == "null" || s == "undefined" {
        return String::new();
    }
    if !s.starts_with('"') {
        return s.to_string();
    }
    let mut out = String::new();
    let mut chars = s[1..].chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => break,
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('b') => out.push('\u{0008}'),
                Some('f') => out.push('\u{000C}'),
                Some('/') => out.push('/'),
                Some('\\') => out.push('\\'),
                Some('"') => out.push('"'),
                Some('u') => {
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
                        // Pasangan surrogate UTF-16 digabung bila ada.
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
                                            let c =
                                                0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                                            if let Some(ch) = char::from_u32(c) {
                                                out.push(ch);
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
                        } else if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                    }
                }
                Some(other) => out.push(other),
                None => {}
            },
            other => out.push(other),
        }
    }
    out
}

/// Ekspor seluruh Kapsul Bukti dan Buku Klaim di satu ruang ke format Markdown.
pub fn export_notes_markdown(ruang_name: &str, kapsuls: &[Kapsul], klaims: &[Klaim]) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Catatan Launara — {ruang_name}\n\n"));
    out.push_str(&format!("## Buku Klaim ({})\n\n", klaims.len()));
    if klaims.is_empty() {
        out.push_str("_Belum ada klaim._\n\n");
    } else {
        for kl in klaims {
            let st = claim_status(kl, kapsuls).label(false);
            out.push_str(&format!("### {} ({st})\n\n", kl.text));
            for kid in &kl.kapsul_ids {
                if let Some(k) = kapsuls.iter().find(|k| k.id == *kid) {
                    out.push_str(&format!("- [{}]({})", k.title, k.url));
                    if !k.quote.trim().is_empty() {
                        out.push_str(&format!(" — \"{}\"", k.quote.trim()));
                    }
                    out.push('\n');
                }
            }
            out.push('\n');
        }
    }
    out.push_str(&format!("## Kapsul Bukti ({})\n\n", kapsuls.len()));
    if kapsuls.is_empty() {
        out.push_str("_Belum ada kapsul._\n");
    } else {
        for k in kapsuls {
            let tag = if k.ai { " [AI]" } else { "" };
            out.push_str(&format!("### {}{tag}\n", k.title));
            if !k.url.is_empty() {
                out.push_str(&format!("- Sumber: <{}>\n", k.url));
            }
            if !k.quote.trim().is_empty() {
                out.push_str(&format!("\n> {}\n", k.quote.trim().replace('\n', "\n> ")));
            }
            if k.ai && !k.result.trim().is_empty() {
                out.push_str(&format!("\n{}\n", k.result.trim()));
            }
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kapsul(id: usize, url: &str) -> Kapsul {
        Kapsul {
            id,
            ruang: 1,
            tab_id: 0,
            quote: "cuplikan".to_string(),
            url: url.to_string(),
            title: "Judul".to_string(),
            unix: 100,
            ai: false,
            prompt_title: String::new(),
            prompt_text: String::new(),
            result: String::new(),
        }
    }

    #[test]
    fn status_klaim_dari_keragaman_domain() {
        let kapsuls = vec![
            kapsul(1, "https://www.sumber-a.example/p/1"),
            kapsul(2, "https://sumber-a.example/p/2"),
            kapsul(3, "https://sumber-b.example/p/3"),
        ];
        let mut k = Klaim {
            id: 1,
            ruang: 1,
            text: "klaim".to_string(),
            kapsul_ids: vec![],
        };
        assert_eq!(claim_status(&k, &kapsuls), ClaimStatus::BelumAda);
        k.kapsul_ids = vec![1];
        assert_eq!(claim_status(&k, &kapsuls), ClaimStatus::Lemah);
        k.kapsul_ids = vec![1, 2];
        assert_eq!(claim_status(&k, &kapsuls), ClaimStatus::Lemah);
        k.kapsul_ids = vec![1, 3];
        assert_eq!(claim_status(&k, &kapsuls), ClaimStatus::Cukup);
        // Kapsul yang sudah dihapus tidak dihitung.
        k.kapsul_ids = vec![99];
        assert_eq!(claim_status(&k, &kapsuls), ClaimStatus::BelumAda);
        assert!(toggle_link(&mut k, 1));
        assert!(!toggle_link(&mut k, 1));
    }

    #[test]
    fn domain_dari_url() {
        assert_eq!(
            domain_of("https://www.Fab.com:443/p?q=1").as_deref(),
            Some("fab.com")
        );
        assert_eq!(domain_of("about:blank"), None);
        assert_eq!(
            domain_of("http://localhost:8080/x").as_deref(),
            Some("localhost")
        );
    }

    #[test]
    fn pantau_berubah_hanya_bila_isi_berubah() {
        let awal = normalize_text("Harga  $14.99\n\nStok ada", 200_000);
        let mut p = Pantau {
            id: 1,
            ruang: 1,
            url: "https://example.com".to_string(),
            title: "Produk".to_string(),
            hash: hash_text(&awal),
            snippet: snippet_of(&awal, 160),
            created_unix: 10,
            last_check_unix: 10,
            changed: false,
            prev_snippet: String::new(),
            new_snippet: String::new(),
            changed_unix: 0,
        };
        // Beda whitespace saja bukan perubahan isi.
        assert!(!apply_check(&mut p, "Harga $14.99   Stok ada", 20));
        assert!(!p.changed);
        assert!(apply_check(&mut p, "Harga $16.99 Stok ada", 30));
        assert!(p.changed);
        assert!(p.prev_snippet.contains("$14.99"));
        assert!(p.new_snippet.contains("$16.99"));
        assert_eq!(p.last_check_unix, 30);
    }

    #[test]
    fn keputusan_izin_per_domain_dan_jenis() {
        let mut izins = Vec::new();
        assert_eq!(permission_decision(&izins, "example.com", 2), None);
        set_permission(&mut izins, "www.Example.com", 2, false);
        assert_eq!(permission_decision(&izins, "example.com", 2), Some(false));
        assert_eq!(
            permission_decision(&izins, "meet.example.com", 2),
            Some(false)
        );
        // Jenis lain belum diputuskan.
        assert_eq!(permission_decision(&izins, "example.com", 1), None);
        // Ubah keputusan tidak menduplikat record.
        set_permission(&mut izins, "example.com", 2, true);
        assert_eq!(izins.len(), 1);
        assert_eq!(permission_decision(&izins, "example.com", 2), Some(true));
        assert!(remove_permission(&mut izins, 0));
        assert_eq!(permission_decision(&izins, "example.com", 2), None);
        assert_eq!(permission_label(2, false), "Kamera");
        assert_eq!(permission_label(3, true), "Location");
    }

    #[test]
    fn decode_hasil_script() {
        assert_eq!(decode_script_string("\"halo dunia\""), "halo dunia");
        assert_eq!(decode_script_string("\"baris\\nsatu\""), "baris\nsatu");
        assert_eq!(decode_script_string("\"\\u0041\\u00e9\""), "Aé");
        assert_eq!(decode_script_string("null"), "");
        assert_eq!(decode_script_string(""), "");
        assert_eq!(
            decode_script_string("\"ada \\\"kutip\\\"\""),
            "ada \"kutip\""
        );
        assert_eq!(decode_script_string("\"\\uD83D\\uDE80\\u12\""), "🚀u12");
    }

    #[test]
    fn ekspor_catatan_ke_markdown() {
        let kapsuls = vec![Kapsul {
            id: 1,
            ruang: 1,
            tab_id: 1,
            quote: "Kutipan penting".into(),
            url: "https://example.org/a".into(),
            title: "Sumber A".into(),
            unix: 10,
            ai: false,
            prompt_title: String::new(),
            prompt_text: String::new(),
            result: String::new(),
        }];
        let klaims = vec![Klaim {
            id: 1,
            ruang: 1,
            text: "Klaim uji".into(),
            kapsul_ids: vec![1],
        }];
        let md = export_notes_markdown("Riset", &kapsuls, &klaims);
        assert!(md.contains("# Catatan Launara — Riset"));
        assert!(md.contains("### Klaim uji (Lemah)"));
        assert!(md.contains("> Kutipan penting"));
        assert!(md.contains("<https://example.org/a>"));
    }

    #[cfg(windows)]
    #[test]
    fn permission_labels_match_webview2_enum_constants() {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            COREWEBVIEW2_PERMISSION_KIND_AUTOPLAY, COREWEBVIEW2_PERMISSION_KIND_CAMERA,
            COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ,
            COREWEBVIEW2_PERMISSION_KIND_FILE_READ_WRITE, COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION,
            COREWEBVIEW2_PERMISSION_KIND_LOCAL_FONTS, COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
            COREWEBVIEW2_PERMISSION_KIND_MIDI_SYSTEM_EXCLUSIVE_MESSAGES,
            COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS,
            COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS, COREWEBVIEW2_PERMISSION_KIND_OTHER_SENSORS,
            COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION,
            COREWEBVIEW2_PERMISSION_KIND_WINDOW_MANAGEMENT,
        };
        assert_eq!(
            permission_label(COREWEBVIEW2_PERMISSION_KIND_MICROPHONE.0, true),
            "Microphone"
        );
        assert_eq!(
            permission_label(COREWEBVIEW2_PERMISSION_KIND_CAMERA.0, true),
            "Camera"
        );
        assert_eq!(
            permission_label(COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION.0, true),
            "Location"
        );
        assert_eq!(
            permission_label(COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS.0, true),
            "Notifications"
        );
        assert_eq!(
            permission_label(COREWEBVIEW2_PERMISSION_KIND_OTHER_SENSORS.0, true),
            "Other sensors"
        );
        assert_eq!(
            permission_label(COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ.0, true),
            "Clipboard read"
        );
        assert_eq!(
            permission_label(
                COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS.0,
                true
            ),
            "Multiple automatic downloads"
        );
        assert_eq!(
            permission_label(COREWEBVIEW2_PERMISSION_KIND_FILE_READ_WRITE.0, true),
            "File read/write"
        );
        assert_eq!(
            permission_label(COREWEBVIEW2_PERMISSION_KIND_AUTOPLAY.0, true),
            "Media autoplay"
        );
        assert_eq!(
            permission_label(COREWEBVIEW2_PERMISSION_KIND_LOCAL_FONTS.0, true),
            "Local fonts"
        );
        assert_eq!(
            permission_label(
                COREWEBVIEW2_PERMISSION_KIND_MIDI_SYSTEM_EXCLUSIVE_MESSAGES.0,
                true
            ),
            "MIDI system exclusive"
        );
        assert_eq!(
            permission_label(COREWEBVIEW2_PERMISSION_KIND_WINDOW_MANAGEMENT.0, true),
            "Window management"
        );
        assert_eq!(
            permission_label(COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION.0, true),
            "Other permission"
        );
    }
}
