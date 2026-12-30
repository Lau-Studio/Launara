//! Host audio WebView2 tersembunyi berbasis YouTube Music (`music.youtube.com/watch?v=...`)
//! dengan jembatan `AddScriptToExecuteOnDocumentCreated` bebas iklan:
//! - Memangkas `adPlacements`/`playerAds`/`adSlots` dari `ytInitialPlayerResponse` & `fetch`
//! - Fallback skip/mute otomatis bila `.ad-showing` muncul
//! - Kontrol pemutaran (`playTrack`, `pause`, `resume`, `seek`, `setVol`, `setEq`)
//! - 3-band Web Audio EQ (same-origin pada `music.youtube.com`, tanpa CORS mute)
//! - Integrasi `navigator.mediaSession` (Windows 11 SMTC & tombol media keyboard)
//! - Pelaporan event bertanda `videoId` agar event lagu lama tidak menimpa lagu baru

pub fn render_ytm_bridge_js() -> &'static str {
    r#"(() => {
  if (window !== window.top) return;
  if (window.__lmBridgeInstalled) return;
  window.__lmBridgeInstalled = true;

  // Auto-lewatkan layar persetujuan cookie (consent.youtube.com) bila muncul di region EU/VPN
  if (/consent\.youtube\.com$/i.test(location.hostname || '')) {
    const clickConsent = () => {
      const btn = document.querySelector(
        'form[action*="consent"] button[type="submit"], button[aria-label*="Accept"], button[aria-label*="Reject"], form button'
      );
      if (btn) { try { btn.click(); } catch (_) {} return true; }
      return false;
    };
    if (!clickConsent()) {
      document.addEventListener('DOMContentLoaded', () => { clickConsent(); }, { once: true });
      setTimeout(clickConsent, 1200);
    }
    return;
  }

  const post = (m) => {
    try { window.chrome.webview.postMessage(m); } catch (_) {}
  };

  // 1. Prune payload iklan pada ytInitialPlayerResponse & fetch(/youtubei/v1/player)
  const pruneAds = (o) => {
    if (!o || typeof o !== 'object') return o;
    try { delete o.adPlacements; delete o.playerAds; delete o.adSlots; } catch (_) {}
    return o;
  };
  try {
    let _ipr = pruneAds(window.ytInitialPlayerResponse);
    Object.defineProperty(window, 'ytInitialPlayerResponse', {
      configurable: true,
      get() { return _ipr; },
      set(v) { _ipr = pruneAds(v); }
    });
  } catch (_) {}
  try {
    const origFetch = window.fetch;
    if (typeof origFetch === 'function') {
      window.fetch = function(input, init) {
        const url = typeof input === 'string' ? input : (input && input.url) || '';
        const p = origFetch.apply(this, arguments);
        if (!url.includes('/youtubei/v1/player')) return p;
        return p.then(async (res) => {
          try {
            const ct = (res.headers && res.headers.get('content-type')) || '';
            if (!ct.includes('json')) return res;
            const clone = res.clone();
            const data = pruneAds(await clone.json());
            const hdr = new Headers(res.headers);
            hdr.delete('content-encoding');
            hdr.delete('content-length');
            return new Response(JSON.stringify(data), {
              status: res.status,
              statusText: res.statusText,
              headers: hdr
            });
          } catch (_) {
            return res;
          }
        });
      };
    }
  } catch (_) {}

  // 2. State jembatan pemutaran
  const readUrlVid = () => {
    try { return new URLSearchParams(location.search).get('v') || ''; } catch (_) { return ''; }
  };

  let targetVid = readUrlVid();
  let desiredVol = 80;
  let desiredEq = 'flat';
  let desiredPlaying = true;
  let endedReported = false;
  let seenTargetPlaying = false;
  let switching = false;
  let switchTimer = null;
  let verifyTimer = null;
  let loadTimer = null;
  let errorReported = false;
  let pendingSeek = 0;
  let meta = { title: '', artist: '', thumb: '' };

  let boundVideo = null;
  let ctx = null, srcNode = null, eqEl = null, low = null, mid = null, high = null;
  let eqEnabled = false;
  let tickTimer = null;

  const getPlayer = () => document.querySelector('#movie_player');
  const getVideo = () => document.querySelector('video.html5-main-video') || document.querySelector('video');

  const isAdShowing = () => {
    const p = getPlayer();
    return !!(p && (p.classList.contains('ad-showing') || p.classList.contains('ad-interrupting')));
  };

  const applyEqValues = (preset) => {
    if (!low || !mid || !high) return;
    if (preset === 'bass') { low.gain.value = 6; mid.gain.value = 0; high.gain.value = 1; }
    else if (preset === 'vocal') { low.gain.value = -2; mid.gain.value = 5; high.gain.value = 2; }
    else if (preset === 'latenight') { low.gain.value = -4; mid.gain.value = 2; high.gain.value = -5; }
    else { low.gain.value = 0; mid.gain.value = 0; high.gain.value = 0; }
  };

  const ensureEq = (preset, video) => {
    desiredEq = preset || 'flat';
    if (desiredEq === 'flat' && !eqEnabled) return;
    const v = video || getVideo();
    if (!v) return;
    try {
      if (!ctx || eqEl !== v) {
        const AC = window.AudioContext || window.webkitAudioContext;
        if (!AC) return;
        ctx = new AC();
        srcNode = ctx.createMediaElementSource(v);
        low = ctx.createBiquadFilter(); low.type = 'lowshelf'; low.frequency.value = 220;
        mid = ctx.createBiquadFilter(); mid.type = 'peaking'; mid.frequency.value = 1200; mid.Q.value = 1.0;
        high = ctx.createBiquadFilter(); high.type = 'highshelf'; high.frequency.value = 4000;
        srcNode.connect(low); low.connect(mid); mid.connect(high); high.connect(ctx.destination);
        eqEl = v;
        eqEnabled = true;
      }
      if (ctx.state === 'suspended') ctx.resume().catch(() => {});
      applyEqValues(desiredEq);
    } catch (_) {
      // Abaikan kegagalan Web Audio agar pemutaran utama tetap jalan mulus.
    }
  };

  const applyVolume = (video) => {
    const v = video || getVideo();
    const clamped = Math.max(0, Math.min(100, Number(desiredVol) || 0));
    const p = getPlayer();
    try {
      if (p && typeof p.setVolume === 'function') p.setVolume(clamped);
      if (p && typeof p.unMute === 'function' && !isAdShowing()) p.unMute();
    } catch (_) {}
    if (v && !isAdShowing()) {
      try {
        v.muted = false;
        v.volume = clamped / 100;
      } catch (_) {}
    }
  };

  const syncMediaSession = () => {
    if (!('mediaSession' in navigator) || !window.MediaMetadata) return;
    try {
      if (meta.title || meta.artist) {
        navigator.mediaSession.metadata = new MediaMetadata({
          title: meta.title || '',
          artist: meta.artist || '',
          artwork: meta.thumb ? [{ src: meta.thumb, sizes: '256x256', type: 'image/jpeg' }] : []
        });
      }
    } catch (_) {}
  };

  const setPlaybackState = (st) => {
    if (!('mediaSession' in navigator)) return;
    try { navigator.mediaSession.playbackState = st; } catch (_) {}
  };

  const setupMediaSessionHandlers = () => {
    if (!('mediaSession' in navigator)) return;
    try {
      navigator.mediaSession.setActionHandler('play', () => post('music:play'));
      navigator.mediaSession.setActionHandler('pause', () => post('music:pause'));
      navigator.mediaSession.setActionHandler('previoustrack', () => post('music:prev'));
      navigator.mediaSession.setActionHandler('nexttrack', () => post('music:next'));
      navigator.mediaSession.setActionHandler('seekto', (d) => {
        if (d && Number.isFinite(d.seekTime)) {
          window.__lm.seek(d.seekTime);
        }
      });
    } catch (_) {}
  };

  const clearLoadWatchdog = () => {
    if (loadTimer) { clearTimeout(loadTimer); loadTimer = null; }
  };

  const armLoadWatchdog = () => {
    clearLoadWatchdog();
    if (!desiredPlaying || !targetVid) return;
    const expectedVid = targetVid;
    loadTimer = setTimeout(() => {
      loadTimer = null;
      if (!desiredPlaying || seenTargetPlaying || errorReported || endedReported) return;
      if (targetVid !== expectedVid || isAdShowing()) return;
      const v = boundVideo || getVideo();
      if (v && !v.paused && !v.ended && v.readyState >= 2) return;
      errorReported = true;
      post(`music:audio:error:${expectedVid}:Waktu muat audio habis — coba putar ulang`);
    }, 15000);
  };

  const enforcePaused = (v) => {
    try { const p = getPlayer(); if (p && typeof p.pauseVideo === 'function') p.pauseVideo(); } catch (_) {}
    if (v) {
      try {
        if (endedReported) v.muted = true;
        if (!v.paused) v.pause();
      } catch (_) {}
    }
  };

  const handleAdMitigation = (v) => {
    if (!isAdShowing()) return false;
    document.querySelectorAll('.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button,.ytp-ad-overlay-close-button').forEach((b) => {
      try { b.click(); } catch (_) {}
    });
    if (v) {
      try {
        v.muted = true;
        v.playbackRate = 16;
        if (Number.isFinite(v.duration) && v.duration > 0 && v.currentTime < v.duration - 0.1) {
          v.currentTime = v.duration;
        }
      } catch (_) {}
    }
    return true;
  };

  const activePlayerVid = () => {
    const p = getPlayer();
    try {
      if (p && typeof p.getVideoData === 'function') {
        const d = p.getVideoData();
        if (d && d.video_id) return d.video_id;
      }
    } catch (_) {}
    return readUrlVid();
  };

  const triggerEnded = (v) => {
    if (endedReported || !targetVid) return;
    endedReported = true;
    desiredPlaying = false;
    clearLoadWatchdog();
    enforcePaused(v);
    setPlaybackState('paused');
    post(`music:audio:ended:${targetVid}`);
  };

  const bindVideo = (v) => {
    if (!v || boundVideo === v) return;
    boundVideo = v;

    const tryKickPlay = () => {
      if (!desiredPlaying || endedReported) {
        enforcePaused(v);
        return;
      }
      if (switching) return;
      if (handleAdMitigation(v)) return;
      applyVolume(v);
      const p = getPlayer();
      try { if (p && typeof p.playVideo === 'function' && v.paused && !v.ended) p.playVideo(); } catch (_) {}
      if (v.paused && !v.ended) {
        const pr = v.play();
        if (pr && pr.catch) pr.catch(() => {});
      }
    };

    v.addEventListener('loadeddata', tryKickPlay);
    v.addEventListener('canplay', tryKickPlay);

    v.addEventListener('playing', () => {
      if (!desiredPlaying || endedReported) {
        enforcePaused(v);
        return;
      }
      if (handleAdMitigation(v)) return;
      const pv = activePlayerVid();
      if (targetVid && pv && pv !== targetVid) {
        if (seenTargetPlaying && !switching) {
          triggerEnded(v);
        }
        return;
      }
      seenTargetPlaying = true;
      switching = false;
      errorReported = false;
      clearLoadWatchdog();
      if (pendingSeek > 0) {
        const s = pendingSeek;
        pendingSeek = 0;
        try {
          const p = getPlayer();
          if (p && typeof p.seekTo === 'function') p.seekTo(s, true);
          else v.currentTime = s;
        } catch (_) {}
      }
      try { if (v.playbackRate !== 1) v.playbackRate = 1; } catch (_) {}
      applyVolume(v);
      if (desiredEq && desiredEq !== 'flat') ensureEq(desiredEq, v);
      syncMediaSession();
      setupMediaSessionHandlers();
      setPlaybackState('playing');
      if (targetVid) post(`music:audio:state:${targetVid}:playing`);
    });

    v.addEventListener('pause', () => {
      if (isAdShowing() || switching || endedReported || v.ended) return;
      if (targetVid && !desiredPlaying) {
        setPlaybackState('paused');
        post(`music:audio:state:${targetVid}:paused`);
      }
    });

    v.addEventListener('ended', () => {
      if (isAdShowing()) return;
      triggerEnded(v);
    });

    v.addEventListener('error', () => {
      if (isAdShowing() || errorReported || !targetVid) return;
      errorReported = true;
      clearLoadWatchdog();
      const code = v.error ? v.error.code : 0;
      post(`music:audio:error:${targetVid}:Kode media ${code}`);
    });

    applyVolume(v);
    if (desiredEq && desiredEq !== 'flat') ensureEq(desiredEq, v);
    tryKickPlay();
  };

  const scan = () => {
    const v = getVideo();
    if (v) {
      bindVideo(v);
      if (!desiredPlaying || endedReported) {
        if (!v.paused) enforcePaused(v);
        return;
      }
      if (!handleAdMitigation(v)) {
        // Deteksi bila YTM otomatis berpindah ke lagu lain sebelum event ended
        const pv = activePlayerVid();
        if (seenTargetPlaying && targetVid && pv && pv !== targetVid && !switching && !endedReported) {
          triggerEnded(v);
          return;
        }
        if (desiredPlaying && v.paused && !v.ended && v.readyState >= 2 && !switching) {
          const pr = v.play();
          if (pr && pr.catch) pr.catch(() => {});
        }
      }
    }
    // Deteksi layar error tidak tersedia dari YTM
    if (!errorReported && targetVid) {
      const errEl = document.querySelector('yt-playability-error-supported-renderers .reason, .ytp-error-content-wrap-reason');
      const txt = errEl ? (errEl.textContent || '').trim() : '';
      if (txt) {
        errorReported = true;
        clearLoadWatchdog();
        post(`music:audio:error:${targetVid}:${txt}`);
      }
    }
  };

  tickTimer = setInterval(() => {
    scan();
    const v = boundVideo || getVideo();
    if (!v || v.paused || !desiredPlaying || endedReported || isAdShowing() || switching || pendingSeek > 0 || !targetVid) return;
    const pv = activePlayerVid();
    if (pv && pv !== targetVid) return;
    const pos = Math.floor(v.currentTime || 0);
    const dur = Number.isFinite(v.duration) ? Math.floor(v.duration) : 0;
    post(`music:audio:tick:${targetVid}:${pos}:${dur}`);
  }, 1000);

  const startObserver = () => {
    const root = document.documentElement || document.body;
    if (root) {
      const obs = new MutationObserver(() => scan());
      obs.observe(root, { childList: true, subtree: true, attributes: true, attributeFilter: ['class'] });
    }
    scan();
  };

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', startObserver, { once: true });
  } else {
    startObserver();
  }

  window.__lm = {
    configure(vid, title, artist, thumb, vol, eq, shouldPlay) {
      const curVid = activePlayerVid() || readUrlVid();
      if (vid && curVid && curVid !== vid && shouldPlay !== false) {
        window.__lm.playTrack(vid, title, artist, thumb, vol, eq);
        return;
      }
      if (vid) targetVid = vid;
      meta = { title: title || '', artist: artist || '', thumb: thumb || '' };
      desiredVol = vol ?? 80;
      desiredEq = eq || 'flat';
      desiredPlaying = shouldPlay !== false;
      endedReported = false;
      seenTargetPlaying = false;
      errorReported = false;
      applyVolume();
      if (desiredEq !== 'flat' || eqEnabled) ensureEq(desiredEq);
      syncMediaSession();
      setupMediaSessionHandlers();
      if (desiredPlaying) armLoadWatchdog(); else clearLoadWatchdog();
      scan();
    },
    playTrack(vid, title, artist, thumb, vol, eq) {
      targetVid = vid || '';
      meta = { title: title || '', artist: artist || '', thumb: thumb || '' };
      desiredVol = vol ?? 80;
      desiredEq = eq || 'flat';
      desiredPlaying = true;
      endedReported = false;
      seenTargetPlaying = false;
      errorReported = false;
      pendingSeek = 0;
      switching = true;
      if (switchTimer) clearTimeout(switchTimer);
      if (verifyTimer) clearTimeout(verifyTimer);
      switchTimer = setTimeout(() => { switching = false; }, 6000);
      armLoadWatchdog();
      applyVolume();
      if (desiredEq !== 'flat' || eqEnabled) ensureEq(desiredEq);
      syncMediaSession();
      setupMediaSessionHandlers();

      const p = getPlayer();
      if (p && typeof p.loadVideoById === 'function' && targetVid) {
        try {
          p.loadVideoById(targetVid);
          verifyTimer = setTimeout(() => {
            if (!targetVid) return;
            const pv = activePlayerVid();
            if (pv && pv !== targetVid) {
              location.href = 'https://music.youtube.com/watch?v=' + encodeURIComponent(targetVid);
            }
          }, 2600);
          return;
        } catch (_) {}
      }
      if (targetVid) {
        location.href = 'https://music.youtube.com/watch?v=' + encodeURIComponent(targetVid);
      }
    },
    pause() {
      desiredPlaying = false;
      clearLoadWatchdog();
      const v = boundVideo || getVideo();
      enforcePaused(v);
      setPlaybackState('paused');
      if (targetVid) post(`music:audio:state:${targetVid}:paused`);
    },
    resume() {
      desiredPlaying = true;
      endedReported = false;
      const v = boundVideo || getVideo();
      const p = getPlayer();
      applyVolume(v);
      armLoadWatchdog();
      try { if (p && typeof p.playVideo === 'function') p.playVideo(); } catch (_) {}
      if (v) {
        const pr = v.play();
        if (pr && pr.catch) pr.catch(() => {});
      }
    },
    seek(sec) {
      const s = Math.max(0, Number(sec) || 0);
      const v = boundVideo || getVideo();
      const p = getPlayer();
      if (!seenTargetPlaying || (!v && !p)) {
        pendingSeek = s;
        return;
      }
      pendingSeek = 0;
      try {
        if (p && typeof p.seekTo === 'function') p.seekTo(s, true);
        else if (v) v.currentTime = s;
        const dur = v && Number.isFinite(v.duration) ? Math.floor(v.duration) : 0;
        if (targetVid) post(`music:audio:tick:${targetVid}:${Math.floor(s)}:${dur}`);
      } catch (_) {}
    },
    setVol(vol) {
      desiredVol = Math.max(0, Math.min(100, Number(vol) || 0));
      applyVolume();
    },
    setEq(preset) {
      ensureEq(preset);
    }
  };

  setupMediaSessionHandlers();
  post('music:audio:ready');
})();"#
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ytm_bridge_exposes_control_api_and_ad_pruning() {
        let js = render_ytm_bridge_js();
        assert!(js.contains("window !== window.top"));
        assert!(js.contains("consent\\.youtube\\.com"));
        assert!(js.contains("ytInitialPlayerResponse"));
        assert!(js.contains("adPlacements"));
        assert!(js.contains("window.__lm"));
        assert!(js.contains("playTrack("));
        assert!(js.contains("configure("));
        assert!(js.contains("enforcePaused("));
        assert!(js.contains("pendingSeek"));
        assert!(js.contains("pendingSeek > 0"));
        assert!(js.contains("armLoadWatchdog("));
        assert!(js.contains("music:audio:ready"));
        assert!(js.contains("music:audio:ended:"));
        assert!(js.contains("music:play"));
        assert!(js.contains("music:pause"));
        assert!(js.contains("playbackState"));
        assert!(js.contains("mediaSession"));
    }
}
