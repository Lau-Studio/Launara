//! Renderer HTML/CSS modern gaya Linear untuk panel samping Launara.
//! Sinkron penuh dengan palet aktif `theme::colors(app.theme)` dan
//! mengirim aksi pengguna ke Rust lewat `window.chrome.webview.postMessage`.

use crate::app::{App, PanelTab};
use crate::bukti::{self, ClaimStatus};
use crate::hemat::{self, TabState};
use crate::settings;
use crate::theme;

fn hex(c: u32) -> String {
    format!("#{:06x}", c & 0x00ff_ffff)
}

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Escape string untuk nilai literal JS bertanda kutip tunggal di dalam atribut HTML
/// `onclick="send('...')"`, mencegah JS/XSS breakout dari karakter `'` atau `\`.
fn esc_js_attr(s: &str) -> String {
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

fn time_ago(ts: u64, now: u64, en: bool) -> String {
    let diff = now.saturating_sub(ts);
    if diff < 60 {
        if en {
            "just now".into()
        } else {
            "baru saja".into()
        }
    } else if diff < 3600 {
        let m = diff / 60;
        if en {
            format!("{m}m ago")
        } else {
            format!("{m} mnt lalu")
        }
    } else if diff < 86400 {
        let h = diff / 3600;
        if en {
            format!("{h}h ago")
        } else {
            format!("{h} jam lalu")
        }
    } else {
        let d = diff / 86400;
        if en {
            format!("{d}d ago")
        } else {
            format!("{d} hr lalu")
        }
    }
}

pub fn render_html(app: &App) -> String {
    if app.panel_tab == PanelTab::Musik {
        return crate::music::ui_html::render_music_html(app, false);
    }
    let c = app.active_colors();
    let st = theme::style(app.theme);
    let en = app.language.is_en();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let body = match app.panel_tab {
        PanelTab::Kapsul | PanelTab::Klaim => render_catatan(app, now, en),
        PanelTab::Jejak => render_jejak(app, now, en),
        PanelTab::Pantau => render_pantau(app, now, en),
        PanelTab::Prompt => render_prompt(app, en),
        PanelTab::Izin => render_izin(app, en),
        PanelTab::Hemat => render_hemat(app, en),
        PanelTab::Unduhan => render_unduhan(app, en),
        PanelTab::Byok => render_byok(app, en),
        PanelTab::Ekstensi => render_ekstensi(app, en),
        PanelTab::Musik | PanelTab::Ai => String::new(),
    };

    format!(
        r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>
:root {{
  --bar: {bar};
  --page: {page};
  --field: {field};
  --hover: {hover};
  --text: {text};
  --dim: {dim};
  --accent: {accent};
  --on-accent: {on_accent};
  --deep: {deep};
  --grad-a: {grad_a};
  --grad-b: {grad_b};
  --border: {border};
  --border-strong: {border_strong};
  --r: {rad}px;
  --r-sm: {rad_sm}px;
  --bw: {bw}px;
  --font-ui: {font_ui};
  --shadow-card: {shadow_card};
  --clip-card: {clip_card};
  --scroll-thumb: {scroll_thumb};
  --scroll-thumb-hover: {scroll_thumb_hover};
  --green: #22c55e;
  --amber: #f59e0b;
  --red: #ef4444;
}}
* {{ box-sizing: border-box; margin: 0; padding: 0; }}
html, body {{
  background: var(--page);
  color: var(--text);
  font-family: var(--font-ui);
  font-size: 13px;
  line-height: 1.45;
  -webkit-font-smoothing: antialiased;
  overflow-x: hidden;
  user-select: none;
}}
::-webkit-scrollbar {{ width: 6px; }}
::-webkit-scrollbar-track {{ background: transparent; }}
::-webkit-scrollbar-thumb {{ background: var(--scroll-thumb); border-radius: 99px; }}
::-webkit-scrollbar-thumb:hover {{ background: var(--scroll-thumb-hover); }}

.wrap {{ padding: 12px 14px 28px; display: flex; flex-direction: column; gap: 12px; }}

/* Segmented switcher (Catatan: Kapsul | Klaim) */
.seg {{
  display: grid; grid-template-columns: 1fr 1fr; gap: 4px;
  background: var(--bar); border: var(--bw) solid var(--border);
  border-radius: var(--r); padding: 3px;
}}
.seg button {{
  border: 0; background: transparent; color: var(--dim);
  font: inherit; font-size: 12.5px; font-weight: 600;
  padding: 6px 8px; border-radius: var(--r-sm); cursor: pointer;
  transition: background .15s, color .15s;
}}
.seg button:hover {{ color: var(--text); }}
.seg button.active {{
  background: var(--field); color: var(--text);
  box-shadow: 0 1px 2px rgba(0,0,0,0.35);
}}

/* Primary CTA button */
.btn-primary {{
  width: 100%; border: 1px solid rgba(255,255,255,0.14);
  background: linear-gradient(135deg, var(--deep), var(--grad-a));
  color: #fff; font: inherit; font-size: 12.5px; font-weight: 600;
  padding: 9px 12px; border-radius: 9px; cursor: pointer;
  display: flex; align-items: center; justify-content: center; gap: 7px;
  transition: filter .15s, transform .1s;
}}
.btn-primary:hover {{ filter: brightness(1.12); }}
.btn-primary:active {{ transform: scale(0.99); }}

.btn-row {{ display: flex; gap: 6px; }}
.btn-sec {{
  flex: 1; border: 1px solid var(--border-strong);
  background: var(--field); color: var(--text);
  font: inherit; font-size: 12px; font-weight: 500;
  padding: 7px 10px; border-radius: 8px; cursor: pointer;
  transition: background .15s;
}}
.btn-sec:hover {{ background: var(--hover); }}

/* Inputs */
.input-row {{ display: flex; gap: 6px; }}
input[type="text"], textarea {{
  width: 100%; background: var(--bar); color: var(--text);
  border: 1px solid var(--border-strong); border-radius: 8px;
  padding: 7px 10px; font: inherit; font-size: 12.5px; outline: none;
  transition: border-color .15s;
}}
input[type="text"]:focus, textarea:focus {{ border-color: var(--accent); }}
input::placeholder, textarea::placeholder {{ color: var(--dim); opacity: .75; }}
textarea {{ resize: vertical; min-height: 70px; }}

/* Section headers */
.sec-title {{
  font-size: 11px; font-weight: 600; letter-spacing: .04em;
  text-transform: uppercase; color: var(--dim);
  display: flex; align-items: center; justify-content: space-between;
  margin-top: 2px;
}}

/* Cards (Linear aesthetic) */
.card {{
  background: var(--field); border: var(--bw) solid var(--border);
  border-radius: var(--r); padding: 10px 12px;
  display: flex; flex-direction: column; gap: 6px;
  box-shadow: var(--shadow-card);
  clip-path: var(--clip-card);
  transition: border-color .15s, background .15s;
}}
.card:hover {{ border-color: var(--border-strong); }}
.card.current {{
  border-color: var(--accent);
  box-shadow: inset 3px 0 0 var(--accent);
}}

.meta {{
  display: flex; align-items: center; gap: 6px; flex-wrap: wrap;
  font-size: 11px; color: var(--dim);
}}
.badge {{
  display: inline-flex; align-items: center; gap: 4px;
  padding: 1px 7px; border-radius: 99px; font-size: 10.5px; font-weight: 600;
  background: rgba(255,255,255,0.07); color: var(--text);
}}
.badge.ai {{ background: rgba(168,85,247,0.18); color: #d8b4fe; }}
.badge.green {{ background: rgba(34,197,94,0.16); color: #4ade80; }}
.badge.amber {{ background: rgba(245,158,11,0.16); color: #fbbf24; }}
.badge.muted {{ background: rgba(255,255,255,0.06); color: var(--dim); }}

.title {{ font-size: 13px; font-weight: 600; color: var(--text); word-break: break-word; }}
.sub {{ font-size: 11.5px; color: var(--dim); word-break: break-word; }}

.quote {{
  border-left: 2.5px solid var(--accent);
  padding: 2px 0 2px 10px;
  font-size: 12.5px; color: var(--text);
  line-height: 1.5; word-break: break-word;
  user-select: text;
}}

.actions {{
  display: flex; align-items: center; gap: 5px; margin-top: 2px; flex-wrap: wrap;
}}
.chip-btn {{
  border: 1px solid var(--border); background: transparent;
  color: var(--dim); font: inherit; font-size: 11.5px; font-weight: 500;
  padding: 3px 8px; border-radius: 6px; cursor: pointer;
  transition: background .12s, color .12s, border-color .12s;
}}
.chip-btn:hover {{ background: var(--hover); color: var(--text); border-color: var(--border-strong); }}
.chip-btn.danger:hover {{ background: rgba(239,68,68,0.16); color: #fca5a5; border-color: rgba(239,68,68,0.35); }}
.chip-btn.allow {{ background: rgba(34,197,94,0.18); color: #4ade80; border-color: rgba(34,197,94,0.35); }}
.chip-btn.allow:hover {{ background: rgba(34,197,94,0.28); }}

/* Toggle row */
.toggle-row {{
  display: flex; align-items: center; justify-content: space-between; gap: 10px;
  cursor: pointer;
}}
.switch {{
  width: 34px; height: 19px; border-radius: 99px; flex: none;
  background: var(--bar); border: 1px solid var(--border-strong);
  position: relative; transition: background .15s;
}}
.switch::after {{
  content: ""; position: absolute; top: 2px; left: 2px;
  width: 13px; height: 13px; border-radius: 50%; background: #fff;
  transition: transform .15s;
}}
.switch.on {{ background: linear-gradient(135deg, var(--grad-a), var(--grad-b)); border-color: transparent; }}
.switch.on::after {{ transform: translateX(15px); }}

/* Timeline (Jejak) */
.tree-item {{
  display: flex; align-items: center; gap: 8px;
  padding: 7px 10px; border-radius: 8px; cursor: pointer;
  background: transparent; border: 1px solid transparent;
  transition: background .12s;
}}
.tree-item:hover {{ background: var(--field); }}
.tree-item.active {{
  background: var(--field); border-color: var(--border-strong);
  box-shadow: inset 2.5px 0 0 var(--accent);
}}
.dot {{ width: 7px; height: 7px; border-radius: 50%; background: var(--dim); flex: none; }}
.tree-item.active .dot {{ background: var(--accent); }}
.tree-txt {{ min-width: 0; flex: 1; }}
.tree-txt b {{ display: block; font-size: 12.5px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
.tree-txt span {{ display: block; font-size: 11px; color: var(--dim); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}

/* Diff box (Pantau) */
.diff-old {{ font-size: 11.5px; color: var(--dim); text-decoration: line-through; }}
.diff-new {{ font-size: 12px; color: #4ade80; font-weight: 500; }}

.empty {{
  text-align: center; padding: 26px 14px; color: var(--dim);
  border: 1px dashed var(--border-strong); border-radius: 10px;
  font-size: 12px; line-height: 1.55;
}}
/* History clean flat list */
.hist-sticky {{
  position: sticky; top: 0; z-index: 5;
  background: var(--page); padding: 0 0 8px;
  display: flex; flex-direction: column; gap: 8px;
  border-bottom: 1px solid var(--border);
}}
.hist-top {{ display: flex; align-items: center; gap: 6px; }}
.hist-top .seg {{ flex: 1; }}
.hist-clear {{
  flex: none; border: 1px solid var(--border); background: transparent;
  color: var(--dim); font: inherit; font-size: 11.5px; font-weight: 500;
  padding: 6px 10px; border-radius: 7px; cursor: pointer;
  transition: color .15s, border-color .15s, background .15s;
}}
.hist-clear:hover {{
  color: var(--red); border-color: rgba(239,68,68,0.45);
  background: rgba(239,68,68,0.08);
}}
.hist-group {{
  font-size: 10.5px; font-weight: 600; letter-spacing: .04em;
  text-transform: uppercase; color: var(--dim);
  padding: 8px 6px 3px;
}}
.hist-list {{ display: flex; flex-direction: column; gap: 1px; }}
.hist-row {{
  display: flex; align-items: center; gap: 9px;
  padding: 6px 8px; border-radius: 8px;
  cursor: pointer; transition: background .12s;
}}
.hist-row:hover {{ background: var(--field); }}
.hist-ico {{
  width: 22px; height: 22px; border-radius: 6px;
  background: var(--bar); border: 1px solid var(--border);
  color: var(--dim); font-size: 11px; font-weight: 700;
  display: flex; align-items: center; justify-content: center;
  flex: none; text-transform: uppercase;
  transition: color .12s, border-color .12s;
}}
.hist-row:hover .hist-ico {{ color: var(--text); border-color: var(--border-strong); }}
.hist-txt {{ flex: 1; min-width: 0; }}
.hist-title {{
  font-size: 12.5px; font-weight: 500; color: var(--text);
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}}
.hist-sub {{
  font-size: 11px; color: var(--dim);
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}}
.hist-del {{
  flex: none; width: 22px; height: 22px; border-radius: 6px;
  border: 0; background: transparent; color: var(--dim);
  font: inherit; font-size: 14px; line-height: 1; cursor: pointer;
  display: flex; align-items: center; justify-content: center;
  opacity: 0; transition: opacity .12s, color .12s, background .12s;
}}
.hist-row:hover .hist-del {{ opacity: 1; }}
.hist-del:focus-visible {{ opacity: 1; }}
.hist-del:hover {{ color: var(--red); background: rgba(239,68,68,0.12); }}
.hist-panel.hidden {{ display: none; }}
.hist-details {{
  margin-top: 10px; border-top: 1px solid var(--border);
  padding-top: 8px;
}}
.hist-details summary {{
  cursor: pointer; font-size: 11.5px; font-weight: 600;
  color: var(--dim); padding: 4px 2px; list-style: none;
}}
.hist-details summary:hover {{ color: var(--text); }}
.hist-details summary::-webkit-details-marker {{ display: none; }}
.hist-details-body {{ display: flex; flex-direction: column; gap: 10px; padding-top: 8px; }}
.empty b {{ display: block; color: var(--text); margin-bottom: 4px; font-size: 13px; }}
</style>
</head>
<body>
<div class="wrap">{body}</div>
<script>
function send(msg) {{
  if (window.chrome && window.chrome.webview) {{
    window.chrome.webview.postMessage(msg);
  }}
}}
function filterCards(q) {{
  q = (q || '').toLowerCase();
  document.querySelectorAll('[data-search]').forEach(el => {{
    el.style.display = el.getAttribute('data-search').includes(q) ? '' : 'none';
  }});
}}
function switchHistView(mode) {{
  const allBtn = document.getElementById('histTabAll');
  const curBtn = document.getElementById('histTabCur');
  const allView = document.getElementById('histViewAll');
  const curView = document.getElementById('histViewTab');
  if (!allBtn || !curBtn || !allView || !curView) return;
  const isTab = mode === 'tab';
  allBtn.classList.toggle('active', !isTab);
  curBtn.classList.toggle('active', isTab);
  allView.classList.toggle('hidden', isTab);
  curView.classList.toggle('hidden', !isTab);
  const s = document.getElementById('histSearch');
  filterHistory(s ? s.value : '');
}}
function filterHistory(q) {{
  q = (q || '').toLowerCase();
  ['histViewAll', 'histViewTab'].forEach(id => {{
    const root = document.getElementById(id);
    if (!root) return;
    root.querySelectorAll('[data-search]').forEach(el => {{
      el.style.display = el.getAttribute('data-search').includes(q) ? '' : 'none';
    }});
    root.querySelectorAll('.hist-grp-wrap').forEach(grp => {{
      const any = Array.from(grp.querySelectorAll('.hist-row')).some(r => r.style.display !== 'none');
      grp.style.display = any ? '' : 'none';
    }});
  }});
}}
</script>
</body>
</html>"#,
        bar = hex(c.bar),
        page = hex(c.page),
        field = hex(c.field),
        hover = hex(c.hover),
        text = hex(c.text),
        dim = hex(c.dim),
        accent = hex(c.accent),
        on_accent = hex(c.on_accent),
        deep = hex(c.deep),
        grad_a = hex(c.grad_a),
        grad_b = hex(c.grad_b),
        border = hex(c.border_subtle),
        border_strong = hex(c.border_control),
        rad = st.r(st.radius),
        rad_sm = st.r(st.radius_sm),
        bw = st.border_w,
        font_ui = st.font_css,
        shadow_card = st.css_shadow(),
        clip_card = st.css_clip(),
        scroll_thumb = if c.is_light {
            "rgba(22,30,43,0.22)"
        } else {
            "rgba(255,255,255,0.14)"
        },
        scroll_thumb_hover = if c.is_light {
            "rgba(22,30,43,0.36)"
        } else {
            "rgba(255,255,255,0.24)"
        },
        body = body,
    )
}

fn render_catatan(app: &App, now: u64, en: bool) -> String {
    let is_klaim = app.panel_tab == PanelTab::Klaim;
    let kapsuls: Vec<_> = app
        .kapsuls
        .iter()
        .filter(|k| k.ruang == app.active_ruang)
        .collect();
    let klaims: Vec<_> = app
        .klaims
        .iter()
        .filter(|k| k.ruang == app.active_ruang)
        .collect();

    let mut out = format!(
        r#"<div class="seg">
  <button class="{}" onclick="send('tab:kapsul')">{} ({})</button>
  <button class="{}" onclick="send('tab:klaim')">{} ({})</button>
</div>
<div class="btn-row">
  <button class="btn-sec" onclick="send('catatan:export_md')">⬇ {}</button>
</div>"#,
        if !is_klaim { "active" } else { "" },
        if en { "Capsules" } else { "Kapsul" },
        kapsuls.len(),
        if is_klaim { "active" } else { "" },
        if en { "Claims" } else { "Klaim" },
        klaims.len(),
        if en {
            "Export Markdown"
        } else {
            "Ekspor Markdown"
        },
    );

    if !is_klaim {
        out.push_str(&format!(
            r#"<button class="btn-primary" onclick="send('kapsul:capture')">+ {}</button>
<input type="text" placeholder="{}" oninput="filterCards(this.value)">"#,
            if en {
                "Capture Selection / Page"
            } else {
                "Tangkap Kutipan / Halaman"
            },
            if en {
                "Filter capsules..."
            } else {
                "Cari kapsul..."
            },
        ));
        if kapsuls.is_empty() {
            out.push_str(&format!(
                r#"<div class="empty"><b>{}</b>{}</div>"#,
                if en { "No capsules yet" } else { "Belum ada kapsul di ruang ini" },
                if en {
                    "Select text on any page and press Ctrl+Shift+K, or click the button above."
                } else {
                    "Blok teks penting di halaman lalu tekan Ctrl+Shift+K, atau klik tombol di atas."
                }
            ));
        } else {
            for k in kapsuls.iter().rev() {
                let dom = bukti::domain_of(&k.url).unwrap_or_else(|| "halaman".into());
                let ago = time_ago(k.unix, now, en);
                let display_quote = if k.ai && !k.result.trim().is_empty() {
                    k.result.as_str()
                } else {
                    k.quote.as_str()
                };
                let search_key =
                    esc(&format!("{} {} {}", display_quote, k.title, dom).to_lowercase());
                let ai_badge = if k.ai {
                    r#"<span class="badge ai">AI</span>"#
                } else {
                    ""
                };
                let quote_html = if display_quote.trim().is_empty() {
                    format!(r#"<div class="title">{}</div>"#, esc(&k.title))
                } else {
                    format!(
                        r#"<div class="quote">{}</div><div class="sub">{}</div>"#,
                        esc(display_quote),
                        esc(&k.title)
                    )
                };
                out.push_str(&format!(
                    r#"<div class="card" data-search="{search_key}">
  <div class="meta"><span class="badge">{dom}</span>{ai_badge}<span>{ago}</span></div>
  {quote_html}
  <div class="actions">
    <button class="chip-btn" onclick="send('kapsul:open:{id}')">{open_lbl}</button>
    <button class="chip-btn" onclick="send('kapsul:copy:{id}')">{copy_lbl}</button>
    <button class="chip-btn danger" onclick="send('kapsul:del:{id}')">{del_lbl}</button>
  </div>
</div>"#,
                    dom = esc(&dom),
                    id = k.id,
                    open_lbl = if en { "Open" } else { "Buka" },
                    copy_lbl = if en { "Copy" } else { "Salin" },
                    del_lbl = if en { "Delete" } else { "Hapus" },
                ));
            }
        }
    } else {
        out.push_str(&format!(
            r#"<div class="input-row">
  <input id="klaimIn" type="text" placeholder="{}" onkeydown="if(event.key==='Enter'&&this.value.trim()){{send('klaim:add:'+this.value.trim());this.value='';}}">
  <button class="btn-sec" style="flex:none" onclick="var i=document.getElementById('klaimIn');if(i.value.trim()){{send('klaim:add:'+i.value.trim());i.value='';}}">+</button>
</div>"#,
            if en { "Write a new claim + Enter..." } else { "Tulis klaim baru + Enter..." }
        ));
        if klaims.is_empty() {
            out.push_str(&format!(
                r#"<div class="empty"><b>{}</b>{}</div>"#,
                if en { "No claims yet" } else { "Belum ada klaim" },
                if en {
                    "Write a statement above and link capsules from different domains to check evidence."
                } else {
                    "Tulis kesimpulan di atas lalu tautkan kapsul dari beberapa domain sebagai bukti."
                }
            ));
        } else {
            for kl in klaims.iter().rev() {
                let status = bukti::claim_status(kl, &app.kapsuls);
                let (st_cls, st_lbl) = match status {
                    ClaimStatus::Cukup => ("green", status.label(en)),
                    ClaimStatus::Lemah => ("amber", status.label(en)),
                    ClaimStatus::BelumAda => ("muted", status.label(en)),
                };
                let mut linked_html = String::new();
                for &kid in &kl.kapsul_ids {
                    if let Some(kp) = app.kapsuls.iter().find(|x| x.id == kid) {
                        let dom = bukti::domain_of(&kp.url).unwrap_or_else(|| "sumber".into());
                        linked_html.push_str(&format!(
                            r#"<div class="meta" style="justify-content:space-between;background:var(--bar);padding:4px 8px;border-radius:6px">
  <span><b>{}</b> · {}</span>
  <button class="chip-btn danger" style="padding:1px 6px" onclick="send('klaim:unlink:{}:{}')">×</button>
</div>"#,
                            esc(&dom),
                            esc(kp.title.chars().take(28).collect::<String>().as_str()),
                            kl.id,
                            kp.id
                        ));
                    }
                }
                let mut unlinked_btns = String::new();
                for kp in kapsuls
                    .iter()
                    .rev()
                    .filter(|kp| !kl.kapsul_ids.contains(&kp.id))
                    .take(3)
                {
                    let dom = bukti::domain_of(&kp.url).unwrap_or_else(|| "kapsul".into());
                    unlinked_btns.push_str(&format!(
                        r#"<button class="chip-btn" onclick="send('klaim:link:{}:{}')">+ {}</button>"#,
                        kl.id,
                        kp.id,
                        esc(&dom)
                    ));
                }
                out.push_str(&format!(
                    r#"<div class="card">
  <div class="meta"><span class="badge {st_cls}">{st_lbl}</span></div>
  <div class="title">{}</div>
  {linked_html}
  <div class="actions">
    {unlinked_btns}
    <button class="chip-btn danger" onclick="send('klaim:del:{}')">{}</button>
  </div>
</div>"#,
                    esc(&kl.text),
                    kl.id,
                    if en { "Delete" } else { "Hapus" },
                ));
            }
        }
    }
    out
}

/// Kelompok tanggal ramah untuk daftar Riwayat Global.
pub fn history_date_group(unix: u64, now: u64, en: bool) -> &'static str {
    let diff = now.saturating_sub(unix);
    if diff < 86_400 {
        if en {
            "Today"
        } else {
            "Hari Ini"
        }
    } else if diff < 172_800 {
        if en {
            "Yesterday"
        } else {
            "Kemarin"
        }
    } else if diff < 604_800 {
        if en {
            "This Week"
        } else {
            "Minggu Ini"
        }
    } else if en {
        "Older"
    } else {
        "Lebih Lama"
    }
}

fn clean_hist_host(url: &str) -> (String, char) {
    let raw = settings::host_of(url).unwrap_or_else(|| {
        url.strip_prefix("https://")
            .or_else(|| url.strip_prefix("http://"))
            .unwrap_or(url)
            .split('/')
            .next()
            .unwrap_or(url)
            .to_string()
    });
    let host = raw.strip_prefix("www.").unwrap_or(&raw).to_string();
    let initial = host
        .chars()
        .find(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_uppercase())
        .unwrap_or('•');
    (host, initial)
}

fn render_jejak(app: &App, now: u64, en: bool) -> String {
    let tab_opt = app.tabs.get(app.active);
    let tab_hist_count = tab_opt.map(|t| t.history.len()).unwrap_or(0);
    let clear_btn = if app.global_history.is_empty() {
        String::new()
    } else {
        format!(
            r#"<button class="hist-clear" onclick="send('jejak:clear_history')">{}</button>"#,
            if en { "Clear" } else { "Hapus" }
        )
    };

    let mut out = format!(
        r#"<div class="hist-sticky">
  <input id="histSearch" type="text" placeholder="{}" oninput="filterHistory(this.value)">
  <div class="hist-top">
    <div class="seg">
      <button id="histTabAll" class="active" onclick="switchHistView('all')">{} ({})</button>
      <button id="histTabCur" onclick="switchHistView('tab')">{} ({})</button>
    </div>
    {clear_btn}
  </div>
</div>"#,
        if en {
            "Search history..."
        } else {
            "Cari riwayat..."
        },
        if en { "All" } else { "Semua" },
        app.global_history.len(),
        if en { "This Tab" } else { "Tab Ini" },
        tab_hist_count,
    );

    // Tab 1: Riwayat Global (flat list, grouped by date, hover-only delete)
    out.push_str(r#"<div id="histViewAll" class="hist-panel">"#);
    if app.global_history.is_empty() {
        out.push_str(&format!(
            r#"<div class="empty">{}</div>"#,
            if en {
                "Visited pages across all spaces will appear here."
            } else {
                "Halaman yang pernah dibuka lintas ruang akan tampil di sini."
            }
        ));
    } else {
        let mut last_group = "";
        let mut open_group = false;
        for h in app.global_history.iter().rev().take(120) {
            let grp = history_date_group(h.unix, now, en);
            if grp != last_group {
                if open_group {
                    out.push_str("</div></div>");
                }
                last_group = grp;
                open_group = true;
                out.push_str(&format!(
                    r#"<div class="hist-grp-wrap"><div class="hist-group">{grp}</div><div class="hist-list">"#
                ));
            }
            let ago = time_ago(h.unix, now, en);
            let (host, initial) = clean_hist_host(&h.url);
            let search_key = format!("{} {} {}", h.title, host, h.url).to_lowercase();
            out.push_str(&format!(
                r#"<div class="hist-row" data-search="{}" onclick="send('jejak:nav:{}')">
  <div class="hist-ico">{initial}</div>
  <div class="hist-txt">
    <div class="hist-title">{}</div>
    <div class="hist-sub">{} · {ago}</div>
  </div>
  <button class="hist-del" title="{}" onclick="event.stopPropagation();send('jejak:del_history:{}')">×</button>
</div>"#,
                esc(&search_key),
                esc_js_attr(&h.url),
                esc(&h.title),
                esc(&host),
                if en { "Remove" } else { "Hapus" },
                esc_js_attr(&h.url),
            ));
        }
        if open_group {
            out.push_str("</div></div>");
        }
    }
    out.push_str("</div>");

    // Tab 2: Riwayat Tab Ini + detail & silsilah tab terlipat rapi
    out.push_str(r#"<div id="histViewTab" class="hist-panel hidden">"#);
    if let Some(tab) = tab_opt {
        if tab.history.is_empty() {
            out.push_str(&format!(
                r#"<div class="empty">{}</div>"#,
                if en {
                    "No history in this tab yet."
                } else {
                    "Belum ada riwayat di tab ini."
                }
            ));
        } else {
            out.push_str(r#"<div class="hist-list">"#);
            for h in tab.history.iter().rev().take(24) {
                let ago = time_ago(h.unix, now, en);
                let (host, initial) = clean_hist_host(&h.url);
                let search_key = format!("{} {} {}", h.title, host, h.url).to_lowercase();
                out.push_str(&format!(
                    r#"<div class="hist-row" data-search="{}" onclick="send('jejak:nav:{}')">
  <div class="hist-ico">{initial}</div>
  <div class="hist-txt">
    <div class="hist-title">{}</div>
    <div class="hist-sub">{} · {ago}</div>
  </div>
</div>"#,
                    esc(&search_key),
                    esc_js_attr(&h.url),
                    esc(&h.title),
                    esc(&host),
                ));
            }
            out.push_str("</div>");
        }

        let domain = bukti::domain_of(&tab.url).unwrap_or_default();
        let awake = !domain.is_empty() && settings::is_whitelisted(&app.awake, &tab.url);
        out.push_str(&format!(
            r#"<details class="hist-details"><summary>▸ {}</summary><div class="hist-details-body">"#,
            if en {
                "Tab details & lineage"
            } else {
                "Detail & silsilah tab"
            }
        ));
        out.push_str(&format!(
            r#"<div><div class="sec-title" style="margin-bottom:4px">{}</div>
<div class="input-row">
  <input id="purpIn" type="text" value="{}" placeholder="{}" onkeydown="if(event.key==='Enter')send('jejak:purpose:'+this.value);">
  <button class="btn-sec" style="flex:none" onclick="send('jejak:purpose:'+document.getElementById('purpIn').value)">{}</button>
</div></div>"#,
            if en { "Tab Purpose" } else { "Tujuan Tab Ini" },
            esc(&tab.purpose),
            if en { "Why did you open this tab?" } else { "Untuk apa tab ini dibuka?" },
            if en { "Save" } else { "Simpan" },
        ));
        if !domain.is_empty() {
            out.push_str(&format!(
                r#"<div class="card">
  <div class="toggle-row" onclick="send('jejak:awake')">
    <div>
      <div class="title" style="font-size:12.5px">{}</div>
      <div class="sub">{}</div>
    </div>
    <div class="switch {}"></div>
  </div>
</div>"#,
                if en {
                    "Never sleep this site"
                } else {
                    "Jangan tidurkan situs ini"
                },
                esc(&domain),
                if awake { "on" } else { "" },
            ));
        }
        out.push_str(&format!(
            r#"<div><div class="sec-title" style="margin-bottom:4px">{}</div><div style="display:flex;flex-direction:column;gap:3px">"#,
            if en { "Tab Lineage" } else { "Silsilah Tab" }
        ));
        for idx in app.visible_tabs() {
            let t = &app.tabs[idx];
            let active = idx == app.active;
            let indent = if t.parent != 0 { 16 } else { 0 };
            let state_badge = match t.state {
                TabState::Sleeping => r#"<span class="badge muted">tidur</span>"#,
                TabState::Discarded => r#"<span class="badge muted">discard</span>"#,
                _ => "",
            };
            out.push_str(&format!(
                r#"<div class="tree-item {}" style="margin-left:{}px" onclick="send('jejak:switch:{}')">
  <div class="dot"></div>
  <div class="tree-txt"><b>{}</b><span>{}</span></div>
  {}
</div>"#,
                if active { "active" } else { "" },
                indent,
                idx,
                esc(&t.title),
                esc(&t.url),
                state_badge
            ));
        }
        out.push_str("</div></div></div></details>");
    }
    out.push_str("</div>");
    out
}

fn render_pantau(app: &App, now: u64, en: bool) -> String {
    let mut out = format!(
        r#"<div class="btn-row">
  <button class="btn-primary" style="flex:1.4" onclick="send('pantau:add')">+ {}</button>
  <button class="btn-sec" onclick="send('pantau:check_all')">{}</button>
</div>"#,
        if en {
            "Watch This Page"
        } else {
            "Pantau Halaman Ini"
        },
        if en { "Check All" } else { "Cek Semua" },
    );

    let list: Vec<_> = app
        .pantaus
        .iter()
        .filter(|p| p.ruang == app.active_ruang)
        .collect();

    if list.is_empty() {
        out.push_str(&format!(
            r#"<div class="empty"><b>{}</b>{}</div>"#,
            if en { "No watched pages" } else { "Belum ada halaman dipantau" },
            if en {
                "Watch prices, announcements, or articles. Launara checks on startup and every 30 min."
            } else {
                "Pantau harga produk, pengumuman, atau artikel. Launara cek saat mulai & tiap 30 menit."
            }
        ));
    } else {
        for p in list.iter().rev() {
            let dom = bukti::domain_of(&p.url).unwrap_or_else(|| "halaman".into());
            let ago = time_ago(p.last_check_unix, now, en);
            let badge = if p.changed {
                format!(
                    r#"<span class="badge green">{}</span>"#,
                    if en { "CHANGED" } else { "BERUBAH" }
                )
            } else {
                format!(
                    r#"<span class="badge muted">{}</span>"#,
                    if en { "Unchanged" } else { "Belum berubah" }
                )
            };
            let diff_html = if p.changed {
                let newer = if p.new_snippet.is_empty() {
                    &p.snippet
                } else {
                    &p.new_snippet
                };
                format!(
                    r#"<div class="diff-old">{}</div><div class="diff-new">→ {}</div>"#,
                    esc(p.prev_snippet.chars().take(80).collect::<String>().as_str()),
                    esc(newer.chars().take(100).collect::<String>().as_str()),
                )
            } else {
                String::new()
            };
            out.push_str(&format!(
                r#"<div class="card">
  <div class="meta"><span class="badge">{dom}</span>{badge}<span>{ago}</span></div>
  <div class="title">{title}</div>
  {diff_html}
  <div class="actions">
    <button class="chip-btn" onclick="send('pantau:open:{id}')">{open_lbl}</button>
    <button class="chip-btn" onclick="send('pantau:check:{id}')">{chk_lbl}</button>
    <button class="chip-btn danger" onclick="send('pantau:del:{id}')">{del_lbl}</button>
  </div>
</div>"#,
                dom = esc(&dom),
                title = esc(&p.title),
                id = p.id,
                open_lbl = if en { "Open" } else { "Buka" },
                chk_lbl = if en { "Check" } else { "Cek" },
                del_lbl = if en { "Delete" } else { "Hapus" },
            ));
        }
    }
    out
}

fn render_prompt(app: &App, en: bool) -> String {
    let mut out = format!(
        r#"<div class="btn-row">
  <button class="btn-sec" onclick="send('tab:ai')">← {}</button>
</div>
<div class="card">
  <input id="pTitle" type="text" placeholder="{}">
  <textarea id="pBody" placeholder="{}"></textarea>
  <button class="btn-primary" onclick="var t=document.getElementById('pTitle').value.trim(),b=document.getElementById('pBody').value.trim();if(t&&b){{send('prompt:add:'+t+'\n'+b);}}">+ {}</button>
</div>"#,
        if en {
            "Back to AI Chat"
        } else {
            "Kembali ke Chat AI"
        },
        if en {
            "Prompt title..."
        } else {
            "Judul prompt..."
        },
        if en {
            "Write reusable prompt template..."
        } else {
            "Tulis isi template prompt..."
        },
        if en { "Save Prompt" } else { "Simpan Prompt" },
    );

    let list: Vec<_> = app
        .prompts
        .iter()
        .filter(|p| p.ruang == app.active_ruang)
        .collect();
    if list.is_empty() {
        out.push_str(&format!(
            r#"<div class="empty"><b>{}</b>{}</div>"#,
            if en {
                "No prompts saved"
            } else {
                "Belum ada prompt tersimpan"
            },
            if en {
                "Save prompts you reuse often per Space."
            } else {
                "Simpan prompt yang sering dipakai per Ruang."
            }
        ));
    } else {
        for pr in list.iter().rev() {
            let ver = pr.versions.len().max(1);
            let body = pr.versions.last().map(|v| v.body.as_str()).unwrap_or("");
            out.push_str(&format!(
                r#"<div class="card">
  <div class="meta"><span class="badge">v{ver}</span></div>
  <div class="title">{}</div>
  <div class="sub">{}</div>
  <div class="actions">
    <button class="chip-btn" onclick="send('prompt:use:{}')">{}</button>
    <button class="chip-btn" onclick="send('prompt:copy:{}')">{}</button>
    <button class="chip-btn danger" onclick="send('prompt:del:{}')">{}</button>
  </div>
</div>"#,
                esc(&pr.title),
                esc(body.chars().take(120).collect::<String>().as_str()),
                pr.id,
                if en { "Use + Page" } else { "Pakai + Halaman" },
                pr.id,
                if en { "Copy" } else { "Salin" },
                pr.id,
                if en { "Delete" } else { "Hapus" },
            ));
        }
    }
    out
}

fn render_izin(app: &App, en: bool) -> String {
    let mut out = String::new();
    if let Some((req_id, _tab_id, domain, kind)) = &app.pending_permission {
        out.push_str(&format!(
            r#"<div class="sec-title">{}</div>"#,
            if en {
                "Permission Request"
            } else {
                "Permintaan Izin Baru"
            }
        ));
        let kind_lbl = bukti::permission_label(*kind, en);
        out.push_str(&format!(
            r#"<div class="card current">
  <div class="meta"><span class="badge amber">{}</span></div>
  <div class="title">{}</div>
  <div class="actions">
    <button class="chip-btn allow" onclick="send('izin:allow:{}')">{}</button>
    <button class="chip-btn danger" onclick="send('izin:deny:{}')">{}</button>
  </div>
</div>"#,
            esc(kind_lbl),
            esc(domain),
            req_id,
            if en { "Allow" } else { "Izinkan" },
            req_id,
            if en { "Deny" } else { "Tolak" },
        ));
    }

    out.push_str(&format!(
        r#"<div class="sec-title">{} ({})</div>"#,
        if en {
            "Saved Decisions"
        } else {
            "Keputusan Tersimpan"
        },
        app.izins.len()
    ));
    if app.izins.is_empty() {
        out.push_str(&format!(
            r#"<div class="empty"><b>{}</b>{}</div>"#,
            if en {
                "No site permissions"
            } else {
                "Belum ada izin situs"
            },
            if en {
                "Sites requesting camera, mic, or location will appear here automatically."
            } else {
                "Situs yang meminta kamera, mikrofon, atau lokasi akan muncul otomatis di sini."
            }
        ));
    } else {
        for iz in &app.izins {
            let kind_lbl = bukti::permission_label(iz.kind, en);
            let st = if iz.allow {
                format!(
                    r#"<span class="badge green">{}</span>"#,
                    if en { "Allowed" } else { "Diizinkan" }
                )
            } else {
                format!(
                    r#"<span class="badge muted">{}</span>"#,
                    if en { "Denied" } else { "Ditolak" }
                )
            };
            out.push_str(&format!(
                r#"<div class="card">
  <div class="meta"><span class="badge">{}</span>{}</div>
  <div class="title">{}</div>
  <div class="actions">
    <button class="chip-btn danger" onclick="send('izin:revoke:{}:{}')">{}</button>
  </div>
</div>"#,
                esc(kind_lbl),
                st,
                esc(&iz.domain),
                esc_js_attr(&iz.domain),
                iz.kind,
                if en { "Revoke" } else { "Cabut" },
            ));
        }
    }
    out
}

fn render_hemat(app: &App, en: bool) -> String {
    let ram_str = app
        .ram_bytes
        .map(hemat::format_ram)
        .unwrap_or_else(|| "…".into());
    let active_ruang = app.active_ruang_name();
    let split_idx = app.split_index();
    let mut order: Vec<usize> = (0..app.tabs.len())
        .filter(|&i| app.tabs[i].ruang == app.active_ruang)
        .collect();
    order.extend((0..app.tabs.len()).filter(|&i| app.tabs[i].ruang != app.active_ruang));

    let can_sleep = order
        .iter()
        .filter(|&&i| {
            app.tabs[i].ruang == app.active_ruang
                && app.tabs[i].state == TabState::Awake
                && !app.is_tab_sleep_protected(i)
        })
        .count();

    let mut rows = String::new();
    for idx in &order {
        let idx = *idx;
        let t = &app.tabs[idx];
        let is_active = idx == app.active;
        let is_split = split_idx == Some(idx);
        let wl = settings::is_whitelisted(&app.awake, &t.url);
        let protected = app.is_tab_sleep_protected(idx);
        let other_ruang = if t.ruang != app.active_ruang {
            app.ruangs
                .iter()
                .find(|r| r.id == t.ruang)
                .map(|r| format!(r#" <span class="badge muted">{}</span>"#, esc(&r.name)))
                .unwrap_or_default()
        } else {
            String::new()
        };
        let init = bukti::domain_of(&t.url)
            .and_then(|d| d.chars().next())
            .map(|c| c.to_ascii_uppercase().to_string())
            .unwrap_or_else(|| "•".into());
        let badge = if t.playing_audio {
            "🔊"
        } else if t.pinned {
            "📌"
        } else if wl {
            "🛡"
        } else {
            ""
        };
        let (dimmed, right_txt) = if is_active {
            (false, if en { "active" } else { "aktif" })
        } else if is_split {
            (false, "split")
        } else if t.playing_audio {
            (false, "audio")
        } else if t.pinned {
            (false, "pin")
        } else {
            match t.state {
                TabState::Awake => (false, if wl || en { "awake" } else { "bangun" }),
                TabState::LowMemory => (false, if en { "low" } else { "hemat" }),
                TabState::Sleeping => (true, if en { "sleep" } else { "tidur" }),
                TabState::Discarded => (true, "0 MB"),
            }
        };
        let row_style = if dimmed { "opacity:.6" } else { "" };
        let mut actions = String::new();
        if !protected && t.state == TabState::Awake {
            actions.push_str(&format!(
                r#"<button class="chip-btn" style="padding:1px 5px;font-size:10.5px" title="{}" onclick="event.stopPropagation();send('hemat:sleep_tab:{idx}')">🌙</button>"#,
                if en { "Sleep tab" } else { "Tidurkan tab" },
            ));
        }
        if !protected && t.has_view() {
            actions.push_str(&format!(
                r#"<button class="chip-btn" style="padding:1px 5px;font-size:10.5px" title="{}" onclick="event.stopPropagation();send('hemat:discard_tab:{idx}')">⏻</button>"#,
                if en { "Discard tab" } else { "Buang memori tab" },
            ));
        }
        if app.tabs.len() > 1 {
            actions.push_str(&format!(
                r#"<button class="chip-btn danger" style="padding:1px 5px;font-size:10.5px" title="{}" onclick="event.stopPropagation();send('hemat:close_tab:{idx}')">×</button>"#,
                if en { "Close tab" } else { "Tutup tab" },
            ));
        }
        rows.push_str(&format!(
            r#"<div style="display:flex;align-items:center;gap:6px;padding:7px 0;border-top:1px solid var(--border);cursor:pointer;{row_style}" onclick="send('hemat:switch:{idx}')">
  <span style="width:18px;height:18px;border-radius:4px;background:var(--bar);border:1px solid var(--border-strong);display:grid;place-items:center;font-size:10px;font-weight:700;flex:none">{init}</span>
  <span style="flex:1;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-size:12px">{badge} {title}{other_ruang}</span>
  <span style="font-size:10.5px;font-weight:600;color:var(--dim);flex:none">{right_txt}</span>
  <span style="display:flex;gap:3px;flex:none">{actions}</span>
</div>"#,
            init = esc(&init),
            title = esc(&t.title),
        ));
    }
    if let Some(bd) = app.ram_breakdown {
        let total_f = bd.total.max(1) as f64;
        let parts = [
            (
                "main",
                if en {
                    "Main (Launara UI)"
                } else {
                    "Induk (UI Launara)"
                },
                bd.main,
            ),
            (
                "pages",
                if en {
                    "Pages (Renderers)"
                } else {
                    "Halaman (Renderer)"
                },
                bd.pages,
            ),
            ("gpu", "GPU", bd.gpu),
            (
                "util",
                if en {
                    "Utility & Network"
                } else {
                    "Utilitas & Jaringan"
                },
                bd.utility,
            ),
        ];
        for (key, lbl, bytes) in parts {
            let disp = if bytes == 0 { "none" } else { "flex" };
            let pct = ((bytes as f64 / total_f) * 100.0).round().clamp(3.0, 100.0) as u32;
            let val_s = hemat::format_ram(bytes);
            rows.push_str(&format!(
                r#"<div id="row-{key}" style="display:{disp};align-items:center;gap:8px;padding:6px 0;border-top:1px solid var(--border);color:var(--dim)">
  <span style="flex:1;font-size:12px">{lbl}</span>
  <span style="width:62px;height:4px;border-radius:99px;background:var(--bar);overflow:hidden;flex:none"><i id="bar-{key}" style="display:block;width:{pct}%;height:100%;background:linear-gradient(90deg,var(--grad-a),var(--grad-b))"></i></span>
  <span id="ram-{key}" style="width:58px;text-align:right;font-size:11.5px;flex:none">{val_s}</span>
</div>"#
            ));
        }
    } else {
        let own_str = hemat::measure::own_private_bytes()
            .map(hemat::format_ram)
            .unwrap_or_else(|| "…".into());
        rows.push_str(&format!(
            r#"<div style="display:flex;align-items:center;gap:8px;padding:7px 0;border-top:1px solid var(--border);color:var(--dim)">
  <span style="flex:1;font-size:12px">{}</span>
  <span style="width:62px;height:4px;border-radius:99px;background:var(--bar);overflow:hidden;flex:none"><i style="display:block;width:14%;height:100%;background:linear-gradient(90deg,var(--grad-a),var(--grad-b))"></i></span>
  <span style="width:52px;text-align:right;font-size:11.5px;flex:none">{own_str}</span>
</div>"#,
            if en { "Launara (toolbar & panel)" } else { "Launara (toolbar dan panel)" },
        ));
    }

    let sleep_label = if can_sleep > 0 {
        if en {
            format!("Sleep {can_sleep} other tab(s)")
        } else {
            format!("Tidurkan {can_sleep} tab lain")
        }
    } else if en {
        "All other tabs are sleeping".into()
    } else {
        "Semua tab lain sudah tidur".into()
    };

    let blocked = crate::webview::blocked_tracker_count();
    let tab_blocked = app
        .tabs
        .get(app.active)
        .map(|t| crate::webview::tab_blocked_count(t.id))
        .unwrap_or(0);
    let active_domain = app
        .tabs
        .get(app.active)
        .and_then(|t| settings::host_of(&t.url));
    let active_zap_count = active_domain
        .as_deref()
        .map(|dom| {
            app.adblock_rules
                .iter()
                .filter(|(d, _)| d.eq_ignore_ascii_case(dom))
                .count()
        })
        .unwrap_or(0);
    let zap_row_html = if app.block_trackers {
        if let Some(ref dom) = active_domain {
            let is_allowed =
                settings::is_whitelisted(&app.adblock_allow, &format!("https://{dom}/"));
            if is_allowed {
                String::new()
            } else {
                let reset_btn = if active_zap_count > 0 {
                    format!(
                        r#"<button class="chip-btn danger" style="flex:none" onclick="send('hemat:zap_clear:{}')">Reset ({active_zap_count})</button>"#,
                        esc_js_attr(dom),
                    )
                } else {
                    String::new()
                };
                format!(
                    r#"<div class="btn-row" style="margin-top:6px">
  <button class="btn-sec" onclick="send('hemat:zap_start')">⚡ {}</button>
  {reset_btn}
</div>"#,
                    if en {
                        "Zap Element (Hide Ad/Popup)"
                    } else {
                        "Zap Elemen (Sembunyikan Iklan)"
                    },
                )
            }
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    let site_block_html = if app.block_trackers {
        if let Some(dom) = active_domain {
            let allowed = settings::is_whitelisted(&app.adblock_allow, &format!("https://{dom}/"));
            if allowed {
                format!(
                    r#"<div style="margin-top:8px;padding:8px 10px;border-radius:8px;background:var(--bar);border:1px solid var(--border);display:flex;align-items:center;justify-content:space-between;gap:8px">
  <div style="min-width:0">
    <div style="font-size:12px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{}</div>
    <div class="sub">{}</div>
  </div>
  <button class="chip-btn allow" style="flex:none" onclick="send('hemat:toggle_adblock_site')">{}</button>
</div>"#,
                    esc(&dom),
                    if en {
                        "Blocker paused on this site"
                    } else {
                        "Blokir nonaktif di situs ini"
                    },
                    if en { "Enable" } else { "Aktifkan" },
                )
            } else {
                format!(
                    r#"<div style="margin-top:8px;padding:8px 10px;border-radius:8px;background:var(--bar);border:1px solid var(--border);display:flex;align-items:center;justify-content:space-between;gap:8px">
  <div style="min-width:0">
    <div style="font-size:12px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{}</div>
    <div class="sub">{}</div>
  </div>
  <button class="chip-btn" style="flex:none" onclick="send('hemat:toggle_adblock_site')">{}</button>
</div>"#,
                    esc(&dom),
                    if en {
                        "Anti-adblock popup? Pause here"
                    } else {
                        "Ada popup anti-adblock?"
                    },
                    if en { "Allow site" } else { "Izinkan situs" },
                )
            }
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    let blocked_summary = if app.block_trackers {
        if en {
            format!("This tab: <b>{tab_blocked}</b> · Session: <b>{blocked} blocked</b>. ")
        } else {
            format!("Tab ini: <b>{tab_blocked}</b> · Sesi: <b>{blocked} diblokir</b>. ")
        }
    } else if en {
        "Tracker blocker is off. ".to_string()
    } else {
        "Pemblokir pelacak nonaktif. ".to_string()
    };

    let presets = ["music.youtube.com", "open.spotify.com", "web.whatsapp.com"];
    let mut preset_html = String::new();
    for p in presets {
        if !app.awake.iter().any(|d| d.eq_ignore_ascii_case(p)) {
            preset_html.push_str(&format!(
                r#"<button class="chip-btn" onclick="send('hemat:awake_add:{p}')">+ {p}</button>"#
            ));
        }
    }
    let mut awake_list_html = String::new();
    for dom in &app.awake {
        awake_list_html.push_str(&format!(
            r#"<span class="badge" style="display:inline-flex;align-items:center;gap:4px;padding:3px 7px">{dom_esc}<button style="background:none;border:none;color:inherit;cursor:pointer;padding:0;font-weight:700" onclick="send('hemat:awake_del:{dom_js}')">×</button></span>"#,
            dom_esc = esc(dom),
            dom_js = esc_js_attr(dom),
        ));
    }
    if awake_list_html.is_empty() {
        awake_list_html.push_str(&format!(
            r#"<span class="sub">{}</span>"#,
            if en {
                "No custom sites yet."
            } else {
                "Belum ada situs khusus."
            }
        ));
    }

    format!(
        r#"<div class="card" style="padding:14px;gap:4px">
  <div style="font-size:14.5px;font-weight:700">{}</div>
  <div class="sub" style="margin-bottom:6px">{} <b>{}</b>).</div>
  {rows}
  <div style="display:flex;justify-content:space-between;align-items:baseline;border-top:1px solid var(--border-strong);padding-top:10px;margin-top:4px;margin-bottom:10px">
    <span style="font-size:13px;font-weight:600">{}</span>
    <span id="ram-total" style="font-size:16px;font-weight:700">±{ram_str}</span>
  </div>
  <button class="btn-primary" onclick="send('hemat:sleep_others')">🌙 {sleep_label}</button>
  <div class="btn-row" style="margin-top:6px">
    <button class="btn-sec" onclick="send('hemat:trim_ram')">⚡ Trim RAM</button>
    <button class="btn-sec" onclick="send('hemat:discard_sleeping')">{}</button>
    <button class="btn-sec" onclick="send('hemat:open_settings')">{}</button>
  </div>
  {site_block_html}
  {zap_row_html}
  <div class="sub" style="margin-top:8px;line-height:1.5">{blocked_summary}{}</div>
</div>
<div class="card" style="padding:12px;gap:8px;margin-top:8px">
  <div style="font-size:13px;font-weight:700">{}</div>
  <div class="input-row">
    <input id="awakeIn" type="text" placeholder="example.com" onkeydown="if(event.key==='Enter')send('hemat:awake_add:'+this.value);">
    <button class="btn-sec" style="flex:none" onclick="send('hemat:awake_add:'+document.getElementById('awakeIn').value)">{}</button>
  </div>
  <div style="display:flex;flex-wrap:wrap;gap:5px">{awake_list_html}</div>
  <div style="display:flex;flex-wrap:wrap;gap:5px">{preset_html}</div>
</div>"#,
        if en { "Memory Saver" } else { "Mode Hemat" },
        if en {
            "All tabs & RAM (active space:"
        } else {
            "Semua tab & RAM (ruang aktif:"
        },
        esc(active_ruang),
        if en { "Total now" } else { "Total sekarang" },
        if en {
            "Discard sleeping"
        } else {
            "Discard tab tidur"
        },
        if en { "Settings" } else { "Pengaturan" },
        if en {
            "Tabs playing audio, pinned, downloading, or on your whitelist are never put to sleep."
        } else {
            "Tab yang memutar audio, disematkan (pinned), mengunduh, atau masuk whitelist tidak ditidurkan."
        },
        if en {
            "Never-Sleep Whitelist"
        } else {
            "Whitelist Anti-Tidur"
        },
        if en { "Add" } else { "Tambah" },
    )
}

fn format_bytes(b: i64) -> String {
    let b = b.max(0) as f64;
    if b < 1024.0 {
        format!("{} B", b as i64)
    } else if b < 1024.0 * 1024.0 {
        format!("{:.1} KB", b / 1024.0)
    } else if b < 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} MB", b / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", b / (1024.0 * 1024.0 * 1024.0))
    }
}

fn format_eta(secs: u64) -> String {
    if secs == 0 {
        return String::new();
    }
    if secs < 60 {
        format!("{secs}s")
    } else if secs < 3600 {
        format!("{}m {}s", secs / 60, secs % 60)
    } else {
        format!("{}h {}m", secs / 3600, (secs % 3600) / 60)
    }
}

fn render_unduhan(app: &App, en: bool) -> String {
    let ask_lbl = if app.download_ask_path {
        if en {
            "Ask path: ON"
        } else {
            "Tanya lokasi: ON"
        }
    } else if en {
        "Ask path: OFF"
    } else {
        "Tanya lokasi: OFF"
    };
    let dir_lbl = if app.download_dir.is_empty() {
        if en {
            "Default folder"
        } else {
            "Folder bawaan"
        }
    } else {
        &app.download_dir
    };
    let mut out = format!(
        r#"<div class="sec-title"><span>{} ({})</span>{}</div>
<div class="card" style="padding:10px;gap:8px">
  <div style="display:flex;gap:6px;flex-wrap:wrap">
    <button class="chip-btn {ask_cls}" onclick="send('dl:toggle_ask')">{ask_lbl}</button>
    <button class="chip-btn" onclick="send('dl:choose_dir')">{}</button>
  </div>
  <div class="sub" style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{}</div>
</div>"#,
        if en { "Downloads" } else { "Unduhan" },
        app.downloads.len(),
        if app.downloads.iter().any(|d| d.state != 0) {
            format!(
                r#"<button class="chip-btn" onclick="send('dl:clear')">{}</button>"#,
                if en {
                    "Clear finished"
                } else {
                    "Bersihkan selesai"
                }
            )
        } else {
            String::new()
        },
        if en { "Change folder" } else { "Ubah folder" },
        esc(dir_lbl),
        ask_cls = if app.download_ask_path { "allow" } else { "" },
    );
    if app.downloads.is_empty() {
        out.push_str(&format!(
            r#"<div class="empty"><b>{}</b>{}</div>"#,
            if en { "No downloads yet" } else { "Belum ada unduhan" },
            if en {
                "Files you download in Launara will appear here with speed, ETA, pause/resume, open file, and reveal in Explorer."
            } else {
                "Berkas yang diunduh di Launara akan tampil di sini lengkap dengan kecepatan, ETA, jeda/lanjutkan, buka berkas, dan buka folder."
            }
        ));
        return out;
    }
    for d in app.downloads.iter().rev() {
        let (badge_cls, badge_txt) = match d.state {
            2 => ("green", if en { "Completed" } else { "Selesai" }),
            1 => ("muted", if en { "Cancelled" } else { "Dibatalkan" }),
            _ if d.paused => ("muted", if en { "Paused" } else { "Dijeda" }),
            _ => ("amber", if en { "Downloading" } else { "Mengunduh" }),
        };
        let pct = if d.total > 0 {
            ((d.received as f64 / d.total as f64) * 100.0).clamp(0.0, 100.0)
        } else if d.state == 2 {
            100.0
        } else {
            0.0
        };
        let mut size_str = if d.total > 0 {
            format!("{} / {}", format_bytes(d.received), format_bytes(d.total))
        } else {
            format_bytes(d.received)
        };
        if d.state == 0 && !d.paused && d.speed_bps > 0 {
            size_str.push_str(&format!(" · {}/s", format_bytes(d.speed_bps as i64)));
            let eta = format_eta(d.eta_secs);
            if !eta.is_empty() {
                size_str.push_str(&format!(" · {eta}"));
            }
        }
        let bar_html = if d.state == 0 {
            format!(
                r#"<div style="height:5px;border-radius:99px;background:var(--bar);overflow:hidden;margin:2px 0">
  <div style="height:100%;width:{pct:.1}%;background:linear-gradient(90deg,var(--grad-a),var(--grad-b));transition:width .2s"></div>
</div>"#
            )
        } else {
            String::new()
        };
        let actions_html = match d.state {
            0 if d.paused => format!(
                r#"<button class="chip-btn allow" onclick="send('dl:resume:{}')">{}</button>
<button class="chip-btn danger" onclick="send('dl:cancel:{}')">{}</button>"#,
                d.id,
                if en { "Resume" } else { "Lanjutkan" },
                d.id,
                if en { "Cancel" } else { "Batal" }
            ),
            0 => format!(
                r#"<button class="chip-btn" onclick="send('dl:pause:{}')">{}</button>
<button class="chip-btn danger" onclick="send('dl:cancel:{}')">{}</button>"#,
                d.id,
                if en { "Pause" } else { "Jeda" },
                d.id,
                if en { "Cancel" } else { "Batal" }
            ),
            2 => format!(
                r#"<button class="chip-btn allow" onclick="send('dl:open:{}')">{}</button>
<button class="chip-btn" onclick="send('dl:folder:{}')">{}</button>"#,
                d.id,
                if en { "Open file" } else { "Buka berkas" },
                d.id,
                if en { "Show in folder" } else { "Buka folder" }
            ),
            _ => String::new(),
        };
        out.push_str(&format!(
            r#"<div class="card">
  <div class="meta"><span class="badge {badge_cls}">{badge_txt}</span><span>{size_str}</span></div>
  <div class="title">{}</div>
  <div class="sub">{}</div>
  {bar_html}
  <div class="actions">{actions_html}</div>
</div>"#,
            esc(&d.filename),
            esc(d.uri.chars().take(52).collect::<String>().as_str()),
        ));
    }
    out
}

fn render_byok(app: &App, en: bool) -> String {
    let has_key = crate::ai_byok::has_api_key();
    let prov = app.byok_provider.code();
    let def_model = app.byok_provider.default_model();
    let key_badge = if has_key {
        format!(
            r#"<span class="badge green">{}</span>"#,
            if en {
                "Saved in Windows Credential Manager"
            } else {
                "Tersimpan di Windows Credential Manager"
            }
        )
    } else {
        format!(
            r#"<span class="badge amber">{}</span>"#,
            if en {
                "API key not set"
            } else {
                "Kunci API belum diatur"
            }
        )
    };
    let mut out = format!(
        r#"<div class="seg">
  <button onclick="send('tab:ai')">{}</button>
  <button class="active">BYOK API</button>
</div>
<div class="card">
  <div class="meta">{key_badge}</div>
  <div class="sec-title">Provider</div>
  <div class="btn-row">
    <button class="chip-btn {p_oa}" onclick="send('byok:prov:openai')">OpenAI</button>
    <button class="chip-btn {p_ds}" onclick="send('byok:prov:deepseek')">DeepSeek</button>
    <button class="chip-btn {p_or}" onclick="send('byok:prov:openrouter')">OpenRouter</button>
    <button class="chip-btn {p_gm}" onclick="send('byok:prov:gemini')">Gemini</button>
  </div>
  <div class="sec-title">Model</div>
  <div class="input-row">
    <input id="byokModel" type="text" value="{model_val}" placeholder="{def_model}" onchange="send('byok:model:'+this.value)">
  </div>
  <div class="sec-title">API Key</div>
  <div class="input-row">
    <input id="byokKey" type="password" style="width:100%;background:var(--bar);color:var(--text);border:1px solid var(--border-strong);border-radius:8px;padding:7px 10px;font:inherit;font-size:12.5px;outline:none" placeholder="{key_ph}">
    <button class="btn-sec" style="flex:none" onclick="var el=document.getElementById('byokKey');if(el.value.trim()){{send('byok:save_key:'+el.value);el.value='';}}">{save_lbl}</button>
  </div>
  {del_btn}
</div>"#,
        if en { "Web AI" } else { "AI Web" },
        p_oa = if prov == "openai" { "allow" } else { "" },
        p_ds = if prov == "deepseek" { "allow" } else { "" },
        p_or = if prov == "openrouter" { "allow" } else { "" },
        p_gm = if prov == "gemini" { "allow" } else { "" },
        model_val = esc(&app.byok_model),
        def_model = esc(def_model),
        key_ph = if has_key {
            if en {
                "Enter new key to replace..."
            } else {
                "Masukkan kunci baru untuk ganti..."
            }
        } else if en {
            "Paste API key (stored in Windows Credential Manager)"
        } else {
            "Tempel API key (disimpan di Credential Manager)"
        },
        save_lbl = if en { "Save" } else { "Simpan" },
        del_btn = if has_key {
            format!(
                r#"<div class="actions"><button class="chip-btn danger" onclick="send('byok:del_key')">{}</button></div>"#,
                if en {
                    "Delete saved key"
                } else {
                    "Hapus kunci tersimpan"
                }
            )
        } else {
            String::new()
        },
    );

    // Chat messages
    if !app.byok_messages.is_empty() {
        out.push_str(&format!(
            r#"<div class="sec-title"><span>{}</span><button class="chip-btn" onclick="send('byok:clear')">{}</button></div>"#,
            if en { "Conversation" } else { "Percakapan" },
            if en { "Clear" } else { "Bersihkan" }
        ));
        for (is_user, text) in &app.byok_messages {
            let role = if *is_user {
                if en {
                    "You"
                } else {
                    "Kamu"
                }
            } else {
                "AI"
            };
            let cls = if *is_user { "card" } else { "card current" };
            out.push_str(&format!(
                r#"<div class="{cls}">
  <div class="meta"><span class="badge {bcls}">{role}</span></div>
  <div style="white-space:pre-wrap;word-break:break-word;user-select:text;font-size:12.5px">{}</div>
</div>"#,
                esc(text),
                bcls = if *is_user { "muted" } else { "ai" },
            ));
        }
    }
    if app.byok_busy {
        out.push_str(&format!(
            r#"<div class="card"><div class="sub">⏳ {}</div></div>"#,
            if en {
                "Waiting for API response..."
            } else {
                "Menunggu balasan API..."
            }
        ));
    }

    out.push_str(&format!(
        r#"<textarea id="byokPrompt" placeholder="{}"></textarea>
<button class="btn-primary" onclick="var p=document.getElementById('byokPrompt').value.trim();if(p)send('byok:send:'+p)">{}</button>
<div class="btn-row">
  <button class="btn-sec" onclick="send('byok:send_page:'+document.getElementById('byokPrompt').value)">{}</button>
</div>"#,
        if en { "Ask your BYOK AI..." } else { "Tulis pertanyaan ke AI BYOK..." },
        if en { "Send" } else { "Kirim" },
        if en { "Send + Active Page Context" } else { "Kirim + Konteks Halaman Aktif" },
    ));
    out
}

fn render_ekstensi(app: &App, en: bool) -> String {
    let active_cws = app
        .tabs
        .get(app.active)
        .and_then(|t| crate::extensions::parse_cws_id(&t.url));
    let active_cws_btn = if let Some(ref cid) = active_cws {
        format!(
            r#"<button class="btn-primary" onclick="send('ext:install_cws:{}')">{}</button>"#,
            esc_js_attr(cid),
            if en {
                "Install Extension from Active Tab"
            } else {
                "Pasang Ekstensi dari Tab Aktif"
            }
        )
    } else {
        String::new()
    };
    let mut out = format!(
        r#"<div class="sec-title"><span>{} ({})</span></div>
<div class="card" style="padding:10px;gap:8px">
  <div class="sub">{}</div>
  {active_cws_btn}
  <div class="input-row">
    <input id="cwsInput" type="text" placeholder="{}" onkeydown="if(event.key==='Enter'){{var v=this.value.trim();if(v){{send('ext:install_cws:'+v);this.value='';}}}}">
    <button class="btn-primary" style="flex:none;width:auto;padding:7px 12px" onclick="var el=document.getElementById('cwsInput');if(el.value.trim()){{send('ext:install_cws:'+el.value.trim());el.value='';}}">{}</button>
  </div>
  <div class="btn-row">
    <button class="btn-sec" onclick="send('ext:open_cws')">{}</button>
    <button class="btn-sec" onclick="send('ext:load_unpacked')">{}</button>
  </div>
</div>"#,
        if en { "Extensions" } else { "Ekstensi" },
        app.extensions.len(),
        if en {
            "Browse Chrome Web Store, paste a URL or 32-char ID, or load an unpacked developer folder."
        } else {
            "Buka Chrome Web Store, tempel URL atau ID 32 huruf, atau muat folder developer unpacked."
        },
        if en {
            "Chrome Web Store URL or Extension ID..."
        } else {
            "URL Chrome Web Store atau ID Ekstensi..."
        },
        if en { "Install" } else { "Pasang" },
        if en {
            "Open Chrome Web Store"
        } else {
            "Buka Chrome Web Store"
        },
        if en {
            "Load Unpacked..."
        } else {
            "Muat Unpacked..."
        },
    );

    if app.ext_busy {
        out.push_str(&format!(
            r#"<div class="card"><div class="sub">⏳ {}</div></div>"#,
            if en {
                "Downloading & unpacking CRX3 package..."
            } else {
                "Mengunduh & mengekstrak paket CRX3..."
            }
        ));
    } else if let Some(ref st) = app.ext_status {
        out.push_str(&format!(
            r#"<div class="card"><div class="sub">{}</div></div>"#,
            esc(st)
        ));
    }

    let adguard_id = "bgnkhhnnamicmpeenaelnjfhikgbkllg";
    let has_adguard = app
        .extensions
        .iter()
        .any(|e| e.id.eq_ignore_ascii_case(adguard_id));
    if !has_adguard {
        out.push_str(&format!(
            r#"<div class="card" style="padding:10px;gap:6px;display:flex;align-items:center;justify-content:space-between;flex-direction:row">
  <div style="min-width:0">
    <div style="font-size:12.5px;font-weight:700">AdGuard AdBlocker</div>
    <div class="sub">{}</div>
  </div>
  <button class="btn-primary" style="flex:none;width:auto;padding:6px 10px" onclick="send('ext:install_cws:{adguard_id}')">{}</button>
</div>"#,
            if en {
                "Extra ad & YouTube tracker protection"
            } else {
                "Lapisan blokir iklan & YouTube ekstra"
            },
            if en { "Install" } else { "Pasang" },
        ));
    }

    if app.extensions.is_empty() {
        out.push_str(&format!(
            r#"<div class="empty"><b>{}</b>{}</div>"#,
            if en { "No extensions installed" } else { "Belum ada ekstensi terpasang" },
            if en {
                "Paste a Chrome Web Store link above or click Load Unpacked Folder to add MV2/MV3 browser extensions."
            } else {
                "Tempel tautan Chrome Web Store di atas atau klik Muat Folder Unpacked untuk memasang ekstensi browser MV2/MV3."
            }
        ));
        return out;
    }

    for ext in &app.extensions {
        let src_badge = match ext.source {
            crate::extensions::ExtensionSource::Cws => "CWS",
            crate::extensions::ExtensionSource::Unpacked => "Unpacked",
        };
        let state_badge = if ext.enabled {
            format!(
                r#"<span class="badge green">{}</span>"#,
                if en { "Enabled" } else { "Aktif" }
            )
        } else {
            format!(
                r#"<span class="badge muted">{}</span>"#,
                if en { "Disabled" } else { "Nonaktif" }
            )
        };
        let toggle_lbl = if ext.enabled {
            if en {
                "Disable"
            } else {
                "Matikan"
            }
        } else if en {
            "Enable"
        } else {
            "Aktifkan"
        };
        let mut actions = format!(
            r#"<button class="chip-btn {cls}" onclick="send('ext:toggle:{id}')">{toggle_lbl}</button>
<button class="chip-btn {pcls}" onclick="send('ext:pin:{id}')">{pin_lbl}</button>"#,
            cls = if ext.enabled { "allow" } else { "" },
            pcls = if ext.pinned { "allow" } else { "" },
            pin_lbl = if ext.pinned {
                if en {
                    "Pinned"
                } else {
                    "Tersemat"
                }
            } else if en {
                "Pin"
            } else {
                "Sematkan"
            },
            id = esc_js_attr(&ext.id),
        );
        if ext.enabled && !ext.popup.is_empty() && !ext.wv_id.is_empty() {
            actions.push_str(&format!(
                r#"<button class="chip-btn" onclick="send('ext:popup:{}')">Popup</button>"#,
                esc_js_attr(&ext.id),
            ));
        }
        if ext.enabled && !ext.options.is_empty() && !ext.wv_id.is_empty() {
            actions.push_str(&format!(
                r#"<button class="chip-btn" onclick="send('ext:options:{}')">{}</button>"#,
                esc_js_attr(&ext.id),
                if en { "Options" } else { "Opsi" }
            ));
        }
        actions.push_str(&format!(
            r#"<button class="chip-btn danger" onclick="send('ext:remove:{}')">{}</button>"#,
            esc_js_attr(&ext.id),
            if en { "Remove" } else { "Hapus" }
        ));
        let desc_html = if ext.description.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="sub">{}</div>"#, esc(&ext.description))
        };
        out.push_str(&format!(
            r#"<div class="card">
  <div class="meta">
    <span class="badge muted">{src_badge} · v{}</span>
    {state_badge}
  </div>
  <div class="title">{}</div>
  {desc_html}
  <div class="actions">{actions}</div>
</div>"#,
            esc(&ext.version),
            esc(&ext.name),
        ));
    }
    out
}

/// Render HTML kartu popover Ekstensi modern sinkron tema Launara
/// (menggantikan menu Win32 putih polos).
pub fn render_ext_popover_html(app: &App) -> String {
    let en = app.language.is_en();
    let c = app.active_colors();
    let st = theme::style(app.theme);
    let rad = st.r(12.0);
    let rad_sm = st.r(8.0);
    let bw = st.border_w;
    let font_ui = st.font_css;
    let shadow_card = st.css_shadow();
    let bg = hex(c.bar);
    let card = hex(c.field);
    let hover = hex(c.hover);
    let text = hex(c.text);
    let muted = hex(c.dim);
    let accent = hex(c.accent);
    let is_dark = ((c.bar >> 16) & 0xFF) < 128;
    let border = if is_dark {
        "rgba(255,255,255,0.10)"
    } else {
        "rgba(0,0,0,0.10)"
    };
    let active_exts: Vec<&crate::extensions::ExtensionRecord> =
        app.extensions.iter().filter(|e| e.enabled).collect();
    let inactive_exts: Vec<&crate::extensions::ExtensionRecord> =
        app.extensions.iter().filter(|e| !e.enabled).collect();

    let mut rows = String::new();
    if app.extensions.is_empty() {
        rows.push_str(&format!(
            r#"<div class="empty"><b>{}</b><div>{}</div></div>"#,
            if en {
                "No extensions installed"
            } else {
                "Belum ada ekstensi"
            },
            if en {
                "Open Chrome Web Store or Manage Extensions to install MV2/MV3 extensions."
            } else {
                "Buka Chrome Web Store atau Kelola Ekstensi untuk memasang ekstensi MV2/MV3."
            }
        ));
    } else {
        if !active_exts.is_empty() {
            rows.push_str(&format!(
                r#"<div class="sec">{}</div><div class="sec-sub">{}</div>"#,
                if en {
                    "Active Extensions"
                } else {
                    "Ekstensi Aktif"
                },
                if en {
                    "Click an extension to open its popup, or pin it to the toolbar."
                } else {
                    "Klik ekstensi untuk membuka popup, atau sematkan ke toolbar."
                }
            ));
            for ext in &active_exts {
                let mono = esc(&ext_monogram(&ext.name));
                let pin_cls = if ext.pinned {
                    "icon-btn pinned"
                } else {
                    "icon-btn"
                };
                let pin_tip = if ext.pinned {
                    if en {
                        "Unpin from toolbar"
                    } else {
                        "Lepas dari toolbar"
                    }
                } else if en {
                    "Pin to toolbar"
                } else {
                    "Sematkan ke toolbar"
                };
                let open_cmd = if ext.popup_url().is_some() {
                    format!("ext:popup:{}", esc_js_attr(&ext.id))
                } else if ext.options_url().is_some() {
                    format!("ext:options:{}", esc_js_attr(&ext.id))
                } else {
                    "ext:manage".to_string()
                };
                let opt_btn = if ext.options_url().is_some() {
                    format!(
                        r#"<button class="icon-btn" title="{}" onclick="event.stopPropagation();send('ext:options:{}')">⚙</button>"#,
                        if en { "Options" } else { "Opsi" },
                        esc_js_attr(&ext.id)
                    )
                } else {
                    String::new()
                };
                rows.push_str(&format!(
                    r#"<div class="row" onclick="send('{open_cmd}')">
  <div class="ava">{mono}</div>
  <div class="info">
    <div class="name">{}</div>
    <div class="ver">v{}</div>
  </div>
  <div class="acts">
    <button class="{pin_cls}" title="{pin_tip}" onclick="event.stopPropagation();send('ext:pin:{}')">
      <svg width="13" height="13" viewBox="0 0 16 16" fill="currentColor"><path d="M9.8 1.5l4.7 4.7-1.1 1.1-1.3-.4-2.5 2.5.4 2.4-1.1 1.1-2.6-2.6-3.4 3.4-.9-.9 3.4-3.4-2.6-2.6 1.1-1.1 2.4.4 2.5-2.5-.4-1.3 1.1-1.1z"/></svg>
    </button>
    {opt_btn}
    <button class="icon-btn on" title="{}" onclick="event.stopPropagation();send('ext:toggle:{}')">●</button>
  </div>
</div>"#,
                    esc(&ext.name),
                    esc(&ext.version),
                    esc_js_attr(&ext.id),
                    if en { "Disable" } else { "Matikan" },
                    esc_js_attr(&ext.id),
                ));
            }
        }
        if !inactive_exts.is_empty() {
            rows.push_str(&format!(
                r#"<div class="sec" style="margin-top:10px">{}</div>"#,
                if en { "Disabled" } else { "Nonaktif" }
            ));
            for ext in &inactive_exts {
                let mono = esc(&ext_monogram(&ext.name));
                rows.push_str(&format!(
                    r#"<div class="row off" onclick="send('ext:toggle:{}')">
  <div class="ava off">{mono}</div>
  <div class="info">
    <div class="name">{}</div>
    <div class="ver">v{} · {}</div>
  </div>
  <div class="acts">
    <button class="icon-btn" title="{}" onclick="event.stopPropagation();send('ext:toggle:{}')">○</button>
  </div>
</div>"#,
                    esc_js_attr(&ext.id),
                    esc(&ext.name),
                    esc(&ext.version),
                    if en { "Disabled" } else { "Nonaktif" },
                    if en { "Enable" } else { "Aktifkan" },
                    esc_js_attr(&ext.id),
                ));
            }
        }
    }

    format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><style>
*{{box-sizing:border-box;margin:0;padding:0;user-select:none}}
html,body{{height:100%;background:{bg};color:{text};font:13px/1.4 {font_ui};overflow:hidden}}
.shell{{display:flex;flex-direction:column;height:100%;border:{bw}px solid {border};border-radius:{rad}px;overflow:hidden;background:{bg};box-shadow:{shadow_card}}}
.hdr{{display:flex;align-items:center;justify-content:space-between;padding:12px 14px 10px;border-bottom:1px solid {border}}}
.hdr h1{{font-size:14.5px;font-weight:600;letter-spacing:.1px}}
.xbtn{{background:transparent;border:none;color:{muted};width:24px;height:24px;border-radius:{rad_sm}px;cursor:pointer;font-size:15px;display:flex;align-items:center;justify-content:center}}
.xbtn:hover{{background:{hover};color:{text}}}
.body{{flex:1;overflow-y:auto;padding:10px 10px 8px}}
.sec{{font-size:12px;font-weight:600;color:{text};padding:2px 6px}}
.sec-sub{{font-size:11px;color:{muted};padding:0 6px 8px}}
.row{{display:flex;align-items:center;gap:10px;padding:7px 8px;border-radius:{rad_sm}px;cursor:pointer;transition:background .12s}}
.row:hover{{background:{hover}}}
.row.off{{opacity:.62}}
.ava{{width:28px;height:28px;border-radius:{rad_sm}px;background:{card};border:{bw}px solid {border};color:{accent};font-weight:700;font-size:11.5px;display:flex;align-items:center;justify-content:center;flex:none}}
.ava.off{{color:{muted}}}
.info{{flex:1;min-width:0}}
.name{{font-size:12.5px;font-weight:500;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
.ver{{font-size:10.5px;color:{muted}}}
.acts{{display:flex;align-items:center;gap:3px;flex:none}}
.icon-btn{{width:26px;height:26px;border-radius:{rad_sm}px;border:none;background:transparent;color:{muted};cursor:pointer;display:flex;align-items:center;justify-content:center;font-size:12px}}
.icon-btn:hover{{background:{card};color:{text}}}
.icon-btn.pinned{{color:{accent};background:{card}}}
.icon-btn.on{{color:#22c55e}}
.empty{{padding:22px 14px;text-align:center;color:{muted};font-size:12px}}
.empty b{{display:block;color:{text};margin-bottom:4px;font-size:13px}}
.ftr{{display:flex;gap:6px;padding:10px 12px;border-top:1px solid {border};background:{card}}}
.fbtn{{flex:1;padding:8px 10px;border-radius:{rad_sm}px;border:{bw}px solid {border};background:{bg};color:{text};font:500 12px/1 {font_ui};cursor:pointer;transition:background .12s}}
.fbtn:hover{{background:{hover}}}
</style></head><body>
<div class="shell">
  <div class="hdr">
    <h1>{}</h1>
    <button class="xbtn" onclick="send('ext:close_popover')">×</button>
  </div>
  <div class="body">{rows}</div>
  <div class="ftr">
    <button class="fbtn" onclick="send('ext:manage')">{}</button>
    <button class="fbtn" onclick="send('ext:open_cws')">{}</button>
  </div>
</div>
<script>function send(m){{if(window.chrome&&window.chrome.webview)window.chrome.webview.postMessage(m);}}</script>
</body></html>"#,
        if en { "Extensions" } else { "Ekstensi" },
        if en {
            "Manage Extensions"
        } else {
            "Kelola Ekstensi"
        },
        "Web Store",
    )
}

pub fn ext_monogram(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().filter(|w| !w.is_empty()).collect();
    if words.len() >= 2 {
        let a = words[0].chars().next().unwrap_or('E');
        let b = words[1].chars().next().unwrap_or('X');
        format!("{}{}", a.to_uppercase(), b.to_uppercase())
    } else {
        let mut chars = name.trim().chars();
        let a = chars.next().unwrap_or('E');
        let b = chars.next();
        match b {
            Some(c2) => format!("{}{}", a.to_uppercase(), c2.to_uppercase()),
            None => a.to_uppercase().to_string(),
        }
    }
}

fn popover_shell_html(app: &App, body_html: &str) -> String {
    let c = app.active_colors();
    let st = theme::style(app.theme);
    let rad = st.r(12.0);
    let rad_sm = st.r(7.0);
    let bw = st.border_w;
    let font_ui = st.font_css;
    let shadow_card = st.css_shadow();
    let bg = hex(c.bar);
    let card = hex(c.field);
    let hover = hex(c.hover);
    let text = hex(c.text);
    let muted = hex(c.dim);
    let accent = hex(c.accent);
    let is_dark = ((c.bar >> 16) & 0xFF) < 128;
    let border = if is_dark {
        "rgba(255,255,255,0.10)"
    } else {
        "rgba(0,0,0,0.10)"
    };
    format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><style>
*{{box-sizing:border-box;margin:0;padding:0;user-select:none}}
html,body{{height:100%;background:{bg};color:{text};font:12.5px/1.35 {font_ui};overflow:hidden}}
.menu{{display:flex;flex-direction:column;height:100%;padding:6px;border:{bw}px solid {border};border-radius:{rad}px;background:{bg};overflow-y:auto;box-shadow:{shadow_card}}}
.mi{{display:flex;align-items:center;justify-content:space-between;gap:8px;padding:7px 10px;border-radius:{rad_sm}px;cursor:pointer;color:{text};transition:background .1s}}
.mi:hover{{background:{hover}}}
.mi.dis{{opacity:.42;pointer-events:none}}
.mi.danger{{color:#f87171}}
.mi.danger:hover{{background:rgba(248,113,113,.14)}}
.chk{{font-size:11px;color:{accent};font-weight:700}}
.sep{{height:1px;background:{border};margin:5px 6px}}
.grp-lbl{{font-size:11px;color:{muted};padding:3px 10px 4px}}
.dots{{display:flex;align-items:center;gap:6px;padding:2px 10px 5px}}
.dot{{width:18px;height:18px;border-radius:999px;border:2px solid transparent;cursor:pointer;display:flex;align-items:center;justify-content:center;font-size:10px;color:{muted};background:{card};transition:transform .1s}}
.dot:hover{{transform:scale(1.14)}}
.dot.sel{{border-color:{text};box-shadow:0 0 0 1px {bg} inset}}
</style></head><body>
<div class="menu">{body_html}</div>
<script>function send(m){{if(window.chrome&&window.chrome.webview)window.chrome.webview.postMessage(m);}}</script>
</body></html>"#
    )
}

fn render_group_dots(cur_group: u8, cmd_prefix: &str, en: bool) -> String {
    let dots = [
        (0u8, "", if en { "None" } else { "Tanpa warna" }),
        (1, "#6366f1", "Indigo"),
        (2, "#10b981", if en { "Emerald" } else { "Hijau" }),
        (3, "#f59e0b", if en { "Amber" } else { "Kuning" }),
        (4, "#f43f5e", if en { "Rose" } else { "Merah muda" }),
        (5, "#06b6d4", if en { "Cyan" } else { "Biru muda" }),
    ];
    let mut out = String::from(r#"<div class="dots">"#);
    for (ci, color, title) in dots {
        let sel = if cur_group == ci { " sel" } else { "" };
        if ci == 0 {
            out.push_str(&format!(
                r#"<button class="dot{sel}" title="{title}" onclick="send('{cmd_prefix}0')">×</button>"#
            ));
        } else {
            out.push_str(&format!(
                r#"<button class="dot{sel}" style="background:{color}" title="{title}" onclick="send('{cmd_prefix}{ci}')"></button>"#
            ));
        }
    }
    out.push_str("</div>");
    out
}

/// Render HTML Menu Cepat (`...`) sinkron tema Launara.
pub fn render_quick_menu_html(app: &App) -> String {
    let en = app.language.is_en();
    let cur_group = app.tabs.get(app.active).map(|t| t.group_color).unwrap_or(0);
    let dots = render_group_dots(cur_group, "qm:group:", en);
    let fs_chk = if app.zen_mode {
        r#"<span class="chk">✓</span>"#
    } else {
        ""
    };
    let ext_chk = if app.panel_open && app.panel_tab == PanelTab::Ekstensi {
        r#"<span class="chk">✓</span>"#
    } else {
        ""
    };
    let ai_chk = if app.panel_open && app.panel_tab == PanelTab::Ai {
        r#"<span class="chk">✓</span>"#
    } else {
        ""
    };
    let set_chk = if app.settings_open {
        r#"<span class="chk">✓</span>"#
    } else {
        ""
    };
    let split_chk = if app.split_index().is_some() {
        r#"<span class="chk">✓</span>"#
    } else {
        ""
    };
    let body = format!(
        r#"<div class="mi" onclick="send('qm:palette')"><span>{}</span><span style="opacity:.6;font-size:11px">Ctrl+Shift+P</span></div>
<div class="mi" onclick="send('qm:split')"><span>{}</span>{split_chk}</div>
<div class="sep"></div>
<div class="mi" onclick="send('qm:burn')"><span>{}</span></div>
<div class="mi" onclick="send('qm:private')"><span>{}</span></div>
<div class="mi" onclick="send('qm:reopen')"><span>{}</span></div>
<div class="mi" onclick="send('qm:history')"><span>{}</span><span style="opacity:.6;font-size:11px">Ctrl+H</span></div>
<div class="sep"></div>
<div class="grp-lbl">{}</div>
{dots}
<div class="sep"></div>
<div class="mi" onclick="send('qm:reader')"><span>{}</span></div>
<div class="mi" onclick="send('qm:pip')"><span>{}</span></div>
<div class="mi" onclick="send('qm:fullscreen')"><span>{}</span>{fs_chk}</div>
<div class="mi" onclick="send('qm:print')"><span>{}</span></div>
<div class="sep"></div>
<div class="mi" onclick="send('qm:kapsul')"><span>{}</span></div>
<div class="mi" onclick="send('qm:ai')"><span>{}</span>{ai_chk}</div>
<div class="mi" onclick="send('qm:extensions')"><span>{}</span>{ext_chk}</div>
<div class="mi" onclick="send('qm:report_bug')"><span>{}</span></div>
<div class="mi" onclick="send('qm:settings')"><span>{}</span>{set_chk}</div>"#,
        if en {
            "Command Palette"
        } else {
            "Palet Perintah"
        },
        if en {
            "Split View (Side-by-Side)"
        } else {
            "Split View (2 Tab Berdampingan)"
        },
        if en {
            "New Burn Tab (temporary)"
        } else {
            "Buka Burn Tab (sementara)"
        },
        if en {
            "New Private Window"
        } else {
            "Jendela Privat Baru"
        },
        if en {
            "Reopen Closed Tab"
        } else {
            "Buka Kembali Tab Tertutup"
        },
        if en {
            "History & Trail"
        } else {
            "Riwayat & Jejak"
        },
        if en {
            "Active Tab Group Color"
        } else {
            "Warna Grup Tab Aktif"
        },
        if en {
            "Reader Mode"
        } else {
            "Mode Baca (Reader)"
        },
        if en {
            "Picture-in-Picture (Video)"
        } else {
            "Video Mengambang (PiP)"
        },
        if en {
            "FullScreen Mode"
        } else {
            "Mode FullScreen"
        },
        if en {
            "Print Page..."
        } else {
            "Cetak Halaman..."
        },
        if en {
            "Capture Evidence Capsule"
        } else {
            "Tangkap Kapsul Bukti"
        },
        if en { "AI Panel" } else { "Panel AI" },
        if en { "Extensions" } else { "Ekstensi" },
        if en { "Report Bug" } else { "Laporkan Bug" },
        if en { "Settings" } else { "Pengaturan" },
    );
    popover_shell_html(app, &body)
}

/// Render HTML kartu popup Pelaporan Bug / Diagnostik sinkron tema Launara.
pub fn render_bug_report_popover_html(
    app: &App,
    auto_incident: bool,
    diag_preview: &str,
) -> String {
    let en = app.language.is_en();
    let title = if auto_incident {
        if en {
            "Launara detected an issue"
        } else {
            "Launara mendeteksi kendala teknis"
        }
    } else if en {
        "Report a Bug"
    } else {
        "Laporkan Bug"
    };
    let sub = if en {
        "Share non-personal diagnostics (no URLs, history, or personal data)."
    } else {
        "Info diagnostik tanpa URL, riwayat, atau data pribadi."
    };
    let btn_gh = if en {
        "Report on GitHub"
    } else {
        "Laporkan ke GitHub"
    };
    let btn_copy = if en { "Copy Info" } else { "Salin Info" };
    let btn_close = if en { "Close" } else { "Tutup" };
    let body = format!(
        r#"<div style="padding:10px 10px 8px;display:flex;flex-direction:column;gap:8px">
  <div style="font-size:13px;font-weight:700">{title}</div>
  <div style="font-size:11px;opacity:.75;line-height:1.35">{sub}</div>
  <pre style="margin:0;padding:8px;border-radius:6px;background:rgba(127,127,127,.12);font-size:10.5px;line-height:1.35;max-height:150px;overflow:auto;white-space:pre-wrap;word-break:break-word">{}</pre>
  <div style="display:flex;gap:6px;justify-content:flex-end;padding-top:2px">
    <button onclick="send('bug:close')" style="padding:6px 10px;border-radius:6px;border:1px solid rgba(127,127,127,.35);background:transparent;color:inherit;font-size:11px;cursor:pointer">{btn_close}</button>
    <button onclick="send('bug:copy')" style="padding:6px 10px;border-radius:6px;border:1px solid rgba(127,127,127,.35);background:transparent;color:inherit;font-size:11px;cursor:pointer">{btn_copy}</button>
    <button onclick="send('bug:github')" style="padding:6px 12px;border-radius:6px;border:none;background:#e4e4e7;color:#111113;font-size:11px;font-weight:600;cursor:pointer">{btn_gh}</button>
  </div>
</div>"#,
        esc(diag_preview)
    );
    popover_shell_html(app, &body)
}

/// Render HTML Menu Klik Kanan Tab sinkron tema Launara.
pub fn render_tab_menu_html(app: &App, index: usize) -> String {
    let en = app.language.is_en();
    let Some(tab) = app.tabs.get(index) else {
        return popover_shell_html(app, "");
    };
    let pinned = tab.pinned;
    let muted = tab.muted;
    let is_active = index == app.active;
    let is_split = app.split_index() == Some(index);
    let cur_group = tab.group_color;
    let cur_folder = tab.folder_id;
    let cur_ruang = tab.ruang;
    let other_folders: Vec<(usize, String)> = app
        .folders
        .iter()
        .filter(|f| f.ruang == cur_ruang && f.id != cur_folder)
        .map(|f| (f.id, f.name.clone()))
        .collect();
    let other_ruangs: Vec<(usize, String)> = app
        .ruangs
        .iter()
        .filter(|r| r.id != cur_ruang)
        .map(|r| (r.id, r.name.clone()))
        .collect();

    let mut body = format!(
        r#"<div class="mi" onclick="send('tm:pin:{index}')"><span>{}</span></div>
<div class="mi{split_cls}" onclick="send('tm:split:{index}')"><span>{}</span></div>
<div class="mi" onclick="send('tm:dup:{index}')"><span>{}</span></div>
<div class="mi" onclick="send('tm:mute:{index}')"><span>{}</span></div>
<div class="mi{sleep_cls}" onclick="send('tm:sleep:{index}')"><span>{}</span></div>
<div class="sep"></div>
<div class="grp-lbl">{}</div>
{}
<div class="mi" onclick="send('tm:burn')"><span>{}</span></div>"#,
        match (pinned, en) {
            (true, false) => "Lepas pin tab",
            (true, true) => "Unpin tab",
            (false, false) => "Pin tab",
            (false, true) => "Pin tab",
        },
        match (is_split, en) {
            (true, true) => "Close Split View",
            (true, false) => "Tutup Split View",
            (false, true) => "Open in Split View",
            (false, false) => "Buka di Split View",
        },
        if en { "Duplicate tab" } else { "Duplikat tab" },
        match (muted, en) {
            (true, false) => "Bunyikan tab",
            (true, true) => "Unmute tab",
            (false, false) => "Bisukan tab",
            (false, true) => "Mute tab",
        },
        if en { "Sleep tab" } else { "Tidurkan tab" },
        if en {
            "Tab Group Color"
        } else {
            "Warna Grup Tab"
        },
        render_group_dots(cur_group, &format!("tm:group:{index}:"), en),
        if en {
            "New Burn Tab (temporary)"
        } else {
            "Buka Burn Tab (sementara)"
        },
        split_cls = if is_active { " dis" } else { "" },
        sleep_cls = if is_active || is_split { " dis" } else { "" },
    );

    body.push_str(r#"<div class="sep"></div>"#);
    body.push_str(&format!(
        r#"<div class="mi" onclick="send('tm:newfolder:{index}')"><span>{}</span></div>"#,
        if en {
            "New Folder from Tab"
        } else {
            "Buat Folder Baru"
        }
    ));
    for (fid, fname) in other_folders {
        let lbl = if en {
            format!("Add to {}", esc(&fname))
        } else {
            format!("Masukkan ke {}", esc(&fname))
        };
        body.push_str(&format!(
            r#"<div class="mi" onclick="send('tm:tofolder:{index}:{fid}')"><span>{lbl}</span></div>"#
        ));
    }
    if cur_folder != 0 {
        body.push_str(&format!(
            r#"<div class="mi" onclick="send('tm:tofolder:{index}:0')"><span>{}</span></div>"#,
            if en {
                "Remove from Folder"
            } else {
                "Keluarkan dari Folder"
            }
        ));
    }

    if !other_ruangs.is_empty() {
        body.push_str(r#"<div class="sep"></div>"#);
        for (rid, name) in other_ruangs {
            let lbl = if en {
                format!("Move to {}", esc(&name))
            } else {
                format!("Pindah ke Ruang {}", esc(&name))
            };
            body.push_str(&format!(
                r#"<div class="mi" onclick="send('tm:move:{index}:{rid}')"><span>{lbl}</span></div>"#
            ));
        }
    }

    body.push_str(&format!(
        r#"<div class="sep"></div>
<div class="mi" onclick="send('tm:close_others:{index}')"><span>{}</span></div>
<div class="mi danger" onclick="send('tm:close:{index}')"><span>{}</span></div>"#,
        if en {
            "Close other tabs"
        } else {
            "Tutup tab lain"
        },
        if en { "Close tab" } else { "Tutup tab" },
    ));
    popover_shell_html(app, &body)
}

/// Menu klik kanan pada header folder tab — sinkron tema.
pub fn render_folder_menu_html(app: &App, folder_id: usize) -> String {
    let en = app.language.is_en();
    let Some(folder) = app.folders.iter().find(|f| f.id == folder_id) else {
        return popover_shell_html(app, "");
    };
    let members: Vec<&crate::app::Tab> = app
        .tabs
        .iter()
        .filter(|t| t.ruang == folder.ruang && !t.pinned && t.folder_id == folder_id)
        .collect();
    let audio_members: Vec<&&crate::app::Tab> = members
        .iter()
        .filter(|t| t.playing_audio || t.muted)
        .collect();
    let has_audio = !audio_members.is_empty();
    let all_muted = has_audio && audio_members.iter().all(|t| t.muted);

    let newtab_lbl = if en {
        "New tab in folder"
    } else {
        "Tab baru di folder"
    };
    let toggle_lbl = match (folder.collapsed, en) {
        (true, true) => "Expand folder",
        (true, false) => "Buka folder",
        (false, true) => "Collapse folder",
        (false, false) => "Lipat folder",
    };
    let rename_lbl = if en {
        "Rename folder"
    } else {
        "Ganti nama folder"
    };
    let sleep_lbl = if en {
        "Sleep tabs in folder (Save RAM)"
    } else {
        "Tidurkan tab folder (Hemat RAM)"
    };
    let mute_lbl = match (all_muted, en) {
        (true, true) => "Unmute folder audio",
        (true, false) => "Nyalakan suara folder",
        (false, true) => "Mute folder audio",
        (false, false) => "Bisukan suara folder",
    };
    let color_lbl = if en { "Folder Color" } else { "Warna Folder" };
    let delete_lbl = if en {
        "Ungroup folder (keep tabs)"
    } else {
        "Lepas folder (simpan tab)"
    };
    let closeall_lbl = if en {
        "Close all tabs in folder"
    } else {
        "Tutup semua tab folder"
    };

    let mut body = format!(
        r#"<div class="mi" onclick="send('fm:newtab:{folder_id}')"><span>{newtab_lbl}</span></div>
<div class="mi" onclick="send('fm:toggle:{folder_id}')"><span>{toggle_lbl}</span></div>
<div class="mi" onclick="send('fm:rename:{folder_id}')"><span>{rename_lbl}</span></div>
<div class="sep"></div>
<div class="mi" onclick="send('fm:sleep:{folder_id}')"><span>{sleep_lbl}</span></div>"#
    );
    if has_audio {
        body.push_str(&format!(
            r#"
<div class="mi" onclick="send('fm:mute:{folder_id}')"><span>{mute_lbl}</span></div>"#
        ));
    }
    let other_ruangs: Vec<_> = app
        .ruangs
        .iter()
        .filter(|r| r.id != folder.ruang)
        .take(4)
        .collect();
    if !other_ruangs.is_empty() {
        let move_hdr = if en {
            "Move to Space"
        } else {
            "Pindah ke Ruang"
        };
        body.push_str(&format!(
            r#"
<div class="sep"></div>
<div class="grp-lbl">{move_hdr}</div>"#
        ));
        for rg in other_ruangs {
            let rname = esc(&rg.name);
            let rid = rg.id;
            body.push_str(&format!(
                r#"
<div class="mi" onclick="send('fm:move:{folder_id}:{rid}')"><span>{rname}</span></div>"#
            ));
        }
    }
    let icon_lbl = if en { "Folder Icon" } else { "Ikon Folder" };
    let icon_items: [(u8, &str, &str, &str); 10] = [
        (0, "Folder", "Folder", "<path d='M2 4.5h4.2l1.4 1.5H14v7H2z'/>"),
        (1, "Bintang", "Star", "<path d='M8 2l1.8 3.7L14 6.3l-3 2.9.7 4.1L8 11.4 4.3 13.3l.7-4.1-3-2.9 4.2-.6z'/>"),
        (2, "Kilau", "Sparkle", "<path d='M8 1.8L9.6 6.4 14.2 8 9.6 9.6 8 14.2 6.4 9.6 1.8 8 6.4 6.4z'/>"),
        (3, "Musik", "Music", "<path d='M6 12.2V4.5l7-1.5v7.7'/><circle cx='4.5' cy='12.2' r='1.5'/><circle cx='11.5' cy='10.7' r='1.5'/>"),
        (4, "Catatan", "Notes", "<rect x='3' y='2.5' width='10' height='11' rx='2'/><path d='M5.5 6h5M5.5 9h5'/>"),
        (5, "Waktu", "Clock", "<circle cx='8' cy='8' r='5.8'/><path d='M8 4.8V8l2.4 1.6'/>"),
        (6, "Pantau", "Watch", "<path d='M1.8 8s2.4-4 6.2-4 6.2 4 6.2 4-2.4 4-6.2 4-6.2-4-6.2-4z'/><circle cx='8' cy='8' r='1.6'/>"),
        (7, "Perisai", "Shield", "<path d='M8 2.2l5 2v3.6c0 3-2.1 5.2-5 6-2.9-.8-5-3-5-6V4.2z'/>"),
        (8, "Daun", "Leaf", "<path d='M13 3C7 3 3.5 6.5 3.5 12.5c6 0 9.5-3.5 9.5-9.5z'/><path d='M3.5 12.5L9 7'/>"),
        (9, "Pin", "Pin", "<path d='M9.5 2.5l4 4-2.2 2.2.8 3.2-2.6-2.6-4.5 4.2 4.2-4.5-2.6-2.6 3.2.8z'/>"),
    ];
    let mut icons_html = String::from(
        "<div style=\"display:grid;grid-template-columns:repeat(5,1fr);gap:4px;padding:2px 6px 4px\">",
    );
    for (idx, id_t, en_t, svg_inner) in icon_items {
        let title = if en { en_t } else { id_t };
        let active_st = if folder.icon == idx {
            "background:var(--hover);border-color:var(--accent);color:var(--text)"
        } else {
            "background:transparent;border-color:transparent;color:var(--muted)"
        };
        icons_html.push_str(&format!(
            "<button title=\"{title}\" onclick=\"send('fm:icon:{folder_id}:{idx}')\" style=\"height:26px;border-radius:6px;border:1px solid transparent;cursor:pointer;display:flex;align-items:center;justify-content:center;{active_st}\"><svg width=\"14\" height=\"14\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{svg_inner}</svg></button>"
        ));
    }
    icons_html.push_str("</div>");
    let emoji_items: [(u8, &str); 10] = [
        (10, "📁"),
        (11, "⭐"),
        (12, "💻"),
        (13, "🎵"),
        (14, "📚"),
        (15, "🎮"),
        (16, "🔥"),
        (17, "💼"),
        (18, "❤️"),
        (19, "🌐"),
    ];
    icons_html.push_str(
        "<div style=\"display:grid;grid-template-columns:repeat(5,1fr);gap:4px;padding:0 6px 4px\">",
    );
    for (idx, em) in emoji_items {
        let active_st = if folder.icon == idx {
            "background:var(--hover);border-color:var(--accent)"
        } else {
            "background:transparent;border-color:transparent"
        };
        icons_html.push_str(&format!(
            "<button onclick=\"send('fm:icon:{folder_id}:{idx}')\" style=\"height:26px;border-radius:6px;border:1px solid transparent;cursor:pointer;font-size:13px;line-height:1;display:flex;align-items:center;justify-content:center;{active_st}\">{em}</button>"
        ));
    }
    icons_html.push_str("</div>");

    body.push_str(&format!(
        r#"
<div class="sep"></div>
<div class="grp-lbl">{color_lbl}</div>
{}
<div class="grp-lbl">{icon_lbl}</div>
{icons_html}
<div class="sep"></div>
<div class="mi" onclick="send('fm:delete:{folder_id}')"><span>{delete_lbl}</span></div>
<div class="mi danger" onclick="send('fm:closeall:{folder_id}')"><span>{closeall_lbl}</span></div>"#,
        render_group_dots(folder.color, &format!("fm:color:{folder_id}:"), en),
    ));
    popover_shell_html(app, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_js_attr_prevents_single_quote_onclick_breakout() {
        let payload = "ext');alert(\"xss\");//\\";
        let safe = esc_js_attr(payload);
        // Must escape single quote with backslash (NOT &#39;, which HTML attribute parser decodes back to ')
        assert!(!safe.contains("&#39;"));
        assert!(safe.contains("\\'"));
        assert!(safe.contains("\\\\"));
        assert!(safe.contains("&quot;"));
    }

    #[test]
    fn history_date_group_buckets() {
        let now = 1_000_000u64;
        assert_eq!(history_date_group(now - 60, now, true), "Today");
        assert_eq!(history_date_group(now - 100_000, now, true), "Yesterday");
        assert_eq!(history_date_group(now - 300_000, now, true), "This Week");
        assert_eq!(history_date_group(now - 900_000, now, true), "Older");
        assert_eq!(history_date_group(now - 60, now, false), "Hari Ini");
        assert_eq!(history_date_group(now - 100_000, now, false), "Kemarin");
        assert_eq!(history_date_group(now - 300_000, now, false), "Minggu Ini");
        assert_eq!(history_date_group(now - 900_000, now, false), "Lebih Lama");
    }
}
