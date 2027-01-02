(() => {
  const I18N = {
    en: {
      "a11y.skip": "Skip to content",
      "nav.features": "Features",
      "nav.shortcuts": "Shortcuts",
      "nav.install": "Install",
      "nav.architecture": "Architecture",
      "nav.faq": "FAQ",
      "nav.download": "Download",
      "hero.meta": "Windows 10/11 (x64) · Native Rust · MIT License",
      "hero.title": "A native Windows browser<br>written in Rust.",
      "hero.sub": "Built on Win32, Direct2D, DirectWrite, and WebView2 with only two Cargo dependencies. No Electron, no telemetry\u2014featuring Proteus seamless site-color theme, Tab Folders, Zero-WebView2 Link Peek, Launara Pet, built-in ad-free Music, Split View, and per-process RAM control.",
      "hero.ctaDownload": "Download for Windows",
      "hero.ctaGithub": "View Source on GitHub",
      "hero.ctaPortable": "Portable Mode \u2192",
      "hero.caption": "\u201cExplore the world, remember the way back.\u201d \u2014 Lau Studio",
      "trust.cleanRoom": "100% Clean-Room Rust",
      "trust.sha256": "SHA-256 Verified Releases",
      "trust.zeroTelemetry": "Zero Telemetry & Zero Cloud Lock-in",
      "trust.bilingual": "English & Bahasa Indonesia UI",
      "stats.depsLabel": "Cargo Dependencies",
      "stats.telemetryLabel": "Telemetry & Forced Accounts",
      "stats.telemetryNote": "Strictly local on your device",
      "stats.ramLabel": "Auto Tab-Sleep RAM Cap",
      "stats.ramNote": "Plus 30s\u201330m idle suspend",
      "stats.importLabel": "Browsers Supported for Import",
      "features.eyebrow": "FEATURES",
      "features.title": "What\u2019s inside",
      "f1.tag": "Performance",
      "f1.title": "Native Rust + Transparent RAM Control",
      "f1.body": "The Win32/Direct2D window opens immediately while the engine initializes asynchronously. Inspect live per-process RAM (Main, Pages, GPU, Utility), auto-sleep idle tabs on a timer or hard RAM cap, and opt into RAM-only cache or Disable GPU modes.",
      "f2.tag": "Workflow & Design",
      "f2.title": "Proteus Seamless Theme, Tab Folders & Split View",
      "f2.body": "5 Ancient Greek Studio themes including Proteus (blends sidebar & top bar seamlessly with any website color, borderless with WCAG contrast), collapsible Tab Folders with Lucide icons & color emojis, 1-click Auto-Group by Domain, Split View (Ctrl+Shift+S), Command Palette, and Peek FullScreen.",
      "f3.tag": "Privacy & Peek",
      "f3.title": "Zero-WebView2 Link Peek & Network Ad Blocker",
      "f3.body": "Hover links (or Shift+Hover same-domain) for instant previews, Quick Read, and dead-link/HTTP badges using 0 WebView2 instances & SSRF protection\u2014paired with network-layer ad/tracker blocking, Zap Mode, AdGuard recommendation, DoH, and Private Windows.",
      "f4.tag": "Companion & Media",
      "f4.title": "Launara Pet, Built-In Music & Local Research",
      "f4.body": "Optional 2D anime browser companion (5 skins \u00d7 12 poses, <1.2 MB RAM, 0% idle CPU, Radial Arc Menu, Pomodoro & smart clipboard), ad-free Launara Music with Dynamic Island & 3-band EQ, plus Isolated Workspaces, Evidence Clipper, and BYOK AI.",
      "f5.tag": "Extensions",
      "f5.title": "Chrome Extensions, Tab Groups & Downloads",
      "f5.body": "Install MV2/MV3 extensions straight from the Chrome Web Store (by URL or 32-char ID) or unpacked folders. Organize with Colored Tab Groups, ephemeral Burn Tabs, Reader Mode, Picture-in-Picture, and a full Download Manager.",
      "f6.tag": "Migration",
      "f6.title": "13-Browser Import & Portable Mode",
      "f6.body": "Migrate bookmarks, history, and CSV passwords from Chrome, Edge, Brave, Vivaldi, Opera, Arc, Firefox, LibreWolf, Zen, Floorp, and more. Place portable.txt next to launara.exe to keep everything self-contained on any folder or USB drive.",
      "shortcuts.eyebrow": "KEYBOARD SHORTCUTS",
      "shortcuts.title": "Keyboard shortcuts",
      "shortcuts.lead": "All major actions (Tab Groups, Burn Tabs, Split View, Reader Mode, Picture-in-Picture, and Settings) work from the keyboard and from the Quick Menu (\u2026) at the top of the sidebar.",
      "shortcuts.tryPalette": "Try Live Command Palette (Ctrl+Shift+P)",
      "shortcuts.colKey": "Shortcut",
      "shortcuts.colAction": "Action",
      "sc.palette": "Open Command Palette",
      "sc.split": "Toggle Split View (side-by-side tabs)",
      "sc.sidebar": "Toggle compact vertical sidebar",
      "sc.fullscreen": "Toggle FullScreen with translucent peek",
      "sc.reader": "Toggle Reader Mode",
      "sc.pip": "Toggle Picture-in-Picture",
      "sc.ext": "Toggle Extensions panel",
      "install.eyebrow": "INSTALL",
      "install.title": "Get Launara for Windows",
      "install.lead": "Requires Windows 10 or Windows 11 (64-bit) with Microsoft Edge WebView2 Runtime (pre-installed on most Windows machines).",
      "install.opt1Tag": "Recommended",
      "install.opt1Title": "Standalone Installer",
      "install.opt1Body": "Single native Direct2D executable with atomic updates, clean uninstaller, and SHA-256 verification. Opt-in update checks are off by default.",
      "install.opt1Btn": "Download launara-setup.exe",
      "install.opt2Tag": "Portable",
      "install.opt2Title": "Portable Mode",
      "install.opt2Body": "Keep <code>launara.exe</code> and <code>WebView2Loader.dll</code> together in any folder or USB drive, then add an empty <code>portable.txt</code> (or <code>data/</code> folder). Everything stays local without touching <code>%APPDATA%</code>.",
      "install.opt3Tag": "From Source",
      "install.opt3Title": "Build from Source",
      "install.opt3Body": "Compile locally with <code>stable-x86_64-pc-windows-gnu</code>. Build <code>launara</code> first, then <code>launara-setup</code>.",
      "verify.tag": "SMARTSCREEN & SHA-256",
      "verify.body": "Because Launara is an independent open-source release without a paid EV code-signing certificate, Windows SmartScreen may show \u201cWindows protected your PC.\u201d Click <strong>More info \u2192 Run anyway</strong>, or verify the binary hash against GitHub Actions\u2019 published <code>SHA256SUMS.txt</code> first:",
      "arch.eyebrow": "ARCHITECTURE",
      "arch.title": "Two crates, no framework",
      "arch.lead": "Launara talks directly to Windows APIs and the system WebView2 runtime. It does not bundle Electron, a custom Chromium build, or a third-party UI framework.",
      "arch.r1k": "Renderer",
      "arch.r2k": "Engine",
      "arch.r3k": "Cargo Crates",
      "arch.r4k": "Credentials",
      "arch.r5k": "Updates",
      "arch.r5v": "GitHub Releases + SHA-256 (Opt-in only)",
      "arch.r6k": "License",
      "arch.r6v": "MIT \u00b7 100% Open Source",
      "faq.eyebrow": "FAQ",
      "faq.title": "Common questions",
      "faq.lead": "Short technical answers about the engine, platform support, local credentials, and updates.",
      "faq.q1": "Why WebView2 instead of Electron or a custom Chromium fork?",
      "faq.a1": "WebView2 reuses the web engine already maintained by Windows, so Launara avoids shipping a 200+ MB duplicate browser binary or Electron runtime. The window chrome, Direct2D renderer, network-layer ad blocker, RAM controller, local storage, and IPC are written directly in Rust with zero telemetry.",
      "faq.q2": "Is Launara available for macOS or Linux?",
      "faq.a2": "Not currently. Launara is built specifically around native Windows APIs (Win32, Direct2D, DirectComposition, Windows Credential Manager, and WebView2) for Windows 10 and 11 (64-bit).",
      "faq.q3": "How are my BYOK AI keys and saved passwords protected?",
      "faq.a3": "They stay local on your machine. BYOK AI keys and imported passwords are stored in Windows Credential Manager and are never sent to any Lau Studio server. Notes, prompts, and workspaces stay in local atomic storage.",
      "faq.q4": "How do updates and uninstalling work?",
      "faq.a4": "Startup auto-update checks are off by default for Zero Telemetry (opt-in under Settings \u2192 Data & About). Manual updates verify SHA-256 hashes from GitHub Releases. Uninstalling via Windows Settings cleanly removes the app while preserving your profile data in %APPDATA%\\Launara.",
      "cta.title": "Try Launara on Windows",
      "cta.lead": "Free and MIT open source. Fresh installs start empty, with no preloaded bookmarks, accounts, or sync prompts.",
      "cta.download": "Download Launara for Windows",
      "cta.star": "Star on GitHub",
      "cta.kofi": "Support on Ko-fi \u2192",
      "footer.tagline": "\u201cExplore the world, remember the way back.\u201d",
      "footer.releases": "Releases",
      "footer.license": "MIT License",
      "footer.issues": "Issues",
      "palette.openBtn": "Open Command Palette",
      "palette.placeholder": "Type a command or jump to a section...",
      "palette.hint": "\u2191\u2193 navigate \u00b7 Enter run \u00b7 Esc close",
      "palette.empty": "No matching commands.",
      "common.copy": "Copy",
      "common.copied": "\u2713 Copied"
    },
    id: {
      "a11y.skip": "Lompat ke konten",
      "nav.features": "Fitur",
      "nav.shortcuts": "Pintasan",
      "nav.install": "Instalasi",
      "nav.architecture": "Arsitektur",
      "nav.faq": "FAQ",
      "nav.download": "Unduh",
      "hero.meta": "Windows 10/11 (x64) · Rust Native · Lisensi MIT",
      "hero.title": "Browser Windows native<br>yang ditulis dengan Rust.",
      "hero.sub": "Dibangun di atas Win32, Direct2D, DirectWrite, dan WebView2 hanya dengan dua dependensi Cargo. Tanpa Electron, tanpa telemetri\u2014dilengkapi tema adaptif Proteus tanpa garis pemisah, Folder Tab, Intip Tautan 0-WebView2, Launara Pet, Musik bebas iklan, Split View, dan kontrol RAM per-proses.",
      "hero.ctaDownload": "Unduh untuk Windows",
      "hero.ctaGithub": "Lihat Kode di GitHub",
      "hero.ctaPortable": "Mode Portabel \u2192",
      "hero.caption": "\u201cJelajahi dunia, ingat jalan pulangnya.\u201d \u2014 Lau Studio",
      "trust.cleanRoom": "100% Clean-Room Rust",
      "trust.sha256": "Rilis Terverifikasi SHA-256",
      "trust.zeroTelemetry": "Zero Telemetri & Tanpa Akun Paksa",
      "trust.bilingual": "Antarmuka Inggris & Bahasa Indonesia",
      "stats.depsLabel": "Dependensi Cargo",
      "stats.telemetryLabel": "Telemetri & Akun Cloud Paksa",
      "stats.telemetryNote": "Sepenuhnya lokal di perangkat Anda",
      "stats.ramLabel": "Batas RAM Auto Tab-Sleep",
      "stats.ramNote": "Plus tidur otomatis 30d\u201330m",
      "stats.importLabel": "Browser Didukung untuk Impor",
      "features.eyebrow": "FITUR",
      "features.title": "Fitur utama",
      "f1.tag": "Performa",
      "f1.title": "Rust Native + Monitor RAM Transparan",
      "f1.body": "Jendela Win32/Direct2D langsung terbuka saat mesin inisialisasi di latar belakang. Pantau RAM per-proses (Main, Pages, GPU, Utility), tidurkan tab menganggur berdasarkan timer atau batas RAM, plus opsi RAM-only cache dan Disable GPU.",
      "f2.tag": "Alur Kerja & Desain",
      "f2.title": "Tema Seamless Proteus, Folder Tab & Split View",
      "f2.body": "5 tema Studio Yunani Kuno termasuk Proteus (sidebar & top bar menyatu otomatis dengan warna situs tanpa garis pemisah), Folder Tab dengan ikon Lucide & emoji warna, Kelompokkan per Domain 1-klik, Split View (Ctrl+Shift+S), Command Palette, dan FullScreen Intip.",
      "f3.tag": "Privasi & Intip",
      "f3.title": "Intip Tautan 0-WebView2 & Pemblokir Iklan",
      "f3.body": "Hover tautan (atau Shift+Hover domain sama) untuk pratinjau instan, Baca Cepat, & badge keamanan tanpa WebView2 + proteksi SSRF\u2014dipadu pemblokir iklan lapisan jaringan, Zap Mode, rekomendasi AdGuard, DoH, dan Private Window.",
      "f4.tag": "Pendamping & Media",
      "f4.title": "Launara Pet, Musik Bawaan & Riset Lokal",
      "f4.body": "Pendamping 2D anime opsional (5 skin \u00d7 12 pose, <1.2 MB RAM, 0% CPU diam, Radial Arc Menu, Pomodoro & clipboard pintar), Launara Music bebas iklan dengan Dynamic Island & EQ 3-band, plus Workspace Terisolasi, Klip Bukti, dan AI BYOK.",
      "f5.tag": "Ekstensi",
      "f5.title": "Ekstensi Chrome, Grup Tab & Manajer Unduhan",
      "f5.body": "Pasang ekstensi MV2/MV3 langsung dari Chrome Web Store (lewat URL atau ID 32 karakter) atau folder lokal. Atur tab dengan Grup Tab berwarna, Burn Tab sementara, Mode Baca, Picture-in-Picture, dan Download Manager lengkap.",
      "f6.tag": "Migrasi",
      "f6.title": "Impor dari 13 Browser & Mode Portabel",
      "f6.body": "Pindahkan bookmark, riwayat, dan sandi CSV dari Chrome, Edge, Brave, Vivaldi, Opera, Arc, Firefox, LibreWolf, Zen, Floorp, dan lainnya. Taruh portable.txt di sebelah launara.exe agar semua data tetap di folder atau USB.",
      "shortcuts.eyebrow": "PINTASAN KEYBOARD",
      "shortcuts.title": "Pintasan keyboard",
      "shortcuts.lead": "Semua aksi utama (Grup Tab, Burn Tab, Split View, Mode Baca, Picture-in-Picture, dan Pengaturan) bisa dijalankan lewat keyboard atau Quick Menu (\u2026) di bagian atas sidebar.",
      "shortcuts.tryPalette": "Coba Command Palette Langsung (Ctrl+Shift+P)",
      "shortcuts.colKey": "Pintasan",
      "shortcuts.colAction": "Aksi",
      "sc.palette": "Buka Command Palette",
      "sc.split": "Aktifkan Split View (dua tab berdampingan)",
      "sc.sidebar": "Buka/tutup sidebar vertikal ringkas",
      "sc.fullscreen": "Mode FullScreen dengan sidebar intip",
      "sc.reader": "Aktifkan Mode Baca (Reader Mode)",
      "sc.pip": "Aktifkan Picture-in-Picture",
      "sc.ext": "Buka panel Ekstensi",
      "install.eyebrow": "INSTALASI",
      "install.title": "Pasang Launara di Windows",
      "install.lead": "Membutuhkan Windows 10 atau Windows 11 (64-bit) dengan Microsoft Edge WebView2 Runtime (sudah terpasang bawaan di sebagian besar perangkat Windows).",
      "install.opt1Tag": "Disarankan",
      "install.opt1Title": "Installer Mandiri",
      "install.opt1Body": "Satu file installer Direct2D native dengan update atomik, uninstaller bersih, dan verifikasi SHA-256. Cek update otomatis nonaktif secara bawaan demi Zero Telemetri.",
      "install.opt1Btn": "Unduh launara-setup.exe",
      "install.opt2Tag": "Portabel",
      "install.opt2Title": "Mode Portabel",
      "install.opt2Body": "Simpan <code>launara.exe</code> dan <code>WebView2Loader.dll</code> bersama di folder atau USB mana pun, lalu buat file kosong <code>portable.txt</code> (atau folder <code>data/</code>). Semua data tetap lokal tanpa menyentuh <code>%APPDATA%</code>.",
      "install.opt3Tag": "Dari Kode Sumber",
      "install.opt3Title": "Kompilasi dari Sumber",
      "install.opt3Body": "Kompilasi lokal memakai <code>stable-x86_64-pc-windows-gnu</code>. Build <code>launara</code> dulu, baru <code>launara-setup</code>.",
      "verify.tag": "SMARTSCREEN & SHA-256",
      "verify.body": "Karena Launara adalah rilis open-source independen tanpa sertifikat EV berbayar, Windows SmartScreen bisa menampilkan \u201cWindows protected your PC.\u201d Klik <strong>More info \u2192 Run anyway</strong>, atau verifikasi hash biner dengan <code>SHA256SUMS.txt</code> dari GitHub Actions terlebih dahulu:",
      "arch.eyebrow": "ARSITEKTUR",
      "arch.title": "Dua crate, tanpa framework",
      "arch.lead": "Launara memanggil API Windows dan runtime WebView2 bawaan secara langsung. Tidak membundel Electron, fork Chromium sendiri, atau framework UI pihak ketiga.",
      "arch.r1k": "Renderer",
      "arch.r2k": "Mesin Web",
      "arch.r3k": "Dependensi Cargo",
      "arch.r4k": "Kredensial",
      "arch.r5k": "Pembaruan",
      "arch.r5v": "GitHub Releases + SHA-256 (Hanya opt-in)",
      "arch.r6k": "Lisensi",
      "arch.r6v": "MIT \u00b7 100% Open Source",
      "faq.eyebrow": "FAQ",
      "faq.title": "Pertanyaan yang sering muncul",
      "faq.lead": "Jawaban teknis singkat soal mesin web, dukungan sistem operasi, keamanan kredensial lokal, dan pembaruan.",
      "faq.q1": "Kenapa pakai WebView2, bukan Electron atau fork Chromium sendiri?",
      "faq.a1": "WebView2 memakai ulang mesin web yang sudah dipelihara Windows, jadi Launara tidak perlu membundel biner Chromium 200+ MB atau runtime Electron. UI Direct2D, pemblokir iklan lapisan jaringan, pengontrol RAM, penyimpanan lokal, dan IPC ditulis langsung di Rust tanpa telemetri.",
      "faq.q2": "Apakah Launara tersedia untuk macOS atau Linux?",
      "faq.a2": "Belum untuk saat ini. Launara dibuat khusus memanfaatkan API native Windows (Win32, Direct2D, DirectComposition, Windows Credential Manager, dan WebView2) untuk Windows 10 dan 11 (64-bit).",
      "faq.q3": "Bagaimana keamanan API key AI BYOK dan sandi tersimpan?",
      "faq.a3": "Semuanya disimpan lokal di perangkat Anda. API key BYOK AI dan sandi impor masuk ke Windows Credential Manager dan tidak pernah dikirim ke server Lau Studio. Catatan, prompt, dan workspace tersimpan lokal secara atomik.",
      "faq.q4": "Bagaimana mekanisme update dan uninstall?",
      "faq.a4": "Cek update otomatis saat startup nonaktif secara bawaan demi Zero Telemetri (bisa diaktifkan di Pengaturan \u2192 Data & Tentang). Update manual memverifikasi hash SHA-256 dari GitHub Releases. Uninstall lewat Windows Settings menghapus aplikasi dengan bersih sambil menjaga data profil di %APPDATA%\\Launara.",
      "cta.title": "Coba Launara di Windows",
      "cta.lead": "Gratis dan open-source berlisensi MIT. Instalasi baru langsung bersih, tanpa bookmark bawaan, akun, atau paksaan sinkronisasi.",
      "cta.download": "Unduh Launara untuk Windows",
      "cta.star": "Beri Bintang di GitHub",
      "cta.kofi": "Dukung di Ko-fi \u2192",
      "footer.tagline": "\u201cJelajahi dunia, ingat jalan pulangnya.\u201d",
      "footer.releases": "Rilis",
      "footer.license": "Lisensi MIT",
      "footer.issues": "Laporkan Masalah",
      "palette.openBtn": "Buka Command Palette",
      "palette.placeholder": "Ketik perintah atau lompat ke bagian...",
      "palette.hint": "\u2191\u2193 navigasi \u00b7 Enter jalankan \u00b7 Esc tutup",
      "palette.empty": "Perintah tidak ditemukan.",
      "common.copy": "Salin",
      "common.copied": "\u2713 Disalin"
    }
  };

  const HTML_KEYS = new Set(["hero.title", "install.opt2Body", "install.opt3Body", "verify.body"]);
  let smoothScrollTo = null;

  function currentLang() {
    return document.documentElement.lang === "id" ? "id" : "en";
  }

  function applyLang(lang, withFade) {
    const target = lang === "id" ? "id" : "en";
    const dict = I18N[target];
    const run = () => {
      document.documentElement.lang = target;
      document.querySelectorAll("[data-i18n]").forEach((el) => {
        const key = el.getAttribute("data-i18n");
        if (!(key in dict)) return;
        if (HTML_KEYS.has(key)) {
          el.innerHTML = dict[key];
        } else {
          el.textContent = dict[key];
        }
      });
      document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
        const key = el.getAttribute("data-i18n-placeholder");
        if (key in dict) el.setAttribute("placeholder", dict[key]);
      });
      const btn = document.getElementById("lang-toggle");
      if (btn) {
        btn.textContent = target.toUpperCase();
        btn.setAttribute(
          "aria-label",
          target === "id" ? "Switch language to English" : "Ganti bahasa ke Bahasa Indonesia"
        );
      }
      try {
        localStorage.setItem("launara-lang", target);
      } catch (_) {}
    };

    if (withFade) {
      document.body.classList.add("lang-fading");
      setTimeout(() => {
        run();
        document.body.classList.remove("lang-fading");
      }, 90);
    } else {
      run();
    }
  }

  function applyTheme(theme) {
    const isLight = theme === "light";
    document.documentElement.setAttribute("data-theme", isLight ? "light" : "dark");
    const lockup = isLight
      ? "./assets/brand/launara-lockup-horizontal.svg"
      : "./assets/brand/launara-lockup-horizontal-white.svg";
    const symbol = isLight
      ? "./assets/brand/launara-symbol.svg"
      : "./assets/brand/launara-symbol-white.svg";

    const brandLogo = document.getElementById("brand-logo");
    const footerLogo = document.getElementById("footer-logo");
    const ctaSymbol = document.getElementById("cta-symbol");
    if (brandLogo) brandLogo.src = lockup;
    if (footerLogo) footerLogo.src = lockup;
    if (ctaSymbol) ctaSymbol.src = symbol;

    const metaTheme = document.querySelector('meta[name="theme-color"]');
    if (metaTheme) metaTheme.setAttribute("content", isLight ? "#FFFFFF" : "#000000");

    const themeBtn = document.getElementById("theme-toggle");
    if (themeBtn) {
      themeBtn.setAttribute("aria-label", isLight ? "Switch to dark theme" : "Switch to light theme");
    }

    try {
      localStorage.setItem("launara-theme", isLight ? "light" : "dark");
    } catch (_) {}
  }

  function animateCount(el) {
    const target = parseInt(el.getAttribute("data-count"), 10);
    if (Number.isNaN(target) || target === 0) return;
    const duration = 620;
    const start = performance.now();
    function tick(now) {
      const p = Math.min((now - start) / duration, 1);
      const eased = 1 - Math.pow(1 - p, 3);
      el.textContent = String(Math.round(eased * target));
      if (p < 1) requestAnimationFrame(tick);
    }
    requestAnimationFrame(tick);
  }

  function jumpToSection(selector) {
    const dest = document.querySelector(selector);
    if (!dest) return;
    const header = document.getElementById("site-header");
    const headerH = header ? header.offsetHeight : 0;
    const maxY = Math.max(0, document.documentElement.scrollHeight - window.innerHeight);
    const destY = Math.min(Math.max(dest.getBoundingClientRect().top + window.scrollY - headerH - 8, 0), maxY);
    if (smoothScrollTo) {
      smoothScrollTo(destY);
    } else {
      window.scrollTo({ top: destY, behavior: "smooth" });
    }
    if (selector.startsWith("#") && selector !== "#top") {
      try {
        history.replaceState(null, "", selector);
      } catch (_) {}
    }
  }

  function initMotionAndScroll() {
    const reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const heroVideo = document.getElementById("hero-video");

    // Respect reduced-motion on video & auto-pause when scrolled offscreen
    if (heroVideo) {
      if (reduced) {
        heroVideo.removeAttribute("autoplay");
        heroVideo.pause();
      } else if ("IntersectionObserver" in window) {
        const videoIo = new IntersectionObserver(
          (entries) => {
            entries.forEach((entry) => {
              if (entry.isIntersecting) {
                heroVideo.play().catch(() => {});
              } else {
                heroVideo.pause();
              }
            });
          },
          { threshold: 0.15 }
        );
        videoIo.observe(heroVideo);
      }
    }

    // Scroll-spy for desktop navigation links
    const navLinks = Array.from(document.querySelectorAll(".nav-links a[data-section]"));
    const trackedSections = navLinks
      .map((a) => document.getElementById(a.getAttribute("data-section")))
      .filter(Boolean);

    if (trackedSections.length && "IntersectionObserver" in window) {
      const spy = new IntersectionObserver(
        (entries) => {
          entries.forEach((entry) => {
            if (!entry.isIntersecting) return;
            const id = entry.target.id;
            navLinks.forEach((a) => a.classList.toggle("is-active", a.getAttribute("data-section") === id));
          });
        },
        { rootMargin: "-25% 0px -60% 0px", threshold: 0 }
      );
      trackedSections.forEach((s) => spy.observe(s));
    }

    if (reduced) return;

    document.documentElement.classList.add("js-motion");

    const revealGroups = [
      { sel: ".section-head", stagger: 0 },
      { sel: ".bento-grid .card", stagger: 65 },
      { sel: ".install-grid .card", stagger: 75 },
      { sel: ".split-layout > div", stagger: 80 },
      { sel: ".shortcuts-table tbody tr", stagger: 35 },
      { sel: ".arch-row", stagger: 35 },
      { sel: ".faq-item", stagger: 55 },
      { sel: ".cta-box", stagger: 0 }
    ];
    revealGroups.forEach(({ sel, stagger }) => {
      document.querySelectorAll(sel).forEach((el, idx) => {
        el.classList.add("reveal");
        if (stagger > 0) el.style.setProperty("--d", `${(idx % 6) * stagger}ms`);
      });
    });

    const reveals = document.querySelectorAll(".reveal");
    if ("IntersectionObserver" in window) {
      const io = new IntersectionObserver(
        (entries) => {
          entries.forEach((entry) => {
            if (!entry.isIntersecting) return;
            entry.target.classList.add("is-visible");
            const counter = entry.target.querySelector("[data-count]");
            if (counter) animateCount(counter);
            io.unobserve(entry.target);
          });
        },
        { threshold: 0.1, rootMargin: "0px 0px -36px 0px" }
      );
      reveals.forEach((el) => io.observe(el));
    } else {
      reveals.forEach((el) => el.classList.add("is-visible"));
    }

    // Hairline scroll progress + sticky header border accent
    const progress = document.getElementById("scroll-progress");
    const header = document.getElementById("site-header");
    let ticking = false;
    function updateScroll() {
      ticking = false;
      const max = document.documentElement.scrollHeight - window.innerHeight;
      const ratio = max > 0 ? Math.min(Math.max(window.scrollY / max, 0), 1) : 0;
      if (progress) progress.style.transform = `scaleX(${ratio})`;
      if (header) header.classList.toggle("is-scrolled", window.scrollY > 12);
    }
    window.addEventListener("scroll", () => {
      if (!ticking) {
        ticking = true;
        requestAnimationFrame(updateScroll);
      }
    }, { passive: true });
    updateScroll();

    // Soft inertia wheel scroll (delta-time normalized, cancels cleanly on manual scrollbar/keyboard)
    const coarsePointer = window.matchMedia && window.matchMedia("(pointer: coarse)").matches;
    if (!coarsePointer) {
      document.documentElement.classList.add("js-smooth-scroll");
      let currentY = window.scrollY;
      let targetY = window.scrollY;
      let rafId = 0;
      let lastTime = 0;

      const maxScroll = () => Math.max(0, document.documentElement.scrollHeight - window.innerHeight);

      function cancelGlide() {
        if (rafId) {
          cancelAnimationFrame(rafId);
          rafId = 0;
          lastTime = 0;
        }
        currentY = window.scrollY;
        targetY = window.scrollY;
      }

      function step(now) {
        const dt = lastTime ? Math.min((now - lastTime) / 16.6667, 2.5) : 1;
        lastTime = now;
        const factor = 1 - Math.pow(1 - 0.105, dt);
        currentY += (targetY - currentY) * factor;

        if (Math.abs(targetY - currentY) < 0.35) {
          currentY = targetY;
          window.scrollTo(0, currentY);
          rafId = 0;
          lastTime = 0;
          return;
        }
        window.scrollTo(0, currentY);
        rafId = requestAnimationFrame(step);
      }

      function startGlide() {
        if (!rafId) {
          currentY = window.scrollY;
          lastTime = 0;
          rafId = requestAnimationFrame(step);
        }
      }

      smoothScrollTo = (destY) => {
        targetY = Math.min(Math.max(destY, 0), maxScroll());
        startGlide();
      };

      window.addEventListener("wheel", (e) => {
        const paletteBackdrop = document.getElementById("palette-backdrop");
        if (paletteBackdrop && !paletteBackdrop.hidden) return;
        if (e.ctrlKey || e.defaultPrevented) return;
        const scrollable = e.target && e.target.closest ? e.target.closest(".code-box, .table-wrap, .palette-list") : null;
        if (scrollable && scrollable.scrollWidth > scrollable.clientWidth && Math.abs(e.deltaX) > Math.abs(e.deltaY)) return;
        e.preventDefault();
        const delta = e.deltaMode === 1 ? e.deltaY * 36 : e.deltaMode === 2 ? e.deltaY * window.innerHeight : e.deltaY;
        if (!rafId) {
          currentY = window.scrollY;
          targetY = window.scrollY;
        }
        targetY = Math.min(Math.max(targetY + delta * 0.92, 0), maxScroll());
        startGlide();
      }, { passive: false });

      window.addEventListener("mousedown", cancelGlide, { passive: true });
      window.addEventListener("keydown", (e) => {
        if (["PageDown", "PageUp", "Home", "End", "Space", "ArrowUp", "ArrowDown"].includes(e.code)) {
          cancelGlide();
        }
      }, { passive: true });

      window.addEventListener("scroll", () => {
        if (!rafId) {
          currentY = window.scrollY;
          targetY = window.scrollY;
        }
      }, { passive: true });

      document.querySelectorAll('a[href^="#"]:not(.skip-link)').forEach((link) => {
        link.addEventListener("click", (e) => {
          const id = link.getAttribute("href");
          if (!id || id === "#") return;
          if (!document.querySelector(id)) return;
          e.preventDefault();
          jumpToSection(id);
        });
      });
    }
  }

  function initCommandPalette() {
    const backdrop = document.getElementById("palette-backdrop");
    const input = document.getElementById("palette-input");
    const list = document.getElementById("palette-list");
    if (!backdrop || !input || !list) return;

    let selectedIdx = 0;
    let filtered = [];

    function getCommands() {
      const id = currentLang() === "id";
      return [
        {
          label: id ? "Unduh Launara untuk Windows (launara-setup.exe)" : "Download Launara for Windows (launara-setup.exe)",
          hint: "EXE",
          run: () => { window.location.href = "https://github.com/Lau-Studio/Launara/releases/latest/download/launara-setup.exe"; }
        },
        {
          label: id ? "Ganti Tema (Gelap / Terang)" : "Toggle Theme (Dark / Light)",
          hint: "THEME",
          run: () => {
            const next = document.documentElement.getAttribute("data-theme") === "light" ? "dark" : "light";
            applyTheme(next);
          }
        },
        {
          label: id ? "Ganti Bahasa ke English" : "Switch Language to Bahasa Indonesia",
          hint: "LANG",
          run: () => applyLang(id ? "en" : "id", true)
        },
        { label: id ? "Lompat ke Fitur" : "Jump to Features", hint: "#features", run: () => jumpToSection("#features") },
        { label: id ? "Lompat ke Pintasan Keyboard" : "Jump to Keyboard Shortcuts", hint: "#shortcuts", run: () => jumpToSection("#shortcuts") },
        { label: id ? "Lompat ke Instalasi & Verifikasi SHA-256" : "Jump to Install & SHA-256 Verification", hint: "#install", run: () => jumpToSection("#install") },
        { label: id ? "Lompat ke Arsitektur Clean-Room" : "Jump to Clean-Room Architecture", hint: "#architecture", run: () => jumpToSection("#architecture") },
        { label: id ? "Lompat ke Pertanyaan Umum (FAQ)" : "Jump to FAQ", hint: "#faq", run: () => jumpToSection("#faq") },
        {
          label: id ? "Buka Repositori GitHub" : "Open GitHub Repository",
          hint: "GITHUB",
          run: () => window.open("https://github.com/Lau-Studio/Launara", "_blank", "noopener,noreferrer")
        },
        {
          label: id ? "Dukung Lau Studio di Ko-fi" : "Support Lau Studio on Ko-fi",
          hint: "KO-FI",
          run: () => window.open("https://ko-fi.com/laustudio_", "_blank", "noopener,noreferrer")
        }
      ];
    }

    function render() {
      const q = input.value.trim().toLowerCase();
      const cmds = getCommands();
      filtered = q ? cmds.filter((c) => c.label.toLowerCase().includes(q) || c.hint.toLowerCase().includes(q)) : cmds;
      selectedIdx = Math.min(selectedIdx, Math.max(0, filtered.length - 1));

      list.innerHTML = "";
      if (!filtered.length) {
        const li = document.createElement("li");
        li.className = "palette-empty mono";
        li.textContent = I18N[currentLang()]["palette.empty"];
        list.appendChild(li);
        return;
      }

      filtered.forEach((cmd, idx) => {
        const li = document.createElement("li");
        li.className = "palette-item" + (idx === selectedIdx ? " is-selected" : "");
        li.setAttribute("role", "option");
        li.setAttribute("aria-selected", idx === selectedIdx ? "true" : "false");
        li.innerHTML = `<span></span><span class="palette-item-hint mono"></span>`;
        li.firstChild.textContent = cmd.label;
        li.lastChild.textContent = cmd.hint;
        li.addEventListener("mouseenter", () => {
          selectedIdx = idx;
          updateSelection();
        });
        li.addEventListener("click", () => execute(idx));
        list.appendChild(li);
      });
    }

    function updateSelection() {
      list.querySelectorAll(".palette-item").forEach((el, idx) => {
        el.classList.toggle("is-selected", idx === selectedIdx);
        el.setAttribute("aria-selected", idx === selectedIdx ? "true" : "false");
      });
    }

    function openPalette() {
      backdrop.hidden = false;
      input.value = "";
      selectedIdx = 0;
      render();
      input.focus();
    }

    function closePalette() {
      backdrop.hidden = true;
    }

    function execute(idx) {
      const cmd = filtered[idx];
      if (!cmd) return;
      closePalette();
      cmd.run();
    }

    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === "p") {
        e.preventDefault();
        if (backdrop.hidden) openPalette();
        else closePalette();
        return;
      }
      if (backdrop.hidden) return;
      if (e.key === "Escape") {
        e.preventDefault();
        closePalette();
      } else if (e.key === "ArrowDown") {
        e.preventDefault();
        if (filtered.length) {
          selectedIdx = (selectedIdx + 1) % filtered.length;
          updateSelection();
        }
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        if (filtered.length) {
          selectedIdx = (selectedIdx - 1 + filtered.length) % filtered.length;
          updateSelection();
        }
      } else if (e.key === "Enter") {
        e.preventDefault();
        execute(selectedIdx);
      }
    });

    input.addEventListener("input", () => {
      selectedIdx = 0;
      render();
    });

    backdrop.addEventListener("click", (e) => {
      if (e.target === backdrop) closePalette();
    });

    ["palette-trigger", "try-palette-btn", "mobile-palette-btn"].forEach((id) => {
      const btn = document.getElementById(id);
      if (btn) {
        btn.addEventListener("click", () => {
          const drawer = document.getElementById("mobile-drawer");
          const menuBtn = document.getElementById("mobile-menu-btn");
          if (drawer) drawer.hidden = true;
          if (menuBtn) menuBtn.setAttribute("aria-expanded", "false");
          openPalette();
        });
      }
    });
  }

  function initMobileMenu() {
    const btn = document.getElementById("mobile-menu-btn");
    const drawer = document.getElementById("mobile-drawer");
    if (!btn || !drawer) return;

    btn.addEventListener("click", () => {
      const open = drawer.hidden;
      drawer.hidden = !open;
      btn.setAttribute("aria-expanded", open ? "true" : "false");
    });

    drawer.querySelectorAll("a").forEach((link) => {
      link.addEventListener("click", () => {
        drawer.hidden = true;
        btn.setAttribute("aria-expanded", "false");
      });
    });
  }

  async function copyText(text) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(text);
      return;
    }
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.setAttribute("readonly", "");
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    document.execCommand("copy");
    document.body.removeChild(ta);
  }

  function init() {
    let savedLang = null;
    let savedTheme = "dark";
    try {
      savedLang = localStorage.getItem("launara-lang");
      savedTheme = localStorage.getItem("launara-theme") || "dark";
    } catch (_) {}

    if (!savedLang) {
      const browserLang = (navigator.language || "").toLowerCase();
      savedLang = browserLang.startsWith("id") ? "id" : "en";
    }

    applyLang(savedLang === "id" ? "id" : "en", false);
    applyTheme(savedTheme === "light" ? "light" : "dark");
    initMotionAndScroll();
    initCommandPalette();
    initMobileMenu();

    const langBtn = document.getElementById("lang-toggle");
    if (langBtn) {
      langBtn.addEventListener("click", () => {
        applyLang(currentLang() === "id" ? "en" : "id", true);
      });
    }

    const themeBtn = document.getElementById("theme-toggle");
    if (themeBtn) {
      themeBtn.addEventListener("click", () => {
        const current = document.documentElement.getAttribute("data-theme");
        applyTheme(current === "light" ? "dark" : "light");
      });
    }

    document.querySelectorAll(".copy-btn").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const text = btn.getAttribute("data-copy") || "";
        try {
          await copyText(text);
          btn.classList.add("is-copied");
          btn.textContent = I18N[currentLang()]["common.copied"];
          setTimeout(() => {
            btn.classList.remove("is-copied");
            btn.textContent = I18N[currentLang()]["common.copy"];
          }, 1500);
        } catch (_) {}
      });
    });
  }

  document.addEventListener("DOMContentLoaded", init);
})();
