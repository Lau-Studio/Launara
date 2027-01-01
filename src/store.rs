//! Penyimpanan lokal Launara: ruang, tab, jejak asal-usul, riwayat,
//! dan bookmark milik pengguna.
//!
//! Keputusan fase 1: format teks terstruktur milik sendiri
//! (`%APPDATA%\Launara\data.txt`), bukan SQLite. PRD menyebut SQLite,
//! tetapi rusqlite versi bundled membawa dependensi C besar dan risiko
//! build `windows-gnu` yang tidak sebanding untuk data sekecil ini
//! (ruang + tab + jejak). Format ini satu record per baris, field
//! dipisah tab dengan escaping, sehingga migrasi ke SQLite nanti
//! tinggal memetakan record yang sama ke tabel. Penulisan atomik:
//! tulis `data.txt.tmp` lalu rename, jadi crash di tengah tulis tidak
//! merusak data lama.
//!
//! Seluruh modul ini murni (std saja, tanpa Win32) sehingga logikanya
//! teruji di platform mana pun dengan `rustc --test src/store.rs`.

/// Dari mana sebuah tab lahir (Jejak Tab, PRD F2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// Ctrl+T / tombol +.
    Manual,
    /// Klik baris bookmark.
    Bookmark,
    /// Kata kunci pencarian dari address bar.
    Pencarian,
    /// Alamat URL diketik di address bar.
    Alamat,
    /// Klik tautan yang membuka jendela/tab baru dari tab induk.
    Tautan,
    /// Dibuka dari entri panel Jejak.
    Jejak,
    /// Dibuka dari Kapsul Bukti (sumber kapsul).
    Kapsul,
    /// Dibuka dari Pantau Ubah.
    Pantau,
}

impl Origin {
    pub fn code(self) -> &'static str {
        match self {
            Origin::Manual => "manual",
            Origin::Bookmark => "bookmark",
            Origin::Pencarian => "pencarian",
            Origin::Alamat => "alamat",
            Origin::Tautan => "tautan",
            Origin::Jejak => "jejak",
            Origin::Kapsul => "kapsul",
            Origin::Pantau => "pantau",
        }
    }

    pub fn from_code(code: &str) -> Origin {
        match code {
            "bookmark" => Origin::Bookmark,
            "pencarian" => Origin::Pencarian,
            "alamat" => Origin::Alamat,
            "tautan" => Origin::Tautan,
            "jejak" => Origin::Jejak,
            "kapsul" => Origin::Kapsul,
            "pantau" => Origin::Pantau,
            _ => Origin::Manual,
        }
    }

    /// Label Bahasa Indonesia untuk panel Jejak.
    pub fn label(self) -> &'static str {
        match self {
            Origin::Manual => "dibuka manual",
            Origin::Bookmark => "dari bookmark",
            Origin::Pencarian => "dari pencarian address bar",
            Origin::Alamat => "dari alamat diketik",
            Origin::Tautan => "dari tautan tab induk",
            Origin::Jejak => "dari panel Jejak",
            Origin::Kapsul => "dari Kapsul Bukti",
            Origin::Pantau => "dari Pantau Ubah",
        }
    }
}

/// Satu entri riwayat navigasi tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistEntry {
    pub unix: u64,
    pub url: String,
    pub title: String,
}

/// Catatan persisten satu tab beserta jejaknya. Tab yang sudah ditutup
/// pindah ke arsip dengan bentuk yang sama (tanpa riwayat) supaya
/// silsilah anaknya tidak putus (PRD F2: menutup induk tidak menghapus
/// jejak anak).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabRecord {
    pub id: usize,
    pub ruang: usize,
    /// Id tab induk; 0 = akar.
    pub parent: usize,
    pub origin: Origin,
    pub created_unix: u64,
    pub url: String,
    pub title: String,
    /// Tujuan tab yang ditulis pengguna, boleh kosong.
    pub purpose: String,
    /// Cuplikan induk saat tab lahir; tetap terbaca walau induk ditutup
    /// dan arsipnya sudah terpotong.
    pub parent_url: String,
    pub parent_title: String,
    pub history: Vec<HistEntry>,
    pub pinned: bool,
    /// Warna grup tab (0 = tanpa grup, 1..=5 = warna aksen grup).
    pub group_color: u8,
    /// Id folder tab (0 = di luar folder).
    pub folder_id: usize,
}

/// Folder/grup tab collapsible di sidebar (inspirasi Arc, clean-room).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabFolder {
    pub id: usize,
    pub ruang: usize,
    pub name: String,
    pub color: u8,
    pub collapsed: bool,
    pub icon: u8,
}

/// Catatan riwayat unduhan persisten.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadRecord {
    pub uri: String,
    pub path: String,
    pub filename: String,
    pub total: i64,
    pub state: u8,
}

/// Satu Ruang Launara (PRD F7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ruang {
    pub id: usize,
    pub name: String,
}

/// Satu bookmark milik pengguna. Launara tidak menyediakan bookmark
/// bawaan; baris bookmark kosong sampai pengguna menambah sendiri.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

/// Seluruh data persisten Launara.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Data {
    pub ruangs: Vec<Ruang>,
    pub active_ruang: usize,
    pub tabs: Vec<TabRecord>,
    /// Tab yang sudah ditutup, terbaru di belakang. Dibatasi
    /// `ARSIP_MAKS` supaya file tidak tumbuh tanpa batas.
    pub arsip: Vec<TabRecord>,
    /// Bookmark pengguna, urutan tampil di baris bookmark.
    pub bookmarks: Vec<Bookmark>,
    /// Riwayat global lintas tab dan ruang (terbaru di belakang),
    /// dibatasi `GLOBAL_HISTORY_MAKS` untuk autocomplete & pencarian.
    pub global_history: Vec<HistEntry>,
    /// Domain whitelist anti-tidur Mode Hemat (mis. web.whatsapp.com).
    /// Kosong secara bawaan; pengguna menambah sendiri dari
    /// Pengaturan atau toggle cepat di panel Jejak.
    pub awake: Vec<String>,
    /// Domain pengecualian pemblokir pelacak (mis. situs anti-adblock).
    /// Kosong secara bawaan; pengguna menambah 1-klik dari Mode Hemat.
    pub adblock_allow: Vec<String>,
    /// Kapsul Bukti pengguna (F3); kosong secara bawaan.
    pub kapsuls: Vec<crate::bukti::Kapsul>,
    /// Buku Klaim pengguna (F4); kosong secara bawaan.
    pub klaims: Vec<crate::bukti::Klaim>,
    /// Pantauan halaman pengguna (F5); kosong secara bawaan.
    pub pantaus: Vec<crate::bukti::Pantau>,
    /// Keputusan izin situs pengguna (F6); kosong secara bawaan.
    pub izins: Vec<crate::bukti::Izin>,
    /// Kotak Prompt pengguna per ruang (F10); kosong secara
    /// bawaan, tidak ada prompt contoh.
    pub prompts: Vec<crate::prompt::Prompt>,
    /// Riwayat unduhan persisten (terbaru di belakang, maks 100).
    pub downloads: Vec<DownloadRecord>,
    /// Folder tab collapsible per ruang (v2.3.0).
    pub folders: Vec<TabFolder>,
    pub next_tab_id: usize,
    pub next_ruang_id: usize,
    pub next_kapsul_id: usize,
    pub next_klaim_id: usize,
    pub next_pantau_id: usize,
    pub next_prompt_id: usize,
    pub next_folder_id: usize,
}

pub const ARSIP_MAKS: usize = 200;
pub const RIWAYAT_MAKS: usize = 50;
pub const GLOBAL_HISTORY_MAKS: usize = 2000;

impl Default for Data {
    fn default() -> Self {
        Data {
            // Pertama kali jalan hanya satu ruang netral; ruang lain
            // ditambahkan sendiri oleh pengguna, bukan diatur Launara.
            ruangs: vec![Ruang {
                id: 1,
                name: "Pribadi".to_string(),
            }],
            active_ruang: 1,
            tabs: Vec::new(),
            arsip: Vec::new(),
            bookmarks: Vec::new(),
            global_history: Vec::new(),
            awake: Vec::new(),
            adblock_allow: Vec::new(),
            kapsuls: Vec::new(),
            klaims: Vec::new(),
            pantaus: Vec::new(),
            izins: Vec::new(),
            prompts: Vec::new(),
            downloads: Vec::new(),
            folders: Vec::new(),
            next_tab_id: 1,
            next_ruang_id: 2,
            next_kapsul_id: 1,
            next_klaim_id: 1,
            next_pantau_id: 1,
            next_prompt_id: 1,
            next_folder_id: 1,
        }
    }
}

impl Data {
    /// Cari catatan tab hidup atau arsip berdasarkan id.
    #[cfg(test)]
    pub fn find_record(&self, id: usize) -> Option<&TabRecord> {
        self.tabs
            .iter()
            .chain(self.arsip.iter())
            .find(|t| t.id == id)
    }

    /// Rantai leluhur tab `id`, dari akar sampai induk langsung.
    #[cfg(test)]
    pub fn ancestors(&self, id: usize) -> Vec<&TabRecord> {
        ancestor_chain(id, |cur| self.find_record(cur).map(|t| t.parent))
            .iter()
            .filter_map(|cur| self.find_record(*cur))
            .collect()
    }

    /// Anak langsung tab `id` yang masih hidup. Dipakai unit test
    /// dan fase berikutnya; runtime app.rs membaca tab hidup langsung.
    #[cfg(test)]
    pub fn children(&self, id: usize) -> Vec<&TabRecord> {
        self.tabs.iter().filter(|t| t.parent == id).collect()
    }

    /// Pindahkan tab hidup ke arsip (tab ditutup). Riwayat dibuang,
    /// jejak asal dan cuplikan induk dipertahankan.
    #[cfg(test)]
    pub fn archive_tab(&mut self, id: usize) {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            let mut rec = self.tabs.remove(pos);
            rec.history.clear();
            self.arsip.push(rec);
            if self.arsip.len() > ARSIP_MAKS {
                let excess = self.arsip.len() - ARSIP_MAKS;
                self.arsip.drain(..excess);
            }
        }
    }
}

/// Tambah entri riwayat bila URL berubah dari entri terakhir.
/// Mengembalikan true bila ada perubahan.
pub fn push_history(history: &mut Vec<HistEntry>, unix: u64, url: &str, title: &str) -> bool {
    if url.is_empty()
        || url == "about:blank"
        || url == crate::home_page::HOME_URL
        || url.starts_with("data:")
    {
        return false;
    }
    if let Some(last) = history.last_mut() {
        if last.url == url {
            if !title.trim().is_empty() && last.title != title {
                last.title = title.to_string();
                return true;
            }
            return false;
        }
    }
    history.push(HistEntry {
        unix,
        url: url.to_string(),
        title: title.to_string(),
    });
    if history.len() > RIWAYAT_MAKS {
        let excess = history.len() - RIWAYAT_MAKS;
        history.drain(..excess);
    }
    true
}

/// Catat kunjungan ke riwayat global lintas tab/ruang.
/// URL yang sama dipindah ke posisi paling baru (tanpa duplikat),
/// dibatasi `GLOBAL_HISTORY_MAKS`.
pub fn push_global_history(
    history: &mut Vec<HistEntry>,
    unix: u64,
    url: &str,
    title: &str,
) -> bool {
    let url = url.trim();
    if url.is_empty()
        || url == "about:blank"
        || url == crate::home_page::HOME_URL
        || url.starts_with("data:")
    {
        return false;
    }
    let clean_title = title.trim();
    if let Some(pos) = history.iter().position(|h| h.url == url) {
        let mut entry = history.remove(pos);
        entry.unix = unix;
        if !clean_title.is_empty() {
            entry.title = clean_title.to_string();
        }
        history.push(entry);
    } else {
        history.push(HistEntry {
            unix,
            url: url.to_string(),
            title: if clean_title.is_empty() {
                url.to_string()
            } else {
                clean_title.to_string()
            },
        });
        if history.len() > GLOBAL_HISTORY_MAKS {
            let excess = history.len() - GLOBAL_HISTORY_MAKS;
            history.drain(..excess);
        }
    }
    true
}

/// Tambah bookmark bila URL belum ada. Mengembalikan true bila
/// benar-benar ditambahkan; URL kosong/about:blank dan duplikat
/// persis (setelah trim) ditolak. Judul kosong jatuh ke URL.
pub fn add_bookmark(bookmarks: &mut Vec<Bookmark>, title: &str, url: &str) -> bool {
    let url = url.trim();
    if url.is_empty() || url == "about:blank" {
        return false;
    }
    if bookmarks.iter().any(|b| b.url == url) {
        return false;
    }
    let title = title.trim();
    bookmarks.push(Bookmark {
        title: if title.is_empty() {
            url.to_string()
        } else {
            title.to_string()
        },
        url: url.to_string(),
    });
    true
}

/// Hapus bookmark pada indeks tampil. Mengembalikan true bila ada
/// yang terhapus.
pub fn remove_bookmark(bookmarks: &mut Vec<Bookmark>, index: usize) -> bool {
    if index < bookmarks.len() {
        bookmarks.remove(index);
        true
    } else {
        false
    }
}

/// Tambah domain ke whitelist anti-tidur. Domain diasumsikan sudah
/// dinormalisasi pemanggil (settings::normalize_domain); duplikat
/// persis dan string kosong ditolak.
pub fn add_awake(awake: &mut Vec<String>, domain: &str) -> bool {
    let domain = domain.trim();
    if domain.is_empty() || awake.iter().any(|d| d == domain) {
        return false;
    }
    awake.push(domain.to_string());
    true
}

/// Hapus domain dari whitelist berdasarkan indeks tampil.
pub fn remove_awake(awake: &mut Vec<String>, index: usize) -> bool {
    if index < awake.len() {
        awake.remove(index);
        true
    } else {
        false
    }
}

/// Toggle domain di whitelist: ada -> hapus, belum ada -> tambah.
/// Mengembalikan keadaan sesudahnya (true = kini dilindungi).
pub fn toggle_awake(awake: &mut Vec<String>, domain: &str) -> bool {
    if let Some(pos) = awake.iter().position(|d| d == domain) {
        awake.remove(pos);
        false
    } else {
        add_awake(awake, domain)
    }
}

/// Rantai id leluhur tab `id` (akar dulu) mengikuti fungsi induk.
/// Berhenti aman bila ada siklus atau induk hilang dari catatan.
/// Dipakai panel Jejak runtime dan `Data::ancestors`.
pub fn ancestor_chain(id: usize, parent_of: impl Fn(usize) -> Option<usize>) -> Vec<usize> {
    let mut chain = Vec::new();
    let mut seen = vec![id];
    let mut cur = parent_of(id).unwrap_or(0);
    while cur != 0 && !seen.contains(&cur) {
        seen.push(cur);
        match parent_of(cur) {
            Some(parent) => {
                chain.push(cur);
                cur = parent;
            }
            None => break,
        }
    }
    chain.reverse();
    chain
}

/// Waktu sekarang sebagai detik Unix.
pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Label waktu relatif Bahasa Indonesia untuk panel Jejak,
/// mis. "baru saja", "5 mnt lalu", "2 jam lalu", "3 hari lalu".
pub fn waktu_relatif(unix: u64, now: u64) -> String {
    if unix == 0 || now <= unix {
        return "baru saja".to_string();
    }
    let d = now - unix;
    if d < 60 {
        "baru saja".to_string()
    } else if d < 3600 {
        format!("{} mnt lalu", d / 60)
    } else if d < 86_400 {
        format!("{} jam lalu", d / 3600)
    } else {
        format!("{} hari lalu", d / 86_400)
    }
}

// ---------------------------------------------------------------------------
// Format file: satu record per baris, field dipisah '\t', escaping
// '\\' -> "\\\\", '\t' -> "\\t", '\n' -> "\\n", '\r' -> "\\r".
// Baris tak dikenal / rusak diabaikan saat membaca, jadi file dari
// versi lebih baru tidak membuat aplikasi gagal membuka data lama.
// ---------------------------------------------------------------------------

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

fn unesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn render_tab(kind: &str, t: &TabRecord, out: &mut String) {
    out.push_str(&format!(
        "{kind}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        t.id,
        t.ruang,
        t.parent,
        t.origin.code(),
        t.created_unix,
        esc(&t.url),
        esc(&t.title),
        esc(&t.purpose),
        esc(&t.parent_url),
        esc(&t.parent_title),
        if t.pinned { "1" } else { "0" },
        t.group_color,
        t.folder_id,
    ));
}

/// Tulis seluruh data jadi teks file.
pub fn render(data: &Data) -> String {
    let mut out = String::from("launara-data\t1\n");
    out.push_str(&format!(
        "meta\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        data.active_ruang,
        data.next_tab_id,
        data.next_ruang_id,
        data.next_kapsul_id,
        data.next_klaim_id,
        data.next_pantau_id,
        data.next_prompt_id,
        data.next_folder_id
    ));
    for r in &data.ruangs {
        out.push_str(&format!("ruang\t{}\t{}\n", r.id, esc(&r.name)));
    }
    for f in &data.folders {
        out.push_str(&format!(
            "folder\t{}\t{}\t{}\t{}\t{}\t{}\n",
            f.id,
            f.ruang,
            esc(&f.name),
            f.color,
            if f.collapsed { 1 } else { 0 },
            f.icon.min(19)
        ));
    }
    for t in &data.tabs {
        render_tab("tab", t, &mut out);
        for h in &t.history {
            out.push_str(&format!(
                "hist\t{}\t{}\t{}\t{}\n",
                t.id,
                h.unix,
                esc(&h.url),
                esc(&h.title)
            ));
        }
    }
    for t in &data.arsip {
        render_tab("arsip", t, &mut out);
    }
    for b in &data.bookmarks {
        out.push_str(&format!("bookmark\t{}\t{}\n", esc(&b.title), esc(&b.url)));
    }
    for d in data.downloads.iter().rev().take(100).rev() {
        out.push_str(&format!(
            "dl\t{}\t{}\t{}\t{}\t{}\n",
            d.state,
            d.total,
            esc(&d.filename),
            esc(&d.path),
            esc(&d.uri)
        ));
    }
    for h in &data.global_history {
        out.push_str(&format!(
            "ghist\t{}\t{}\t{}\n",
            h.unix,
            esc(&h.url),
            esc(&h.title)
        ));
    }
    for domain in &data.awake {
        out.push_str(&format!("awake\t{}\n", esc(domain)));
    }
    for domain in &data.adblock_allow {
        out.push_str(&format!("adblock_allow\t{}\n", esc(domain)));
    }
    for k in &data.kapsuls {
        out.push_str(&format!(
            "kapsul\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            k.id,
            k.ruang,
            k.tab_id,
            k.unix,
            esc(&k.quote),
            esc(&k.url),
            esc(&k.title),
            if k.ai { 1 } else { 0 },
            esc(&k.prompt_title),
            esc(&k.prompt_text),
            esc(&k.result)
        ));
    }
    for k in &data.klaims {
        let ids: Vec<String> = k.kapsul_ids.iter().map(|i| i.to_string()).collect();
        out.push_str(&format!(
            "klaim\t{}\t{}\t{}\t{}\n",
            k.id,
            k.ruang,
            esc(&k.text),
            ids.join(",")
        ));
    }
    for p in &data.pantaus {
        out.push_str(&format!(
            "pantau\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            p.id,
            p.ruang,
            esc(&p.url),
            esc(&p.title),
            p.hash,
            esc(&p.snippet),
            p.created_unix,
            p.last_check_unix,
            if p.changed { 1 } else { 0 },
            esc(&p.prev_snippet),
            esc(&p.new_snippet)
        ));
        // changed_unix menyusul sebagai record terpisah agar format
        // record pantau tetap terbaca versi yang lebih lama.
        out.push_str(&format!("pantau_ubah\t{}\t{}\n", p.id, p.changed_unix));
    }
    for pr in &data.prompts {
        out.push_str(&format!(
            "prompt\t{}\t{}\t{}\n",
            pr.id,
            pr.ruang,
            esc(&pr.title)
        ));
        for v in &pr.versions {
            out.push_str(&format!(
                "prompt_versi\t{}\t{}\t{}\t{}\n",
                pr.id,
                v.version,
                v.unix,
                esc(&v.body)
            ));
        }
    }
    for i in &data.izins {
        out.push_str(&format!(
            "izin\t{}\t{}\t{}\n",
            esc(&i.domain),
            i.kind,
            if i.allow { 1 } else { 0 }
        ));
    }
    out
}

fn parse_tab(fields: &[&str]) -> Option<TabRecord> {
    if fields.len() < 11 {
        return None;
    }
    Some(TabRecord {
        id: fields[1].parse().ok()?,
        ruang: fields[2].parse().ok()?,
        parent: fields[3].parse().unwrap_or(0),
        origin: Origin::from_code(fields[4]),
        created_unix: fields[5].parse().unwrap_or(0),
        url: unesc(fields[6]),
        title: unesc(fields[7]),
        purpose: unesc(fields[8]),
        parent_url: unesc(fields[9]),
        parent_title: unesc(fields[10]),
        history: Vec::new(),
        pinned: fields.get(11).copied() == Some("1"),
        group_color: fields
            .get(12)
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(0)
            .min(5),
        folder_id: fields
            .get(13)
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0),
    })
}

/// Baca teks file jadi data. File kosong/rusak menghasilkan data
/// bawaan; record rusak dilewati satu per satu.
pub fn parse(content: &str) -> Data {
    let mut data = Data::default();
    data.ruangs.clear();
    let mut saw_ruang = false;
    for line in content.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.first().copied() {
            Some("meta") if fields.len() >= 4 => {
                data.active_ruang = fields[1].parse().unwrap_or(1);
                data.next_tab_id = fields[2].parse().unwrap_or(1).max(1);
                data.next_ruang_id = fields[3].parse().unwrap_or(2).max(1);
                // Field id fase 2 opsional: file lama tetap terbaca.
                if fields.len() >= 7 {
                    data.next_kapsul_id = fields[4].parse().unwrap_or(1).max(1);
                    data.next_klaim_id = fields[5].parse().unwrap_or(1).max(1);
                    data.next_pantau_id = fields[6].parse().unwrap_or(1).max(1);
                }
                // Field id fase 3 opsional: file lama tetap terbaca.
                if fields.len() >= 8 {
                    data.next_prompt_id = fields[7].parse().unwrap_or(1).max(1);
                }
                // Field id folder v2.3.0 opsional: file lama tetap terbaca.
                if fields.len() >= 9 {
                    data.next_folder_id = fields[8].parse().unwrap_or(1).max(1);
                }
            }
            Some("ruang") if fields.len() >= 3 => {
                if let Ok(id) = fields[1].parse::<usize>() {
                    saw_ruang = true;
                    data.ruangs.push(Ruang {
                        id,
                        name: unesc(fields[2]),
                    });
                }
            }
            Some("folder") if fields.len() >= 6 => {
                if let (Ok(id), Ok(ruang)) =
                    (fields[1].parse::<usize>(), fields[2].parse::<usize>())
                {
                    if id > 0 {
                        let name = unesc(fields[3]);
                        let color = fields[4].parse::<u8>().unwrap_or(0).min(5);
                        let collapsed = fields[5] == "1";
                        let icon = fields
                            .get(6)
                            .and_then(|s| s.parse::<u8>().ok())
                            .unwrap_or(0)
                            .min(19);
                        data.folders.push(TabFolder {
                            id,
                            ruang,
                            name,
                            color,
                            collapsed,
                            icon,
                        });
                        data.next_folder_id = data.next_folder_id.max(id + 1);
                    }
                }
            }
            Some("tab") => {
                if let Some(rec) = parse_tab(&fields) {
                    data.tabs.push(rec);
                }
            }
            Some("arsip") => {
                if let Some(rec) = parse_tab(&fields) {
                    data.arsip.push(rec);
                }
            }
            Some("bookmark") if fields.len() >= 3 => {
                // Duplikat di file (edit manual) hanya diambil sekali.
                add_bookmark(&mut data.bookmarks, &unesc(fields[1]), &unesc(fields[2]));
            }
            Some("dl") if fields.len() >= 6 => {
                data.downloads.push(DownloadRecord {
                    state: fields[1].parse().unwrap_or(2),
                    total: fields[2].parse().unwrap_or(0),
                    filename: unesc(fields[3]),
                    path: unesc(fields[4]),
                    uri: unesc(fields[5]),
                });
            }
            Some("ghist") if fields.len() >= 4 => {
                if let Ok(unix) = fields[1].parse::<u64>() {
                    push_global_history(
                        &mut data.global_history,
                        unix,
                        &unesc(fields[2]),
                        &unesc(fields[3]),
                    );
                }
            }
            Some("awake") if fields.len() >= 2 => {
                // Duplikat di file hanya diambil sekali.
                add_awake(&mut data.awake, &unesc(fields[1]));
            }
            Some("adblock_allow") if fields.len() >= 2 => {
                add_awake(&mut data.adblock_allow, &unesc(fields[1]));
            }
            Some("kapsul") if fields.len() >= 8 => {
                if let Ok(id) = fields[1].parse::<usize>() {
                    data.kapsuls.push(crate::bukti::Kapsul {
                        id,
                        ruang: fields[2].parse().unwrap_or(1),
                        tab_id: fields[3].parse().unwrap_or(0),
                        unix: fields[4].parse().unwrap_or(0),
                        quote: unesc(fields[5]),
                        url: unesc(fields[6]),
                        title: unesc(fields[7]),
                        // Field kapsul AI fase 3 opsional: record
                        // lama terbaca sebagai kapsul bukti biasa.
                        ai: fields.get(8).copied() == Some("1"),
                        prompt_title: fields.get(9).map(|f| unesc(f)).unwrap_or_default(),
                        prompt_text: fields.get(10).map(|f| unesc(f)).unwrap_or_default(),
                        result: fields.get(11).map(|f| unesc(f)).unwrap_or_default(),
                    });
                }
            }
            Some("klaim") if fields.len() >= 4 => {
                if let Ok(id) = fields[1].parse::<usize>() {
                    let kapsul_ids = if fields.len() >= 5 {
                        fields[4]
                            .split(',')
                            .filter_map(|v| v.trim().parse::<usize>().ok())
                            .collect()
                    } else {
                        Vec::new()
                    };
                    data.klaims.push(crate::bukti::Klaim {
                        id,
                        ruang: fields[2].parse().unwrap_or(1),
                        text: unesc(fields[3]),
                        kapsul_ids,
                    });
                }
            }
            Some("pantau") if fields.len() >= 12 => {
                if let Ok(id) = fields[1].parse::<usize>() {
                    data.pantaus.push(crate::bukti::Pantau {
                        id,
                        ruang: fields[2].parse().unwrap_or(1),
                        url: unesc(fields[3]),
                        title: unesc(fields[4]),
                        hash: fields[5].parse().unwrap_or(0),
                        snippet: unesc(fields[6]),
                        created_unix: fields[7].parse().unwrap_or(0),
                        last_check_unix: fields[8].parse().unwrap_or(0),
                        changed: fields[9] == "1",
                        prev_snippet: unesc(fields[10]),
                        new_snippet: unesc(fields[11]),
                        changed_unix: 0,
                    });
                }
            }
            Some("pantau_ubah") if fields.len() >= 3 => {
                let id: usize = fields[1].parse().unwrap_or(0);
                if let Some(p) = data.pantaus.iter_mut().find(|p| p.id == id) {
                    p.changed_unix = fields[2].parse().unwrap_or(0);
                }
            }
            Some("prompt") if fields.len() >= 4 => {
                if let Ok(id) = fields[1].parse::<usize>() {
                    data.prompts.push(crate::prompt::Prompt {
                        id,
                        ruang: fields[2].parse().unwrap_or(1),
                        title: unesc(fields[3]),
                        versions: Vec::new(),
                    });
                }
            }
            Some("prompt_versi") if fields.len() >= 5 => {
                let id: usize = fields[1].parse().unwrap_or(0);
                if let Some(pr) = data.prompts.iter_mut().find(|pr| pr.id == id) {
                    if let Ok(version) = fields[2].parse::<u32>() {
                        pr.versions.push(crate::prompt::PromptVersion {
                            version,
                            unix: fields[3].parse().unwrap_or(0),
                            body: unesc(fields[4]),
                        });
                    }
                }
            }
            Some("izin") if fields.len() >= 4 => {
                if let Ok(kind) = fields[2].parse::<i32>() {
                    crate::bukti::set_permission(
                        &mut data.izins,
                        &unesc(fields[1]),
                        kind,
                        fields[3] == "1",
                    );
                }
            }
            Some("hist") if fields.len() >= 5 => {
                let tab_id: usize = fields[1].parse().unwrap_or(0);
                if let Some(rec) = data.tabs.iter_mut().find(|t| t.id == tab_id) {
                    rec.history.push(HistEntry {
                        unix: fields[2].parse().unwrap_or(0),
                        url: unesc(fields[3]),
                        title: unesc(fields[4]),
                    });
                }
            }
            _ => {}
        }
    }
    if !saw_ruang {
        data.ruangs = Data::default().ruangs;
    }
    // Ruang aktif harus benar-benar ada; id berikutnya tidak boleh
    // menabrak id yang sudah dipakai.
    if !data.ruangs.iter().any(|r| r.id == data.active_ruang) {
        data.active_ruang = data.ruangs.first().map(|r| r.id).unwrap_or(1);
    }
    let max_tab = data
        .tabs
        .iter()
        .chain(data.arsip.iter())
        .map(|t| t.id)
        .max()
        .unwrap_or(0);
    data.next_tab_id = data.next_tab_id.max(max_tab + 1);
    let max_ruang = data.ruangs.iter().map(|r| r.id).max().unwrap_or(0);
    data.next_ruang_id = data.next_ruang_id.max(max_ruang + 1);
    data.next_kapsul_id = data
        .next_kapsul_id
        .max(data.kapsuls.iter().map(|k| k.id).max().unwrap_or(0) + 1);
    data.next_klaim_id = data
        .next_klaim_id
        .max(data.klaims.iter().map(|k| k.id).max().unwrap_or(0) + 1);
    data.next_pantau_id = data
        .next_pantau_id
        .max(data.pantaus.iter().map(|p| p.id).max().unwrap_or(0) + 1);
    for pr in &mut data.prompts {
        pr.versions.sort_by_key(|v| v.version);
        // Record prompt tanpa versi (file terpotong/edit manual):
        // judulnya dipertahankan dengan versi 1 kosong, bukan hilang.
        if pr.versions.is_empty() {
            pr.versions.push(crate::prompt::PromptVersion {
                version: 1,
                unix: 0,
                body: String::new(),
            });
        }
    }
    data.next_prompt_id = data
        .next_prompt_id
        .max(data.prompts.iter().map(|pr| pr.id).max().unwrap_or(0) + 1);
    data
}

/// Impor bookmark dari berkas Netscape Bookmark HTML (ekspor Chrome/Edge/Firefox).
pub fn parse_netscape_bookmarks_html(html: &str) -> Vec<Bookmark> {
    let mut out = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut pos = 0usize;
    while let Some(rel) = lower[pos..].find("<a ") {
        let start = pos + rel;
        let Some(tag_end_rel) = lower[start..].find('>') else {
            break;
        };
        let tag_end = start + tag_end_rel;
        let tag = &html[start..tag_end];
        let tag_low = &lower[start..tag_end];
        if let Some(href_pos) = tag_low.find("href=") {
            let after = &tag[href_pos + 5..].trim_start();
            let url = if let Some(rest) = after.strip_prefix('"') {
                rest.split('"').next().unwrap_or("")
            } else if let Some(rest) = after.strip_prefix('\'') {
                rest.split('\'').next().unwrap_or("")
            } else {
                after.split_whitespace().next().unwrap_or("")
            };
            let title_start = tag_end + 1;
            let title_end = lower[title_start..]
                .find("</a>")
                .map(|r| title_start + r)
                .unwrap_or(title_start);
            let title = html_unescape(html[title_start..title_end].trim());
            let url = html_unescape(url.trim());
            if url.starts_with("http://") || url.starts_with("https://") {
                add_bookmark(&mut out, &title, &url);
            }
            pos = title_end;
        } else {
            pos = tag_end + 1;
        }
    }
    out
}

/// Impor bookmark langsung dari berkas JSON `Bookmarks` milik Chrome / Edge.
pub fn parse_chromium_bookmarks_json(json: &str) -> Vec<Bookmark> {
    let mut out = Vec::new();
    let mut last_name = String::new();
    let mut rest = json;
    while let Some(qpos) = rest.find('"') {
        rest = &rest[qpos + 1..];
        let Some(end_key) = rest.find('"') else {
            break;
        };
        let key = &rest[..end_key];
        rest = &rest[end_key + 1..];
        let after_colon = rest.trim_start();
        let Some(after_colon) = after_colon.strip_prefix(':') else {
            continue;
        };
        let val_str = after_colon.trim_start();
        if (key == "name" || key == "url") && val_str.starts_with('"') {
            if let Some((val, consumed)) = parse_json_string_lit(&val_str[1..]) {
                if key == "name" {
                    last_name = val;
                } else if key == "url"
                    && (val.starts_with("http://") || val.starts_with("https://"))
                {
                    add_bookmark(&mut out, &last_name, &val);
                }
                rest = &val_str[1 + consumed..];
            }
        }
    }
    out
}

fn parse_json_string_lit(s: &str) -> Option<(String, usize)> {
    let mut out = String::new();
    let mut iter = s.char_indices();
    while let Some((i, ch)) = iter.next() {
        match ch {
            '"' => return Some((out, i + 1)),
            '\\' => match iter.next()?.1 {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000C}'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    let mut look_hex = iter.clone();
                    let mut hex = String::with_capacity(4);
                    for _ in 0..4 {
                        if let Some((_, hc)) = look_hex.next() {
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
                    iter = look_hex;
                    if let Ok(code) = u32::from_str_radix(&hex, 16) {
                        if (0xD800..0xDC00).contains(&code) {
                            let mut look = iter.clone();
                            if matches!(look.next(), Some((_, '\\')))
                                && matches!(look.next(), Some((_, 'u')))
                            {
                                let mut hex2 = String::with_capacity(4);
                                for _ in 0..4 {
                                    if let Some((_, c2)) = look.next() {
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
                                            let cp =
                                                0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                                            if let Some(ch_u) = char::from_u32(cp) {
                                                out.push(ch_u);
                                                iter = look;
                                                continue;
                                            }
                                        }
                                    }
                                }
                            }
                            out.push('\u{FFFD}');
                        } else if (0xDC00..0xE000).contains(&code) {
                            out.push('\u{FFFD}');
                        } else if let Some(ch_u) = char::from_u32(code) {
                            out.push(ch_u);
                        }
                    }
                }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

fn html_unescape(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

/// Tulis data secara atomik ke `path`: tulis berkas sementara di
/// folder yang sama, lalu rename menimpa berkas lama.
pub fn save_atomic(path: &std::path::Path, data: &Data) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("txt.tmp");
    std::fs::write(&tmp, render(data))?;
    std::fs::rename(&tmp, path)
}

/// Baca data dari `path`; berkas belum ada/rusak menghasilkan bawaan.
pub fn load(path: &std::path::Path) -> Data {
    match std::fs::read_to_string(path) {
        Ok(content) => parse(&content),
        Err(_) => Data::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contoh() -> Data {
        let mut d = Data::default();
        d.ruangs.push(Ruang {
            id: 2,
            name: "Proyek Saya".to_string(),
        });
        d.next_ruang_id = 3;
        d.active_ruang = 2;
        d.next_tab_id = 4;
        d.tabs.push(TabRecord {
            id: 1,
            ruang: 2,
            parent: 0,
            origin: Origin::Pencarian,
            created_unix: 1_700_000_000,
            url: "https://duckduckgo.com/?q=harga\tpack".to_string(),
            title: "harga pack\\stylized\nbaris".to_string(),
            purpose: "cek harga contoh".to_string(),
            parent_url: String::new(),
            parent_title: String::new(),
            history: vec![HistEntry {
                unix: 1_700_000_100,
                url: "https://example.com/".to_string(),
                title: "Contoh — ünicode ✓".to_string(),
            }],
            pinned: true,
            group_color: 2,
            folder_id: 0,
        });
        d.tabs.push(TabRecord {
            id: 2,
            ruang: 2,
            parent: 1,
            origin: Origin::Tautan,
            created_unix: 1_700_000_200,
            url: "https://example.com/item/x".to_string(),
            title: "Contoh Pack".to_string(),
            purpose: String::new(),
            parent_url: "https://duckduckgo.com/".to_string(),
            parent_title: "pencarian".to_string(),
            history: Vec::new(),
            pinned: false,
            group_color: 0,
            folder_id: 0,
        });
        d.bookmarks.push(Bookmark {
            title: "Contoh\tTab".to_string(),
            url: "https://example.com/".to_string(),
        });
        d.bookmarks.push(Bookmark {
            title: "Dokumentasi".to_string(),
            url: "https://example.org/docs".to_string(),
        });
        d.awake.push("web.whatsapp.com".to_string());
        d.awake.push("open.spotify.com".to_string());
        d.arsip.push(TabRecord {
            id: 3,
            ruang: 1,
            parent: 0,
            origin: Origin::Manual,
            created_unix: 1_699_000_000,
            url: "https://example.org/".to_string(),
            title: "Contoh Org".to_string(),
            purpose: String::new(),
            parent_url: String::new(),
            parent_title: String::new(),
            history: Vec::new(),
            pinned: false,
            group_color: 0,
            folder_id: 0,
        });
        d.downloads.push(DownloadRecord {
            uri: "https://example.com/file.pdf".to_string(),
            path: "C:\\Downloads\\file.pdf".to_string(),
            filename: "file.pdf".to_string(),
            total: 4096,
            state: 2,
        });
        d
    }

    #[test]
    fn bulat_balik_format() {
        let d = contoh();
        assert_eq!(parse(&render(&d)), d);
    }

    #[test]
    fn tab_folder_roundtrip_and_backward_compat() {
        let mut d = contoh();
        d.folders.push(TabFolder {
            id: 1,
            ruang: 2,
            name: "Riset\tv2.3".to_string(),
            color: 3,
            collapsed: true,
            icon: 2,
        });
        d.next_folder_id = 2;
        d.tabs[1].folder_id = 1;
        let round = parse(&render(&d));
        assert_eq!(round.folders, d.folders);
        assert_eq!(round.next_folder_id, 2);
        assert_eq!(round.tabs[1].folder_id, 1);

        // Baris tab format lama (13 field tanpa folder_id) tetap terbaca sebagai 0.
        let legacy = "launara-data\t1\nmeta\t1\t2\t2\nruang\t1\tPribadi\ntab\t1\t1\t0\tM\t100\thttps://a.test/\tA\t\t\t\t0\t0\n";
        let parsed = parse(legacy);
        assert_eq!(parsed.tabs.len(), 1);
        assert_eq!(parsed.tabs[0].folder_id, 0);
        assert!(parsed.folders.is_empty());
        assert_eq!(parsed.next_folder_id, 1);
    }

    #[test]
    fn file_kosong_dan_rusak_jatuh_ke_bawaan() {
        // Seed pertama kali: hanya satu ruang netral "Pribadi".
        let d = parse("");
        assert_eq!(d.ruangs.len(), 1);
        assert_eq!(d.ruangs[0].name, "Pribadi");
        assert_eq!(d.active_ruang, 1);
        assert_eq!(d.next_ruang_id, 2);
        let d = parse("baris asing\ntab\trusak\nruang\tx\tNama\nmeta\ta\tb\tc\n");
        assert_eq!(d.ruangs.len(), 1);
        assert_eq!(d.ruangs[0].name, "Pribadi");
        assert!(d.tabs.is_empty());
    }

    #[test]
    fn ruang_pengguna_yang_sudah_ada_tidak_diubah() {
        // Data lama dipakai apa adanya: tidak ditambah ruang bawaan,
        // tidak dihapus ruang pengguna.
        let d = parse("launara-data\t1\nmeta\t7\t1\t8\nruang\t7\tKerja\nruang\t3\tHobi\n");
        let nama: Vec<&str> = d.ruangs.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(nama, vec!["Kerja", "Hobi"]);
        assert_eq!(d.active_ruang, 7);
        assert_eq!(d.next_ruang_id, 8);
    }

    #[test]
    fn silsilah_dan_arsip() {
        let mut d = contoh();
        // Anak tab 1 adalah tab 2; leluhur tab 2 adalah [1].
        assert_eq!(d.children(1).len(), 1);
        let anc: Vec<usize> = d.ancestors(2).iter().map(|t| t.id).collect();
        assert_eq!(anc, vec![1]);
        // Tutup induk: jejak anak tetap bisa menelusuri induk dari arsip.
        d.archive_tab(1);
        let anc: Vec<usize> = d.ancestors(2).iter().map(|t| t.id).collect();
        assert_eq!(anc, vec![1]);
        assert!(d.find_record(1).unwrap().history.is_empty());
    }

    #[test]
    fn riwayat_tidak_duplikat_dan_terbatas() {
        let mut rec = contoh().tabs.remove(0);
        rec.history.clear();
        assert!(push_history(&mut rec.history, 10, "https://a/", "A"));
        assert!(!push_history(&mut rec.history, 11, "https://a/", "A"));
        // Judul menyusul untuk URL yang sama memperbarui entri terakhir.
        assert!(push_history(&mut rec.history, 12, "https://a/", "A baru"));
        assert_eq!(rec.history.len(), 1);
        assert_eq!(rec.history[0].title, "A baru");
        assert!(!push_history(&mut rec.history, 13, "about:blank", ""));
        for i in 0..80 {
            push_history(&mut rec.history, 100 + i, &format!("https://x/{i}"), "X");
        }
        assert_eq!(rec.history.len(), RIWAYAT_MAKS);
    }

    #[test]
    fn waktu_relatif_indonesia() {
        assert_eq!(waktu_relatif(1000, 1030), "baru saja");
        assert_eq!(waktu_relatif(1000, 1000 + 300), "5 mnt lalu");
        assert_eq!(waktu_relatif(1000, 1000 + 7200), "2 jam lalu");
        assert_eq!(waktu_relatif(1000, 1000 + 3 * 86_400), "3 hari lalu");
        assert_eq!(waktu_relatif(0, 9999), "baru saja");
    }

    #[test]
    fn bookmark_bawaan_kosong_dan_data_lama_tetap_terbaca() {
        // Pertama kali jalan: tidak ada bookmark bawaan.
        assert!(Data::default().bookmarks.is_empty());
        assert!(parse("").bookmarks.is_empty());
        // Data lama tanpa record bookmark tetap terbaca utuh.
        let lama = "launara-data\t1\nmeta\t1\t1\t2\nruang\t1\tPribadi\n";
        let d = parse(lama);
        assert_eq!(d.ruangs[0].name, "Pribadi");
        assert!(d.bookmarks.is_empty());
    }

    #[test]
    fn bookmark_tambah_duplikat_hapus_dan_bulat_balik() {
        let mut list: Vec<Bookmark> = Vec::new();
        assert!(add_bookmark(&mut list, "Contoh", "https://example.com/"));
        // Duplikat URL persis tidak ditambah dua kali.
        assert!(!add_bookmark(&mut list, "Lain", " https://example.com/ "));
        assert!(!add_bookmark(&mut list, "Kosong", "about:blank"));
        assert!(!add_bookmark(&mut list, "Kosong", "  "));
        // Judul kosong jatuh ke URL.
        assert!(add_bookmark(&mut list, "", "https://example.org/"));
        assert_eq!(list[1].title, "https://example.org/");
        // Bulat balik lewat format file, termasuk escaping judul.
        let d = Data {
            bookmarks: list.clone(),
            ..Data::default()
        };
        assert_eq!(parse(&render(&d)).bookmarks, list);
        // Duplikat di file hanya diambil sekali.
        let teks = "bookmark\tA\thttps://example.com/\nbookmark\tB\thttps://example.com/\n";
        assert_eq!(parse(teks).bookmarks.len(), 1);
        // Hapus berdasarkan indeks tampil.
        assert!(remove_bookmark(&mut list, 0));
        assert_eq!(list.len(), 1);
        assert!(!remove_bookmark(&mut list, 9));
    }

    #[test]
    fn whitelist_awake_kosong_bawaan_dan_bulat_balik() {
        assert!(Data::default().awake.is_empty());
        assert!(parse("").awake.is_empty());
        // Data lama tanpa record awake tetap terbaca.
        let lama = "launara-data\t1\nmeta\t1\t1\t2\nruang\t1\tPribadi\n";
        assert!(parse(lama).awake.is_empty());
        // Tambah, duplikat, toggle, hapus.
        let mut list: Vec<String> = Vec::new();
        assert!(add_awake(&mut list, "web.whatsapp.com"));
        assert!(!add_awake(&mut list, "web.whatsapp.com"));
        assert!(!add_awake(&mut list, "  "));
        assert!(toggle_awake(&mut list, "open.spotify.com"));
        assert!(!toggle_awake(&mut list, "web.whatsapp.com"));
        assert_eq!(list, vec!["open.spotify.com".to_string()]);
        // Bulat balik lewat format file; duplikat di file sekali saja.
        let d = Data {
            awake: list.clone(),
            ..Data::default()
        };
        assert_eq!(parse(&render(&d)).awake, list);
        let teks = "awake\tweb.whatsapp.com\nawake\tweb.whatsapp.com\n";
        assert_eq!(parse(teks).awake.len(), 1);
        assert!(remove_awake(&mut list, 0));
        assert!(!remove_awake(&mut list, 3));
    }

    #[test]
    fn id_berikutnya_tidak_menabrak() {
        // Meta rusak/menyesatkan: next id dihitung ulang dari isi.
        let teks = "meta\t99\t1\t1\nruang\t7\tSatu-satunya\n";
        let d = parse(teks);
        assert_eq!(d.active_ruang, 7);
        assert_eq!(d.next_ruang_id, 8);
    }
    #[test]
    fn fase2_kosong_bawaan_dan_bulat_balik() {
        let d0 = Data::default();
        assert!(d0.kapsuls.is_empty() && d0.klaims.is_empty());
        assert!(d0.pantaus.is_empty() && d0.izins.is_empty());
        // Data lama (meta 3 field, tanpa record fase 2) tetap terbaca.
        let lama = "launara-data\t1\nmeta\t1\t1\t2\nruang\t1\tPribadi\n";
        let dl = parse(lama);
        assert!(dl.kapsuls.is_empty() && dl.next_kapsul_id == 1);
        let mut d = Data::default();
        d.kapsuls.push(crate::bukti::Kapsul {
            id: 1,
            ruang: 1,
            tab_id: 7,
            quote: "harga\t$14.99\nbaru".to_string(),
            url: "https://example.com/p".to_string(),
            title: "Produk".to_string(),
            unix: 123,
            ai: false,
            prompt_title: String::new(),
            prompt_text: String::new(),
            result: String::new(),
        });
        d.next_kapsul_id = 2;
        d.klaims.push(crate::bukti::Klaim {
            id: 1,
            ruang: 1,
            text: "Harga produk $14.99".to_string(),
            kapsul_ids: vec![1],
        });
        d.next_klaim_id = 2;
        d.pantaus.push(crate::bukti::Pantau {
            id: 1,
            ruang: 1,
            url: "https://example.com/p".to_string(),
            title: "Produk".to_string(),
            hash: 42,
            snippet: "Harga $14.99".to_string(),
            created_unix: 100,
            last_check_unix: 200,
            changed: true,
            prev_snippet: "Harga $14.99".to_string(),
            new_snippet: "Harga $16.99".to_string(),
            changed_unix: 200,
        });
        d.next_pantau_id = 2;
        crate::bukti::set_permission(&mut d.izins, "example.com", 2, false);
        let back = parse(&render(&d));
        assert_eq!(back.kapsuls, d.kapsuls);
        assert_eq!(back.klaims, d.klaims);
        assert_eq!(back.pantaus, d.pantaus);
        assert_eq!(back.izins, d.izins);
        assert_eq!(back.next_kapsul_id, 2);
    }

    #[test]
    fn fase3_prompt_dan_kapsul_ai_bulat_balik() {
        // Kosong secara bawaan: tidak ada prompt/kapsul contoh.
        let d0 = Data::default();
        assert!(d0.prompts.is_empty());
        assert_eq!(d0.next_prompt_id, 1);
        // Data fase 2 (meta tanpa field prompt, kapsul 8 field)
        // tetap terbaca; kapsul lama bukan kapsul AI.
        let lama = "launara-data\t1\nmeta\t1\t1\t2\t2\t1\t1\nruang\t1\tPribadi\n\
                    kapsul\t1\t1\t0\t100\tkutipan\thttps://example.com/\tJudul\n";
        let dl = parse(lama);
        assert!(dl.prompts.is_empty());
        assert_eq!(dl.kapsuls.len(), 1);
        assert!(!dl.kapsuls[0].ai);
        assert!(dl.kapsuls[0].result.is_empty());
        // Prompt berversi + kapsul AI bulat balik, escaping utuh.
        let mut d = Data::default();
        let mut pr = crate::prompt::new_prompt(1, 1, "Ringkas\tuji", "isi v1\nbaris", 100).unwrap();
        pr.edit("isi v2", 200);
        d.prompts.push(pr);
        d.next_prompt_id = 2;
        d.kapsuls.push(crate::bukti::Kapsul {
            id: 1,
            ruang: 1,
            tab_id: 3,
            quote: String::new(),
            url: "https://example.com/artikel".to_string(),
            title: "Artikel".to_string(),
            unix: 300,
            ai: true,
            prompt_title: "Ringkas uji".to_string(),
            prompt_text: "isi v2".to_string(),
            result: "Hasil tempelan\npengguna.".to_string(),
        });
        d.next_kapsul_id = 2;
        let back = parse(&render(&d));
        assert_eq!(back.prompts, d.prompts);
        assert_eq!(back.kapsuls, d.kapsuls);
        assert_eq!(back.next_prompt_id, 2);
        assert_eq!(back.prompts[0].current_no(), 2);
    }

    #[test]
    fn riwayat_global_bulat_balik() {
        let mut data = Data::default();
        assert!(push_global_history(
            &mut data.global_history,
            100,
            "https://rust-lang.org/",
            "Rust"
        ));
        assert!(push_global_history(
            &mut data.global_history,
            200,
            "https://docs.rs/",
            "Docs.rs"
        ));
        // Kunjungan ulang memindah ke paling belakang tanpa duplikat
        assert!(push_global_history(
            &mut data.global_history,
            300,
            "https://rust-lang.org/",
            "Rust Lang"
        ));
        assert_eq!(data.global_history.len(), 2);
        assert_eq!(data.global_history[1].url, "https://rust-lang.org/");
        assert_eq!(data.global_history[1].title, "Rust Lang");

        let parsed = parse(&render(&data));
        assert_eq!(parsed.global_history, data.global_history);
        assert_eq!(GLOBAL_HISTORY_MAKS, 2000);
    }

    #[test]
    fn impor_bookmark_html_dan_chromium_json() {
        let html = r#"<DL><DT><A HREF="https://rust-lang.org/?a=1&amp;b=2">Rust &amp; Docs</A><DT><A HREF="javascript:void(0)">Skip</A></DL>"#;
        let b1 = parse_netscape_bookmarks_html(html);
        assert_eq!(b1.len(), 1);
        assert_eq!(b1[0].title, "Rust & Docs");
        assert_eq!(b1[0].url, "https://rust-lang.org/?a=1&b=2");

        let json = r#"{"roots":{"bookmark_bar":{"children":[{"name":"GitHub \uD83D\uDE80","type":"url","url":"https://github.com/?a=1\u0026b=2"},{"name":"Bad\u12","type":"url","url":"https://docs.rs/"}]}}}"#;
        let b2 = parse_chromium_bookmarks_json(json);
        assert_eq!(b2.len(), 2);
        assert_eq!(b2[0].title, "GitHub 🚀");
        assert_eq!(b2[0].url, "https://github.com/?a=1&b=2");
        assert_eq!(b2[1].title, "Badu12");
        assert_eq!(b2[1].url, "https://docs.rs/");

        let mut h = Vec::new();
        assert!(!push_history(&mut h, 10, "launara://home", "Launara"));
        assert!(!push_history(
            &mut h,
            10,
            "data:text/html,<h1>x</h1>",
            "Err"
        ));
        assert!(!push_global_history(
            &mut h,
            10,
            "launara://home",
            "Launara"
        ));
    }
}
