# Changelog

All notable changes to **Launara** are documented in this file.

## v2.1.0

### Highlights
- **Split View (`Ctrl+Shift+S`):** View two tabs side-by-side in a single window with a theme-synced draggable divider (`25%–75%`, double-click to reset `50/50`), sidebar split indicator, automatic sleep protection for the right pane, and **Open in Split View** in the tab right-click menu.
- **Command Palette (`Ctrl+Shift+P`):** Instant theme-synced keyboard launcher to jump to open tabs, switch workspaces or themes, toggle Split View / FullScreen / Reader / PiP / Force Dark, and run actions without touching menus.
- **Opt-in Auto-Update Check:** Optional startup update check toggle in **Settings → Data & About** (off by default for Zero Telemetry; silently notifies via toast only when a newer GitHub Release is available).
- **Cleaner Settings UI:** Reorganized **Data & About** (Updates & About moved to the top), **Privacy & Permissions**, and **Memory Saver & RAM** into focused, easy-to-scan cards, with updated keyboard shortcuts.
- **3×2 Speed Dial Grid:** Polished `launara://home` into a balanced 3×2 grid aligned with the search bar (responsive 2-column layout in narrow Split View panes).
- **GitHub Actions CI/CD:** Added automated `ci.yml` (`fmt`, `clippy -D warnings`, unit tests, release build check) and `release.yml` (automated `launara-setup.exe` + `SHA256SUMS.txt` publishing, zero ZIP archives).
- **Modular Architecture Refactor:** Split large `src/app.rs` and `src/ui.rs` into focused submodules (`src/app/{palette,shortcuts,panel_bridge,panel_entries,io_ops,ext_ops}.rs` and `src/ui/{settings_view,popup_view}.rs`) while maintaining 100% backward compatibility with existing user data.

### Verification
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --all-targets -- -D warnings`: 0 warnings
- `cargo test --bin launara`: 76/76 PASS
- Standalone installer: `launara-setup.exe` + `SHA256SUMS.txt` (SHA-256 verified, no ZIP archives)

## v2.0.0

### Highlights
- **Browser Extensions (CRX3/CRX2 & Unpacked):** Install extensions directly from the Chrome Web Store or load local unpacked developer folders with enable/disable, pinned toolbar icons, floating `380×540` popup windows, and clean removal.
- **Modern Theme-Synced Popovers:** Replaced native Win32 popup menus (Extensions, Quick Menu `...`, Tab Right-Click) with rounded, theme-synced popover cards.
- **Uniform Settings Hero Banners:** Added minimalist pixel hero banners across all 6 Settings tabs.
- **Security Hardening:** XSS escaping across panel and home views, fail-closed SHA-256 verification with WinHTTP timeouts, custom-folder `--update` retry, and Windows `VERSIONINFO` metadata.
