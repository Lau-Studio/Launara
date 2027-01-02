<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/launara-logo/masters/launara-lockup-horizontal-white.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/brand/launara-logo/masters/launara-lockup-horizontal.svg" />
  <img alt="Launara" src="assets/brand/launara-logo/exports/horizontal/launara-lockup-horizontal-1200.png" width="320" />
</picture>

<br />

### *“Explore the world, remember the way back.”*

**A native Windows desktop browser crafted from scratch in Rust — Win32, Direct2D, DirectWrite, DirectComposition & WebView2.**  
Zero Electron · Zero Telemetry · 2 Cargo Crates · 100% Clean-Room

<br />

[![Release](https://img.shields.io/github/v/release/Lau-Studio/Launara?style=for-the-badge&label=release&labelColor=111111&color=e4e4e7)](https://github.com/Lau-Studio/Launara/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Lau-Studio/Launara/total?style=for-the-badge&label=downloads&labelColor=111111&color=e4e4e7)](https://github.com/Lau-Studio/Launara/releases)
[![Stars](https://img.shields.io/github/stars/Lau-Studio/Launara?style=for-the-badge&label=stars&labelColor=111111&color=e4e4e7)](https://github.com/Lau-Studio/Launara/stargazers)
[![License](https://img.shields.io/github/license/Lau-Studio/Launara?style=for-the-badge&label=license&labelColor=111111&color=e4e4e7)](LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/Lau-Studio/Launara/ci.yml?style=for-the-badge&label=CI&labelColor=111111&color=22c55e)](https://github.com/Lau-Studio/Launara/actions/workflows/ci.yml)

<br />

[**Download for Windows (`launara-setup.exe`)**](https://github.com/Lau-Studio/Launara/releases/latest/download/launara-setup.exe) · [**Website**](https://lau-studio.github.io/Launara/) · [**Changelog**](CHANGELOG.md) · [**Support on Ko-fi**](https://ko-fi.com/laustudio_)

<br />

<img src="assets/demo/launara-intro-preview.webp" alt="Launara Desktop Browser Preview" width="100%" />

<br /><br />

<a href="https://ko-fi.com/laustudio_">
  <img src="https://ko-fi.com/img/githubbutton_sm.svg" alt="Support Lau Studio on Ko-fi" height="38" />
</a>

</div>

---

<div align="center">

| **2** | **0** | **512 MB – 2 GB** | **13** |
| :---: | :---: | :---: | :---: |
| **Cargo Dependencies**<br />`windows` + `webview2-com` | **Telemetry & Cloud Lock-In**<br />100% local on your device | **Auto Tab-Sleep RAM Cap**<br />+ 30s–30m idle suspend | **Browser Importers**<br />Chrome, Edge, Brave, Arc, Firefox… |

</div>

---

## Visual Showcase (`v2.3.0`)

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/launara-v23-nyx.png" alt="Launara Nyx Dark Theme with Tab Folders and Pet" width="100%" />
      <br />
      <sub><strong>Nyx Theme</strong> — Crisp ClearType, Collapsible Tab Folders with color emoji & favicon stacks, and Launara Pet</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/launara-v23-proteus.png" alt="Launara Proteus Seamless Adaptive Theme on Wikipedia" width="100%" />
      <br />
      <sub><strong>Proteus Seamless Theme</strong> — Automatically blends sidebar &amp; top bar into any website color with zero chrome borders</sub>
    </td>
  </tr>
</table>

---

## What Makes Launara Different

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🎨 5 Ancient Greek Themes + Proteus Seamless</h3>
      <p>Switch between <strong>Nyx</strong>, <strong>Proteus</strong> (<code>AUTO SITE</code>), <strong>Arcadia</strong>, <strong>Apollo</strong>, and <strong>Aegean</strong> — all calibrated for OKLCH, WCAG AA/AAA, and APCA readability. <strong>Proteus</strong> reads the actual viewport background color per tab (0 polling, ~0 RAM) and merges sidebar, top bar, and peek overlay seamlessly with the site.</p>
    </td>
    <td width="50%" valign="top">
      <h3>📁 Collapsible Tab Folders + Emoji &amp; Auto-Group</h3>
      <p>Organize tabs per Space with <strong>10 Lucide vector icons + 10 color emojis</strong>, subtle tinted containers, collapsed 3-favicon stacks, hover <code>+</code> new-tab, double-click inline rename, smooth 60 FPS FLIP drag-and-drop, 1-click <strong>Auto-Group by Domain</strong>, and batch actions (<em>Sleep</em>, <em>Mute</em>, <em>Move Space</em>, <em>Close All</em>).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🔍 Zero-WebView2 Link Peek (<em>Intip Tautan</em>)</h3>
      <p>Hover external links (or <code>Shift+Hover</code> same-domain links, or right-click → <em>Peek Link</em>) to preview title, summary, Quick Read, and Dead-Link / HTTP / Download badges in a crisp native card using <strong>0 WebView2 instances</strong>, a 64-URL LRU cache, and strict SSRF protection.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎵 Launara Music (Ad-Free Built-In Player)</h3>
      <p>Stream via YouTube Music Innertube in a Side Panel, Full Tab (<code>launara://music</code>), or <strong>Dynamic Island v2</strong> pill — complete with live suggestions, 3-band Web Audio EQ, Sleep Timer, lazy synced lyrics (LRCLIB), Auto-Radio, and 60s Auto-Sleep RAM.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ Native Rust + Transparent RAM Control</h3>
      <p>Window opens instantaneously while WebView2 initializes asynchronously. Monitor real-time per-process RAM (<em>Main</em>, <em>Pages</em>, <em>GPU</em>, <em>Utility</em>), auto-sleep idle tabs on a timer or hard RAM cap, and opt into RAM-only cache or Disable GPU modes.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🛡️ Network Ad Blocker, Zap Mode &amp; Extensions</h3>
      <p>Blocks ad &amp; tracker domains at the network layer with 1-click per-site whitelisting, interactive <strong>Element Picker (Zap Mode)</strong>, DNS over HTTPS (DoH), Private Windows, and MV2/MV3 Chrome Web Store extensions (with 1-click <strong>AdGuard AdBlocker</strong> suggestion).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📐 Split View, Command Palette &amp; Peek FullScreen</h3>
      <p>Compare two tabs side-by-side with <code>Ctrl+Shift+S</code>, jump anywhere via <code>Ctrl+Shift+P</code>, open background tabs with <code>Middle-Click</code> / <code>Ctrl+Click</code>, or go borderless in FullScreen with a frosted DirectComposition Acrylic peek sidebar.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔬 Isolated Workspaces, Clipper &amp; BYOK AI</h3>
      <p>Separate cookies and profiles per Space, clip quotes into Evidence Capsules &amp; Claims (Markdown export), watch page changes, manage versioned prompts, and connect your own AI key (<strong>BYOK</strong>) stored securely in Windows Credential Manager.</p>
    </td>
  </tr>
</table>

---

## Launara Pet — Optional 2D Anime Companion

A lightweight (`< 1.2 MB` RAM, `0% CPU` when idle or in Calm Mode, strictly disabled in Private & Burn Tabs) browser companion featuring **5 built-in skins × 12 poses**, custom `<data_dir>/pet/*.png` skin support, a frosted-glass **Radial Arc Menu**, **Edge-Peek**, and **Magic Pocket** (Pomodoro timer, reminders, local smart clipboard with math/URL actions, and quick scratchpad).

<div align="center">

| <img src="assets/pet_chibi_sora/idle.png" width="92" alt="Chibi Sora" /> | <img src="assets/pet_chibi_ren/idle.png" width="92" alt="Chibi Ren" /> | <img src="assets/pet_kai/idle.png" width="92" alt="Kai Skater" /> | <img src="assets/pet_sera/idle.png" width="92" alt="Sera Angel" /> | <img src="assets/pet_noel/idle.png" width="92" alt="Noel" /> |
| :---: | :---: | :---: | :---: | :---: |
| **Chibi Sora**<br /><sub>Default · Custom folder</sub> | **Chibi Ren**<br /><sub>Street Hoodie</sub> | **Kai Skater**<br /><sub>Skateboard Cruise</sub> | **Sera Angel**<br /><sub>Wing-Flap Levitation</sub> | **Noel**<br /><sub>Aristocrat Tea</sub> |

</div>

---

## 5 Ancient Greek Studio Themes

| Theme | Style | Description |
| :--- | :--- | :--- |
| **Nyx** | Monochrome Dark | Neutral charcoal canvas with crisp ClearType text & pixel-snapped icons |
| **Proteus** | `AUTO SITE` Seamless | Dynamically matches the active website's background color with zero chrome borders & automatic WCAG contrast |
| **Arcadia** | Calm Olive | Soft botanical green tint over deep Studio charcoal |
| **Apollo** | Warm Terracotta | Subtle amber-ember warmth for long reading sessions |
| **Aegean** | Deep Sea Jade | Cool ocean teal tint calibrated for low eye strain |

> [!TIP]
> Try **Proteus** on bright sites like Wikipedia or dark sites like GitHub — the sidebar, top bar, and translucent peek overlay adapt instantly with zero polling and ~0 RAM overhead.

---

## Installation

**Requirements:** Windows 10 or Windows 11 (64-bit) with Microsoft Edge WebView2 Runtime (pre-installed on most Windows 10/11 PCs).

### Option 1 — Standalone Installer *(Recommended)*
1. Download [`launara-setup.exe`](https://github.com/Lau-Studio/Launara/releases/latest/download/launara-setup.exe) from the [Latest Release](https://github.com/Lau-Studio/Launara/releases/latest).
2. Run `launara-setup.exe`, optionally pick a custom install folder, and click **Install**. *(Supports `--silent` for unattended installs.)*
3. Updates are opt-in and verified with **SHA-256** (`SHA256SUMS.txt`).

### Option 2 — Portable Mode *(Zero `%APPDATA%` Footprint)*
1. Place `launara.exe` and `WebView2Loader.dll` in any folder or USB drive.
2. Create an empty `portable.txt` file (or a `data/` folder) next to `launara.exe`.
3. Run `launara.exe` — all settings, workspaces, and profiles stay self-contained.

> [!NOTE]
> Fresh installations start completely clean: no preloaded bookmarks, sample workspaces, accounts, or sync prompts. Uninstalling via Windows Settings cleanly removes the binary while preserving your profile data in `%APPDATA%\Launara`.

---

<details>
<summary><strong>⌨️ Essential Keyboard Shortcuts</strong></summary>

<br />

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+Shift+P` | Open Command Palette |
| `Ctrl+Shift+S` | Toggle Split View (side-by-side tabs) |
| `Ctrl+B` | Toggle vertical sidebar |
| `Ctrl+Shift+B` | Toggle FullScreen with translucent peek |
| `Ctrl+T` / `Ctrl+W` | New tab / close active tab |
| `Ctrl+Shift+T` | Reopen last closed tab |
| `Ctrl+L` / `Ctrl+K` / `Alt+D` | Focus address bar |
| `Ctrl+F` | Find in page |
| `Ctrl+H` | Open Tab Trail & History |
| `Ctrl+Shift+A` | Toggle AI Panel |
| `Ctrl+Shift+E` | Toggle Extensions panel |
| `Alt+R` / `Alt+P` | Toggle Reader Mode / Picture-in-Picture |
| `Shift+Hover` | Instant Link Peek (same-domain) |
| `Middle-Click` / `Ctrl+Click` | Open link or bookmark in background tab |

> All major features are also accessible by mouse via the **Quick Menu (`...`)**, tab/folder right-click menus, and the **Radial Arc Menu** on Launara Pet.

</details>

<details>
<summary><strong>🛠️ Building from Source</strong></summary>

<br />

**Requirements:** Windows 10/11 (x64), Rust toolchain (`stable-x86_64-pc-windows-gnu`), and Microsoft Edge WebView2 Runtime.

```powershell
# Run the full unit test suite (134 tests)
cargo test --bin launara

# Build release browser binary first, then standalone installer
cargo build --release --bin launara
cargo build --release --bin launara-setup

# Run directly or launch the standalone installer
.\target\release\launara.exe
.\target\release\launara-setup.exe
```

</details>

<details>
<summary><strong>🧱 Code Architecture (2 Crates, Zero Frameworks)</strong></summary>

<br />

| Module | Responsibility |
| :--- | :--- |
| `src/main.rs` | Entry point, COM initialization, per-monitor DPI setup |
| `src/app.rs` + `src/app/` | Application state, Win32 message loop, Split View, Command Palette (`palette.rs`), shortcuts (`shortcuts.rs`), panel bridge (`panel_bridge.rs`), extension ops (`ext_ops.rs`), Pet ops (`pet_ops.rs`), I/O ops (`io_ops.rs`) |
| `src/ui.rs` + `src/ui/` | Chrome layout, vertical sidebar, Tab Folders, Link Peek (`link_peek_view.rs`), Settings UI (`settings_view.rs`), popovers (`popup_view.rs`) |
| `src/render.rs` | Direct2D/DirectWrite ClearType renderer, pixel-snapped Lucide icons, color emoji & DirectComposition peek blur |
| `src/theme.rs` | 5 Ancient Greek Studio themes + `Proteus` adaptive site-color WCAG generator |
| `src/pet/` | Launara Pet companion (`mod.rs`, `render.rs`, `store.rs`, `ui_html.rs`) — 5 anime skins × 12 poses, Radial Arc Menu & Magic Pocket |
| `src/music/` | Ad-free Launara Music player (`mod.rs`, `innertube.rs`, `store.rs`, `ui_html.rs`) |
| `src/webview.rs` | WebView2 lifecycle, ad blocker, Zap Mode, site color detector, downloads, context menus |
| `src/hemat.rs` | Memory Saver, tab sleep scheduler, RAM budget guard, per-process memory tracking |
| `src/extensions.rs` | Chrome Web Store CRX3/CRX2 unpacker, `manifest.json` parser, unpacked loader |
| `src/store.rs` / `src/settings.rs` | Atomic local storage (`data.txt`, `config.txt`) for workspaces, tabs, folders, history, downloads & settings |
| `src/bukti.rs` / `src/prompt.rs` / `src/ai_byok.rs` | Evidence Capsules, Claims, Page Monitor, versioned Prompt Box & Windows Credential Manager BYOK AI |
| `src/bug_report.rs` / `src/updater.rs` / `src/migrate.rs` | Zero-telemetry crash/freeze reporter, SHA-256 GitHub updater, 13-browser importer & Portable Mode |
| `src/bin/launara_setup.rs` | Standalone native Direct2D installer, uninstaller & atomic updater (`launara-setup.exe`) |

</details>

---

<div align="center">

**100% Clean-Room Rust · Zero Telemetry · MIT License**  
Official brand identity: **Launara** with the monochrome **Orbit Wheel** mark (`#000000` & `#FFFFFF`) — see [`LAUNARA-BRAND-GUIDELINES.md`](assets/brand/launara-logo/LAUNARA-BRAND-GUIDELINES.md).

</div>
