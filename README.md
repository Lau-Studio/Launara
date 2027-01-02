# Launara

> *“Explore the world, remember the way back.”*

**Launara** is a native Windows desktop browser by **Lau Studio**, built from scratch with Rust, Win32, Direct2D/DirectWrite, and Microsoft Edge WebView2. Designed to be fast, lightweight, and memory-efficient—without Electron—it keeps your browsing, research, and privacy strictly local on your device.

![Launara Desktop Browser](assets/demo/launara-intro-preview.webp)

---

<p align="center">
  <a href="https://ko-fi.com/laustudio_">
    <img src="https://ko-fi.com/img/githubbutton_sm.svg" alt="Support Lau Studio on Ko-fi" height="36" />
  </a>
</p>

---

[![Release](https://img.shields.io/github/v/release/Lau-Studio/Launara?style=flat&label=release&labelColor=111111&color=e5e5e5)](https://github.com/Lau-Studio/Launara/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Lau-Studio/Launara/total?style=flat&label=downloads&labelColor=111111&color=e5e5e5)](https://github.com/Lau-Studio/Launara/releases)
[![Stars](https://img.shields.io/github/stars/Lau-Studio/Launara?style=flat&label=stars&labelColor=111111&color=e5e5e5)](https://github.com/Lau-Studio/Launara/stargazers)
[![License](https://img.shields.io/github/license/Lau-Studio/Launara?style=flat&label=license&labelColor=111111&color=e5e5e5)](LICENSE)
[![CI](https://github.com/Lau-Studio/Launara/actions/workflows/ci.yml/badge.svg)](https://github.com/Lau-Studio/Launara/actions/workflows/ci.yml)
[![Release Build](https://github.com/Lau-Studio/Launara/actions/workflows/release.yml/badge.svg)](https://github.com/Lau-Studio/Launara/releases/latest)

Windows Native · Rust · Zero Telemetry · 100% Clean-Room

---

## Why Launara?

- **Lightweight & Memory-Efficient:** Built natively for Windows with no Electron overhead, complete with a per-process RAM monitor and automatic tab sleeping.
- **Local-First Privacy:** Built-in ad and tracker blocking, DNS over HTTPS, and zero telemetry or forced cloud sync.
- **Built for Focus & Research:** Isolated workspaces, an evidence clipper, claim notes, page change tracking, versioned prompt storage, and optional Bring-Your-Own-Key (BYOK) AI.
- **Clean Out of the Box:** Fresh installations start completely clean—no preloaded bookmarks, sample workspaces, or promotional clutter.

---

## Key Features

### Interface & Reading Experience
- **5 Ancient Greek Studio Themes + Proteus Seamless Mode:** Choose from **Nyx** (neutral charcoal), **Proteus** (seamless adaptive theme that automatically blends the top bar, sidebar, and translucent peek overlay with the active website's color—borderless with automatic WCAG-verified contrast), **Arcadia**, **Apollo**, and **Aegean**.
- **Crisp Native Rendering:** Direct2D ClearType text on opaque surfaces, pixel-snapped Lucide vector icons, full Windows color emoji support, and ComCtl32 v6 bilingual placeholders.
- **Compact Vertical Sidebar & Collapsible Tab Folders:** Group tabs into color-coded collapsible folders with **10 Lucide vector icons + 10 color emojis**, subtle folder containers, collapsed 3-favicon previews, hover `+` new-tab button, double-click inline rename, 1-click **Auto-Group by Domain**, smooth 60 FPS FLIP drag-and-drop, and batch folder actions (*Sleep Tabs*, *Mute Audio*, *Move to Space*, *Ungroup*, *Close All*). Middle-click (`Scroll Click`) or `Ctrl+Click` opens links in the background while inheriting the parent tab's folder.
- **Zero-WebView2 Link Peek (*Intip Tautan*):** Hover external text links (or `Shift+Hover` for instant same-domain previews, or right-click → *Peek Link*) to inspect page title, summary, security badges (Dead Link / HTTP / Download), Quick Read, and Pin—all in a compact native card using **0 WebView2 instances**, SSRF protection, and a 64-URL LRU cache.
- **Launara Pet (Optional Browser Companion):** A lightweight (`< 1.2 MB` RAM, `0% CPU` when idle/Calm Mode, strictly blocked in Private/Burn Tabs) 2D anime desktop companion featuring **5 skins × 12 poses** (*Sora*, *Ren*, *Kai Skater*, *Sera Angel*, *Noel*) + custom `<data_dir>/pet/*.png` skin folder support, a frosted-glass **Radial Arc Menu**, **Edge-Peek**, **Magic Pocket** (Pomodoro timer, reminders, local clipboard history with smart math/URL detection, and quick scratchpad), and smart sentinels (downloads, RAM, audio tab mute).
- **Launara Music (Ad-Free Built-In Player):** Built-in YouTube Music Innertube player with Side Panel, Full Tab (`launara://music`), Dynamic Island v2 pill & popover, live search suggestions, 3-band Web Audio EQ, Sleep Timer, lazy synced lyrics (LRCLIB), Auto-Radio, and 60s Auto-Sleep RAM.
- **Split View (`Ctrl+Shift+S`):** View two tabs side-by-side in one window with a theme-synced draggable divider (double-click divider to reset 50/50) and one-click **Open in Split View** from the tab right-click menu.
- **Command Palette (`Ctrl+Shift+P`):** Instant keyboard launcher to jump between tabs, switch workspaces or themes, auto-group tabs by domain, toggle Split View / FullScreen / Reader / PiP, quick-play music, and run actions without touching menus.
- **FullScreen Mode with Translucent Peek:** Hide the entire sidebar for distraction-free browsing; move your cursor to the left edge of the screen to reveal a frosted translucent peek sidebar.
- **Visual Comfort & Default Page Zoom:** Optional **Force Dark Mode**, anti-white-flash backgrounds, default zoom `60%–200%`, customizable Speed Dial (`launara://home` + custom wallpaper), and instant **English / Bahasa Indonesia** switching.

### Performance & Memory Management
- **Instant Startup:** The native window appears immediately while the browser engine initializes asynchronously in the background.
- **Transparent RAM Monitor:** View real-time memory usage broken down by process (*Main*, *Pages*, *GPU*, and *Utility*) directly from the sidebar.
- **Automatic Tab Sleeping:** Automatically suspend inactive tabs after a chosen idle period (`30s` – `30m`) or whenever total memory crosses your configured RAM limit (`512 MB` – `2.0 GB`).
- **Engine Optimizations:** Tuned media buffers, automatic garbage collection after navigation, plus opt-in **RAM-only cache** and **Disable GPU** modes.

### Privacy & Ad Blocking
- **Fast Per-Domain Ad & Tracker Blocker + Zap Mode:** Blocks ad and tracker domains directly at the network request layer, with **1-click per-site whitelisting**, interactive **Element Picker (Zap Mode)**, first-party protection, and 1-click **AdGuard AdBlocker** recommendation in the Extensions panel for extra blocking.
- **Cleaner Web Pages & Zero-Telemetry Bug Reporter:** Lightweight cosmetic ad hiding, anti-autoplay protection, automatic blocking of unrequested popups, native OAuth sign-in popups, and a local sanitized crash/freeze bug reporter (`Report Bug` in Quick Menu & Command Palette).
- **Data Control & Security:** DNS over HTTPS (DoH), automatic tracking-parameter stripping from URLs, local password storage, cross-workspace browsing data clearing, and optional clear-on-exit.

### Workspaces, Research & Productivity
- **Isolated Workspaces:** Organize work, research, and personal browsing in one window with separate profiles and cookies per workspace, plus **Private Windows** (`--private`).
- **Integrated Research Side Panel:**
  - **Notes (Evidence Capsules & Claims):** Clip selected text straight from the web right-click menu, log claims with sources, and export everything to Markdown (`.md`).
  - **Tab Trail & History:** Retrace your browsing path and search global history effortlessly.
  - **Page Monitor:** Periodically check selected web pages for content changes.
  - **Versioned Prompt Box:** Save, organize, and iterate on local prompt templates.
  - **Visible Permissions:** Review and manage camera, microphone, location, and notification permissions per site.
- **Flexible AI Integration:** Use web-based AI tools in the side panel or connect your own API key (**BYOK**) stored securely in Windows Credential Manager.
- **Tab & Download Controls:**
  - **Browser Extensions (CRX3 & Unpacked):** Install MV2/MV3 extensions directly from the Chrome Web Store (by URL or 32-character ID) or load local unpacked developer folders, with enable/disable, popup/options launcher, and clean removal via the **Extensions** side panel.
  - **Colored Tab Groups & Burn Tabs:** Group tabs by color or open ephemeral Burn Tabs that leave no history behind—accessible in 1 click via the **Quick Menu (`...`)** or tab right-click menu.
  - **Reader Mode & Picture-in-Picture:** Read articles without clutter or pop videos out into a floating player.
  - **Download Manager:** Real-time transfer speed, ETA, pause/resume/cancel, custom save folder or ask-every-time prompt, persistent download history, and close confirmation while downloads are active.

### Migration, Portability & Updates
- **Import from 13 Browsers:** Automatically import bookmarks and history from Chrome, Edge, Brave, Vivaldi, Opera, Opera GX, Arc, Chromium, Firefox, LibreWolf, Waterfox, Zen, and Floorp. Also supports HTML bookmark export and CSV password import into Windows Credential Manager.
- **Portable Mode:** Place a `data/` folder or an empty `portable.txt` file next to `launara.exe` to store all settings, data, and profiles locally without touching `%APPDATA%`.
- **Default Browser & Single-Instance:** External links clicked in other Windows apps open seamlessly in your existing Launara window.
- **Single-File Installer & Verified Updates:** Install with one standalone `launara-setup.exe` featuring atomic updates, a clean self-removing uninstaller, GitHub Releases update checks verified with **SHA-256**, and an opt-in startup auto-update check toggle in **Settings → Data & About** (off by default for Zero Telemetry).

---

## Essential Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+Shift+P` | Open Command Palette |
| `Ctrl+Shift+S` | Toggle Split View (side-by-side tabs) |
| `Ctrl+B` | Toggle sidebar |
| `Ctrl+Shift+B` | Toggle FullScreen mode |
| `Ctrl+T` / `Ctrl+W` | New tab / close active tab |
| `Ctrl+L` | Focus address bar |
| `Ctrl+F` | Find in page |
| `Ctrl+P` | Print page |
| `Alt+R` | Toggle Reader Mode |
| `Alt+P` | Toggle Picture-in-Picture |
| `Shift+Hover` / `Middle-Click` | Instant Link Peek (same-domain) / Open link in background tab |
| `Ctrl+Shift+E` | Toggle Extensions panel |

> All major features (Tab Groups, Burn Tabs, Private Window, Reader Mode, PiP, FullScreen, and Settings) are also directly accessible by mouse via the **Quick Menu (`...`)** at the top of the sidebar or by right-clicking any tab.

---

## Installation

**System Requirements:** Windows 10 or Windows 11 (64-bit) with Microsoft Edge WebView2 Runtime (pre-installed on most Windows 10/11 machines).

### Option 1: Standalone Installer (Recommended)
1. Download `launara-setup.exe` from the [Latest Release](https://github.com/Lau-Studio/Launara/releases/latest).
2. Run `launara-setup.exe`.
3. *(Optional)* Choose a custom installation folder and check **Set as Default Browser** or **Launch Launara after install**.
4. Click **Install** — the installer verifies WebView2 Runtime, copies the app, and creates Start Menu / Desktop shortcuts automatically. *(For unattended setup, run `launara-setup.exe --silent`.)*

### Option 2: Portable Mode (No Installation)
1. Place `launara.exe` and `WebView2Loader.dll` in any folder (or USB drive).
2. Create an empty file named `portable.txt` (or a folder named `data/`) in the same directory.
3. Run `launara.exe`. All settings, profiles, and browsing data stay self-contained in that folder without touching `%APPDATA%`.

### Updating & Uninstalling
- **Updates:** Open **Settings → Data & About → Check for Updates** to download and apply SHA-256 verified updates automatically.
- **Uninstall:** Remove Launara cleanly from Windows **Settings → Apps → Installed apps** (your local profile data in `%APPDATA%\Launara` is preserved safely unless you remove it manually).

---

## Building from Source

**Requirements:** Windows 10/11 (x64), Rust toolchain (`stable-x86_64-pc-windows-gnu`), and Microsoft Edge WebView2 Runtime.

```powershell
# Run the full unit test suite
cargo test --bin launara

# Build the release browser binary, then the standalone installer (build order matters)
cargo build --release --bin launara
cargo build --release --bin launara-setup

# Run directly or install via the setup executable
.\target\release\launara.exe
.\target\release\launara-setup.exe
```

---

## Code Architecture

Launara keeps dependencies strictly minimal—relying only on `windows` and `webview2-com`, with no heavy serialization crates or UI frameworks.

| File | Responsibility |
|---|---|
| `src/main.rs` | Application entry point, COM initialization, and per-monitor DPI setup |
| `src/app.rs` + `src/app/` | Application state, Win32 message loop, Split View, Command Palette (`palette.rs`), shortcuts (`shortcuts.rs`), panel bridge (`panel_bridge.rs`), extension ops (`ext_ops.rs`), and I/O ops (`io_ops.rs`) |
| `src/ui.rs` + `src/ui/` | Main chrome layout, sidebar, tab folders, hit testing, Link Peek (`link_peek_view.rs`), full-page Settings UI (`settings_view.rs`), and popovers (`popup_view.rs`) |
| `src/pet/` | Launara Pet companion (`mod.rs`, `render.rs`, `store.rs`, `ui_html.rs`) with 5 anime 12-pose skins, Radial Arc Menu, Magic Pocket, and sentinels |
| `src/music/` | Ad-free built-in Launara Music player (`mod.rs`, `innertube.rs`, `store.rs`, `ui_html.rs`) |
| `src/bug_report.rs` | Zero-telemetry local crash/freeze watchdog and sanitized GitHub issue reporter |
| `src/render.rs` | Direct2D/DirectWrite renderer and translucent composition for the peek sidebar |
| `src/panel_ui.rs` | Theme-synced HTML/CSS interface for the side panel |
| `src/webview.rs` | WebView2 lifecycle, engine flags, ad blocker, downloads, context menus, and error pages |
| `src/hemat.rs` | Memory Saver, tab sleep scheduler, automatic RAM limit, and per-process memory tracking |
| `src/settings.rs` | `config.txt` persistence, search engines, DoH, URL privacy, and site whitelist |
| `src/store.rs` | Atomic local storage (`data.txt`) for workspaces, tabs, groups, history, downloads, notes, and prompts |
| `src/bukti.rs` | Evidence Capsules, Claims Book, Page Monitor, and site permission records |
| `src/extensions.rs` | Chrome Web Store CRX3/CRX2 unpacker, `manifest.json` parser, unpacked loader, and extension registry |
| `src/prompt.rs` | Local versioned Prompt Box |
| `src/theme.rs` | Color palettes and appearance theme definitions |
| `src/ai_byok.rs` | Native WinHTTP BYOK AI client and Windows Credential Manager integration |
| `src/home_page.rs` | Speed Dial start page (`launara://home`) and custom wallpaper loader |
| `src/migrate.rs` | 13-browser importer, HTML bookmark export, CSV password import, and Portable Mode |
| `src/ipc.rs` | Single-instance IPC and external URL argument handling |
| `src/updater.rs` | GitHub Releases update checker with SHA-256 verification |
| `src/bin/launara_setup.rs` | Standalone native Direct2D installer, uninstaller, and updater (`launara-setup.exe`) |

---

## Brand & Principles

- **Visual Identity:** Official name **Launara** with the pure monochrome **Orbit Wheel** mark (`#000000` and `#FFFFFF`). See [`assets/brand/launara-logo/LAUNARA-AI-BRAND-BRIEF.md`](assets/brand/launara-logo/LAUNARA-AI-BRAND-BRIEF.md) for guidelines.
- **100% Clean-Room:** Written independently from scratch.
- **Local & Transparent:** Zero telemetry, zero built-in subscriptions.
- **Support Lau Studio:** Launara is free and open-source. If it helps your workflow, you can support ongoing development on [Ko-fi](https://ko-fi.com/laustudio_).
- **License:** [MIT](LICENSE).
