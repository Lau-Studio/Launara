//! Pengaturan Launara: konfigurasi tersimpan dan logika murni di
//! sekitarnya (mesin pencari, paksa HTTPS, bersihkan parameter
//! tracker, whitelist anti-tidur, keputusan discard, deteksi
//! first-run).
//!
//! Seluruh modul ini murni (std saja) sehingga teruji di platform
//! mana pun dengan `rustc --test src/settings.rs`. UI panel
//! Pengaturan dan first-run ada di ui.rs/app.rs; modul ini hanya
//! memutuskan nilai dan teksnya.
//!
//! Konfigurasi tersimpan di `%APPDATA%\Launara\config.txt` format
//! `kunci=nilai` per baris, berkas yang sama sejak v0.1. Kunci tak
//! dikenal diabaikan dan nilai rusak jatuh ke bawaan aman, jadi
//! config lama (hanya `theme=N`, atau theme/hemat/idle_menit)
//! tetap terbaca.

/// Mesin pencari bawaan yang bisa dipilih pengguna.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchEngine {
    DuckDuckGo,
    Google,
    Brave,
    Startpage,
}

impl SearchEngine {
    pub const ALL: [SearchEngine; 4] = [
        SearchEngine::DuckDuckGo,
        SearchEngine::Google,
        SearchEngine::Brave,
        SearchEngine::Startpage,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SearchEngine::DuckDuckGo => "DuckDuckGo",
            SearchEngine::Google => "Google",
            SearchEngine::Brave => "Brave",
            SearchEngine::Startpage => "Startpage",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            SearchEngine::DuckDuckGo => "duckduckgo",
            SearchEngine::Google => "google",
            SearchEngine::Brave => "brave",
            SearchEngine::Startpage => "startpage",
        }
    }

    pub fn from_code(code: &str) -> SearchEngine {
        match code.trim().to_ascii_lowercase().as_str() {
            "google" => SearchEngine::Google,
            "brave" => SearchEngine::Brave,
            "startpage" => SearchEngine::Startpage,
            _ => SearchEngine::DuckDuckGo,
        }
    }

    pub fn index(self) -> usize {
        SearchEngine::ALL
            .iter()
            .position(|e| *e == self)
            .unwrap_or(0)
    }

    /// Halaman awal mesin pencari ini (tombol rumah / tab baru).
    pub fn home_url(self) -> &'static str {
        match self {
            SearchEngine::DuckDuckGo => "https://duckduckgo.com/",
            SearchEngine::Google => "https://www.google.com/",
            SearchEngine::Brave => "https://search.brave.com/",
            SearchEngine::Startpage => "https://www.startpage.com/",
        }
    }

    /// URL hasil pencarian untuk kata kunci yang sudah di-encode.
    fn search_prefix(self) -> &'static str {
        match self {
            SearchEngine::DuckDuckGo => "https://duckduckgo.com/?q=",
            SearchEngine::Google => "https://www.google.com/search?q=",
            SearchEngine::Brave => "https://search.brave.com/search?q=",
            SearchEngine::Startpage => "https://www.startpage.com/sp/search?query=",
        }
    }

    pub fn search_url(self, query: &str) -> String {
        format!("{}{}", self.search_prefix(), percent_encode(query))
    }
}

/// Bahasa antarmuka yang dipilih pengguna.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Indonesia,
    English,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Language::Indonesia => "id",
            Language::English => "en",
        }
    }

    pub fn from_code(code: &str) -> Language {
        let c = code.trim();
        if c.eq_ignore_ascii_case("id") || c.eq_ignore_ascii_case("indonesia") {
            Language::Indonesia
        } else {
            Language::English
        }
    }

    pub fn is_en(self) -> bool {
        self == Language::English
    }
}

/// Layanan AI publik yang bisa dibuka di Panel AI (F10). Ini
/// daftar alamat layanan netral, bukan isi pengguna: akun yang
/// dipakai adalah akun pengguna sendiri di layanan itu. Launara
/// tidak menjual langganan AI dan tidak punya model sendiri;
/// jalur API langsung/BYOK menyusul, fase ini panel akun layanan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiService {
    ChatGpt,
    Claude,
    Gemini,
    DeepSeek,
    /// URL yang diisi sendiri oleh pengguna (config url_ai_kustom).
    Custom,
}

impl AiService {
    pub const ALL: [AiService; 5] = [
        AiService::ChatGpt,
        AiService::Claude,
        AiService::Gemini,
        AiService::DeepSeek,
        AiService::Custom,
    ];

    pub fn name(self, en: bool) -> &'static str {
        match (self, en) {
            (AiService::ChatGpt, _) => "ChatGPT",
            (AiService::Claude, _) => "Claude",
            (AiService::Gemini, _) => "Gemini",
            (AiService::DeepSeek, _) => "DeepSeek",
            (AiService::Custom, false) => "URL kustom",
            (AiService::Custom, true) => "Custom URL",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            AiService::ChatGpt => "chatgpt",
            AiService::Claude => "claude",
            AiService::Gemini => "gemini",
            AiService::DeepSeek => "deepseek",
            AiService::Custom => "kustom",
        }
    }

    pub fn from_code(code: &str) -> AiService {
        match code.trim().to_ascii_lowercase().as_str() {
            "claude" => AiService::Claude,
            "gemini" => AiService::Gemini,
            "deepseek" => AiService::DeepSeek,
            "kustom" | "custom" => AiService::Custom,
            _ => AiService::ChatGpt,
        }
    }

    pub fn index(self) -> usize {
        AiService::ALL.iter().position(|e| *e == self).unwrap_or(0)
    }

    /// Alamat layanan bawaan; None untuk URL kustom.
    pub fn home_url(self) -> Option<&'static str> {
        match self {
            AiService::ChatGpt => Some("https://chatgpt.com/"),
            AiService::Claude => Some("https://claude.ai/"),
            AiService::Gemini => Some("https://gemini.google.com/"),
            AiService::DeepSeek => Some("https://chat.deepseek.com/"),
            AiService::Custom => None,
        }
    }

    /// URL yang benar-benar dibuka panel AI. Untuk URL kustom,
    /// URL pengguna divalidasi/dinormalisasi; None bila belum
    /// diisi atau tidak masuk akal, panel menyatakan itu apa
    /// adanya dan tidak membuka apa pun.
    pub fn resolve_url(self, custom_url: &str) -> Option<String> {
        match self.home_url() {
            Some(url) => Some(url.to_string()),
            None => normalize_custom_url(custom_url),
        }
    }
}

/// Normalisasi URL kustom layanan AI yang diketik pengguna:
/// skema https:// ditambah bila belum ada, host harus masuk akal
/// (mengandung titik atau localhost), tanpa spasi. None bila
/// tidak bisa dipakai.
pub fn normalize_custom_url(input: &str) -> Option<String> {
    let text = input.trim();
    if text.is_empty() || text.contains(char::is_whitespace) {
        return None;
    }
    let url = if text.contains("://") {
        text.to_string()
    } else {
        format!("https://{text}")
    };
    let host = host_of(&url)?;
    if host.contains('.') || host == "localhost" {
        Some(url)
    } else {
        None
    }
}

/// Pilihan ambang discard yang ditawarkan UI (menit setelah tab
/// tidur). 0 = mati, dan itulah bawaannya: discard membuang halaman
/// dari memori, jadi pengguna yang mengaktifkannya sendiri.
pub const DISCARD_CHOICES: [u32; 3] = [0, 60, 120];

/// Pilihan persentase zoom halaman bawaan di Pengaturan > Tampilan.
pub const ZOOM_CHOICES: [u32; 10] = [60, 70, 80, 90, 100, 110, 125, 150, 175, 200];

/// Pilihan jeda hover (ms) untuk Intip Tautan (Link Peek); 0 = mati.
pub const LINK_PEEK_DELAY_CHOICES: [u16; 4] = [500, 700, 1000, 0];

/// Pilihan batas RAM otomatis (MB) untuk menidurkan tab terlama; 0 = mati.
pub const MEM_LIMIT_CHOICES: [u32; 6] = [0, 512, 768, 1024, 1536, 2048];

/// Seluruh pengaturan yang tersimpan di config.txt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub theme: usize,
    /// Persentase zoom halaman bawaan (50..=200, bawaan 100).
    pub default_zoom: u32,
    /// Mode Hemat aktif: tidur otomatis + meter RAM.
    pub hemat: bool,
    /// Ambang idle tidur otomatis dalam menit; 0 = tidak otomatis.
    pub idle_minutes: u32,
    /// Menit setelah tab tidur sebelum controller-nya ditutup penuh
    /// (discard); 0 = mati.
    pub discard_minutes: u32,
    /// Batas RAM otomatis (MB) sebelum tab terlama ditidurkan otomatis; 0 = mati.
    pub mem_limit_mb: u32,
    /// Mode cache RAM-only (`--disk-cache-size=1`); berlaku setelah restart.
    pub ram_cache: bool,
    /// Nonaktifkan akselerasi GPU Chromium (`--disable-gpu`); berlaku setelah restart.
    pub no_gpu: bool,
    /// Paksa mode gelap ke halaman web (`Emulation.setAutoDarkModeOverride`).
    pub force_dark: bool,
    /// Tanya lokasi simpan setiap kali mengunduh berkas.
    pub download_ask_path: bool,
    /// Folder unduhan kustom (kosong = folder Downloads bawaan Windows).
    pub download_dir: String,
    /// Posisi & ukuran jendela terakhir (0 = belum tersimpan).
    pub win_x: i32,
    pub win_y: i32,
    pub win_w: i32,
    pub win_h: i32,
    pub win_max: bool,
    pub search: SearchEngine,
    /// true = pulihkan Ruang & tab terakhir; false = mulai dari
    /// halaman awal baru di ruang Pribadi (data lama tidak dihapus).
    pub startup_restore: bool,
    pub show_bookmarks: bool,
    pub show_meter: bool,
    /// Naikkan navigasi http:// menjadi https:// (selain localhost).
    pub force_https: bool,
    /// Buang parameter tracker (utm_*, fbclid, gclid, ...) dari URL.
    pub strip_trackers: bool,
    /// Blokir request pelacak & skrip iklan pihak ketiga ringan (WebResourceRequested).
    pub block_trackers: bool,
    /// Aktifkan DNS over HTTPS (DoH) otomatis di WebView2 Local State.
    pub doh_enabled: bool,
    /// Aktifkan penyimpanan sandi & isi otomatis bawaan WebView2.
    pub password_autosave: bool,
    /// Hapus data browsing otomatis saat jendela Launara ditutup.
    pub clear_on_exit: bool,
    /// Cek pembaruan otomatis saat Launara dibuka (opt-in, bawaan mati demi Zero Telemetry).
    pub auto_update_check: bool,
    /// Blokir pemutaran media otomatis sebelum pengguna berinteraksi.
    pub block_autoplay: bool,
    pub language: Language,
    /// Layanan AI pilihan pengguna untuk Panel AI (F10).
    pub ai_service: AiService,
    /// URL kustom layanan AI, diisi pengguna; kosong secara bawaan.
    pub ai_custom_url: String,
    /// Jeda hover (ms) untuk Intip Tautan (Link Peek): 500, 700 (bawaan), 1000, atau 0 (mati).
    pub link_peek_delay_ms: u16,
    /// Tampilkan Launara Pet (companion sinkron tema).
    pub pet_enabled: bool,
    /// Mode Tenang Launara Pet (diam tanpa patroli/gelembung non-darurat).
    pub pet_calm_mode: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: 0,
            default_zoom: 100,
            hemat: true,
            idle_minutes: 15,
            discard_minutes: 0,
            mem_limit_mb: 0,
            ram_cache: false,
            no_gpu: false,
            force_dark: false,
            download_ask_path: false,
            download_dir: String::new(),
            win_x: 0,
            win_y: 0,
            win_w: 0,
            win_h: 0,
            win_max: true,
            search: SearchEngine::DuckDuckGo,
            startup_restore: true,
            show_bookmarks: true,
            show_meter: true,
            force_https: false,
            strip_trackers: false,
            block_trackers: true,
            doh_enabled: true,
            password_autosave: true,
            clear_on_exit: false,
            auto_update_check: false,
            block_autoplay: false,
            language: Language::English,
            ai_service: AiService::ChatGpt,
            ai_custom_url: String::new(),
            link_peek_delay_ms: 700,
            pet_enabled: true,
            pet_calm_mode: false,
        }
    }
}

fn parse_bool(value: &str, fallback: bool) -> bool {
    match value.trim() {
        "1" | "true" | "ya" => true,
        "0" | "false" | "tidak" => false,
        _ => fallback,
    }
}

/// Baca config.txt. Kunci tak dikenal diabaikan, nilai rusak jatuh
/// ke bawaan, jadi file lama tetap terbaca.
pub fn parse_config(content: &str) -> Config {
    let mut cfg = Config::default();
    for line in content.lines() {
        let Some((key, value)) = line.trim().split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "theme" => {
                if let Ok(n) = value.parse::<usize>() {
                    cfg.theme = n;
                }
            }
            "zoom_bawaan" => {
                if let Ok(n) = value.parse::<u32>() {
                    cfg.default_zoom = n.clamp(50, 200);
                }
            }
            "hemat" => cfg.hemat = parse_bool(value, cfg.hemat),
            "idle_menit" => {
                if let Ok(n) = value.parse::<u32>() {
                    cfg.idle_minutes = n.min(24 * 60);
                }
            }
            "idle_detik" => {
                if value.trim() == "30" {
                    cfg.idle_minutes = crate::hemat::IDLE_30S;
                }
            }
            "discard_menit" => {
                if let Ok(n) = value.parse::<u32>() {
                    cfg.discard_minutes = n.min(24 * 60);
                }
            }
            "batas_ram_mb" => {
                if let Ok(n) = value.parse::<u32>() {
                    cfg.mem_limit_mb = n.min(32768);
                }
            }
            "cache_ram" => cfg.ram_cache = parse_bool(value, cfg.ram_cache),
            "tanpa_gpu" => cfg.no_gpu = parse_bool(value, cfg.no_gpu),
            "paksa_gelap" => cfg.force_dark = parse_bool(value, cfg.force_dark),
            "tanya_simpan" => cfg.download_ask_path = parse_bool(value, cfg.download_ask_path),
            "folder_unduh" => cfg.download_dir = value.to_string(),
            "win_x" => {
                if let Ok(n) = value.parse::<i32>() {
                    cfg.win_x = n;
                }
            }
            "win_y" => {
                if let Ok(n) = value.parse::<i32>() {
                    cfg.win_y = n;
                }
            }
            "win_w" => {
                if let Ok(n) = value.parse::<i32>() {
                    cfg.win_w = n.clamp(0, 16000);
                }
            }
            "win_h" => {
                if let Ok(n) = value.parse::<i32>() {
                    cfg.win_h = n.clamp(0, 16000);
                }
            }
            "win_max" => cfg.win_max = parse_bool(value, cfg.win_max),
            "mesin_cari" => cfg.search = SearchEngine::from_code(value),
            "awal_pulihkan" => cfg.startup_restore = parse_bool(value, cfg.startup_restore),
            "tampil_bookmark" => cfg.show_bookmarks = parse_bool(value, cfg.show_bookmarks),
            "tampil_meter" => cfg.show_meter = parse_bool(value, cfg.show_meter),
            "paksa_https" => cfg.force_https = parse_bool(value, cfg.force_https),
            "bersihkan_tracker" => cfg.strip_trackers = parse_bool(value, cfg.strip_trackers),
            "blokir_pelacak" => cfg.block_trackers = parse_bool(value, cfg.block_trackers),
            "doh" => cfg.doh_enabled = parse_bool(value, cfg.doh_enabled),
            "simpan_sandi" => cfg.password_autosave = parse_bool(value, cfg.password_autosave),
            "hapus_saat_keluar" => cfg.clear_on_exit = parse_bool(value, cfg.clear_on_exit),
            "cek_update_otomatis" => {
                cfg.auto_update_check = parse_bool(value, cfg.auto_update_check)
            }
            "blokir_autoplay" => cfg.block_autoplay = parse_bool(value, cfg.block_autoplay),
            "bahasa" => cfg.language = Language::from_code(value),
            "layanan_ai" => cfg.ai_service = AiService::from_code(value),
            "url_ai_kustom" => cfg.ai_custom_url = value.to_string(),
            "intip_tautan_ms" => {
                if let Ok(n) = value.parse::<u16>() {
                    cfg.link_peek_delay_ms = match n {
                        0 | 500 | 700 | 1000 => n,
                        _ => 700,
                    };
                }
            }
            "pet_aktif" => cfg.pet_enabled = parse_bool(value, cfg.pet_enabled),
            "pet_tenang" => cfg.pet_calm_mode = parse_bool(value, cfg.pet_calm_mode),
            _ => {}
        }
    }
    cfg
}

/// Tulis config.txt. Semua kunci selalu ditulis supaya tidak ada
/// pengaturan yang hilang saat salah satu diubah.
pub fn render_config(cfg: &Config) -> String {
    let b = |v: bool| if v { 1 } else { 0 };
    let idle_line = if cfg.idle_minutes == crate::hemat::IDLE_30S {
        "idle_detik=30".to_string()
    } else {
        format!("idle_menit={}", cfg.idle_minutes)
    };
    format!(
        "theme={}\nzoom_bawaan={}\nhemat={}\n{}\ndiscard_menit={}\nbatas_ram_mb={}\ncache_ram={}\ntanpa_gpu={}\npaksa_gelap={}\ntanya_simpan={}\nfolder_unduh={}\nwin_x={}\nwin_y={}\nwin_w={}\nwin_h={}\nwin_max={}\nmesin_cari={}\nawal_pulihkan={}\ntampil_bookmark={}\ntampil_meter={}\npaksa_https={}\nbersihkan_tracker={}\nblokir_pelacak={}\ndoh={}\nsimpan_sandi={}\nhapus_saat_keluar={}\ncek_update_otomatis={}\nblokir_autoplay={}\nbahasa={}\nlayanan_ai={}\nurl_ai_kustom={}\nintip_tautan_ms={}\npet_aktif={}\npet_tenang={}\n",
        cfg.theme,
        cfg.default_zoom,
        b(cfg.hemat),
        idle_line,
        cfg.discard_minutes,
        cfg.mem_limit_mb,
        b(cfg.ram_cache),
        b(cfg.no_gpu),
        b(cfg.force_dark),
        b(cfg.download_ask_path),
        cfg.download_dir,
        cfg.win_x,
        cfg.win_y,
        cfg.win_w,
        cfg.win_h,
        b(cfg.win_max),
        cfg.search.code(),
        b(cfg.startup_restore),
        b(cfg.show_bookmarks),
        b(cfg.show_meter),
        b(cfg.force_https),
        b(cfg.strip_trackers),
        b(cfg.block_trackers),
        b(cfg.doh_enabled),
        b(cfg.password_autosave),
        b(cfg.clear_on_exit),
        b(cfg.auto_update_check),
        b(cfg.block_autoplay),
        cfg.language.code(),
        cfg.ai_service.code(),
        cfg.ai_custom_url,
        cfg.link_peek_delay_ms,
        b(cfg.pet_enabled),
        b(cfg.pet_calm_mode),
    )
}

/// First-run hanya bila config.txt belum ada sama sekali. Pengguna
/// lama yang config-nya sudah ada (walau isinya rusak) tidak
/// melihatnya lagi; isi rusak jatuh ke bawaan lewat parse_config.
pub fn is_first_run(config_exists: bool) -> bool {
    !config_exists
}

fn percent_encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Host dari URL, dinormalisasi: huruf kecil, tanpa port, tanpa
/// awalan `www.`. Mengembalikan None untuk URL tanpa host yang
/// masuk akal (about:blank, teks bebas, dan sebagainya).
pub fn host_of(url: &str) -> Option<String> {
    let rest = url.trim().split("://").nth(1)?;
    let authority = rest.split(['/', '?', '#']).next()?;
    // Buang userinfo bila ada.
    let authority = authority.rsplit('@').next()?;
    // Buang port; IPv6 dalam kurung siku dipertahankan apa adanya.
    let host = if let Some(end) = authority.find(']') {
        &authority[..=end]
    } else {
        authority.split(':').next()?
    };
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    if host.is_empty() || host.contains(char::is_whitespace) {
        None
    } else {
        Some(host)
    }
}

/// Normalisasi domain yang diketik pengguna untuk whitelist:
/// menerima "web.whatsapp.com", "https://web.whatsapp.com/chat",
/// "www.spotify.com" dan sebagainya. None bila tidak masuk akal.
pub fn normalize_domain(input: &str) -> Option<String> {
    let text = input.trim();
    if text.is_empty() {
        return None;
    }
    if text.contains("://") {
        return host_of(text);
    }
    host_of(&format!("https://{text}"))
}

/// Apakah host ini dilindungi whitelist? Cocok bila host sama
/// persis dengan domain whitelist atau subdomain-nya, jadi
/// whitelist "whatsapp.com" melindungi "web.whatsapp.com", tetapi
/// tidak melindungi "bukanwhatsapp.com".
pub fn is_whitelisted(whitelist: &[String], url: &str) -> bool {
    let Some(host) = host_of(url) else {
        return false;
    };
    whitelist.iter().any(|domain| {
        host == *domain
            || host
                .strip_suffix(domain.as_str())
                .is_some_and(|prefix| prefix.ends_with('.'))
    })
}

/// Parameter tracker yang dibuang bila opsi bersihkan tracker aktif.
/// Awalan `utm_` ditangani terpisah; daftar ini nama persisnya.
pub const TRACKER_PARAMS: &[&str] = &[
    "fbclid",
    "gclid",
    "dclid",
    "gbraid",
    "wbraid",
    "msclkid",
    "mc_cid",
    "mc_eid",
    "igshid",
    "twclid",
    "ttclid",
    "li_fat_id",
    "_hsenc",
    "_hsmi",
    "vero_id",
    "oly_anon_id",
    "oly_enc_id",
    "__s",
    "rb_clickid",
    "s_cid",
    "yclid",
    "zanpid",
];

fn is_tracker_param(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.starts_with("utm_") || TRACKER_PARAMS.contains(&name.as_str())
}

/// Buang parameter tracker dari URL HTTP(S), mempertahankan parameter
/// lain dan fragment apa adanya. URL non-HTTP(S) (`data:`, `javascript:`,
/// `chrome-extension:`, `about:`, dll.) atau URL tanpa parameter tracker
/// dikembalikan utuh tanpa perubahan.
pub fn strip_trackers(url: &str) -> String {
    let trimmed = url.trim_start();
    let is_http = trimmed
        .get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("http://"))
        || trimmed
            .get(..8)
            .is_some_and(|p| p.eq_ignore_ascii_case("https://"));
    if !is_http {
        return url.to_string();
    }
    let (before_fragment, fragment) = match url.split_once('#') {
        Some((a, b)) => (a, Some(b)),
        None => (url, None),
    };
    let Some((base, query)) = before_fragment.split_once('?') else {
        return url.to_string();
    };
    let mut kept: Vec<&str> = Vec::new();
    let mut removed_any = false;
    for pair in query.split('&') {
        let name = pair.split('=').next().unwrap_or("");
        if !name.is_empty() && is_tracker_param(name) {
            removed_any = true;
        } else if !pair.is_empty() {
            kept.push(pair);
        }
    }
    if !removed_any {
        return url.to_string();
    }
    let mut out = base.to_string();
    if !kept.is_empty() {
        out.push('?');
        out.push_str(&kept.join("&"));
    }
    if let Some(fragment) = fragment {
        out.push('#');
        out.push_str(fragment);
    }
    out
}

fn is_private_lan_host(host: &str) -> bool {
    if host == "localhost"
        || host == "[::1]"
        || host.ends_with(".local")
        || host.starts_with("127.")
        || host.starts_with("192.168.")
        || host.starts_with("10.")
    {
        return true;
    }
    if let Some(rest) = host.strip_prefix("172.") {
        if let Some((second, _)) = rest.split_once('.') {
            if let Ok(n) = second.parse::<u8>() {
                if (16..=31).contains(&n) {
                    return true;
                }
            }
        }
    }
    false
}

/// Naikkan http:// menjadi https://, kecuali localhost, `.local`, dan
/// rentang IP privat RFC1918 (`10.x`, `172.16-31.x`, `192.168.x`, `127.x`).
pub fn force_https(url: &str) -> String {
    let Some(rest) = url.strip_prefix("http://") else {
        return url.to_string();
    };
    match host_of(url).as_deref() {
        Some(host) if is_private_lan_host(host) => url.to_string(),
        _ => format!("https://{rest}"),
    }
}

/// Terapkan opsi privasi URL berdasarkan flag langsung (dipakai juga di `NavigationStarting`).
pub fn apply_url_privacy_flags(url: &str, force_https_on: bool, strip_trackers_on: bool) -> String {
    let mut out = url.to_string();
    if strip_trackers_on {
        out = strip_trackers(&out);
    }
    if force_https_on {
        out = force_https(&out);
    }
    out
}

/// Template resolver DNS over HTTPS Cloudflare saat DoH diaktifkan.
pub const DOH_CLOUDFLARE_TEMPLATE: &str = "https://cloudflare-dns.com/dns-query";

/// Sinkronkan preferensi DNS over HTTPS (`dns_over_https.mode`) pada berkas
/// `EBWebView\Local State` milik WebView2 (tanpa dependensi serde).
/// WebView2 selalu menempatkan Chromium User Data Directory di bawah subfolder
/// `EBWebView` di dalam `userDataFolder`.
pub fn sync_doh_local_state(user_data_dir: &std::path::Path, enabled: bool) {
    let eb_dir = if user_data_dir
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("EBWebView"))
    {
        user_data_dir.to_path_buf()
    } else {
        let legacy = user_data_dir.join("Local State");
        if std::fs::metadata(&legacy).is_ok_and(|m| m.is_file() && m.len() <= 64) {
            let _ = std::fs::remove_file(&legacy);
        }
        user_data_dir.join("EBWebView")
    };
    let _ = std::fs::create_dir_all(&eb_dir);
    let path = eb_dir.join("Local State");
    let mode = if enabled { "secure" } else { "off" };
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let updated = patch_doh_json(&existing, mode);
    let tmp = eb_dir.join("Local State.tmp");
    if std::fs::write(&tmp, updated).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

fn skip_json_string_bytes(b: &[u8], quote_idx: usize) -> Option<usize> {
    if b.get(quote_idx) != Some(&b'"') {
        return None;
    }
    let mut i = quote_idx + 1;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 2,
            b'"' => return Some(i + 1),
            _ => i += 1,
        }
    }
    None
}

fn skip_json_value_bytes(b: &[u8], val_idx: usize) -> Option<usize> {
    let first = *b.get(val_idx)?;
    match first {
        b'"' => skip_json_string_bytes(b, val_idx),
        b'{' | b'[' => {
            let (open, close) = if first == b'{' {
                (b'{', b'}')
            } else {
                (b'[', b']')
            };
            let mut depth = 0i32;
            let mut i = val_idx;
            while i < b.len() {
                let c = b[i];
                if c == b'"' {
                    i = skip_json_string_bytes(b, i)?;
                    continue;
                }
                if c == open {
                    depth += 1;
                } else if c == close {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i + 1);
                    }
                }
                i += 1;
            }
            None
        }
        _ => {
            let mut i = val_idx;
            while i < b.len() && !matches!(b[i], b',' | b'}' | b']' | b' ' | b'\t' | b'\r' | b'\n')
            {
                i += 1;
            }
            (i > val_idx).then_some(i)
        }
    }
}

fn find_top_json_member_span(s: &str, target_key: &str) -> Option<(usize, usize)> {
    let b = s.as_bytes();
    let mut i = 0usize;
    let mut depth = 0i32;
    while i < b.len() {
        match b[i] {
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                depth -= 1;
                i += 1;
            }
            b'"' if depth == 1 => {
                let str_end = skip_json_string_bytes(b, i)?;
                let raw_key = &s[i + 1..str_end - 1];
                let mut j = str_end;
                while j < b.len() && b[j].is_ascii_whitespace() {
                    j += 1;
                }
                if b.get(j) == Some(&b':') {
                    j += 1;
                    while j < b.len() && b[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    let val_end = skip_json_value_bytes(b, j)?;
                    if raw_key == target_key {
                        return Some((i, val_end));
                    }
                    i = val_end;
                } else {
                    i = str_end;
                }
            }
            b'"' => {
                i = skip_json_string_bytes(b, i)?;
            }
            _ => i += 1,
        }
    }
    None
}

fn patch_doh_json(raw: &str, mode: &str) -> String {
    let trimmed = raw.trim();
    let snippet = if mode == "secure" {
        format!(
            "\"dns_over_https\":{{\"mode\":\"secure\",\"templates\":\"{DOH_CLOUDFLARE_TEMPLATE}\"}}"
        )
    } else {
        format!("\"dns_over_https\":{{\"mode\":\"{mode}\"}}")
    };
    if trimmed.is_empty() || !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return format!("{{{snippet}}}");
    }
    if let Some((start, end)) = find_top_json_member_span(trimmed, "dns_over_https") {
        let mut out = String::with_capacity(trimmed.len() + 32);
        out.push_str(&trimmed[..start]);
        out.push_str(&snippet);
        out.push_str(&trimmed[end..]);
        return out;
    }
    let inner = trimmed[1..trimmed.len() - 1].trim();
    if inner.is_empty() {
        format!("{{{snippet}}}")
    } else {
        format!("{{{inner},{snippet}}}")
    }
}

/// Terapkan opsi privasi URL yang aktif, urutan: bersihkan tracker
/// lalu paksa HTTPS. Dipakai untuk navigasi yang dimulai pengguna
/// (address bar, bookmark, tautan jendela baru), bukan redirect
/// situs sendiri.
pub fn apply_url_privacy(cfg: &Config, url: &str) -> String {
    let mut out = url.to_string();
    if cfg.strip_trackers {
        out = strip_trackers(&out);
    }
    if cfg.force_https {
        out = force_https(&out);
    }
    out
}

/// Ubah teks address bar menjadi URL: URL langsung bila mirip
/// alamat, selain itu pencarian mesin pencari pilihan pengguna.
/// Mengembalikan (url, apakah_pencarian) untuk catatan Jejak Tab.
pub fn resolve_address(input: &str, engine: SearchEngine) -> (String, bool) {
    let text = input.trim();
    if text.is_empty() {
        return (engine.home_url().to_string(), false);
    }
    if text.contains("://") || text.starts_with("about:") {
        return (text.to_string(), false);
    }
    let looks_like_host =
        !text.contains(' ') && (text.contains('.') || text.starts_with("localhost"));
    if looks_like_host {
        return (format!("https://{text}"), false);
    }
    (engine.search_url(text), true)
}

/// Daftar domain pelacak & jaringan iklan pihak ketiga yang aman
/// diblokir pada tingkat jaringan (`WebResourceRequested`) tanpa
/// merusak situs utama.
pub const TRACKER_AD_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "adservice.google.com",
    "fundingchoicesmessages.google.com",
    "ads.youtube.com",
    "connect.facebook.net",
    "pixel.facebook.com",
    "analytics.tiktok.com",
    "ads.tiktok.com",
    "ads-twitter.com",
    "analytics.twitter.com",
    "ads.linkedin.com",
    "px.ads.linkedin.com",
    "snap.licdn.com",
    "sc-static.net",
    "tr.snapchat.com",
    "ct.pinterest.com",
    "ads.pinterest.com",
    "analytics.pinterest.com",
    "ads.reddit.com",
    "alb.reddit.com",
    "events.redditmedia.com",
    "bat.bing.com",
    "clarity.ms",
    "hotjar.com",
    "mixpanel.com",
    "segment.io",
    "segment.com",
    "amplitude.com",
    "fullstory.com",
    "heapanalytics.com",
    "pendo.io",
    "newrelic.com",
    "nr-data.net",
    "scorecardresearch.com",
    "quantserve.com",
    "quantcount.com",
    "criteo.com",
    "criteo.net",
    "outbrain.com",
    "taboola.com",
    "amazon-adsystem.com",
    "adnxs.com",
    "appnexus.com",
    "rubiconproject.com",
    "pubmatic.com",
    "openx.net",
    "openx.org",
    "casalemedia.com",
    "smartadserver.com",
    "sascdn.com",
    "adsrvr.org",
    "moatads.com",
    "doubleverify.com",
    "adsafeprotected.com",
    "branch.io",
    "appsflyer.com",
    "adjust.com",
    "popads.net",
    "propellerads.com",
    "mgid.com",
    "revcontent.com",
    "zemanta.com",
    "sharethrough.com",
    "indexww.com",
    "33across.com",
    "bidswitch.net",
    "demdex.net",
    "omtrdc.net",
    "krxd.net",
    "bluekai.com",
    "exelator.com",
    "rlcdn.com",
    "mathtag.com",
    "mediamath.com",
    "turn.com",
    "agkn.com",
    "eyeota.net",
    "tapad.com",
    "liadm.com",
    "id5-sync.com",
    "ads.yahoo.com",
    "adcolony.com",
    "unityads.unity3d.com",
    "applovin.com",
    "vungle.com",
    "inmobi.com",
    "chartboost.com",
    "ironsrc.com",
    "flurry.com",
    "bugsnag.com",
    "logrocket.com",
    "mouseflow.com",
    "crazyegg.com",
    "optimizely.com",
    "kissmetrics.com",
    "kissinsights.com",
    "mc.yandex.ru",
    "yandexadexchange.net",
    "adroll.com",
    "perfectaudience.com",
    "teads.tv",
    "gumgum.com",
    "sovrn.com",
    "lijit.com",
    "yieldmo.com",
    "triplelift.com",
    "media.net",
    "adblade.com",
    "adsterra.com",
    "exoclick.com",
    "juicyads.com",
    "trafficjunky.net",
    "popcash.net",
    "hilltopads.net",
    "onclickads.net",
    "adnow.com",
    "adskeeper.co.uk",
    "dable.io",
    "innity.com",
    "mediavine.com",
    "adthrive.com",
    "ezoic.net",
    "ezojs.com",
    "adform.net",
    "adition.com",
    "admixer.net",
    "adtechus.com",
    "advertising.com",
    "aniview.com",
    "apester.com",
    "awin1.com",
    "bannerflow.com",
    "betweendigital.com",
    "bidr.io",
    "bnmla.com",
    "bttrack.com",
    "buysellads.com",
    "carbonads.net",
    "clickadu.com",
    "clksite.com",
    "connextra.com",
    "contextweb.com",
    "conversantmedia.com",
    "dotomi.com",
    "dtscout.com",
    "emxdgt.com",
    "everesttech.net",
    "exponential.com",
    "flashtalking.com",
    "fmpub.net",
    "fyber.com",
    "getclicky.com",
    "imrworldwide.com",
    "innovid.com",
    "intentiq.com",
    "ipredictive.com",
    "jivox.com",
    "kargo.com",
    "liveintent.com",
    "lkqd.net",
    "lockerdome.com",
    "loopme.me",
    "mediaforge.com",
    "ml314.com",
    "mookie1.com",
    "mxptint.net",
    "myvisualiq.net",
    "nativo.com",
    "navegg.com",
    "netmng.com",
    "nexac.com",
    "ntv.io",
    "omnitagjs.com",
    "onaudience.com",
    "onead.com.tw",
    "onetrust.com",
    "cookielaw.org",
    "owneriq.net",
    "parrable.com",
    "perfectmarket.com",
    "permutive.com",
    "petametrics.com",
    "pippio.com",
    "pixfuture.com",
    "playwire.com",
    "plista.com",
    "polarcdn.com",
    "postrelease.com",
    "powerlinks.com",
    "primis.tech",
    "pro-market.net",
    "pub.network",
    "r42tag.com",
    "retargetly.com",
    "revjet.com",
    "rfihub.com",
    "richaudience.com",
    "rtbhouse.com",
    "rtk.io",
    "rutarget.ru",
    "s-onetag.com",
    "sail-horizon.com",
    "scarabresearch.com",
    "seedtag.com",
    "servebom.com",
    "serving-sys.com",
    "shareaholic.com",
    "simpli.fi",
    "siteimproveanalytics.com",
    "sitescout.com",
    "skimresources.com",
    "smaato.net",
    "smartclip.net",
    "sonobi.com",
    "spotxchange.com",
    "springserve.com",
    "stackadapt.com",
    "statcounter.com",
    "steelhousemedia.com",
    "stickyadstv.com",
    "strpst.com",
    "sumo.com",
    "sundaysky.com",
    "superawesome.tv",
    "adsymptotic.com",
    "bizographics.com",
    "hs-analytics.net",
    "hsadspixel.net",
    "mktoresp.com",
    "pardot.com",
    "marketo.net",
];

/// Filter pola URL iklan YouTube (apex + subdomain) untuk `AddWebResourceRequestedFilter`.
/// Tidak pernah menyentuh `googlevideo.com/videoplayback` agar video tetap lancar.
pub const YOUTUBE_AD_URL_FILTERS: &[&str] = &[
    "*://youtube.com/pagead/*",
    "*://*.youtube.com/pagead/*",
    "*://youtube.com/api/stats/ads*",
    "*://*.youtube.com/api/stats/ads*",
    "*://youtube.com/ptracking*",
    "*://*.youtube.com/ptracking*",
    "*://youtube.com/get_midroll_info*",
    "*://*.youtube.com/get_midroll_info*",
];

/// Filter pola path/skrip iklan pihak ketiga agar cabang URL di `should_block_resource`
/// benar-benar tercapai di `WebResourceRequested` runtime.
pub const AD_URL_PATH_FILTERS: &[&str] = &[
    "*://*/pagead/*",
    "*://*/adservice/*",
    "*://*/adserver/*",
    "*://*/doubleclick/*",
    "*://*/popunder*",
    "*://*/adframe*",
    "*://*/ads/ga-audiences*",
    "*://*/*prebid.js*",
];

fn tracker_domain_set() -> &'static std::collections::HashSet<&'static str> {
    static SET: std::sync::OnceLock<std::collections::HashSet<&'static str>> =
        std::sync::OnceLock::new();
    SET.get_or_init(|| TRACKER_AD_DOMAINS.iter().copied().collect())
}

fn host_matches(host: &str, domain: &str) -> bool {
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|prefix| prefix.ends_with('.'))
}

fn host_in_tracker_set(host: &str) -> bool {
    let set = tracker_domain_set();
    let mut cur = host;
    loop {
        if set.contains(cur) {
            return true;
        }
        let Some(dot) = cur.find('.') else {
            return false;
        };
        cur = &cur[dot + 1..];
    }
}

/// True bila `url` berada di host YouTube (desktop, mobile, atau YouTube Music).
pub fn is_youtube_host(url: &str) -> bool {
    let Some(h) = host_of(url) else {
        return false;
    };
    matches!(
        h.as_str(),
        "youtube.com" | "m.youtube.com" | "music.youtube.com"
    )
}

/// True bila `req_url` adalah endpoint iklan YouTube (bukan stream video utama).
pub fn is_youtube_ad_url(req_url: &str) -> bool {
    let lower = req_url.to_ascii_lowercase();
    if lower.contains("googlevideo.com/videoplayback") {
        return false;
    }
    let Some(h) = host_of(&lower) else {
        return false;
    };
    if !host_matches(&h, "youtube.com") {
        return false;
    }
    lower.contains("/pagead/")
        || lower.contains("/api/stats/ads")
        || lower.contains("/ptracking")
        || lower.contains("/get_midroll_info")
}

/// Putuskan apakah sub-resource `req_url` pada halaman `page_url`
/// perlu diblokir oleh pemblokir pelacak & iklan.
/// - Tidak memblokir jika fitur mati atau `page_url` ada di daftar
///   pengecualian (`allowed_domains`).
/// - Memblokir endpoint iklan YouTube khusus walau first-party.
/// - Tidak pernah memblokir resource first-party non-iklan.
pub fn should_block_resource(
    req_url: &str,
    page_url: &str,
    enabled: bool,
    allowed_domains: &[String],
) -> bool {
    if !enabled {
        return false;
    }
    if is_whitelisted(allowed_domains, page_url) {
        return false;
    }
    if is_youtube_ad_url(req_url) {
        return true;
    }
    let Some(req_host) = host_of(req_url) else {
        return false;
    };
    if let Some(page_host) = host_of(page_url) {
        if host_matches(&req_host, &page_host) || host_matches(&page_host, &req_host) {
            return false;
        }
    }
    if host_in_tracker_set(&req_host) {
        return true;
    }
    let lower = req_url.to_ascii_lowercase();
    lower.contains("/pagead/")
        || lower.contains("/adservice/")
        || lower.contains("/adserver/")
        || lower.contains("/doubleclick/")
        || lower.contains("/popunder")
        || lower.contains("/adframe")
        || lower.contains("/ads/ga-audiences")
        || lower.contains("prebid.js")
}

/// Bersihkan selector CSS hasil Element Picker (Zap Mode) agar aman disuntikkan ke `<style>`.
pub fn sanitize_css_selector(sel: &str) -> Option<String> {
    let trimmed = sel.trim();
    if trimmed.is_empty() || trimmed.len() > 240 {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("</style")
        || trimmed.ends_with('\\')
        || trimmed
            .chars()
            .any(|c| c.is_control() || matches!(c, '{' | '}' | '<' | '>' | ';' | ','))
    {
        return None;
    }
    if matches!(
        lower.as_str(),
        "*" | "html"
            | "body"
            | "head"
            | "div"
            | "span"
            | "p"
            | "a"
            | "img"
            | "section"
            | "article"
            | "main"
            | "header"
            | "footer"
            | "nav"
            | "ul"
            | "li"
            | "table"
            | "form"
            | "input"
            | "button"
            | "video"
            | "iframe"
    ) {
        return None;
    }
    Some(trimmed.to_string())
}

/// Parse aturan Element Picker lokal (`domain\tselector` per baris).
pub fn parse_adblock_rules(content: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in content.lines() {
        let Some((dom, sel)) = line.split_once('\t') else {
            continue;
        };
        let d = dom.trim().to_ascii_lowercase();
        let Some(s) = sanitize_css_selector(sel) else {
            continue;
        };
        if !d.is_empty() && !out.iter().any(|(ed, es)| ed == &d && es == &s) {
            out.push((d, s));
        }
    }
    out
}

/// Serialize aturan Element Picker lokal ke format `domain\tselector`.
pub fn render_adblock_rules(rules: &[(String, String)]) -> String {
    let mut out = String::new();
    for (dom, sel) in rules {
        if let Some(clean_sel) = sanitize_css_selector(sel) {
            out.push_str(dom.trim());
            out.push('\t');
            out.push_str(&clean_sel);
            out.push('\n');
        }
    }
    out
}

/// Susun JS aman untuk menyembunyikan selector Zap kustom pada domain aktif.
pub fn build_custom_hide_js(selectors: &[String]) -> Option<String> {
    let valid: Vec<String> = selectors
        .iter()
        .filter_map(|s| sanitize_css_selector(s))
        .collect();
    if valid.is_empty() {
        return None;
    }
    let css = format!(
        "{}{{display:none!important;visibility:hidden!important;}}",
        valid.join(",")
    );
    let escaped = css
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\'', "\\'");
    Some(format!(
        "(function(){{try{{let st=document.getElementById('launara-zap-css');if(!st){{st=document.createElement('style');st.id='launara-zap-css';(document.head||document.documentElement).appendChild(st);}}st.textContent=\"{escaped}\";}}catch(e){{}}}})();"
    ))
}

/// Apakah tab tidur ini layak di-discard (controller ditutup penuh)
/// sekarang? Hanya tab yang sudah tidur/hemat, bukan tab aktif,
/// bukan domain whitelist, dan sudah tidur melewati ambang.
/// `slept_secs` = lama tab dalam keadaan tidur; None = belum tidur.
pub fn should_discard(
    discard_minutes: u32,
    is_active: bool,
    whitelisted: bool,
    slept_secs: Option<u64>,
) -> bool {
    if discard_minutes == 0 || is_active || whitelisted {
        return false;
    }
    match slept_secs {
        Some(secs) => secs >= discard_minutes as u64 * 60,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_bulat_balik_dan_lama_terbaca() {
        let cfg = Config {
            theme: 5,
            default_zoom: 125,
            hemat: false,
            idle_minutes: 30,
            discard_minutes: 120,
            mem_limit_mb: 1024,
            ram_cache: true,
            no_gpu: true,
            force_dark: true,
            download_ask_path: true,
            download_dir: "D:\\Downloads".to_string(),
            win_x: 100,
            win_y: 80,
            win_w: 1280,
            win_h: 720,
            win_max: false,
            search: SearchEngine::Brave,
            startup_restore: false,
            show_bookmarks: false,
            show_meter: false,
            force_https: true,
            strip_trackers: true,
            block_trackers: false,
            doh_enabled: false,
            password_autosave: false,
            clear_on_exit: true,
            auto_update_check: true,
            block_autoplay: true,
            language: Language::Indonesia,
            ai_service: AiService::Claude,
            ai_custom_url: "https://example.com/ai".to_string(),
            link_peek_delay_ms: 500,
            pet_enabled: true,
            pet_calm_mode: false,
        };
        assert_eq!(parse_config(&render_config(&cfg)), cfg);
        assert_eq!(Config::default().language, Language::English);
        assert!(!Config::default().auto_update_check);
        assert_eq!(force_https("http://10.0.0.5/app"), "http://10.0.0.5/app");
        assert_eq!(
            force_https("http://172.20.1.2:8080"),
            "http://172.20.1.2:8080"
        );
        assert_eq!(
            force_https("http://printer.local/"),
            "http://printer.local/"
        );
        assert_eq!(force_https("http://172.32.0.1/"), "https://172.32.0.1/");
        let patched_secure = patch_doh_json("{}", "secure");
        assert!(patched_secure.contains("\"mode\":\"secure\""));
        assert!(patched_secure.contains(DOH_CLOUDFLARE_TEMPLATE));
        assert!(patch_doh_json(
            "{\"a\":1,\"dns_over_https\":{\"mode\":\"secure\",\"templates\":\"https://cloudflare-dns.com/dns-query\"}}",
            "off"
        )
        .contains("\"mode\":\"off\""));
        // Config v0.1 dan v0.3 tetap terbaca, sisanya bawaan.
        let lama = parse_config("theme=3\n");
        assert_eq!(lama.theme, 3);
        assert!(lama.hemat);
        assert_eq!(lama.discard_minutes, 0);
        assert_eq!(lama.search, SearchEngine::DuckDuckGo);
        let lama = parse_config("theme=2\nhemat=0\nidle_menit=5\n");
        assert_eq!(lama.theme, 2);
        assert!(!lama.hemat);
        assert_eq!(lama.idle_minutes, 5);
        assert!(lama.startup_restore);
    }

    #[test]
    fn config_rusak_jatuh_ke_bawaan_aman() {
        let cfg = parse_config(
            "theme=abc\nhemat=maybe\ndiscard_menit=-1\nmesin_cari=bing\nbahasa=fr\nasing=1\n",
        );
        assert_eq!(cfg, Config::default());
        assert_eq!(parse_config("discard_menit=99999").discard_minutes, 24 * 60);
    }

    #[test]
    fn first_run_hanya_bila_config_belum_ada() {
        assert!(is_first_run(false));
        assert!(!is_first_run(true));
    }

    #[test]
    fn url_pencarian_tiap_mesin() {
        assert_eq!(
            SearchEngine::DuckDuckGo.search_url("harga prop"),
            "https://duckduckgo.com/?q=harga%20prop"
        );
        assert_eq!(
            SearchEngine::Google.search_url("harga prop"),
            "https://www.google.com/search?q=harga%20prop"
        );
        assert_eq!(
            SearchEngine::Brave.search_url("harga prop"),
            "https://search.brave.com/search?q=harga%20prop"
        );
        assert_eq!(
            SearchEngine::Startpage.search_url("harga prop"),
            "https://www.startpage.com/sp/search?query=harga%20prop"
        );
    }

    #[test]
    fn alamat_vs_pencarian_per_mesin() {
        assert_eq!(
            resolve_address("example.com", SearchEngine::Google),
            ("https://example.com".to_string(), false)
        );
        assert_eq!(
            resolve_address("harga prop pack", SearchEngine::Google),
            (
                "https://www.google.com/search?q=harga%20prop%20pack".to_string(),
                true
            )
        );
        assert_eq!(
            resolve_address("  ", SearchEngine::Brave),
            ("https://search.brave.com/".to_string(), false)
        );
        assert_eq!(
            resolve_address("localhost:8080", SearchEngine::DuckDuckGo),
            ("https://localhost:8080".to_string(), false)
        );
    }

    #[test]
    fn host_dan_whitelist() {
        assert_eq!(
            host_of("https://www.Web.WhatsApp.com:443/chat?x=1").as_deref(),
            Some("web.whatsapp.com")
        );
        assert_eq!(host_of("about:blank"), None);
        assert_eq!(
            normalize_domain("https://open.spotify.com/browse").as_deref(),
            Some("open.spotify.com")
        );
        assert_eq!(
            normalize_domain("www.example.com").as_deref(),
            Some("example.com")
        );
        assert_eq!(normalize_domain("   "), None);

        let list = vec!["whatsapp.com".to_string(), "open.spotify.com".to_string()];
        assert!(is_whitelisted(&list, "https://web.whatsapp.com/"));
        assert!(is_whitelisted(&list, "https://whatsapp.com/"));
        assert!(is_whitelisted(&list, "https://open.spotify.com/"));
        // Subdomain dari subdomain tetap dilindungi domain induknya,
        // tetapi nama mirip tanpa titik pemisah tidak.
        assert!(!is_whitelisted(&list, "https://bukanwhatsapp.com/"));
        assert!(!is_whitelisted(&list, "https://spotify.com/"));
        assert!(!is_whitelisted(&list, "about:blank"));
        assert!(!is_whitelisted(&[], "https://web.whatsapp.com/"));
    }

    #[test]
    fn bersihkan_parameter_tracker() {
        assert_eq!(
            strip_trackers("https://example.com/a?utm_source=x&id=7&fbclid=abc#frag"),
            "https://example.com/a?id=7#frag"
        );
        assert_eq!(
            strip_trackers("https://example.com/a?utm_medium=x&gclid=y"),
            "https://example.com/a"
        );
        assert_eq!(
            strip_trackers("https://example.com/a?id=7"),
            "https://example.com/a?id=7"
        );
        assert_eq!(
            strip_trackers("https://example.com/a"),
            "https://example.com/a"
        );
        // Nama parameter tidak peka huruf besar/kecil.
        assert_eq!(
            strip_trackers("https://example.com/?UTM_SOURCE=x&Q=1"),
            "https://example.com/?Q=1"
        );
        // Non-HTTP(S) (data:, javascript:, chrome-extension:) & URL tanpa tracker wajib utuh.
        let data_url = "data:text/html,<script>if(a?1:0&&b){}</script>";
        assert_eq!(strip_trackers(data_url), data_url);
        let ext_url = "chrome-extension://abc/popup.html?utm_source=keep";
        assert_eq!(strip_trackers(ext_url), ext_url);
        assert_eq!(
            strip_trackers("https://example.com/login?"),
            "https://example.com/login?"
        );
        assert_eq!(
            strip_trackers("https://example.com/form?a=1&&b=2"),
            "https://example.com/form?a=1&&b=2"
        );
    }

    #[test]
    fn patch_doh_json_handles_null_and_nested_objects_safely() {
        let with_null = r#"{"dns_over_https":null,"extensions":{"settings":{"a":1}}}"#;
        let patched = patch_doh_json(with_null, "secure");
        assert_eq!(
            patched,
            r#"{"dns_over_https":{"mode":"secure","templates":"https://cloudflare-dns.com/dns-query"},"extensions":{"settings":{"a":1}}}"#
        );

        let with_nested = r#"{"a":1,"dns_over_https":{"mode":"secure","extra":{"x":"}"}},"b":2}"#;
        let patched2 = patch_doh_json(with_nested, "off");
        assert_eq!(patched2, r#"{"a":1,"dns_over_https":{"mode":"off"},"b":2}"#);

        // WebView2 menyimpan Local State di bawah `<userDataFolder>\EBWebView\Local State`.
        let temp_wv = std::env::temp_dir().join(format!("launara_doh_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_wv);
        std::fs::create_dir_all(&temp_wv).unwrap();
        std::fs::write(
            temp_wv.join("Local State"),
            r#"{"dns_over_https":{"mode":"automatic"}}"#,
        )
        .unwrap();
        sync_doh_local_state(&temp_wv, true);
        assert!(!temp_wv.join("Local State").exists());
        let eb_local_state = temp_wv.join("EBWebView").join("Local State");
        let saved = std::fs::read_to_string(&eb_local_state).unwrap();
        assert!(saved.contains(
            r#""dns_over_https":{"mode":"secure","templates":"https://cloudflare-dns.com/dns-query"}"#
        ));
        sync_doh_local_state(&temp_wv, false);
        let saved_off = std::fs::read_to_string(&eb_local_state).unwrap();
        assert!(saved_off.contains(r#""dns_over_https":{"mode":"off"}"#));
        let _ = std::fs::remove_dir_all(&temp_wv);
    }

    #[test]
    fn paksa_https_kecuali_lokal() {
        assert_eq!(force_https("http://example.com/a"), "https://example.com/a");
        assert_eq!(
            force_https("https://example.com/a"),
            "https://example.com/a"
        );
        assert_eq!(
            force_https("http://localhost:8080/"),
            "http://localhost:8080/"
        );
        assert_eq!(
            force_https("http://127.0.0.1:3000/"),
            "http://127.0.0.1:3000/"
        );
        assert_eq!(force_https("http://192.168.1.10/"), "http://192.168.1.10/");
    }

    #[test]
    fn layanan_ai_dan_url_kustom() {
        assert_eq!(
            AiService::ChatGpt.resolve_url("").as_deref(),
            Some("https://chatgpt.com/")
        );
        assert_eq!(
            AiService::DeepSeek.resolve_url("").as_deref(),
            Some("https://chat.deepseek.com/")
        );
        // URL kustom kosong/rusak tidak membuka apa pun.
        assert_eq!(AiService::Custom.resolve_url(""), None);
        assert_eq!(AiService::Custom.resolve_url("bukan url"), None);
        assert_eq!(
            normalize_custom_url("ai.example.com/chat").as_deref(),
            Some("https://ai.example.com/chat")
        );
        assert_eq!(
            normalize_custom_url("https://example.org/").as_deref(),
            Some("https://example.org/")
        );
        assert_eq!(
            normalize_custom_url("localhost:3000").as_deref(),
            Some("https://localhost:3000")
        );
        // Config lama tanpa kunci AI: bawaan ChatGPT, URL kustom kosong.
        let lama = parse_config("theme=1\n");
        assert_eq!(lama.ai_service, AiService::ChatGpt);
        assert!(lama.ai_custom_url.is_empty());
        let cfg = parse_config("layanan_ai=kustom\nurl_ai_kustom=https://example.com/ai\n");
        assert_eq!(cfg.ai_service, AiService::Custom);
        assert_eq!(cfg.ai_custom_url, "https://example.com/ai");
    }

    #[test]
    fn keputusan_discard() {
        // Mati secara bawaan.
        assert!(!should_discard(0, false, false, Some(999_999)));
        // Belum melewati ambang 60 menit.
        assert!(!should_discard(60, false, false, Some(59 * 60)));
        // Melewati ambang: discard.
        assert!(should_discard(60, false, false, Some(60 * 60)));
        assert!(should_discard(120, false, false, Some(121 * 60)));
        // Tab aktif dan whitelist tidak pernah.
        assert!(!should_discard(60, true, false, Some(999_999)));
        assert!(!should_discard(60, false, true, Some(999_999)));
        // Belum tidur: tidak.
        assert!(!should_discard(60, false, false, None));
    }

    #[test]
    fn pemblokir_pelacak_ringan() {
        let page = "https://berita.example.com/artikel";
        assert!(should_block_resource(
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            page,
            true,
            &[]
        ));
        assert!(should_block_resource(
            "https://www.google-analytics.com/g/collect",
            page,
            true,
            &[]
        ));
        // Fitur mati -> tidak diblokir.
        assert!(!should_block_resource(
            "https://doubleclick.net/pixel",
            page,
            false,
            &[]
        ));
        // Domain halaman masuk pengecualian -> tidak diblokir.
        let allow = vec!["example.com".to_string()];
        assert!(!should_block_resource(
            "https://doubleclick.net/pixel",
            page,
            true,
            &allow
        ));
        // CDN normal -> tidak diblokir.
        assert!(!should_block_resource(
            "https://cdn.jsdelivr.net/npm/app.js",
            page,
            true,
            &[]
        ));
        // First-party -> tidak diblokir.
        assert!(!should_block_resource(
            "https://doubleclick.net/about",
            "https://doubleclick.net/",
            true,
            &[]
        ));
        // Pola URL iklan pihak ketiga -> diblokir.
        assert!(should_block_resource(
            "https://cdn.adnetwork.example/prebid.js",
            page,
            true,
            &[]
        ));
        // YouTube ad endpoint -> diblokir, videoplayback -> tidak pernah diblokir.
        assert!(is_youtube_host("https://www.youtube.com/watch?v=abc"));
        assert!(should_block_resource(
            "https://www.youtube.com/api/stats/ads?ns=yt",
            "https://www.youtube.com/watch?v=abc",
            true,
            &[]
        ));
        assert!(!should_block_resource(
            "https://rr1---sn.googlevideo.com/videoplayback?id=1",
            "https://www.youtube.com/watch?v=abc",
            true,
            &[]
        ));
        // Domain tambahan -> diblokir via HashSet O(1).
        assert!(should_block_resource(
            "https://cdn.mediavine.com/script.js",
            page,
            true,
            &[]
        ));
    }

    #[test]
    fn zap_adblock_rules_roundtrip_and_sanitize() {
        assert!(sanitize_css_selector(".ad-box").is_some());
        assert!(sanitize_css_selector(".bad{color:red}").is_none());
        assert!(sanitize_css_selector("</style><script>").is_none());
        assert!(sanitize_css_selector("a;b").is_none());
        assert!(sanitize_css_selector("*, body").is_none());
        assert!(sanitize_css_selector(".foo\\").is_none());
        assert!(sanitize_css_selector("*").is_none());
        assert!(sanitize_css_selector("body").is_none());
        assert!(sanitize_css_selector("div").is_none());

        let rules = vec![
            ("example.com".to_string(), ".cookie-banner".to_string()),
            ("example.com".to_string(), "#popup-ad".to_string()),
        ];
        let rendered = render_adblock_rules(&rules);
        assert_eq!(parse_adblock_rules(&rendered), rules);
        let js = build_custom_hide_js(&[".cookie-banner".to_string()]).expect("valid selector js");
        assert!(js.contains("launara-zap-css"));
        assert!(js.contains(".cookie-banner"));
    }

    #[test]
    fn link_peek_delay_config_roundtrip() {
        let mut cfg = Config::default();
        assert_eq!(cfg.link_peek_delay_ms, 700);
        for &ms in &LINK_PEEK_DELAY_CHOICES {
            cfg.link_peek_delay_ms = ms;
            let parsed = parse_config(&render_config(&cfg));
            assert_eq!(parsed.link_peek_delay_ms, ms);
        }
        let invalid = parse_config("intip_tautan_ms=12345\n");
        assert_eq!(invalid.link_peek_delay_ms, 700);
    }
}
