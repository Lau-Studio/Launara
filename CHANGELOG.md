# Changelog

All notable changes to **Launara** are documented in this file.

## v2.3.2

### Fixes & Improvements
- **Live Memory Saver Sync (`src/app.rs`, `src/panel_ui.rs`):**
  - Synchronized the Memory Saver panel (`Main`, `Pages`, `GPU`, `Utility & Network`, and `Total now`) live every 2 seconds via zero-flicker in-place DOM updates so it always matches the bottom sidebar RAM meter.
- **Auto-Trim & 1-Click `Trim RAM` (`src/hemat.rs`, `src/app.rs`, `src/app/panel_bridge.rs`):**
  - Added Win32 `K32EmptyWorkingSet` (`trim_working_sets`) + V8 `collect_garbage()` to immediately reclaim idle GPU/WebView2 working-set pages back to Windows — triggered automatically 2 seconds after sleeping/discarding tabs and on-demand via the new **⚡ Trim RAM** button in the Memory Saver panel.

### Verification
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --all-targets -- -D warnings`: 0 warnings
- `cargo test --bin launara`: 134/134 PASS

## v2.3.1

### Fixes
- **Proteus Adaptive Theme + Force Dark / Dark Extensions (`src/theme.rs`, `src/app.rs`, `src/app/palette.rs`, `src/webview.rs`):**
  - Fixed Proteus (`AUTO SITE`) rendering bright white (`#FFFFFF`) chrome on light sites darkened by **Force Dark Mode** (`Emulation.setAutoDarkModeOverride`) by mapping light site backgrounds to Blink Auto Dark dark surfaces (`apply_force_dark_bg`) while preserving already-dark site colors and WCAG `>= 4.5:1` contrast.
  - Refreshed DWM titlebar, address bar brush, side panels, Music UI, and Pet immediately when toggling Force Dark Mode (`toggle_force_dark`).
  - Hardened `build_site_color_init_js()` to handle CSS `filter: invert(...)` extensions, `color-scheme: dark` transparent canvases, Dark Reader / Bootstrap theme attributes, and late `<style>`/`<link>` insertions in `<head>` (0 polling).

### Verification
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --all-targets -- -D warnings`: 0 warnings
- `cargo test --bin launara`: 134/134 PASS

## v2.3.0

### Highlights
- **5 Ancient Greek Studio Themes + `Proteus` Seamless Adaptive Mode (`src/theme.rs`, `src/webview.rs`, `src/ui.rs`, `src/app.rs`):**
  - 5 comfortable, OKLCH/WCAG/APCA-verified Studio themes: **Nyx**, **Proteus** (`AUTO SITE`), **Arcadia**, **Apollo**, and **Aegean**.
  - **Proteus** samples the actual painted top/left viewport background color per tab (event-driven, 0 polling, ~0 RAM) and seamlessly blends the top bar, sidebar, translucent peek overlay, address bar, panels, Music UI, Link Peek, and Pet with zero chrome divider lines and automatic WCAG `>= 4.5:1` contrast.
  - Enabled **ClearType** text rendering on opaque Direct2D surfaces, **pixel-snapped Lucide vector icons** (`tiered_stroke` `1.35 / 1.65 / 2.0`), full **Windows color emoji** (`D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT`), ComCtl32 v6 manifest (`EM_SETCUEBANNER`), `frame_inactive`, and `reduced_motion`.
- **Collapsible Tab Folders, Rich UI & Middle-Click Background Tabs (`src/ui.rs`, `src/app.rs`, `src/store.rs`, `src/panel_ui.rs`):**
  - Collapsible Tab Folders per Space with **10 Lucide vector icons + 10 color emojis**, subtle folder containers, color-matched tree guides, collapsed 3-favicon stacks, active-tab & audio indicators, hover `+` quick new-tab button, double-click inline rename, and 60 FPS FLIP drag-and-drop.
  - Rich folder right-click menu: *New tab in folder*, *Sleep tabs in folder (Save RAM)*, *Mute/Unmute folder audio*, *Rename*, *Move to Space*, *Color*, *Icon/Emoji*, *Ungroup*, and *Close all tabs*.
  - 1-click **Auto-Group Tabs by Domain** button in the Open Tabs header and Command Palette.
  - **Middle-Click (`Scroll Click`) / `Ctrl+Click`** opens links (including inside `<iframe>`s) and sidebar bookmarks in the background without stealing focus, inheriting the parent tab's folder.
- **Compact Zero-WebView2 Link Peek (*Intip Tautan*) (`src/ui/link_peek_view.rs`, `src/app.rs`):**
  - Hover external text links (or `Shift+Hover` for instant same-domain previews, or right-click → *Peek Link*) to open a compact native preview card with **0 WebView2 instances**, 64-URL LRU cache, Quick Read, Pin (thumbtack), security badges (Dead Link 404 / HTTP / Download), and SSRF protection (blocking private/loopback/CGNAT/alternate IPv4 notations).
- **Launara Pet Companion (`src/pet/`, `src/app/pet_ops.rs`):**
  - Optional browser-only 2D anime companion (`< 1.2 MB` RAM, `0% CPU` when idle/Calm Mode, strictly blocked in Private/Burn Tabs) with **5 skins × 12 poses** (*Chibi Sora*, *Chibi Ren*, *Kai Skater* with skateboard cruise physics, *Sera Angel* with wing-flap levitation, *Noel*) + custom `<data_dir>/pet/*.png` skin override.
  - Frosted-glass **Radial Arc Menu**, **Edge-Peek**, **Magic Pocket** (Pomodoro timer, reminders, local clipboard history with smart math/URL detection, quick scratchpad with blur flush), and smart sentinels (downloads, RAM, audio tab mute, file drag-and-drop).
- **AdGuard AdBlocker Recommendation & Shortcut Hardening (`src/panel_ui.rs`, `src/ui/settings_view.rs`, `src/app/shortcuts.rs`):**
  - Replaced uBlock Origin Lite recommendation with **AdGuard AdBlocker** (`bgnkhhnnamicmpeenaelnjfhikgbkllg`).
  - Deferred Pet `WM_CLIPBOARDUPDATE` reading by 60ms to eliminate `Ctrl+C` clipboard contention with Chromium/WebView2, added `!shift` guards to single-`Ctrl` shortcuts, fixed `Ctrl+L/K`/`Alt+D`/`F6` from Find/Rename/Peek states, and prioritized `Esc` to close Find/Rename before exiting fullscreen.
  - Includes all `v2.2.1`–`v2.2.3` hotfixes (sidebar peek reliability, fullscreen lockup fix, zero-telemetry bug reporter & watchdog fix).

### Verification
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --all-targets -- -D warnings`: 0 warnings
- `cargo test --bin launara`: 134/134 PASS
- Standalone installer: `launara-setup.exe` + SHA-256 verified, zero ZIP archives

## v2.2.3

### Bug Fixes
- **GitHub Issue Form Auto-Fill (`src/bug_report.rs`):** Replaced the ignored `&body=` query parameter with form field IDs (`&title=`, `&steps=`, `&diagnostics=`) matching `.github/ISSUE_TEMPLATE/bug_report.yml`, so auto-detected crash/freeze reports pre-fill the required description and diagnostics cleanly without empty-field validation errors. Removed duplicate markdown fencing around `diagnostics` (the form already uses `render: text`) and added specific issue titles per incident kind (`ui_freeze`, `webview_crash`, `d2d_recreate`, `panic`).
- **UI Freeze Watchdog False-Positive Fix (`src/bug_report.rs`, `src/app.rs`):** Fixed an off-by-one bug where the watchdog could report `ui_freeze` after only 5 seconds of busyness, added a 15-second startup grace period, added an `IsWindow` guard before posting heartbeat pings, required 3 consecutive missed pings (>=15s continuous unresponsiveness), and removed `last_crash.txt` when a recovered freeze popup is shown so reopening Launara does not show a duplicate popup.

### Verification
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --all-targets -- -D warnings`: 0 warnings
- `cargo test --bin launara`: 115/115 PASS
- Standalone installer: `launara-setup.exe` + `SHA256SUMS.txt` (SHA-256 verified, zero ZIP archives)

## v2.2.2

### Bug Fixes
- **Fullscreen Lockup & White Screen Fix (`src/app.rs`, `src/app/shortcuts.rs`, `src/webview.rs`):**
  - Forwarded `Esc` and `F11` through `is_browser_accelerator` during HTML/browser fullscreen so pressing `Esc` or `F11` always exits fullscreen cleanly (even inside embedded video/iframes).
  - Called `SW_RESTORE` before entering monitor fullscreen when maximized (preventing `WM_NCCALCSIZE` inset bugs and no-op `SW_MAXIMIZE` on exit), and called `SW_MAXIMIZE` + `SWP_FRAMECHANGED` + `sync_peek()` when exiting.
  - Exited `html_fullscreen` automatically when switching away from the fullscreen tab, guarded missing/discarded fullscreen views in `layout_children()`, and processed delayed `EVENT_FULLSCREEN` exit events from background tabs.
  - Always painted `content_host` (`WM_PAINT`) with the active theme's background color (`c.bar`) to eliminate blank white flashes/screens during transitions.

### New Features
- **Zero-Telemetry Bug Reporter & Crash/Freeze Detector (`src/bug_report.rs`, `.github/ISSUE_TEMPLATE/bug_report.yml`):**
  - Added an in-memory 30-event ring buffer of sanitized breadcrumbs (no URLs, titles, history, or personal data).
  - Added a global `panic::set_hook` writing `last_crash.txt` & capped `crash.log` (64 KB); on next startup, Launara automatically shows a non-intrusive Bug Report popup if a crash/freeze occurred.
  - Added a lightweight UI freeze watchdog thread (10s unresponsive detection, 10-minute cooldown) that logs `ui_freeze` and pops up a recovery report card.
  - Added runtime error popup triggers (10-minute per-kind cooldown) for WebView2 `ProcessFailed` and repeated Direct2D target loss (`d2d_recreate`).
  - Added **Report Bug** to the Quick Menu (`...`) and Command Palette (`Ctrl+Shift+P`), with 1-click **Report on GitHub** (pre-filled issue URL) and **Copy Info** buttons.

### Verification
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --all-targets -- -D warnings`: 0 warnings
- `cargo test --bin launara`: 113/113 PASS
- Standalone installer: `launara-setup.exe` + `SHA256SUMS.txt` (SHA-256 verified, zero ZIP archives)

## v2.2.1

### Hotfixes
- **Auto-Hide Sidebar Peek Reliability (`src/app.rs`):** Fixed cases where moving the cursor to the left edge failed to reveal the sidebar when hidden (`Ctrl+B` / `Ctrl+Shift+B`):
  - Expanded foreground window check to recognize Launara-owned popups (`GetAncestor(..., GA_ROOTOWNER)` & `GetWindow(..., GW_OWNER)`) instead of hiding peek whenever an owned popup is active.
  - Checked `IsWindowVisible(peek_hwnd)` and raised `peek_hwnd` with `HWND_TOP` + `SWP_NOACTIVATE | SWP_SHOWWINDOW` so it is never buried behind sibling owned popups.
  - Narrowed `edit_mode` suppression to sidebar-only inline edits (`NewRuang` / `RenameRuang`) so `Ctrl+F` Find and right-side panel inputs no longer block sidebar peek.
  - Added left-edge tolerance (`-6px`), widened Zen Mode trigger zone (`14px`), tightened polling to `80ms` (`2` ticks), added `is_fullscreen()` guard, and added `peek_require_leave` on `Hit::ToggleSidebar` to prevent instant bounce-open when hiding.

### Verification
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --all-targets -- -D warnings`: 0 warnings
- `cargo test --bin launara`: 108/108 PASS
- Standalone installer: `launara-setup.exe` + `SHA256SUMS.txt` (SHA-256 verified, zero ZIP archives)

## v2.2.0

### Highlights
- **Launara Music (Ad-Free Built-In Music Player):** Built directly into Launara with zero new Cargo dependencies — YouTube Music Innertube catalog, Side Panel + Full Tab (`launara://music`) + Dynamic Island v2 pill & expanded popover, live YTM search suggestions (`get_search_suggestions`), history-aware Smart Quick Picks (`RDAMVM`), Smart Auto-Pause across tabs, Sleep Timer (`15m / 30m / 60m / End`), 3-band Web Audio EQ (`Flat / Bass / Vocal / Late Night`), Auto-Radio, lazy LRCLIB synced lyrics, public Spotify & YTM playlist import, 60s Auto-Sleep RAM + Stop/Free RAM button, last-track & position persistence across restarts (`music.dat`), and Command Palette `play <query>` quick-play.
- **Enhanced Ad Blocker & Element Picker (Zap Mode):** Expanded tracker/ad blocklist, YouTube ad-pruning script, per-domain cosmetic Zap Mode rules, per-domain allowlist, and anti-autoplay toggle.
- **Smarter Tab Sleep Protection:** Unified `is_sleep_protected` guarding active/split panes, audible tabs, pinned tabs, whitelisted domains, and active downloads.
- **UI/UX Calibration & Accessibility:** WCAG AA/AAA calibrated Monokrom palette (`ThemeStyle` foundation ready for future shape-based themes), semantic Direct2D icons (`Sparkle`, `Clock`, `Focus`), unified left-rail Extensions styling, improved Sleeping/Discarded tab contrast, smart URL navigation on `launara://home`, fixed `Ctrl+J` shortcut label conflict, and inline SVG music controls with docked quick tools.

### Verification
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --all-targets -- -D warnings`: 0 warnings
- `cargo test --bin launara`: 108/108 PASS
- Standalone installer: `launara-setup.exe` + `SHA256SUMS.txt` (SHA-256 verified, zero ZIP archives)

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
