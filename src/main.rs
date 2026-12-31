//! Launara — browser desktop Windows dari Lau Studio.
//! v0.7 rombak UI: chrome empat baris frameless Direct2D/
//! DirectWrite di atas Fase 1-3 (Mode Hemat, Jejak Tab, Ruang,
//! Pengaturan + first-run, Kapsul/Klaim/Pantau/Izin, Panel AI +
//! Kotak Prompt). Lihat README.md untuk cara build dan batas
//! jujur versi ini.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai_byok;
mod app;
mod bug_report;
mod bukti;
mod extensions;
mod hemat;
mod home_page;
mod ipc;
mod migrate;
mod music;
mod panel_ui;
mod pet;
mod prompt;
mod render;
mod settings;
mod store;
mod theme;
mod ui;
mod updater;
mod webview;

fn main() {
    // COM apartment untuk WebView2, dan kesadaran DPI per-monitor
    // supaya chrome tetap tajam saat pindah layar beda skala.
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
        );
        let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwareness(
            windows::Win32::UI::HiDpi::PROCESS_PER_MONITOR_DPI_AWARE,
        );
    }

    if let Err(e) = app::run() {
        eprintln!("Launara berhenti: {e}");
        std::process::exit(1);
    }
}
