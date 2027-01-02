//! Mode Hemat + tab tidur: logika keputusan murni dan pengukuran RAM.
//!
//! Bagian logika (konfigurasi, keputusan tidur, format angka, laporan
//! hemat) murni tanpa Win32 sehingga dapat diuji di platform mana pun
//! dengan `rustc --test src/hemat.rs` atau `cargo test` di Windows.
//! Pengukuran RAM nyata ada di submodul `measure` khusus Windows.
//!
//! Kejujuran angka adalah inti fitur ini (PRD F9): meter menampilkan
//! total working set proses Launara + proses anak WebView2 yang benar-
//! benar terukur dari API Windows, bukan perkiraan per tab. Working
//! set antarproses berbagi halaman yang sama, jadi totalnya adalah
//! batas atas yang jujur, ditandai "±" di UI.

/// Keadaan satu tab dari sisi Mode Hemat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabState {
    /// Tab hidup normal.
    Awake,
    /// Tab dibekukan WebView2 (`ICoreWebView2_3::TrySuspend` berhasil).
    Sleeping,
    /// WebView2 menolak membekukan tab ini (mis. audio berjalan);
    /// sebagai gantinya level memori diturunkan ke LOW
    /// (`ICoreWebView2_19`), skrip tetap berjalan.
    LowMemory,
    /// Controller ditutup penuh (discard Mode Hemat) atau tab
    /// pulihan sesi yang belum dimuat: RAM bebas, halaman dimuat
    /// ulang saat tab diklik lagi.
    Discarded,
}

/// Pengaturan tersimpan kini didefinisikan di settings.rs (panel
/// Pengaturan + first-run); nama lama dipertahankan di sini supaya
/// pemanggil Mode Hemat tidak berubah.
#[cfg(test)]
pub use crate::settings::Config;

/// Sentinel untuk pilihan tidur otomatis 30 detik (disimpan sebagai `idle_detik=30`).
pub const IDLE_30S: u32 = 9999;

/// Pilihan ambang idle yang ditawarkan UI. 0 = mati, IDLE_30S = 30 detik, lainnya menit.
pub const IDLE_CHOICES: [u32; 6] = [0, IDLE_30S, 1, 5, 15, 30];

/// Konversi nilai pilihan idle menjadi ambang detik nyata.
pub fn idle_threshold_secs(choice: u32) -> u64 {
    if choice == IDLE_30S {
        30
    } else {
        choice as u64 * 60
    }
}

/// Baca config.txt (lihat settings::parse_config).
#[cfg(test)]
pub fn parse_config(content: &str) -> Config {
    crate::settings::parse_config(content)
}

/// Tulis config.txt (lihat settings::render_config).
#[cfg(test)]
pub fn render_config(cfg: &Config) -> String {
    crate::settings::render_config(cfg)
}

/// True bila tab dilindungi dari tidur/discard otomatis (aktif/split,
/// memutar audio, disematkan/pinned, masuk whitelist, atau sedang unduh).
pub fn is_sleep_protected(
    is_visible_pane: bool,
    playing_audio: bool,
    pinned: bool,
    whitelisted: bool,
    downloading: bool,
) -> bool {
    is_visible_pane || playing_audio || pinned || whitelisted || downloading
}

/// Apakah tab ini layak ditidurkan otomatis sekarang?
/// Tab aktif tidak pernah ditidurkan; tab yang sudah tidur/hemat
/// tidak ditidurkan ulang; ambang 0 berarti tidur otomatis mati.
pub fn should_sleep(
    hemat_enabled: bool,
    idle_minutes: u32,
    is_active: bool,
    whitelisted: bool,
    state: TabState,
    idle_secs: u64,
) -> bool {
    hemat_enabled
        && idle_minutes > 0
        && !is_active
        && !whitelisted
        && state == TabState::Awake
        && idle_secs >= idle_threshold_secs(idle_minutes)
}

/// True bila batas RAM otomatis (`mem_limit_mb`) aktif dan total RAM
/// melewati ambang tersebut.
pub fn exceeds_mem_limit(hemat_enabled: bool, mem_limit_mb: u32, total_bytes: u64) -> bool {
    hemat_enabled && mem_limit_mb > 0 && total_bytes > (mem_limit_mb as u64) * 1024 * 1024
}

/// Format byte jadi teks RAM ringkas Bahasa Indonesia:
/// `456 MB`, `1,2 GB`, `0 MB`.
pub fn format_ram(bytes: u64) -> String {
    const MB: u64 = 1024 * 1024;
    if bytes >= 1024 * MB {
        let gb = bytes as f64 / (1024.0 * MB as f64);
        // Satu angka desimal dengan koma, mis. "1,2 GB".
        format!("{:.1} GB", gb).replace('.', ",")
    } else {
        format!("{} MB", bytes / MB)
    }
}

/// Teks laporan hemat dari pengukuran sebelum/sesudah menidurkan tab.
/// Hanya mengklaim hemat bila penurunan terukur melewati ambang derau
/// 5 MB; selain itu menyatakan apa adanya bahwa RAM belum turun
/// terukur (working set bisa tetap karena halaman bersama / OS belum
/// mengambil kembali).
pub fn savings_text(before: u64, after: u64) -> String {
    const NOISE: u64 = 5 * 1024 * 1024;
    if before > after + NOISE {
        format!("Hemat ±{} terukur", format_ram(before - after))
    } else {
        "Tab tidur; RAM belum turun terukur".to_string()
    }
}

/// Pengukuran RAM nyata khusus Windows.
#[cfg(windows)]
pub mod measure {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, K32EmptyWorkingSet, PROCESS_MEMORY_COUNTERS,
        PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows::Win32::System::Threading::{
        GetCurrentProcess, GetCurrentProcessId, OpenProcess, PROCESS_QUERY_INFORMATION,
        PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA, PROCESS_VM_READ,
    };

    /// Rincian pemakaian RAM per kategori proses (Launara + WebView2).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct RamBreakdown {
        pub total: u64,
        pub main: u64,
        pub pages: u64,
        pub gpu: u64,
        pub utility: u64,
        pub proc_count: usize,
    }

    /// Baca `PrivateWorkingSetSize` (cocok dengan kolom "Memory" di Windows Task Manager).
    /// Jatuh ke `PrivateUsage` bila OS lebih lama tidak mendukung `PROCESS_MEMORY_COUNTERS_EX2`.
    unsafe fn query_private_ws(handle: windows::Win32::Foundation::HANDLE) -> Option<u64> {
        let mut ex2 = PROCESS_MEMORY_COUNTERS_EX2 {
            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32,
            ..Default::default()
        };
        if GetProcessMemoryInfo(
            handle,
            &mut ex2 as *mut PROCESS_MEMORY_COUNTERS_EX2 as *mut PROCESS_MEMORY_COUNTERS,
            ex2.cb,
        )
        .is_ok()
            && ex2.PrivateWorkingSetSize > 0
        {
            return Some(ex2.PrivateWorkingSetSize as u64);
        }
        let mut ex = PROCESS_MEMORY_COUNTERS_EX {
            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            ..Default::default()
        };
        if GetProcessMemoryInfo(
            handle,
            &mut ex as *mut PROCESS_MEMORY_COUNTERS_EX as *mut PROCESS_MEMORY_COUNTERS,
            ex.cb,
        )
        .is_ok()
        {
            Some(ex.PrivateUsage as u64)
        } else {
            None
        }
    }

    /// Private Working Set satu proses menurut PID — memakai
    /// `PROCESS_QUERY_LIMITED_INFORMATION` agar proses sandbox WebView2
    /// tetap terbaca akurat tanpa ACCESS_DENIED.
    unsafe fn private_bytes(pid: u32) -> Option<u64> {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
            .or_else(|_| OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid))
            .ok()?;
        let val = query_private_ws(handle);
        let _ = CloseHandle(handle);
        val
    }

    /// Ukur rincian RAM memakai daftar `(pid, process_kind)` dari
    /// `ICoreWebView2Environment8::GetProcessInfos()`, jatuh ke
    /// `total_working_set()` bila daftar kosong.
    pub fn measure_breakdown(wv_procs: &[(u32, i32)]) -> Option<RamBreakdown> {
        let own = own_private_bytes()?;
        if wv_procs.is_empty() {
            let total = total_working_set().unwrap_or(own);
            return Some(RamBreakdown {
                total,
                main: own,
                pages: total.saturating_sub(own),
                gpu: 0,
                utility: 0,
                proc_count: 1,
            });
        }
        let own_pid = unsafe { GetCurrentProcessId() };
        let mut out = RamBreakdown {
            total: own,
            main: own,
            pages: 0,
            gpu: 0,
            utility: 0,
            proc_count: 1,
        };
        let mut seen: Vec<u32> = vec![own_pid];
        for &(pid, kind) in wv_procs {
            if pid == 0 || seen.contains(&pid) {
                continue;
            }
            seen.push(pid);
            if let Some(ws) = unsafe { private_bytes(pid) } {
                out.total += ws;
                out.proc_count += 1;
                const KIND_RENDERER: i32 =
                    webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PROCESS_KIND_RENDERER
                        .0;
                const KIND_GPU: i32 =
                    webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PROCESS_KIND_GPU.0;
                match kind {
                    KIND_RENDERER => out.pages += ws,
                    KIND_GPU => out.gpu += ws,
                    _ => out.utility += ws,
                }
            }
        }
        Some(out)
    }

    /// Minta Windows Memory Manager melepaskan halaman working set tak terpakai
    /// dari proses shell Launara dan seluruh proses anak WebView2 (GPU/Renderer/Utility).
    /// Aman: tidak menutup tab atau membuang state, hanya mengembalikan halaman idle ke OS.
    pub fn trim_working_sets(wv_procs: &[(u32, i32)]) -> usize {
        let mut trimmed = 0usize;
        unsafe {
            if K32EmptyWorkingSet(GetCurrentProcess()).as_bool() {
                trimmed += 1;
            }
            let own_pid = GetCurrentProcessId();
            let mut seen: Vec<u32> = vec![own_pid];
            for &(pid, _) in wv_procs {
                if pid == 0 || seen.contains(&pid) {
                    continue;
                }
                seen.push(pid);
                let handle = OpenProcess(
                    PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION,
                    false,
                    pid,
                )
                .or_else(|_| {
                    OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_INFORMATION, false, pid)
                });
                if let Ok(h) = handle {
                    if K32EmptyWorkingSet(h).as_bool() {
                        trimmed += 1;
                    }
                    let _ = CloseHandle(h);
                }
            }
        }
        trimmed
    }

    /// Private Working Set proses shell Launara sendiri (tanpa WebView2).
    pub fn own_private_bytes() -> Option<u64> {
        unsafe { query_private_ws(GetCurrentProcess()) }
    }

    /// Total private memory proses Launara sendiri + semua proses
    /// keturunannya (browser/renderer/GPU WebView2 adalah proses anak).
    pub fn total_working_set() -> Option<u64> {
        unsafe {
            let own_pid = GetCurrentProcessId();
            let own = own_private_bytes()?;

            // Kumpulkan (pid, parent_pid) semua proses.
            let mut procs: Vec<(u32, u32)> = Vec::new();
            if let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
                let mut entry = PROCESSENTRY32W {
                    dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                    ..Default::default()
                };
                if Process32FirstW(snapshot, &mut entry).is_ok() {
                    loop {
                        procs.push((entry.th32ProcessID, entry.th32ParentProcessID));
                        if Process32NextW(snapshot, &mut entry).is_err() {
                            break;
                        }
                    }
                }
                let _ = CloseHandle(snapshot);
            }

            let mut total = own;
            let mut family: Vec<u32> = vec![own_pid];
            let mut i = 0;
            while i < family.len() {
                let parent = family[i];
                i += 1;
                for &(pid, ppid) in &procs {
                    if ppid == parent && pid != own_pid && !family.contains(&pid) {
                        family.push(pid);
                        if let Some(ws) = private_bytes(pid) {
                            total += ws;
                        }
                    }
                }
            }
            Some(total)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_lama_hanya_tema_tetap_terbaca() {
        let cfg = parse_config("theme=3\n");
        assert_eq!(cfg.theme, 3);
        assert!(cfg.hemat);
        assert_eq!(cfg.idle_minutes, 15);
    }

    #[test]
    fn config_bulat_balik() {
        let cfg = Config {
            theme: 5,
            hemat: false,
            idle_minutes: 30,
            ..Config::default()
        };
        assert_eq!(parse_config(&render_config(&cfg)), cfg);
    }

    #[test]
    fn config_rusak_jatuh_ke_bawaan() {
        let cfg =
            parse_config("theme=abc\nidle_menit=-4\nkunci_asing=9\nbaris tanpa sama dengan\n");
        assert_eq!(cfg, Config::default());
        // Ambang absurd dibatasi sehari.
        assert_eq!(parse_config("idle_menit=99999").idle_minutes, 24 * 60);
    }

    #[test]
    fn keputusan_tidur_otomatis() {
        // Idle melewati ambang 15 menit: tidur.
        assert!(should_sleep(
            true,
            15,
            false,
            false,
            TabState::Awake,
            15 * 60
        ));
        // Belum cukup idle.
        assert!(!should_sleep(
            true,
            15,
            false,
            false,
            TabState::Awake,
            14 * 60
        ));
        // Tab aktif tidak pernah.
        assert!(!should_sleep(true, 15, true, false, TabState::Awake, 9999));
        // Sudah tidur / sudah hemat: tidak diulang.
        assert!(!should_sleep(
            true,
            15,
            false,
            false,
            TabState::Sleeping,
            9999
        ));
        assert!(!should_sleep(
            true,
            15,
            false,
            false,
            TabState::LowMemory,
            9999
        ));
        // Domain whitelist tidak pernah ditidurkan otomatis.
        assert!(!should_sleep(true, 15, false, true, TabState::Awake, 9999));
        // Mode Hemat mati atau ambang 0: tidak otomatis.
        assert!(!should_sleep(
            false,
            15,
            false,
            false,
            TabState::Awake,
            9999
        ));
        assert!(!should_sleep(true, 0, false, false, TabState::Awake, 9999));
    }

    #[test]
    fn format_ram_ringkas() {
        assert_eq!(format_ram(0), "0 MB");
        assert_eq!(format_ram(456 * 1024 * 1024), "456 MB");
        assert_eq!(format_ram(1536 * 1024 * 1024), "1,5 GB");
    }

    #[test]
    fn laporan_hemat_jujur() {
        let mb = 1024 * 1024;
        assert_eq!(savings_text(800 * mb, 500 * mb), "Hemat ±300 MB terukur");
        // Turun kecil di bawah derau: tidak diklaim hemat.
        assert_eq!(
            savings_text(800 * mb, 798 * mb),
            "Tab tidur; RAM belum turun terukur"
        );
        // Naik pun dinyatakan apa adanya.
        assert_eq!(
            savings_text(500 * mb, 800 * mb),
            "Tab tidur; RAM belum turun terukur"
        );
    }

    #[test]
    fn batas_ram_otomatis() {
        let mb = 1024 * 1024;
        assert!(!exceeds_mem_limit(true, 0, 2048 * mb));
        assert!(!exceeds_mem_limit(false, 512, 2048 * mb));
        assert!(!exceeds_mem_limit(true, 1024, 1024 * mb));
        assert!(exceeds_mem_limit(true, 1024, 1025 * mb));
    }

    #[test]
    fn proteksi_anti_tidur_audio_dan_pinned() {
        assert!(!is_sleep_protected(false, false, false, false, false));
        assert!(is_sleep_protected(true, false, false, false, false));
        assert!(is_sleep_protected(false, true, false, false, false));
        assert!(is_sleep_protected(false, false, true, false, false));
        assert!(is_sleep_protected(false, false, false, true, false));
        assert!(is_sleep_protected(false, false, false, false, true));
    }
}
