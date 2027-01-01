//! Pelaporan bug & deteksi crash/freeze lokal 100% Zero Telemetry.
//! Tidak pernah mengirim data diam-diam dan tidak pernah menyimpan URL,
//! judul tab, riwayat, atau data pribadi pengguna.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{IsWindow, PostMessageW};

const MAX_BREADCRUMBS: usize = 30;
const MAX_CRASH_LOG_BYTES: usize = 64 * 1024;
const ERROR_COOLDOWN: Duration = Duration::from_secs(600);
const MAX_ISSUE_BODY_RAW: usize = 1600;
const GITHUB_ISSUES_NEW: &str = "https://github.com/Lau-Studio/Launara/issues/new";

static START_INSTANT: OnceLock<Instant> = OnceLock::new();
static BREADCRUMBS: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();
static ERROR_COOLDOWNS: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
static PANIC_HOOK_INSTALLED: AtomicBool = AtomicBool::new(false);

static WATCHDOG_STARTED: AtomicBool = AtomicBool::new(false);
static WATCHDOG_STOP: AtomicBool = AtomicBool::new(false);
static PING_SEQ: AtomicU64 = AtomicU64::new(0);
static PONG_SEQ: AtomicU64 = AtomicU64::new(0);
static FREEZE_RECOVERED: OnceLock<Mutex<Option<String>>> = OnceLock::new();

/// Konteks diagnostik non-pribadi yang aman dibagikan ke GitHub Issue / clipboard.
pub struct DiagContext {
    pub version: &'static str,
    pub dpi: u32,
    pub theme: &'static str,
    pub tab_count: usize,
    pub ram_mb: u64,
    pub incident: Option<String>,
}

fn elapsed_secs() -> u64 {
    START_INSTANT.get_or_init(Instant::now).elapsed().as_secs()
}

fn unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn breadcrumbs_lock() -> &'static Mutex<VecDeque<String>> {
    BREADCRUMBS.get_or_init(|| Mutex::new(VecDeque::with_capacity(MAX_BREADCRUMBS)))
}

fn sanitize_line(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if out.chars().count() >= max_chars {
            break;
        }
        if ch == '\n' || ch == '\r' {
            out.push(' ');
        } else if !ch.is_control() {
            out.push(ch);
        }
    }
    out.trim().to_string()
}

/// Catat aksi teknis singkat ke ring-buffer RAM (maks 30 entri, tanpa URL/PII).
pub fn record_breadcrumb(tag: &str) {
    let clean = sanitize_line(tag, 64);
    if clean.is_empty() {
        return;
    }
    let entry = format!("+{}s {clean}", elapsed_secs());
    if let Ok(mut q) = breadcrumbs_lock().lock() {
        if q.len() >= MAX_BREADCRUMBS {
            q.pop_front();
        }
        q.push_back(entry);
    }
}

pub fn recent_breadcrumbs() -> Vec<String> {
    breadcrumbs_lock()
        .lock()
        .map(|q| q.iter().cloned().collect())
        .unwrap_or_default()
}

fn format_incident(kind: &str, detail: &str) -> String {
    let clean_kind = sanitize_line(kind, 48);
    let clean_detail = sanitize_line(detail, 300);
    let crumbs = recent_breadcrumbs();
    let mut s = format!(
        "Launara v{} ({})\nTime (unix): {}\nKind: {clean_kind}\nDetail: {clean_detail}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH,
        unix_secs()
    );
    if !crumbs.is_empty() {
        s.push_str("Breadcrumbs:\n");
        for c in crumbs {
            s.push_str("  - ");
            s.push_str(&c);
            s.push('\n');
        }
    }
    s
}

fn append_crash_log(data_dir: &Path, entry: &str) {
    let _ = std::fs::create_dir_all(data_dir);
    let log_path = data_dir.join("crash.log");
    let mut content = std::fs::read_to_string(&log_path).unwrap_or_default();
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str("---\n");
    content.push_str(entry);
    if content.len() > MAX_CRASH_LOG_BYTES {
        let mut cut = content.len() - MAX_CRASH_LOG_BYTES;
        while cut < content.len() && !content.is_char_boundary(cut) {
            cut += 1;
        }
        content = content[cut..].to_string();
    }
    let _ = std::fs::write(&log_path, content);
}

fn write_last_crash(data_dir: &Path, entry: &str) {
    let _ = std::fs::create_dir_all(data_dir);
    let last_path = data_dir.join("last_crash.txt");
    let _ = std::fs::write(last_path, entry);
    append_crash_log(data_dir, entry);
}

/// Pasang panic hook global yang menyimpan ringkasan crash ke `last_crash.txt` & `crash.log`.
pub fn install_panic_hook(data_dir: PathBuf) {
    if PANIC_HOOK_INSTALLED.swap(true, Ordering::SeqCst) {
        return;
    }
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "panic".to_string()
        };
        let loc = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown".to_string());
        let detail = format!("{msg} @ {loc}");
        let entry = format_incident("panic", &detail);
        write_last_crash(&data_dir, &entry);
        prev(info);
    }));
}

fn cooldown_allow(kind: &str) -> bool {
    let map = ERROR_COOLDOWNS.get_or_init(|| Mutex::new(HashMap::new()));
    let now = Instant::now();
    if let Ok(mut guard) = map.lock() {
        if let Some(prev) = guard.get(kind) {
            if now.duration_since(*prev) < ERROR_COOLDOWN {
                return false;
            }
        }
        guard.insert(kind.to_string(), now);
        return true;
    }
    false
}

/// Catat error runtime (mis. WebView2 crash / D2D lost). Mengembalikan `Some(summary)`
/// bila diizinkan tampilkan popup (di luar cooldown 10 menit per jenis error).
pub fn record_runtime_error(data_dir: &Path, kind: &str, detail: &str) -> Option<String> {
    let entry = format_incident(kind, detail);
    append_crash_log(data_dir, &entry);
    if cooldown_allow(kind) {
        Some(entry)
    } else {
        None
    }
}

/// Baca lalu langsung hapus `last_crash.txt` agar popup pasca-crash hanya muncul 1 kali.
pub fn take_pending_crash(data_dir: &Path) -> Option<String> {
    let path = data_dir.join("last_crash.txt");
    let content = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    let trimmed = content.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Dipanggil dari `wndproc` saat menerima `WM_HEARTBEAT_PING`.
pub fn pong() {
    PONG_SEQ.store(PING_SEQ.load(Ordering::Relaxed), Ordering::Relaxed);
}

/// Ambil ringkasan UI freeze yang sudah pulih (jika ada) dan hapus `last_crash.txt`
/// agar popup tidak muncul ulang saat browser dibuka kembali nanti.
pub fn take_freeze_recovered(data_dir: Option<&Path>) -> Option<String> {
    let slot = FREEZE_RECOVERED.get_or_init(|| Mutex::new(None));
    let entry = slot.lock().ok().and_then(|mut opt| opt.take());
    if entry.is_some() {
        if let Some(dir) = data_dir {
            let _ = std::fs::remove_file(dir.join("last_crash.txt"));
        }
    }
    entry
}

/// Jalankan thread watchdog ringan untuk mendeteksi UI thread macet >15 detik.
pub fn start_freeze_watchdog(hwnd_raw: isize, ping_msg: u32, data_dir: PathBuf) {
    if WATCHDOG_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    WATCHDOG_STOP.store(false, Ordering::SeqCst);
    PING_SEQ.store(0, Ordering::Relaxed);
    PONG_SEQ.store(0, Ordering::Relaxed);

    let _ = std::thread::Builder::new()
        .name("launara-watchdog".to_string())
        .spawn(move || {
            let mut last_reported: Option<Instant> = None;
            let mut consecutive_missed: u32 = 0;
            let mut last_ping: u64 = 0;

            // Masa tenggang 15 detik saat startup agar inisialisasi awal tidak memicu false positive.
            for _ in 0..30 {
                if WATCHDOG_STOP.load(Ordering::Relaxed) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(500));
            }

            loop {
                for _ in 0..10 {
                    if WATCHDOG_STOP.load(Ordering::Relaxed) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(500));
                }
                if WATCHDOG_STOP.load(Ordering::Relaxed) {
                    return;
                }
                let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
                if unsafe { !IsWindow(Some(hwnd)).as_bool() } {
                    return;
                }
                if last_ping > 0 {
                    let pong = PONG_SEQ.load(Ordering::Relaxed);
                    if pong < last_ping {
                        consecutive_missed = consecutive_missed.saturating_add(1);
                    } else {
                        consecutive_missed = 0;
                    }
                    if consecutive_missed >= 3 {
                        let allow = last_reported
                            .map(|t| t.elapsed() >= ERROR_COOLDOWN)
                            .unwrap_or(true);
                        if allow {
                            last_reported = Some(Instant::now());
                            let entry = format_incident(
                                "ui_freeze",
                                "UI thread unresponsive for more than 15 seconds",
                            );
                            write_last_crash(&data_dir, &entry);
                            let slot = FREEZE_RECOVERED.get_or_init(|| Mutex::new(None));
                            if let Ok(mut guard) = slot.lock() {
                                *guard = Some(entry);
                            }
                        }
                        consecutive_missed = 0;
                    }
                }
                last_ping = PING_SEQ.fetch_add(1, Ordering::Relaxed) + 1;
                unsafe {
                    let _ = PostMessageW(Some(hwnd), ping_msg, WPARAM(0), LPARAM(0));
                }
            }
        });
}

pub fn stop_freeze_watchdog() {
    WATCHDOG_STOP.store(true, Ordering::Relaxed);
}

/// Format teks diagnostik non-pribadi (aman untuk GitHub Issue / clipboard).
pub fn build_diagnostic_text(ctx: &DiagContext) -> String {
    let mut out = format!(
        "Launara Version: v{}\nArchitecture: {}\nDPI: {}\nTheme: {}\nOpen Tabs: {}\nRAM: {} MB\n",
        ctx.version,
        std::env::consts::ARCH,
        ctx.dpi,
        ctx.theme,
        ctx.tab_count,
        ctx.ram_mb
    );
    if let Some(ref inc) = ctx.incident {
        out.push_str("\nIncident:\n");
        out.push_str(inc.trim());
        out.push('\n');
    } else {
        let crumbs = recent_breadcrumbs();
        if !crumbs.is_empty() {
            out.push_str("\nRecent Events:\n");
            for c in crumbs {
                out.push_str("- ");
                out.push_str(&c);
                out.push('\n');
            }
        }
    }
    out
}

pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 32);
    for &b in input.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if unreserved {
            out.push(b as char);
        } else {
            out.push('%');
            let hi = b >> 4;
            let lo = b & 0x0F;
            out.push(hex_upper(hi));
            out.push(hex_upper(lo));
        }
    }
    out
}

fn hex_upper(v: u8) -> char {
    match v {
        0..=9 => (b'0' + v) as char,
        10..=15 => (b'A' + (v - 10)) as char,
        _ => '0',
    }
}

fn parse_incident_fields(incident: &str) -> (Option<String>, Option<String>) {
    let mut kind = None;
    let mut detail = None;
    for line in incident.lines() {
        let trimmed = line.trim();
        if kind.is_none() {
            if let Some(v) = trimmed.strip_prefix("Kind:") {
                let v = v.trim();
                if !v.is_empty() {
                    kind = Some(v.to_string());
                }
            }
        }
        if detail.is_none() {
            if let Some(v) = trimmed.strip_prefix("Detail:") {
                let v = v.trim();
                if !v.is_empty() {
                    detail = Some(v.to_string());
                }
            }
        }
    }
    (kind, detail)
}

/// Bangun URL GitHub Issue Form baru dengan kolom `title`, `steps`, dan `diagnostics`
/// terisi otomatis sesuai `.github/ISSUE_TEMPLATE/bug_report.yml`.
pub fn build_github_issue_url(ctx: &DiagContext) -> String {
    let mut diagnostics = build_diagnostic_text(ctx).trim().to_string();
    if diagnostics.len() > MAX_ISSUE_BODY_RAW {
        let mut cut = MAX_ISSUE_BODY_RAW;
        while cut > 0 && !diagnostics.is_char_boundary(cut) {
            cut -= 1;
        }
        diagnostics.truncate(cut);
        diagnostics.push_str("\n...");
    }

    if let Some(ref inc) = ctx.incident {
        let (kind, detail) = parse_incident_fields(inc);
        let title = match kind.as_deref() {
            Some("ui_freeze") => format!("[Bug v{}] UI freeze (>15s unresponsive)", ctx.version),
            Some("webview_crash") => {
                format!("[Bug v{}] WebView2 renderer process crashed", ctx.version)
            }
            Some("d2d_recreate") => format!("[Bug v{}] Direct2D render target lost", ctx.version),
            Some("panic") => format!("[Bug v{}] Application panic crash", ctx.version),
            _ => format!("[Bug v{}] Crash / runtime issue", ctx.version),
        };
        let kind_text = kind.as_deref().unwrap_or("runtime_error");
        let detail_text = detail.as_deref().unwrap_or("See diagnostics below");
        let steps = format!(
            "Auto-detected by Launara:\n- Issue: {kind_text}\n- Detail: {detail_text}\n\n(Optional: add what you were doing right before this happened)"
        );
        format!(
            "{GITHUB_ISSUES_NEW}?template=bug_report.yml&title={}&steps={}&diagnostics={}",
            percent_encode(&title),
            percent_encode(&steps),
            percent_encode(&diagnostics)
        )
    } else {
        let title = format!("[Bug v{}] ", ctx.version);
        format!(
            "{GITHUB_ISSUES_NEW}?template=bug_report.yml&title={}&diagnostics={}",
            percent_encode(&title),
            percent_encode(&diagnostics)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("launara_bug_test_{name}_{}", unix_secs()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn breadcrumbs_cap_at_30() {
        if let Ok(mut q) = breadcrumbs_lock().lock() {
            q.clear();
        }
        for i in 0..45 {
            record_breadcrumb(&format!("evt_{i}"));
        }
        let crumbs = recent_breadcrumbs();
        assert_eq!(crumbs.len(), MAX_BREADCRUMBS);
        assert!(crumbs.last().is_some_and(|s| s.ends_with("evt_44")));
    }

    #[test]
    fn percent_encode_handles_special_and_unicode() {
        assert_eq!(percent_encode("a b\nc"), "a%20b%0Ac");
        assert_eq!(percent_encode("v2.2.2_ok-1~"), "v2.2.2_ok-1~");
        assert_eq!(percent_encode("é"), "%C3%A9");
    }

    #[test]
    fn last_crash_roundtrip_and_auto_delete() {
        let dir = temp_dir("last_crash");
        write_last_crash(&dir, "Kind: panic\nDetail: test");
        let first = take_pending_crash(&dir);
        assert!(first.is_some_and(|s| s.contains("Kind: panic")));
        assert!(take_pending_crash(&dir).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn crash_log_capped_at_64kb() {
        let dir = temp_dir("log_cap");
        let big = "x".repeat(20_000);
        for _ in 0..5 {
            append_crash_log(&dir, &big);
        }
        let meta = std::fs::metadata(dir.join("crash.log")).expect("crash.log exists");
        assert!(meta.len() <= MAX_CRASH_LOG_BYTES as u64);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn github_issue_url_autofills_form_fields_for_incident() {
        let ctx = DiagContext {
            version: "2.2.3",
            dpi: 120,
            theme: "Monokrom",
            tab_count: 3,
            ram_mb: 240,
            incident: Some(
                "Launara v2.2.3 (x86_64)\nKind: ui_freeze\nDetail: UI thread unresponsive for more than 15 seconds"
                    .to_string(),
            ),
        };
        let url = build_github_issue_url(&ctx);
        assert!(url.starts_with(GITHUB_ISSUES_NEW));
        assert!(url.contains("template=bug_report.yml"));
        assert!(url.contains("&title="));
        assert!(url.contains("&steps="));
        assert!(url.contains("&diagnostics="));
        assert!(!url.contains("&body="));
        assert!(url.contains("v2.2.3"));
        assert!(url.contains("ui_freeze"));
    }

    #[test]
    fn github_issue_url_uses_specific_title_for_webview_crash() {
        let ctx = DiagContext {
            version: "2.2.3",
            dpi: 96,
            theme: "Monokrom",
            tab_count: 2,
            ram_mb: 180,
            incident: Some(
                "Kind: webview_crash\nDetail: WebView2 renderer process failed".to_string(),
            ),
        };
        let url = build_github_issue_url(&ctx);
        assert!(url.contains("WebView2%20renderer%20process%20crashed"));
    }

    #[test]
    fn github_issue_url_omits_steps_for_manual_report() {
        let ctx = DiagContext {
            version: "2.2.3",
            dpi: 96,
            theme: "Monokrom",
            tab_count: 1,
            ram_mb: 120,
            incident: None,
        };
        let url = build_github_issue_url(&ctx);
        assert!(url.contains("template=bug_report.yml"));
        assert!(url.contains("&title="));
        assert!(url.contains("&diagnostics="));
        assert!(!url.contains("&steps="));
        assert!(!url.contains("&body="));
    }
}
