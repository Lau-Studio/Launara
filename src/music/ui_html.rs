//! Renderer HTML/CSS/JS responsif bersama untuk:
//! - Side Panel Musik (`PanelTab::Musik`, `full = false`)
//! - Mode Tab Penuh (`launara://music`, `full = true`)
//! - Dynamic Island v2 Expanded Popover (`render_island_popover_html`)

use super::{EqPreset, PlaybackState, RepeatMode, Track, TrackSource};
use crate::app::App;
use crate::theme;

const SVG_SHUFFLE: &str = r#"<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 3 21 3 21 8"/><line x1="4" y1="20" x2="21" y2="3"/><polyline points="21 16 21 21 16 21"/><line x1="15" y1="15" x2="21" y2="21"/><line x1="4" y1="4" x2="9" y2="9"/></svg>"#;
const SVG_PREV: &str = r#"<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><polygon points="19 20 9 12 19 4 19 20"/><rect x="5" y="4" width="2.5" height="16" rx="1"/></svg>"#;
const SVG_NEXT: &str = r#"<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><polygon points="5 4 15 12 5 20 5 4"/><rect x="16.5" y="4" width="2.5" height="16" rx="1"/></svg>"#;
const SVG_PLAY: &str = r#"<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><polygon points="6 4 20 12 6 20 6 4"/></svg>"#;
const SVG_PAUSE: &str = r#"<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="4" width="4" height="16" rx="1"/><rect x="14" y="4" width="4" height="16" rx="1"/></svg>"#;
const SVG_STOP: &str = r#"<svg width="11" height="11" viewBox="0 0 24 24" fill="currentColor"><rect x="5" y="5" width="14" height="14" rx="2"/></svg>"#;
const SVG_REPEAT: &str = r#"<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polyline points="17 1 21 5 17 9"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><polyline points="7 23 3 19 7 15"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/></svg>"#;
const SVG_REPEAT_ONE: &str = r#"<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polyline points="17 1 21 5 17 9"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><polyline points="7 23 3 19 7 15"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/><text x="12" y="15.5" text-anchor="middle" font-size="9" font-weight="700" fill="currentColor" stroke="none">1</text></svg>"#;
const SVG_VOL: &str = r#"<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/></svg>"#;

fn tr<'a>(en: bool, id: &'a str, en_s: &'a str) -> &'a str {
    if en {
        en_s
    } else {
        id
    }
}

fn hex(c: u32) -> String {
    format!("#{:06x}", c & 0xFFFFFF)
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn esc_js(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' | '\r' => out.push(' '),
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn fmt_time(sec: u32) -> String {
    format!("{}:{:02}", sec / 60, sec % 60)
}

fn cover_html(t: &Track, size_css: &str, radius_css: &str) -> String {
    let acc = hex(t.accent_rgb);
    let bg = format!(
        "linear-gradient(135deg, {acc}, #{:06x})",
        theme::mix_rgb(t.accent_rgb, 0x0d0d10, 0.55) & 0xFFFFFF
    );
    if !t.thumb_url.is_empty() && t.thumb_url.starts_with("https://") {
        format!(
            r#"<div style="width:{size_css};height:{size_css};border-radius:{radius_css};overflow:hidden;flex-shrink:0;background:{bg};position:relative;"><img src="{}" alt="" loading="lazy" style="width:100%;height:100%;object-fit:cover;display:block;" onerror="this.style.display='none'"></div>"#,
            esc(&t.thumb_url)
        )
    } else {
        let init: String = t.title.chars().take(1).collect();
        format!(
            r#"<div style="width:{size_css};height:{size_css};border-radius:{radius_css};flex-shrink:0;background:{bg};display:grid;place-items:center;font-weight:800;color:#fff;font-size:14px;">{}</div>"#,
            esc(&init.to_uppercase())
        )
    }
}

fn render_track_row(app: &App, t: &Track, removable: bool) -> String {
    let en = app.language.is_en();
    let m = &app.music;
    let is_cur = m.current.as_ref().is_some_and(|c| c.id == t.id);
    let liked = m.is_liked(&t.id);
    let src_badge = if t.source == TrackSource::SpotifyMatched {
        r#"<span class="src-tag sp">Spotify</span>"#
    } else {
        ""
    };
    let action_btn = if removable {
        format!(
            r#"<button class="ibtn" title="{}" onclick="event.stopPropagation();post('music:queue:del:{}')">✕</button>"#,
            tr(en, "Hapus", "Remove"),
            esc_js(&t.id)
        )
    } else {
        format!(
            r#"<button class="ibtn" title="{}" onclick="event.stopPropagation();post('music:queue:add:{}')">+</button>"#,
            tr(en, "Tambah antrean", "Add to queue"),
            esc_js(&t.id)
        )
    };
    format!(
        r#"<div class="trow{}" onclick="post('music:play:{}')">
  <div class="tcover">{}<span class="play-ov">▶</span></div>
  <div class="tinfo">
    <div class="ttitle">{}{src_badge}</div>
    <div class="tartist">{}</div>
  </div>
  <span class="tdur">{}</span>
  <div class="tacts">
    <button class="ibtn{}" title="{}" onclick="event.stopPropagation();post('music:like:{}')">{}</button>
    {action_btn}
  </div>
</div>"#,
        if is_cur { " playing" } else { "" },
        esc_js(&t.id),
        cover_html(t, "40px", "8px"),
        esc(&t.title),
        esc(&t.artist),
        if t.duration_sec > 0 {
            fmt_time(t.duration_sec)
        } else {
            "—".into()
        },
        if liked { " active" } else { "" },
        tr(en, "Sukai", "Like"),
        esc_js(&t.id),
        if liked { "♥" } else { "♡" },
    )
}

fn render_track_card(app: &App, t: &Track) -> String {
    let en = app.language.is_en();
    let m = &app.music;
    let is_cur = m.current.as_ref().is_some_and(|c| c.id == t.id);
    let liked = m.is_liked(&t.id);
    format!(
        r#"<div class="tcard{}" onclick="post('music:play:{}')">
  <div class="tcard-art">{}<span class="play-ov round">▶</span></div>
  <div class="tcard-meta">
    <div class="ttitle">{}</div>
    <div class="tartist">{}</div>
  </div>
  <div class="tcard-foot">
    <span class="tdur">{}</span>
    <div class="tacts">
      <button class="ibtn{}" title="{}" onclick="event.stopPropagation();post('music:like:{}')">{}</button>
      <button class="ibtn" title="{}" onclick="event.stopPropagation();post('music:queue:add:{}')">+</button>
    </div>
  </div>
</div>"#,
        if is_cur { " playing" } else { "" },
        esc_js(&t.id),
        cover_html(t, "100%", "9px"),
        esc(&t.title),
        esc(&t.artist),
        if t.duration_sec > 0 {
            fmt_time(t.duration_sec)
        } else {
            "—".into()
        },
        if liked { " active" } else { "" },
        tr(en, "Sukai", "Like"),
        esc_js(&t.id),
        if liked { "♥" } else { "♡" },
        tr(en, "Tambah antrean", "Add to queue"),
        esc_js(&t.id),
    )
}

pub fn render_music_html(app: &App, full: bool) -> String {
    let en = app.language.is_en();
    let c = theme::colors(app.theme);
    let st = theme::style(app.theme);
    let m = &app.music;
    let ambient = m.current.as_ref().map(|t| t.accent_rgb).unwrap_or(c.accent);
    let amb_hex = hex(ambient);
    let is_playing = m.state == PlaybackState::Playing;
    let is_loading = m.state == PlaybackState::Loading;

    let cur_title = m
        .current
        .as_ref()
        .map(|t| t.title.as_str())
        .unwrap_or_else(|| tr(en, "Belum ada lagu diputar", "Nothing playing"));
    let cur_artist = m
        .current
        .as_ref()
        .map(|t| t.artist.as_str())
        .unwrap_or_else(|| {
            tr(
                en,
                "Cari lagu atau impor playlist",
                "Search songs or import a playlist",
            )
        });
    let cur_dur = m.current.as_ref().map(|t| t.duration_sec).unwrap_or(0);
    let cur_id = m.current.as_ref().map(|t| t.id.as_str()).unwrap_or("");
    let cur_liked = !cur_id.is_empty() && m.is_liked(cur_id);
    let pct = if cur_dur > 0 {
        ((m.position_sec as f64 / cur_dur as f64) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let quality_badge = if !m.current_client.is_empty() {
        tr(en, "YTM • Bebas Iklan", "YTM • Ad-Free")
    } else {
        tr(en, "Bebas Iklan", "Ad-Free")
    };

    let nav = m.active_nav.as_str();
    let content_html = match nav {
        "cari" => {
            let mut chips = String::new();
            for artist in m.top_artists(4) {
                chips.push_str(&format!(
                    r#"<button class="chip" onclick="post('music:search:{}')">♪ {}</button>"#,
                    esc_js(&artist),
                    esc(&artist)
                ));
            }
            let chips_html = if chips.is_empty() {
                String::new()
            } else {
                format!(r#"<div class="chips-row">{chips}</div>"#)
            };

            let local_matches = if !m.search_query.trim().is_empty() {
                m.local_search_matches(&m.search_query)
            } else {
                Vec::new()
            };
            let local_html = if local_matches.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<div class="sec-head"><span>{}</span><span class="sub">{}</span></div><div class="list">{}</div>"#,
                    tr(en, "Dari Perpustakaanmu", "From Your Library"),
                    local_matches.len(),
                    local_matches
                        .iter()
                        .map(|t| render_track_row(app, t, false))
                        .collect::<Vec<_>>()
                        .join("\n")
                )
            };

            let err_html = m
                .search_error
                .as_ref()
                .map(|e| format!(r#"<div class="empty err">{}</div>"#, esc(e)))
                .unwrap_or_default();
            let list_html = if m.search_loading {
                format!(
                    r#"<div class="empty">{}</div>"#,
                    tr(en, "Mencari di YouTube Music…", "Searching YouTube Music…")
                )
            } else if m.search_results.is_empty() {
                if m.search_query.is_empty() {
                    format!(
                        r#"<div class="empty">{}</div>"#,
                        tr(
                            en,
                            "Ketik beberapa huruf untuk saran otomatis YTM.",
                            "Type a few letters for live YTM suggestions."
                        )
                    )
                } else {
                    format!(
                        r#"<div class="empty">{}</div>"#,
                        tr(en, "Tidak ada hasil yang cocok.", "No matching results.")
                    )
                }
            } else {
                m.search_results
                    .iter()
                    .map(|t| render_track_row(app, t, false))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            format!(
                r#"<div class="search-wrap">
  <form class="search-box" onsubmit="event.preventDefault();clearTimeout(sugTimer);hideSug();post('music:search:' + document.getElementById('sq').value)">
    <input id="sq" type="text" autocomplete="off" oninput="onSearchInput(this.value)" onkeydown="if(event.key==='Escape')hideSug()" placeholder="{}" value="{}">
    <button type="submit" class="pill-btn primary">{}</button>
  </form>
  <div id="sugBox" class="sug-box"></div>
</div>
{chips_html}
{err_html}
{local_html}
<div class="sec-head"><span>{}</span><span class="sub">{} {}</span></div>
<div class="list">{list_html}</div>"#,
                tr(
                    en,
                    "Cari lagu, artis, album…",
                    "Search songs, artists, albums…"
                ),
                esc(&m.search_query),
                tr(en, "Cari", "Search"),
                tr(en, "Hasil Pencarian", "Search Results"),
                m.search_results.len(),
                tr(en, "lagu", "tracks")
            )
        }
        "perpustakaan" => {
            let pls = if m.playlists.is_empty() {
                format!(
                    r#"<div class="empty">{}</div>"#,
                    tr(
                        en,
                        "Belum ada playlist. Impor URL publik Spotify atau YTM.",
                        "No saved playlists yet. Import a public Spotify or YTM URL."
                    )
                )
            } else {
                m.playlists
                    .iter()
                    .map(|p| {
                        let (badge, cls) = match p.origin {
                            super::PlaylistOrigin::Spotify(_) => ("Spotify", "sp"),
                            super::PlaylistOrigin::Ytm(_) => ("YTM", "ytm"),
                            super::PlaylistOrigin::Local => (tr(en, "Lokal", "Local"), "loc"),
                        };
                        format!(
                            r#"<div class="pl-card" onclick="post('music:pl:play:{}')">
  <div class="pl-art">{}</div>
  <div class="pl-meta">
    <div class="pl-name">{}</div>
    <div class="pl-sub">{} {} <span class="src-tag {cls}">{badge}</span></div>
  </div>
  <button class="ibtn" title="{}" onclick="event.stopPropagation();post('music:pl:del:{}')">✕</button>
</div>"#,
                            esc_js(&p.id),
                            esc(&p.title.chars().take(2).collect::<String>().to_uppercase()),
                            esc(&p.title),
                            p.tracks.len(),
                            tr(en, "lagu", "tracks"),
                            tr(en, "Hapus playlist", "Delete playlist"),
                            esc_js(&p.id)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            let liked_html = if m.liked.is_empty() {
                format!(
                    r#"<div class="empty">{}</div>"#,
                    tr(
                        en,
                        "Belum ada lagu disukai. Klik ♥ pada lagu mana pun.",
                        "No liked tracks yet. Click ♥ on any track."
                    )
                )
            } else {
                m.liked
                    .iter()
                    .map(|t| render_track_row(app, t, false))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            format!(
                r#"<div class="sec-head"><span>{}</span><button class="pill-btn" onclick="openImp()">+ {}</button></div>
<div class="pl-grid">{pls}</div>
<div class="sec-head" style="margin-top:6px"><span>{}</span><span class="sub">{} {}</span></div>
<div class="list">{liked_html}</div>"#,
                tr(en, "Playlist Tersinkron", "Synced Playlists"),
                tr(en, "Impor", "Import"),
                tr(en, "Lagu Disukai", "Liked Tracks"),
                m.liked.len(),
                tr(en, "lagu", "tracks")
            )
        }
        "antrean" => {
            let list = if m.queue.is_empty() {
                format!(
                    r#"<div class="empty">{}</div>"#,
                    tr(
                        en,
                        "Antrean kosong. Putar lagu dari Beranda atau Cari.",
                        "Queue is empty. Play a track from Home or Search."
                    )
                )
            } else {
                m.queue
                    .iter()
                    .map(|t| render_track_row(app, t, true))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            format!(
                r#"<div class="sec-head"><span>{}</span><span class="sub">{} {} • Auto-Radio {}</span></div>
<div class="list">{list}</div>"#,
                tr(en, "Antrean Putar", "Play Queue"),
                m.queue.len(),
                tr(en, "lagu", "tracks"),
                if m.auto_radio { "ON" } else { "OFF" }
            )
        }
        "lirik" => {
            let body = if m.current.is_none() {
                format!(
                    r#"<div class="empty">{}</div>"#,
                    tr(
                        en,
                        "Putar lagu dulu untuk memuat lirik sinkron dari LRCLIB.",
                        "Play a track first to load synced lyrics from LRCLIB."
                    )
                )
            } else if m.lyrics_loading {
                format!(
                    r#"<div class="empty">{}</div>"#,
                    tr(
                        en,
                        "Mengambil lirik sinkron dari LRCLIB…",
                        "Fetching synced lyrics from LRCLIB…"
                    )
                )
            } else if m.lyrics.is_empty() {
                format!(
                    r#"<div class="empty">{}<br><br><button class="pill-btn primary" onclick="post('music:lyrics:{}')">{}</button></div>"#,
                    tr(
                        en,
                        "Lirik belum dimuat atau tidak ditemukan.",
                        "Lyrics not loaded or unavailable."
                    ),
                    esc_js(cur_id),
                    tr(en, "Muat Lirik", "Load Lyrics")
                )
            } else {
                m.lyrics
                    .iter()
                    .map(|l| {
                        format!(
                            r#"<div class="lyric" data-t="{}" onclick="post('music:seek:{}')">{}</div>"#,
                            l.time_sec,
                            l.time_sec,
                            esc(&l.text)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            format!(
                r#"<div class="lyrics-hero" style="background:radial-gradient(ellipse at top,{amb_hex}2e,transparent 72%)">
  <div class="sec-head"><span>{}</span><span class="sub">LRCLIB</span></div>
  <div class="lyrics-list" id="lyricsList">{body}</div>
</div>"#,
                tr(en, "Lirik Sinkron", "Synced Lyrics")
            )
        }
        _ => {
            let hero = if let Some(t) = &m.current {
                format!(
                    r#"<div class="hero" style="background:radial-gradient(ellipse at left,{amb_hex}34,transparent 68%),var(--field)">
  {}
  <div class="hero-meta">
    <div class="hero-badge">{quality_badge}</div>
    <div class="hero-title">{}</div>
    <div class="hero-artist">{}</div>
    <div class="hero-btns">
      <button class="pill-btn primary" id="heroPlayBtn" onclick="post('music:toggle')">{}</button>
      <button class="pill-btn" onclick="post('music:nav:lirik')">{}</button>
      <button class="pill-btn" onclick="post('music:like:{}')">{}</button>
    </div>
  </div>
</div>"#,
                    cover_html(t, if full { "82px" } else { "56px" }, "10px"),
                    esc(&t.title),
                    esc(&t.artist),
                    if is_playing {
                        "Pause"
                    } else {
                        tr(en, "Lanjutkan", "Resume")
                    },
                    tr(en, "Lirik", "Lyrics"),
                    esc_js(&t.id),
                    if cur_liked {
                        tr(en, "♥ Disukai", "♥ Liked")
                    } else {
                        tr(en, "♡ Sukai", "♡ Like")
                    }
                )
            } else {
                format!(
                    r#"<div class="hero compact">
  <div class="hero-meta">
    <div class="hero-title">{}</div>
    <div class="hero-artist">{}</div>
    <div class="hero-btns">
      <button class="pill-btn primary" onclick="post('music:nav:cari')">{}</button>
      <button class="pill-btn" onclick="openImp()">{}</button>
    </div>
  </div>
</div>"#,
                    tr(en, "Musik bebas iklan", "Ad-free music"),
                    tr(
                        en,
                        "Ringan, otomatis hemat RAM saat pause.",
                        "Lightweight, auto-frees RAM when paused."
                    ),
                    tr(en, "Cari Lagu", "Search"),
                    tr(en, "Impor", "Import")
                )
            };

            let picks_sub = if !m.home_seed_label.is_empty() {
                format!(
                    "{} {}",
                    tr(en, "Mirip", "Based on"),
                    esc(&m.home_seed_label)
                )
            } else {
                tr(en, "Rekomendasi untukmu", "Picked for you").to_string()
            };

            let picks = if m.home_loading {
                format!(
                    r#"<div class="empty">{}</div>"#,
                    tr(
                        en,
                        "Menyusun Quick Picks cerdas…",
                        "Building smart Quick Picks…"
                    )
                )
            } else if m.home_tracks.is_empty() {
                format!(
                    r#"<div class="empty"><button class="pill-btn primary" onclick="post('music:home:refresh')">{}</button></div>"#,
                    tr(en, "Muat Quick Picks", "Load Quick Picks")
                )
            } else if full {
                m.home_tracks
                    .iter()
                    .take(12)
                    .map(|t| render_track_card(app, t))
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                m.home_tracks
                    .iter()
                    .take(12)
                    .map(|t| render_track_row(app, t, false))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            format!(
                r#"{hero}
<div class="sec-head">
  <div style="min-width:0"><span class="sec-title">Quick Picks</span> <span class="sub">• {picks_sub}</span></div>
  <button class="sub link" onclick="post('music:home:refresh')">{}</button>
</div>
<div class="picks">{picks}</div>"#,
                tr(en, "Muat ulang", "Refresh")
            )
        }
    };

    let eq_btns = [
        EqPreset::Flat,
        EqPreset::Bass,
        EqPreset::Vocal,
        EqPreset::LateNight,
    ]
    .iter()
    .map(|p| {
        format!(
            r#"<button class="chip{}" onclick="post('music:eq:{}')">{}</button>"#,
            if m.eq_preset == *p { " active" } else { "" },
            p.code(),
            p.label()
        )
    })
    .collect::<Vec<_>>()
    .join("");

    let sleep_label = match m.sleep_preset {
        "15" => "Sleep: 15m",
        "30" => "Sleep: 30m",
        "60" => "Sleep: 60m",
        "end" => tr(en, "Sleep: Akhir", "Sleep: End"),
        _ => "Sleep: Off",
    };

    let view_btn = if full {
        format!(
            r#"<button class="pill-btn" onclick="post('music:view:panel')" title="{}">Panel</button>"#,
            tr(en, "Buka di Side Panel", "Open in Side Panel")
        )
    } else {
        format!(
            r#"<button class="pill-btn icon-only" onclick="post('music:view:full')" title="{}">⤢</button>"#,
            tr(en, "Buka Tab Penuh", "Open Full Tab")
        )
    };

    let top_header = if full {
        format!(
            r#"<header class="hdr">
    <div class="brand"><span class="badge-dot"></span><span>Launara Music</span></div>
    <div class="hdr-act">
      <button class="pill-btn" onclick="openImp()">+ {lbl_import}</button>
      {view_btn}
    </div>
  </header>"#,
            lbl_import = tr(en, "Impor", "Import"),
        )
    } else {
        format!(
            r#"<header class="hdr compact">
    <nav class="nav-inline">
      <button class="nitem{n_b}" onclick="post('music:nav:beranda')">{lbl_home}</button>
      <button class="nitem{n_c}" onclick="post('music:nav:cari')">{lbl_search}</button>
      <button class="nitem{n_p}" onclick="post('music:nav:perpustakaan')">{lbl_lib}</button>
      <button class="nitem{n_a}" onclick="post('music:nav:antrean')">{lbl_queue}</button>
      <button class="nitem{n_l}" onclick="post('music:nav:lirik')">{lbl_lyrics}</button>
    </nav>
    <div class="hdr-act">
      <button class="pill-btn icon-only" onclick="openImp()" title="{lbl_import}">+</button>
      {view_btn}
    </div>
  </header>"#,
            n_b = if nav == "beranda" { " active" } else { "" },
            n_c = if nav == "cari" { " active" } else { "" },
            n_p = if nav == "perpustakaan" { " active" } else { "" },
            n_a = if nav == "antrean" { " active" } else { "" },
            n_l = if nav == "lirik" { " active" } else { "" },
            lbl_home = tr(en, "Beranda", "Home"),
            lbl_search = tr(en, "Cari", "Search"),
            lbl_lib = tr(en, "Koleksi", "Library"),
            lbl_queue = tr(en, "Antre", "Queue"),
            lbl_lyrics = tr(en, "Lirik", "Lyrics"),
            lbl_import = tr(en, "Impor Spotify / YTM", "Import Spotify / YTM"),
        )
    };

    let sidebar_nav = if full {
        let pls_nav = m
            .playlists
            .iter()
            .take(8)
            .map(|p| {
                format!(
                    r#"<button class="nitem" onclick="post('music:pl:play:{}')" style="font-size:11.5px;overflow:hidden;text-overflow:ellipsis;">♪ {}</button>"#,
                    esc_js(&p.id),
                    esc(&p.title)
                )
            })
            .collect::<Vec<_>>()
            .join("");
        let pls_block = if pls_nav.is_empty() {
            String::new()
        } else {
            format!(
                r#"<div class="nav-sep">{}</div>{pls_nav}"#,
                tr(en, "Playlist", "Playlists")
            )
        };
        format!(
            r#"<nav class="nav-side">
      <button class="nitem{n_b}" onclick="post('music:nav:beranda')">{lbl_home}</button>
      <button class="nitem{n_c}" onclick="post('music:nav:cari')">{lbl_search}</button>
      <button class="nitem{n_p}" onclick="post('music:nav:perpustakaan')">{lbl_lib}</button>
      <button class="nitem{n_a}" onclick="post('music:nav:antrean')">{lbl_queue}</button>
      <button class="nitem{n_l}" onclick="post('music:nav:lirik')">{lbl_lyrics}</button>
      {pls_block}
    </nav>"#,
            n_b = if nav == "beranda" { " active" } else { "" },
            n_c = if nav == "cari" { " active" } else { "" },
            n_p = if nav == "perpustakaan" { " active" } else { "" },
            n_a = if nav == "antrean" { " active" } else { "" },
            n_l = if nav == "lirik" { " active" } else { "" },
            lbl_home = tr(en, "Beranda", "Home"),
            lbl_search = tr(en, "Cari", "Search"),
            lbl_lib = tr(en, "Perpustakaan", "Library"),
            lbl_queue = tr(en, "Antrean", "Queue"),
            lbl_lyrics = tr(en, "Lirik", "Lyrics"),
        )
    } else {
        String::new()
    };

    let err_toast = match &m.state {
        PlaybackState::Error(e) => {
            format!(
                r#"<div class="status-err" id="musicToast">{}</div>"#,
                esc(e)
            )
        }
        _ => m
            .status_toast
            .as_ref()
            .map(|t| format!(r#"<div class="status-ok" id="musicToast">{}</div>"#, esc(t)))
            .unwrap_or_default(),
    };

    let imp_status = m
        .import_msg
        .as_ref()
        .map(|s| {
            format!(
                r#"<div class="sub" style="color:var(--accent)">{}</div>"#,
                esc(s)
            )
        })
        .unwrap_or_default();

    let repeat_lbl = match m.repeat {
        RepeatMode::Off | RepeatMode::All => SVG_REPEAT,
        RepeatMode::One => SVG_REPEAT_ONE,
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="{lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<style>
:root {{
  --page: {page}; --bar: {bar}; --field: {field}; --hover: {hover};
  --text: {text}; --dim: {dim}; --accent: {accent}; --on-accent: {on_accent};
  --grad-a: {ga}; --grad-b: {gb}; --amb: {amb_hex};
  --border: {border}; --scroll-thumb: {scroll_thumb};
  --r: {rad}px; --r-sm: {rad_sm}px; --bw: {bw}px; --font-ui: {font_ui};
}}
* {{ box-sizing:border-box; margin:0; padding:0; }}
html,body {{ height:100%; width:100%; background:var(--page); color:var(--text); font-family:var(--font-ui); font-size:12.5px; overflow:hidden; }}
button {{ font-family:inherit; color:inherit; background:transparent; border:none; cursor:pointer; }}
input {{ font-family:inherit; color:inherit; outline:none; }}
::-webkit-scrollbar {{ width:5px; height:5px; }}
::-webkit-scrollbar-thumb {{ background:var(--scroll-thumb); border-radius:99px; }}
.shell {{ display:flex; flex-direction:column; height:100%; width:100%; overflow:hidden; background:radial-gradient(ellipse 75% 32% at 50% 0%, {amb_hex}1d, transparent 70%), var(--page); }}
.hdr {{ display:flex; align-items:center; justify-content:space-between; gap:6px; padding:10px 14px; border-bottom:1px solid var(--border); background:var(--bar); flex-shrink:0; }}
.hdr.compact {{ padding:6px 8px; gap:4px; }}
.brand {{ display:flex; align-items:center; gap:8px; font-weight:700; font-size:14px; }}
.badge-dot {{ width:8px; height:8px; border-radius:50%; background:linear-gradient(135deg,var(--grad-a),var(--grad-b)); }}
.hdr-act {{ display:flex; align-items:center; gap:3px; flex-shrink:0; }}
.pill-btn {{ height:26px; padding:0 10px; border-radius:8px; background:var(--field); border:1px solid var(--border); font-size:11.5px; font-weight:600; transition:background .14s; white-space:nowrap; }}
.pill-btn.icon-only {{ width:24px; height:24px; padding:0; display:grid; place-items:center; font-size:12px; border-radius:7px; }}
.pill-btn:hover {{ background:var(--hover); }}
.pill-btn.primary {{ background:var(--accent); border-color:transparent; color:var(--on-accent); }}
.body {{ flex:1; display:flex; flex-direction:{body_dir}; min-height:0; min-width:0; overflow:hidden; }}
.nav-inline {{ display:flex; align-items:center; gap:1px; overflow-x:auto; min-width:0; flex:1; }}
.nav-inline::-webkit-scrollbar {{ display:none; }}
.nav-side {{ display:flex; flex-direction:column; gap:3px; padding:12px 10px; width:196px; flex-shrink:0; border-right:1px solid var(--border); overflow-y:auto; }}
.nav-sep {{ font-size:10px; text-transform:uppercase; letter-spacing:.06em; color:var(--dim); padding:10px 10px 3px; font-weight:700; }}
.nitem {{ padding:4px 6px; border-radius:7px; font-size:11px; font-weight:500; color:var(--dim); white-space:nowrap; text-align:left; transition:background .12s,color .12s; }}
.nav-side .nitem {{ padding:6px 10px; font-size:12px; }}
.nitem:hover {{ background:var(--hover); color:var(--text); }}
.nitem.active {{ background:var(--field); color:var(--text); box-shadow:inset 0 0 0 1px var(--border); }}
.content {{ flex:1; overflow-y:auto; overflow-x:hidden; padding:{pad}; display:flex; flex-direction:column; gap:12px; min-width:0; }}
.sec-head {{ display:flex; align-items:center; justify-content:space-between; gap:8px; font-weight:700; font-size:12.5px; min-width:0; flex-shrink:0; }}
.sec-title {{ font-weight:700; font-size:13px; }}
.sub {{ font-size:11px; color:var(--dim); font-weight:400; }}
.sub.link {{ color:var(--accent); font-weight:600; flex-shrink:0; }}
.chips-row {{ display:flex; gap:5px; overflow-x:auto; padding-bottom:2px; flex-shrink:0; }}
.chips-row::-webkit-scrollbar {{ display:none; }}
.hero {{ display:flex; align-items:center; gap:12px; padding:{hero_pad}; border-radius:13px; border:1px solid var(--border); background:var(--field); min-width:0; flex-shrink:0; }}
.hero.compact {{ padding:12px 14px; }}
.hero-meta {{ min-width:0; flex:1; }}
.hero-badge {{ font-size:9.5px; font-weight:700; color:var(--accent); text-transform:uppercase; letter-spacing:.04em; }}
.hero-title {{ font-size:{hero_fs}; font-weight:700; margin-top:2px; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }}
.hero-artist {{ font-size:11.5px; color:var(--dim); margin-top:2px; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }}
.hero-btns {{ display:flex; gap:6px; margin-top:8px; flex-wrap:wrap; }}
.search-wrap {{ position:relative; min-width:0; flex-shrink:0; }}
.search-box {{ display:flex; gap:6px; background:var(--field); border:1px solid var(--border); border-radius:10px; padding:4px 5px 4px 10px; min-width:0; }}
.search-box input {{ flex:1; min-width:0; background:transparent; border:none; font-size:12px; }}
.sug-box {{ display:none; flex-direction:column; margin-top:4px; background:var(--bar); border:1px solid rgba(255,255,255,0.12); border-radius:10px; overflow:hidden; box-shadow:0 10px 24px rgba(0,0,0,0.4); flex-shrink:0; }}
.sug-box.open {{ display:flex; }}
.sug-item {{ display:flex; align-items:center; gap:8px; width:100%; text-align:left; padding:7px 10px; font-size:12px; color:var(--text); border-bottom:1px solid rgba(255,255,255,0.05); min-width:0; }}
.sug-item:last-child {{ border-bottom:none; }}
.sug-item:hover {{ background:var(--hover); }}
.sug-ico {{ color:var(--dim); font-size:11px; flex-shrink:0; }}
.sug-txt {{ flex:1; min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }}
.picks {{ display:grid; grid-template-columns:{grid_cols}; gap:{grid_gap}; min-width:0; }}
.list {{ display:flex; flex-direction:column; gap:3px; min-width:0; }}
.trow {{ display:flex; align-items:center; gap:9px; padding:6px 6px; border-radius:9px; border:1px solid transparent; cursor:pointer; transition:background .12s; min-width:0; width:100%; overflow:hidden; flex-shrink:0; }}
.trow:hover {{ background:var(--hover); }}
.trow.playing {{ background:var(--field); border-color:{amb_hex}4a; }}
.tcard {{ display:flex; flex-direction:column; gap:8px; padding:10px; border-radius:12px; background:var(--field); border:1px solid var(--border); cursor:pointer; transition:background .14s,border-color .14s; min-width:0; overflow:hidden; }}
.tcard:hover {{ background:var(--hover); }}
.tcard.playing {{ border-color:{amb_hex}66; }}
.tcard-art {{ position:relative; width:100%; aspect-ratio:1/1; border-radius:9px; overflow:hidden; }}
.tcard-meta {{ min-width:0; }}
.tcard-foot {{ display:flex; align-items:center; justify-content:space-between; }}
.tcover {{ position:relative; flex-shrink:0; }}
.play-ov {{ position:absolute; inset:0; background:rgba(0,0,0,0.48); border-radius:8px; display:grid; place-items:center; font-size:12px; color:#fff; opacity:0; transition:opacity .14s; }}
.play-ov.round {{ font-size:18px; }}
.trow:hover .play-ov, .tcard:hover .play-ov {{ opacity:1; }}
.tinfo {{ flex:1; min-width:0; overflow:hidden; }}
.ttitle {{ font-size:12px; font-weight:600; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }}
.trow.playing .ttitle, .tcard.playing .ttitle {{ color:var(--accent); }}
.tartist {{ font-size:11px; color:var(--dim); white-space:nowrap; overflow:hidden; text-overflow:ellipsis; margin-top:1px; }}
.tdur {{ font-size:10.5px; color:var(--dim); font-variant-numeric:tabular-nums; flex-shrink:0; }}
.tacts {{ display:flex; align-items:center; gap:2px; flex-shrink:0; }}
.ibtn {{ width:23px; height:23px; border-radius:6px; color:var(--dim); display:grid; place-items:center; font-size:12px; flex-shrink:0; }}
.ibtn:hover {{ background:rgba(255,255,255,0.1); color:var(--text); }}
.ibtn.active {{ color:var(--accent); }}
.src-tag {{ display:inline-block; font-size:9px; padding:1px 5px; border-radius:99px; font-weight:600; vertical-align:middle; margin-left:4px; }}
.src-tag.sp {{ background:rgba(74,222,128,0.16); color:#4ade80; }}
.src-tag.ytm {{ background:rgba(248,113,113,0.16); color:#f87171; }}
.src-tag.loc {{ background:rgba(255,255,255,0.09); color:var(--dim); }}
.pl-grid {{ display:grid; grid-template-columns:{pl_cols}; gap:8px; min-width:0; }}
.pl-card {{ display:flex; align-items:center; gap:10px; padding:8px; border-radius:10px; background:var(--field); border:1px solid var(--border); cursor:pointer; min-width:0; overflow:hidden; flex-shrink:0; }}
.pl-card:hover {{ background:var(--hover); }}
.pl-art {{ width:38px; height:38px; border-radius:8px; background:linear-gradient(135deg,var(--grad-a),var(--grad-b)); display:grid; place-items:center; font-weight:800; color:#fff; flex-shrink:0; font-size:12px; }}
.pl-meta {{ flex:1; min-width:0; }}
.pl-name {{ font-weight:600; font-size:12px; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }}
.pl-sub {{ font-size:10.5px; color:var(--dim); margin-top:2px; }}
.lyrics-hero {{ border-radius:13px; border:1px solid var(--border); padding:14px; }}
.lyrics-list {{ display:flex; flex-direction:column; gap:10px; margin-top:10px; }}
.lyric {{ font-size:{lyric_fs}; font-weight:600; color:var(--dim); opacity:.52; cursor:pointer; transition:opacity .15s,color .15s; }}
.lyric.active {{ color:var(--text); opacity:1; }}
.tools-row {{ display:flex; gap:4px; flex-wrap:wrap; align-items:center; padding:6px 10px 2px; border-top:1px solid var(--border); background:var(--page); flex-shrink:0; }}
.chip {{ padding:3px 9px; border-radius:99px; background:var(--field); border:1px solid var(--border); font-size:10.5px; color:var(--dim); white-space:nowrap; }}
.chip:hover {{ background:var(--hover); color:var(--text); }}
.chip.active {{ background:linear-gradient(135deg,var(--grad-a),var(--grad-b)); border-color:rgba(255,255,255,0.16); color:#fff; }}
.empty {{ color:var(--dim); font-size:12px; padding:16px 8px; text-align:center; line-height:1.5; }}
.empty.err {{ color:#f87171; }}
.status-err {{ padding:5px 12px; font-size:11px; background:rgba(239,68,68,0.16); color:#fca5a5; border-top:1px solid var(--border); }}
.status-ok {{ padding:5px 12px; font-size:11px; background:rgba(255,255,255,0.06); color:var(--accent); border-top:1px solid var(--border); }}
.pbar {{ background:var(--bar); border:1px solid rgba(255,255,255,0.11); border-radius:14px; margin:4px 8px 10px; padding:9px 11px; box-shadow:0 8px 24px rgba(0,0,0,0.42); display:flex; flex-direction:column; gap:5px; flex-shrink:0; }}
.pb-top {{ display:flex; align-items:center; justify-content:space-between; gap:8px; min-width:0; }}
.pb-meta {{ flex:1; min-width:0; overflow:hidden; }}
.pb-title {{ font-size:12px; font-weight:600; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }}
.pb-artist {{ font-size:10.5px; color:var(--dim); white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }}
.pb-ctrl {{ display:flex; align-items:center; gap:2px; flex-shrink:0; }}
.ctrl-sep {{ width:1px; height:16px; background:rgba(255,255,255,0.12); margin:0 3px; flex-shrink:0; }}
.play-main {{ width:28px; height:28px; border-radius:50%; background:linear-gradient(135deg,var(--grad-a),var(--grad-b)); border:1px solid rgba(255,255,255,0.18); color:#fff; font-size:11px; display:grid; place-items:center; }}
.pb-seek {{ display:flex; align-items:center; gap:6px; font-size:10.5px; color:var(--dim); font-variant-numeric:tabular-nums; }}
.vol-wrap {{ display:flex; align-items:center; gap:4px; color:var(--dim); flex-shrink:0; }}
.pb-vol {{ width:50px; accent-color:var(--accent); cursor:pointer; flex-shrink:0; }}
.seek-hit {{ flex:1; padding:7px 0; cursor:pointer; min-width:40px; display:flex; align-items:center; }}
.seek {{ width:100%; height:4px; border-radius:99px; background:rgba(255,255,255,0.16); position:relative; }}
.seek-fill {{ height:100%; border-radius:99px; background:var(--accent); }}
.modal {{ position:fixed; inset:0; background:rgba(0,0,0,0.65); display:none; align-items:center; justify-content:center; padding:14px; z-index:99; }}
.modal.open {{ display:flex; }}
.mcard {{ width:100%; max-width:390px; background:var(--bar); border:1px solid rgba(255,255,255,0.14); border-radius:14px; padding:16px; display:flex; flex-direction:column; gap:10px; }}
</style></head>
<body>
<div class="shell">
  {top_header}
  <div class="body">
    {sidebar_nav}
    <main class="content">
      {content_html}
    </main>
  </div>
  <div class="tools-row">
    <span class="sub" style="margin-right:2px">EQ</span>
    {eq_btns}
    <button class="chip{sleep_act}" onclick="cycleSleep()">{sleep_label}</button>
    <button class="chip{rad_act}" onclick="post('music:radio:{rad_next}')">Radio</button>
    <button class="chip{sp_act}" onclick="post('music:smartpause:{sp_next}')">Auto-Pause</button>
  </div>
  {err_toast}
  <footer class="pbar">
    <div class="pb-top">
      <div class="pb-meta">
        <div class="pb-title">{pb_title}</div>
        <div class="pb-artist">{pb_artist}</div>
      </div>
      <div class="pb-ctrl">
        <button class="ibtn{shuf_act}" onclick="post('music:shuffle')" title="{ttl_shuf}">{svg_shuffle}</button>
        <button class="ibtn" onclick="post('music:prev')" title="{ttl_prev}">{svg_prev}</button>
        <button class="play-main" id="playBtn" onclick="post('music:toggle')" title="Play/Pause">{play_glyph}</button>
        <button class="ibtn" onclick="post('music:next')" title="{ttl_next}">{svg_next}</button>
        <button class="ibtn{rep_act}" onclick="post('music:repeat')" title="{ttl_rep}">{repeat_lbl}</button>
        <span class="ctrl-sep"></span>
        <button class="ibtn" onclick="post('music:stop')" title="{ttl_stop}">{svg_stop}</button>
      </div>
    </div>
    <div class="pb-seek">
      <span id="curT">{cur_time_str}</span>
      <div class="seek-hit" onclick="seekClick(this,event)"><div class="seek"><div class="seek-fill" id="seekF" style="width:{pct:.1}%"></div></div></div>
      <span id="durT">{dur_time_str}</span>
      <div class="vol-wrap">{svg_vol}<input class="pb-vol" type="range" min="0" max="100" value="{vol}" title="Volume" oninput="post('music:vol:'+this.value)"></div>
    </div>
  </footer>
</div>

<div class="modal" id="impModal" onclick="if(event.target===this)closeImp()">
  <div class="mcard">
    <div class="sec-head"><span>{lbl_imp_title}</span><button class="ibtn" onclick="closeImp()">✕</button></div>
    <div class="sub">{lbl_imp_desc}</div>
    <div class="search-box">
      <input id="impUrl" type="text" placeholder="https://open.spotify.com/playlist/...">
    </div>
    {imp_status}
    <div style="display:flex;justify-content:flex-end;gap:6px;">
      <button class="pill-btn" onclick="closeImp()">{lbl_close}</button>
      <button class="pill-btn primary" onclick="submitImp()">{lbl_import}</button>
    </div>
  </div>
</div>

<script>
const post = (m) => {{ try {{ window.chrome.webview.postMessage(m); }} catch (_) {{}} }};
let curDur = {cur_dur};
function openImp() {{ document.getElementById('impModal').classList.add('open'); }}
function closeImp() {{ document.getElementById('impModal').classList.remove('open'); }}
function submitImp() {{
  const u = document.getElementById('impUrl').value.trim();
  if (!u) return;
  post('music:import:' + u);
  closeImp();
}}
function seekClick(el, e) {{
  if (curDur <= 0) return;
  const r = el.getBoundingClientRect();
  const ratio = Math.max(0, Math.min(1, (e.clientX - r.left) / r.width));
  post('music:seek:' + Math.floor(ratio * curDur));
}}
function cycleSleep() {{
  const opts = ['off', '15', '30', '60', 'end'];
  const cur = '{sleep_code}';
  const next = opts[(opts.indexOf(cur) + 1) % opts.length];
  post('music:sleep:' + next);
}}
let sugTimer = null;
function hideSug() {{
  const box = document.getElementById('sugBox');
  if (box) {{ box.classList.remove('open'); box.innerHTML = ''; }}
}}
function onSearchInput(val) {{
  clearTimeout(sugTimer);
  const q = (val || '').trim();
  if (q.length < 2) {{ hideSug(); post('music:suggest:'); return; }}
  sugTimer = setTimeout(() => post('music:suggest:' + q), 200);
}}
document.addEventListener('click', (e) => {{
  const wrap = document.querySelector('.search-wrap');
  if (wrap && !wrap.contains(e.target)) hideSug();
}});
window.__lmUiSuggest = (items) => {{
  const box = document.getElementById('sugBox');
  const inp = document.getElementById('sq');
  if (!box) return;
  if (inp && (inp.value || '').trim().length < 2) {{ hideSug(); return; }}
  if (!items || !items.length) {{ hideSug(); return; }}
  box.innerHTML = '';
  items.slice(0, 6).forEach((txt) => {{
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'sug-item';
    const ico = document.createElement('span');
    ico.className = 'sug-ico';
    ico.textContent = '⌕';
    const span = document.createElement('span');
    span.className = 'sug-txt';
    span.textContent = txt;
    btn.appendChild(ico);
    btn.appendChild(span);
    btn.onclick = () => {{
      if (inp) inp.value = txt;
      clearTimeout(sugTimer);
      hideSug();
      post('music:search:' + txt);
    }};
    box.appendChild(btn);
  }});
  box.classList.add('open');
}};
window.__lmUiState = (st) => {{
  const pb = document.getElementById('playBtn');
  if (pb) pb.innerHTML = st === 'loading' ? '…' : (st === 'playing' ? '{svg_pause_js}' : '{svg_play_js}');
  const hb = document.getElementById('heroPlayBtn');
  if (hb) hb.textContent = st === 'playing' ? 'Pause' : '{lbl_resume}';
  if (st === 'playing') {{
    const toast = document.getElementById('musicToast');
    if (toast && toast.classList.contains('status-ok')) toast.style.display = 'none';
  }}
}};
window.__lmUiTick = (pos, dur) => {{
  const fmt = (s) => Math.floor(s/60) + ':' + String(Math.floor(s%60)).padStart(2,'0');
  if (dur > 0) curDur = dur;
  const ct = document.getElementById('curT');
  const dt = document.getElementById('durT');
  const sf = document.getElementById('seekF');
  if (ct) ct.textContent = fmt(pos);
  if (dt && curDur > 0) dt.textContent = fmt(curDur);
  if (sf && curDur > 0) sf.style.width = Math.min(100, (pos/curDur)*100) + '%';
  const lines = document.querySelectorAll('#lyricsList .lyric');
  let active = -1;
  lines.forEach((el, i) => {{ if (pos >= Number(el.dataset.t || 0)) active = i; }});
  lines.forEach((el, i) => el.classList.toggle('active', i === active));
}};
</script></body></html>"#,
        page = hex(c.page),
        bar = hex(c.bar),
        field = hex(c.field),
        hover = hex(c.hover),
        text = hex(c.text),
        dim = hex(c.dim),
        accent = hex(c.accent),
        ga = hex(c.grad_a),
        gb = hex(c.grad_b),
        body_dir = if full { "row" } else { "column" },
        pad = if full { "20px 26px" } else { "10px 10px" },
        hero_pad = if full { "18px 20px" } else { "11px 12px" },
        hero_fs = if full { "18px" } else { "13.5px" },
        grid_cols = if full {
            "repeat(auto-fill,minmax(170px,1fr))"
        } else {
            "1fr"
        },
        grid_gap = if full { "12px" } else { "2px" },
        pl_cols = if full {
            "repeat(auto-fill,minmax(220px,1fr))"
        } else {
            "1fr"
        },
        lyric_fs = if full { "19px" } else { "14px" },
        sleep_act = if m.sleep_timer_end.is_some() || m.sleep_at_end_of_track {
            " active"
        } else {
            ""
        },
        rad_act = if m.auto_radio { " active" } else { "" },
        rad_next = if m.auto_radio { "off" } else { "on" },
        sp_act = if m.smart_auto_pause { " active" } else { "" },
        sp_next = if m.smart_auto_pause { "off" } else { "on" },
        pb_title = esc(cur_title),
        pb_artist = esc(cur_artist),
        shuf_act = if m.shuffle { " active" } else { "" },
        play_glyph = if is_loading {
            "…"
        } else if is_playing {
            SVG_PAUSE
        } else {
            SVG_PLAY
        },
        svg_shuffle = SVG_SHUFFLE,
        svg_prev = SVG_PREV,
        svg_next = SVG_NEXT,
        svg_stop = SVG_STOP,
        svg_vol = SVG_VOL,
        svg_play_js = SVG_PLAY.replace('\'', "\\'"),
        svg_pause_js = SVG_PAUSE.replace('\'', "\\'"),
        rep_act = if m.repeat != RepeatMode::Off {
            " active"
        } else {
            ""
        },
        cur_time_str = fmt_time(m.position_sec),
        dur_time_str = fmt_time(cur_dur),
        vol = m.volume,
        sleep_code = m.sleep_preset,
        lang = if en { "en" } else { "id" },
        lbl_import = tr(en, "Impor", "Import"),
        ttl_shuf = tr(en, "Acak", "Shuffle"),
        ttl_prev = tr(en, "Sebelumnya", "Previous"),
        ttl_next = tr(en, "Berikutnya", "Next"),
        ttl_rep = tr(en, "Ulangi", "Repeat"),
        ttl_stop = tr(en, "Stop & Bebaskan RAM", "Stop & Free RAM"),
        lbl_imp_title = tr(
            en,
            "Impor Playlist (Spotify / YTM)",
            "Import Playlist (Spotify / YTM)"
        ),
        lbl_imp_desc = tr(
            en,
            "Tempel URL playlist publik Spotify atau YouTube Music. Metadata Spotify akan dicocokkan otomatis ke katalog YTM.",
            "Paste a public Spotify or YouTube Music playlist URL. Spotify metadata will be matched to YTM automatically."
        ),
        lbl_close = tr(en, "Tutup", "Close"),
        lbl_resume = tr(en, "Lanjutkan", "Resume"),
        rad = st.r(st.radius),
        rad_sm = st.r(st.radius_sm),
        bw = st.border_w,
        font_ui = st.font_css,
        on_accent = hex(c.on_accent),
        border = hex(c.border_subtle),
        scroll_thumb = if c.is_light {
            "rgba(22,30,43,0.22)"
        } else {
            "rgba(255,255,255,0.14)"
        },
    )
}

/// Render popup **Dynamic Island v2 Expanded** saat pengguna mengklik pil musik.
pub fn render_island_popover_html(app: &App) -> String {
    let en = app.language.is_en();
    let c = theme::colors(app.theme);
    let st = theme::style(app.theme);
    let m = &app.music;
    let ambient = m.current.as_ref().map(|t| t.accent_rgb).unwrap_or(c.accent);
    let amb_hex = hex(ambient);
    let is_playing = m.state == PlaybackState::Playing;
    let is_loading = m.state == PlaybackState::Loading;
    let cur_dur = m.current.as_ref().map(|t| t.duration_sec).unwrap_or(0);
    let cur_id = m.current.as_ref().map(|t| t.id.as_str()).unwrap_or("");
    let liked = !cur_id.is_empty() && m.is_liked(cur_id);
    let pct = if cur_dur > 0 {
        ((m.position_sec as f64 / cur_dur as f64) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let cover = m
        .current
        .as_ref()
        .map(|t| cover_html(t, "48px", "10px"))
        .unwrap_or_else(|| {
            r#"<div style="width:48px;height:48px;border-radius:10px;background:var(--field);display:grid;place-items:center;">♪</div>"#
                .into()
        });
    let title = m
        .current
        .as_ref()
        .map(|t| t.title.as_str())
        .unwrap_or("Launara Music");
    let artist = m
        .current
        .as_ref()
        .map(|t| t.artist.as_str())
        .unwrap_or_else(|| {
            tr(
                en,
                "Siap memutar lagu bebas iklan",
                "Ready to play ad-free music",
            )
        });

    format!(
        r#"<!DOCTYPE html>
<html lang="{lang}"><head><meta charset="utf-8">
<style>
:root {{ --bar:{bar}; --field:{field}; --text:{text}; --dim:{dim}; --accent:{accent}; --ga:{ga}; --gb:{gb}; --r:{rad}px; --bw:{bw}px; --font-ui:{font_ui}; }}
* {{ box-sizing:border-box; margin:0; padding:0; }}
html,body {{ height:100%; background:var(--bar); color:var(--text); font-family:var(--font-ui); font-size:12px; overflow:hidden; }}
.card {{ height:100%; padding:12px 14px; display:flex; flex-direction:column; justify-content:space-between; border:var(--bw) solid {amb_hex}66; border-radius:var(--r); background:radial-gradient(ellipse at top left,{amb_hex}2b,transparent 65%), var(--bar); box-shadow:{shadow_card}; }}
.top {{ display:flex; align-items:center; gap:10px; min-width:0; }}
.meta {{ flex:1; min-width:0; overflow:hidden; }}
.title {{ font-weight:700; font-size:13px; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }}
.artist {{ color:var(--dim); font-size:11px; margin-top:2px; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }}
.tag {{ font-size:9.5px; padding:2px 6px; border-radius:99px; background:rgba(255,255,255,0.08); color:var(--accent); font-weight:600; flex-shrink:0; }}
.seek-row {{ display:flex; align-items:center; gap:7px; font-size:10px; color:var(--dim); font-variant-numeric:tabular-nums; }}
.seek {{ flex:1; height:4px; border-radius:99px; background:rgba(255,255,255,0.16); cursor:pointer; }}
.seek-fill {{ height:100%; border-radius:99px; background:linear-gradient(90deg,var(--ga),var(--gb)); width:{pct:.1}%; }}
.acts {{ display:flex; align-items:center; justify-content:space-between; gap:5px; }}
.grp {{ display:flex; align-items:center; gap:3px; }}
button {{ background:transparent; border:none; color:var(--dim); cursor:pointer; border-radius:7px; width:25px; height:25px; display:grid; place-items:center; font-size:12px; }}
button:hover {{ background:rgba(255,255,255,0.1); color:var(--text); }}
button.active {{ color:var(--accent); }}
.play {{ width:28px; height:28px; border-radius:50%; background:linear-gradient(135deg,var(--ga),var(--gb)); color:#fff; }}
.vol {{ width:64px; accent-color:var(--accent); cursor:pointer; }}
.lnk {{ width:auto; padding:0 8px; font-size:10.5px; font-weight:600; background:var(--field); }}
</style></head>
<body>
<div class="card">
  <div class="top">
    {cover}
    <div class="meta">
      <div class="title">{}</div>
      <div class="artist">{}</div>
    </div>
    <span class="tag">{}</span>
  </div>
  <div class="seek-row">
    <span id="ct">{}</span>
    <div class="seek" onclick="seek(this,event)"><div class="seek-fill" id="sf"></div></div>
    <span id="dt">{}</span>
  </div>
  <div class="acts">
    <div class="grp">
      <button class="{like_act}" onclick="post('music:like:{cur_id_js}')" title="{ttl_like}">{like_glyph}</button>
      <button onclick="post('music:prev')" title="{ttl_prev}">{svg_prev}</button>
      <button class="play" id="playBtn" onclick="post('music:toggle')" title="Play/Pause">{play_glyph}</button>
      <button onclick="post('music:next')" title="{ttl_next}">{svg_next}</button>
      <button onclick="post('music:stop')" title="{ttl_stop}">{svg_stop}</button>
    </div>
    <div style="display:flex;align-items:center;gap:4px;color:var(--dim)">{svg_vol}<input class="vol" type="range" min="0" max="100" value="{vol}" oninput="post('music:vol:'+this.value)"></div>
    <div class="grp">
      <button class="lnk" onclick="post('music:view:panel')" title="{ttl_panel}">Panel</button>
      <button class="lnk" onclick="post('music:view:full')" title="{ttl_full}">{lbl_full}</button>
    </div>
  </div>
</div>
<script>
const post = (m) => {{ try {{ window.chrome.webview.postMessage(m); }} catch (_) {{}} }};
let dur = {cur_dur};
function seek(el,e) {{
  if (dur <= 0) return;
  const r = el.getBoundingClientRect();
  post('music:seek:' + Math.floor(Math.max(0, Math.min(1, (e.clientX - r.left)/r.width)) * dur));
}}
window.__lmUiState = (st) => {{
  const pb = document.getElementById('playBtn');
  if (pb) pb.textContent = st === 'loading' ? '…' : (st === 'playing' ? '⏸' : '▶');
}};
window.__lmUiTick = (pos, d) => {{
  const fmt = (s) => Math.floor(s/60)+':'+String(Math.floor(s%60)).padStart(2,'0');
  if (d > 0) dur = d;
  const ct = document.getElementById('ct');
  const dt = document.getElementById('dt');
  const sf = document.getElementById('sf');
  if (ct) ct.textContent = fmt(pos);
  if (dt && dur > 0) dt.textContent = fmt(dur);
  if (sf && dur > 0) sf.style.width = Math.min(100,(pos/dur)*100)+'%';
}};
</script></body></html>"#,
        esc(title),
        esc(artist),
        m.eq_preset.label(),
        fmt_time(m.position_sec),
        fmt_time(cur_dur),
        like_act = if liked { "active" } else { "" },
        cur_id_js = esc_js(cur_id),
        like_glyph = if liked { "♥" } else { "♡" },
        play_glyph = if is_loading {
            "…"
        } else if is_playing {
            SVG_PAUSE
        } else {
            SVG_PLAY
        },
        svg_prev = SVG_PREV,
        svg_next = SVG_NEXT,
        svg_stop = SVG_STOP,
        svg_vol = SVG_VOL,
        vol = m.volume,
        lang = if en { "en" } else { "id" },
        bar = hex(c.bar),
        field = hex(c.field),
        text = hex(c.text),
        dim = hex(c.dim),
        accent = hex(c.accent),
        ga = hex(c.grad_a),
        gb = hex(c.grad_b),
        ttl_like = tr(en, "Sukai", "Like"),
        ttl_prev = tr(en, "Sebelumnya", "Previous"),
        ttl_next = tr(en, "Berikutnya", "Next"),
        ttl_stop = tr(en, "Stop & Bebaskan RAM", "Stop & Free RAM"),
        ttl_panel = tr(en, "Buka Side Panel", "Open Side Panel"),
        ttl_full = tr(en, "Buka Tab Penuh", "Open Full Tab"),
        lbl_full = tr(en, "Penuh", "Full"),
        rad = st.r(12.0),
        bw = st.border_w,
        font_ui = st.font_css,
        shadow_card = st.css_shadow(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_js_prevents_entity_and_quote_breakout() {
        let payload = "A&apos;);alert(\"x\")//<script>\\'";
        let safe = esc_js(payload);
        assert!(safe.contains("&amp;apos;"));
        assert!(safe.contains("&quot;"));
        assert!(safe.contains("&lt;script&gt;"));
        assert!(safe.contains("\\\\\\'"));
    }
}
