# Changelog

All notable changes to **Launara** are documented in this file.

## v2.1.1

### Security & Stability Hotfixes
- **OAuth & `window.open` Popups Across Workspaces & Private Mode:** Fixed OAuth sign-in popups (`attach_popup_window`) to inherit the opener tab's isolated workspace profile (`ruang-*`) and `InPrivate` state via `CreateCoreWebView2ControllerWithOptions`, preserving `window.opener` without `E_INVALIDARG` failures, synced popup background & clean User-Agent, and ensured `PendingPopup` deferrals always complete cleanly on early error/drop.
- **Download Cancel/Pause UI Thread Deadlock Fix:** Released the `DOWNLOAD_OPS` mutex before invoking `ICoreWebView2DownloadOperation::Cancel()`, `Pause()`, and `Resume()` so synchronous `StateChanged` COM callbacks never deadlock the UI thread, and unsubscribed download COM event tokens before canceling on shutdown.
- **Extension Manifest, Bookmarks & BYOK JSON Unicode Hardening:** Fixed a 4-byte index overrun on UTF-16 surrogate pair emojis (`\uD83D\uDE80`), prevented UTF-8 char-boundary panics on backslash-escaped multi-byte characters (`\é`) and malformed `\u` escapes in `extensions.rs`, guarded truncated `\u` escapes against swallowing closing quotes in `store.rs`, `ai_byok.rs`, and `bukti.rs`, and added HTTP status checking to BYOK AI requests.
- **Extension Panel & Popover XSS Hardening:** Replaced HTML entity escaping with single-quote JS attribute escaping (`esc_js_attr`) across all `onclick` handlers in the Extensions side panel and popover.
- **Zero FFI Boundary Panics:** Replaced all `.expect()` calls inside WebView2 COM completion callbacks with non-panicking channel sends and removed all remaining non-test `.unwrap()` calls.
- **Accurate Crash Recovery (`ProcessFailedKind`):** Restricted automatic tab reloads to genuine main-frame renderer failures (`RENDER_PROCESS_EXITED` / `RENDER_PROCESS_UNRESPONSIVE`), added full environment & controller recovery for `BROWSER_PROCESS_EXITED`, and stopped harmless subframe/GPU/utility process exits from force-reloading active tabs.
- **Custom Error Page & `launara://home` URL Preservation (Including Back Navigation):** Tagged synthetic `NavigateToString` views (`<!--launara-home-->` and `<!--launara-error-->`) so `data:text/html` never leaks into `tab.url`, history, or the address bar; pressing **Back** returns cleanly to `launara://home`; Error Page **Try again** + `F5` / `Ctrl+R` retries the original failed URL; and all `COREWEBVIEW2_WEB_ERROR_STATUS` / `COREWEBVIEW2_PROCESS_KIND` / Win32 values now map to official crate constants.
- **URL Tracker Stripper Safety:** Restricted `strip_trackers` strictly to `http://` and `https://` URLs that actually contain tracker parameters so `data:`, `javascript:`, `chrome-extension:`, and trailing-`?` POST requests are never altered.
- **Right Alt & International `AltGr` Keyboards:** Switched modifier detection from `VK_LMENU` to `VK_MENU` across WebView2 accelerators, chrome shortcuts, and native `EDIT` controls so `AltGr` character input is never hijacked as `Ctrl+...` shortcuts and Right Alt navigation works reliably.
- **Split View & Burn Tab Edge Cases:** Protected the Split View right pane from manual/timer sleep and discard, automatically woke both panes when switching back to a Space, preserved the left tab's address bar URL on single-tab split, fixed layout & state cleanup when closing or moving a split pane across Spaces, enabled HTML video fullscreen from either split pane, and prevented **Close other tabs** from archiving ephemeral Burn Tabs to `data.txt`.
- **High-DPI Settings Layout & Per-Monitor Installer DPI:** Wrapped Settings option chips across rows so zoom and memory chips never disappear at `125%–200%` DPI or half-screen Snap widths, fixed `Hit::OpenIzinPanel` focus geometry in Settings, and added `WM_DPICHANGED` handling + raw `cmd.exe /C` self-delete quoting for paths with spaces to `launara-setup.exe`.
- **Resource Cleanup, Multi-Space Extensions, `--data-dir` Isolation & Auto-Updater Hardening:** Fixed DoH `Local State` syncing to target WebView2's real `EBWebView\Local State` path and hardened JSON patching against `null`/nested values, freed GDI `HBRUSH`/`HFONT` handles on exit, added `OFN_NOCHANGEDIR` to Win32 file dialogs, forwarded canonicalized `--data-dir` to Private Windows, synced extension install/disable/remove across awake and sleeping Spaces (with Portable Mode CWS path fallback), made `config.txt` saves atomic, fixed `dl:clear` persistence, and improved Unicode matching in Command Palette & address autocomplete.
- **Secure Cloudflare DoH (`mode: "secure"`):** Upgraded DNS-over-HTTPS in `EBWebView\Local State` from `"automatic"` to `"secure"` with Cloudflare (`https://cloudflare-dns.com/dns-query`) to prevent ISP DNS poisoning `ERR_1` errors on DuckDuckGo and other blocked sites.
- **Download Manager Pause/Resume & Completion Polling:** Classified `INTERRUPTED` + `USER_PAUSED` (or `was_paused && can_resume`) as **Paused** instead of **Cancelled**, tracked pause state before calling `op.Pause()`/`Resume()`/`Cancel()`, and added lightweight timer polling for active downloads so completed transfers never stall at `X / X MB`.
- **Internal Popover Context Menu & Tab Right-Click Fix:** Disabled default WebView2 browser context menus, DevTools, status bar, and zoom controls on internal popover/panel WebView2 views and switched tab right-click triggers to `WM_RBUTTONUP`, eliminating the duplicate `Back / Refresh / Inspect` menu overlapping the tab menu.
- **Complete Quick Menu (`...`) & Command Palette Parity:** Added `Reopen Closed Tab` (`Ctrl+Shift+T`), `Capture Evidence Capsule` (`Ctrl+Shift+K`), and `AI Panel` (`Ctrl+Shift+A`) to the Quick Menu (`...`) and Command Palette so every `Ctrl+Shift` action is reachable by mouse even when GPU drivers intercept global hotkeys.

### Verification
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --all-targets -- -D warnings`: 0 warnings
- `cargo test --bin launara`: 88/88 PASS
- Standalone installer: `launara-setup.exe` + `SHA256SUMS.txt` (SHA-256 verified, no ZIP archives)

## v2.1.0

### Highlights
- **Split View (`Ctrl+Shift+S`):** View two tabs side-by-side in a single window with a theme-synced draggable divider (`25%–75%`, double-click to reset `50/50`), sidebar split indicator, automatic sleep protection for the right pane, and **Open in Split View** in the tab right-click menu.
- **Command Palette (`Ctrl+Shift+P`):** Instant theme-synced keyboard launcher to jump to open tabs, switch workspaces or themes, toggle Split View / FullScreen / Reader / PiP / Force Dark, and run actions without touching menus.
- **Opt-in Auto-Update Check:** Optional startup update check toggle in **Settings → Data & About** (off by default for Zero Telemetry; silently notifies via toast only when a newer GitHub Release is available).
- **Cleaner Settings UI:** Reorganized **Data & About** (Updates & About moved to the top), **Privacy & Permissions**, and **Memory Saver & RAM** into focused, easy-to-scan cards, with updated keyboard shortcuts.
- **3×2 Speed Dial Grid:** Polished `launara://home` into a balanced 3×2 grid aligned with the search bar (responsive 2-column layout in narrow Split View panes).
- **GitHub Actions CI/CD:** Added automated `ci.yml` (`fmt`, `clippy -D warnings`, unit tests, release build check) and `release.yml` (automated `launara-setup.exe` + `SHA256SUMS.txt` publishing, zero ZIP archives).
- **Under-the-Hood Improvements:** Modularized internal architecture for faster builds and smoother maintenance, with 100% backward compatibility for existing user profiles and Portable Mode.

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
