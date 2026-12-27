//! Logika murni Fase 3: Kotak Prompt berversi per ruang (F10) dan
//! penyusunan teks "kirim halaman ke AI".
//!
//! Seluruh modul ini std saja, tanpa Win32/WebView2, sehingga
//! teruji di platform mana pun dengan `rustc --test src/prompt.rs`.
//! Catatan persistennya hidup di store.rs (record data.txt).
//!
//! Keputusan produk yang mengikat modul ini: Launara tidak menjual
//! langganan AI, tidak punya model sendiri, dan tidak mengirim isi
//! halaman ke AI tanpa tindakan eksplisit pengguna. Fungsi di sini
//! hanya menyusun teks; pengiriman selalu lewat clipboard dan
//! tempel manual pengguna di panel AI (lihat app.rs).

/// Batas karakter teks halaman yang ikut disalin saat pengguna
/// menekan "Kirim halaman ini ke AI" atau "Salin prompt + konteks
/// halaman ini". Dinyatakan apa adanya di panel dan README.
pub const KONTEKS_MAKS: usize = 6000;

/// Batas isi prompt tersimpan (karakter). Cukup untuk prompt
/// panjang, tetap menjaga data.txt ramping.
pub const PROMPT_MAKS: usize = 8000;

/// Batas hasil AI yang disimpan sebagai kapsul (karakter).
pub const HASIL_MAKS: usize = 20_000;

/// Satu versi isi prompt. Versi lama tidak pernah diubah atau
/// dihapus; suntingan dan pemulihan selalu menambah versi baru.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptVersion {
    /// Nomor versi, mulai 1, selalu naik.
    pub version: u32,
    pub unix: u64,
    pub body: String,
}

/// Satu prompt milik pengguna di satu ruang, dengan riwayat versi.
/// Kosong secara bawaan: Launara tidak menyediakan prompt contoh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    pub id: usize,
    pub ruang: usize,
    pub title: String,
    /// Urut dari versi 1 sampai terkini; tidak pernah kosong untuk
    /// prompt yang dibuat lewat `new_prompt`.
    pub versions: Vec<PromptVersion>,
}

impl Prompt {
    /// Versi terkini (nomor terbesar).
    pub fn current(&self) -> Option<&PromptVersion> {
        self.versions.iter().max_by_key(|v| v.version)
    }

    /// Isi terkini; string kosong bila riwayat rusak/kosong.
    pub fn body(&self) -> &str {
        self.current().map(|v| v.body.as_str()).unwrap_or("")
    }

    /// Nomor versi terkini; 0 bila belum ada versi.
    pub fn current_no(&self) -> u32 {
        self.current().map(|v| v.version).unwrap_or(0)
    }

    /// Sunting isi: menambah versi baru. Mengembalikan nomor versi
    /// baru, atau None bila isi kosong/sama persis dengan terkini
    /// (tidak ada versi sia-sia). Isi dipotong `PROMPT_MAKS`.
    pub fn edit(&mut self, body: &str, now: u64) -> Option<u32> {
        let body = truncate_chars(body.trim(), PROMPT_MAKS);
        if body.is_empty() || body == self.body() {
            return None;
        }
        let version = self.current_no() + 1;
        self.versions.push(PromptVersion {
            version,
            unix: now,
            body,
        });
        Some(version)
    }

    /// Pulihkan versi lama: isinya disalin menjadi versi baru di
    /// ujung riwayat, jadi riwayat tidak hilang dan nomor versi
    /// tetap naik. None bila versi tidak ada atau isinya sudah sama
    /// dengan versi terkini.
    pub fn restore(&mut self, version: u32, now: u64) -> Option<u32> {
        let body = self
            .versions
            .iter()
            .find(|v| v.version == version)
            .map(|v| v.body.clone())?;
        self.edit(&body, now)
    }
}

/// Buat prompt baru versi 1. Judul/isi kosong ditolak (None);
/// judul jatuh ke potongan isi bila pengguna mengosongkannya di
/// pemanggil, bukan di sini.
pub fn new_prompt(id: usize, ruang: usize, title: &str, body: &str, now: u64) -> Option<Prompt> {
    let title = truncate_chars(title.trim(), 120);
    let body = truncate_chars(body.trim(), PROMPT_MAKS);
    if title.is_empty() || body.is_empty() {
        return None;
    }
    Some(Prompt {
        id,
        ruang,
        title,
        versions: vec![PromptVersion {
            version: 1,
            unix: now,
            body,
        }],
    })
}

/// Hapus prompt berdasarkan id. Mengembalikan true bila terhapus.
pub fn delete_prompt(prompts: &mut Vec<Prompt>, id: usize) -> bool {
    let before = prompts.len();
    prompts.retain(|p| p.id != id);
    prompts.len() != before
}

/// Potong string ke maks `maks` karakter (bukan byte), tanpa
/// memecah karakter Unicode.
pub fn truncate_chars(s: &str, maks: usize) -> String {
    s.chars().take(maks).collect()
}

/// Susun teks yang disalin ke clipboard untuk ditempel pengguna di
/// panel AI: instruksi (prompt tersimpan, boleh kosong), lalu
/// judul + URL sumber, lalu teks terpilih atau cuplikan teks
/// halaman terbatas `KONTEKS_MAKS` karakter.
///
/// Ini hanya penyusunan teks lokal. Tidak ada yang terkirim ke
/// layanan AI sampai pengguna sendiri menempel dan mengirimnya di
/// panel AI dengan akunnya.
pub fn compose_context(
    instruction: &str,
    title: &str,
    url: &str,
    page_text: &str,
    is_selection: bool,
    en: bool,
) -> String {
    let mut out = String::new();
    let instruction = instruction.trim();
    if !instruction.is_empty() {
        out.push_str(instruction);
        out.push_str("\n\n");
    }
    if en {
        out.push_str("Source page:\n");
    } else {
        out.push_str("Halaman sumber:\n");
    }
    if !title.trim().is_empty() {
        out.push_str(title.trim());
        out.push('\n');
    }
    out.push_str(url.trim());
    out.push_str("\n\n");
    let label = match (is_selection, en) {
        (true, false) => "Teks terpilih:",
        (true, true) => "Selected text:",
        (false, false) => "Cuplikan teks halaman:",
        (false, true) => "Page text excerpt:",
    };
    out.push_str(label);
    out.push('\n');
    let text = page_text.trim();
    let truncated = text.chars().count() > KONTEKS_MAKS;
    out.push_str(&truncate_chars(text, KONTEKS_MAKS));
    if truncated {
        out.push_str(if en {
            "\n[excerpt truncated]"
        } else {
            "\n[cuplikan dipotong]"
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_baru_versi_satu_dan_suntingan_versi_baru() {
        let mut p = new_prompt(1, 1, "Ringkas", "Ringkas halaman ini.", 100).unwrap();
        assert_eq!(p.current_no(), 1);
        assert_eq!(p.body(), "Ringkas halaman ini.");
        // Suntingan isi = versi baru, versi lama tetap ada.
        assert_eq!(p.edit("Ringkas dalam 3 poin.", 200), Some(2));
        assert_eq!(p.current_no(), 2);
        assert_eq!(p.versions.len(), 2);
        assert_eq!(p.versions[0].body, "Ringkas halaman ini.");
        assert_eq!(p.versions[1].unix, 200);
        // Isi sama / kosong tidak membuat versi sia-sia.
        assert_eq!(p.edit("Ringkas dalam 3 poin.", 300), None);
        assert_eq!(p.edit("   ", 300), None);
        assert_eq!(p.versions.len(), 2);
        // Judul/isi kosong ditolak saat membuat.
        assert!(new_prompt(2, 1, "", "isi", 1).is_none());
        assert!(new_prompt(2, 1, "judul", "  ", 1).is_none());
    }

    #[test]
    fn pulihkan_versi_lama_menambah_versi_baru() {
        let mut p = new_prompt(1, 1, "Judul", "isi satu", 10).unwrap();
        p.edit("isi dua", 20);
        p.edit("isi tiga", 30);
        // Pulihkan v1: menjadi v4 berisi isi v1, riwayat utuh.
        assert_eq!(p.restore(1, 40), Some(4));
        assert_eq!(p.body(), "isi satu");
        assert_eq!(p.versions.len(), 4);
        // Pulihkan versi yang isinya sudah terkini: tidak ada versi baru.
        assert_eq!(p.restore(4, 50), None);
        // Versi tidak ada.
        assert_eq!(p.restore(99, 50), None);
        assert_eq!(p.current_no(), 4);
    }

    #[test]
    fn hapus_prompt_dan_batas_panjang() {
        let mut list = vec![
            new_prompt(1, 1, "A", "isi a", 1).unwrap(),
            new_prompt(2, 2, "B", "isi b", 1).unwrap(),
        ];
        assert!(delete_prompt(&mut list, 1));
        assert_eq!(list.len(), 1);
        assert!(!delete_prompt(&mut list, 99));
        // Isi sangat panjang dipotong batas karakter, Unicode aman.
        let panjang = "é".repeat(PROMPT_MAKS + 10);
        let p = new_prompt(3, 1, "Panjang", &panjang, 1).unwrap();
        assert_eq!(p.body().chars().count(), PROMPT_MAKS);
        assert_eq!(truncate_chars("héllo", 2), "hé");
    }

    #[test]
    fn susun_konteks_halaman_untuk_clipboard() {
        let teks = compose_context(
            "Jelaskan isi halaman ini.",
            "Contoh Judul",
            "https://example.com/artikel",
            "Isi halaman contoh.",
            false,
            false,
        );
        assert!(teks.starts_with("Jelaskan isi halaman ini."));
        assert!(teks.contains("Halaman sumber:\nContoh Judul\nhttps://example.com/artikel"));
        assert!(teks.contains("Cuplikan teks halaman:\nIsi halaman contoh."));
        // Tanpa instruksi dan teks terpilih, labelnya beda.
        let teks = compose_context("", "T", "https://example.com/", "pilihan", true, true);
        assert!(teks.starts_with("Source page:"));
        assert!(teks.contains("Selected text:\npilihan"));
        // Cuplikan dibatasi KONTEKS_MAKS karakter dan ditandai.
        let besar = "z".repeat(KONTEKS_MAKS + 500);
        let teks = compose_context("", "T", "https://example.com/", &besar, false, false);
        assert!(teks.contains("[cuplikan dipotong]"));
        assert_eq!(teks.matches('z').count(), KONTEKS_MAKS);
    }
}
