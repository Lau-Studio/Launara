//! Halaman Beranda Speed Dial internal (`launara://home`) — 100% clean-room.
//! Sinkron 8 tema Launara & bahasa EN/ID, mendukung wallpaper/ilustrasi kustom
//! (mis. hasil generate Gemini) dari `<data_dir>/wallpaper.{png,jpg,jpeg,webp}`.

use std::path::Path;

use crate::settings::SearchEngine;
use crate::store::Bookmark;
use crate::theme::Colors;

pub const HOME_URL: &str = "launara://home";

fn hex(c: u32) -> String {
    format!("#{:06x}", c & 0xffffff)
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Encode bytes menjadi base64 standar (tanpa crate eksternal) untuk wallpaper lokal.
fn b64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Cari wallpaper kustom di `<data_dir>/wallpaper.{png,jpg,jpeg,webp}` (maks 6 MB).
fn load_wallpaper_css(data_dir: Option<&Path>) -> String {
    let Some(dir) = data_dir else {
        return String::new();
    };
    for (ext, mime) in [
        ("png", "image/png"),
        ("jpg", "image/jpeg"),
        ("jpeg", "image/jpeg"),
        ("webp", "image/webp"),
    ] {
        let p = dir.join(format!("wallpaper.{ext}"));
        if let Ok(meta) = std::fs::metadata(&p) {
            if meta.len() > 0 && meta.len() <= 6 * 1024 * 1024 {
                if let Ok(bytes) = std::fs::read(&p) {
                    let b64 = b64_encode(&bytes);
                    return format!(
                        "background-image:linear-gradient(rgba(0,0,0,.42),rgba(0,0,0,.58)),url('data:{mime};base64,{b64}');background-size:cover;background-position:center;"
                    );
                }
            }
        }
    }
    String::new()
}

/// Render HTML halaman Beranda Speed Dial sinkron tema & bahasa.
pub fn render_home_html(
    c: &Colors,
    en: bool,
    search: SearchEngine,
    ruang_name: &str,
    bookmarks: &[Bookmark],
    blocked_count: u64,
    data_dir: Option<&Path>,
) -> String {
    let default_dials = [
        ("Wikipedia", "https://www.wikipedia.org/"),
        ("GitHub", "https://github.com/"),
        ("YouTube", "https://www.youtube.com/"),
        ("DuckDuckGo", "https://duckduckgo.com/"),
        ("MDN Web Docs", "https://developer.mozilla.org/"),
        ("Rust", "https://www.rust-lang.org/"),
    ];
    let mut tiles = String::new();
    let mut count = 0usize;
    for b in bookmarks.iter().take(12) {
        if !b.url.starts_with("http://") && !b.url.starts_with("https://") {
            continue;
        }
        let ch = esc(&b
            .title
            .chars()
            .next()
            .unwrap_or('•')
            .to_ascii_uppercase()
            .to_string());
        tiles.push_str(&format!(
            r#"<a class="tile" href="{url}"><span class="ico">{ch}</span><span class="lbl">{title}</span></a>"#,
            url = esc(&b.url),
            title = esc(&b.title),
        ));
        count += 1;
    }
    if count == 0 {
        for (title, url) in default_dials {
            let ch = title.chars().next().unwrap_or('•');
            tiles.push_str(&format!(
                r#"<a class="tile" href="{url}"><span class="ico">{ch}</span><span class="lbl">{title}</span></a>"#,
            ));
        }
    }

    let (action_url, q_param) = match search {
        SearchEngine::DuckDuckGo => ("https://duckduckgo.com/", "q"),
        SearchEngine::Google => ("https://www.google.com/search", "q"),
        SearchEngine::Brave => ("https://search.brave.com/search", "q"),
        SearchEngine::Startpage => ("https://www.startpage.com/sp/search", "query"),
    };
    let placeholder = if en {
        format!("Search with {} or enter URL...", search.name())
    } else {
        format!("Cari dengan {} atau ketik alamat...", search.name())
    };
    let stat_line = if en {
        format!(
            "Space: <b>{}</b> · Trackers blocked: <b>{blocked_count}</b> · Tip: <code>Ctrl+Shift+P</code> Palette · <code>Ctrl+Shift+S</code> Split",
            esc(ruang_name)
        )
    } else {
        format!(
            "Ruang: <b>{}</b> · Pelacak diblokir: <b>{blocked_count}</b> · Tips: <code>Ctrl+Shift+P</code> Palette · <code>Ctrl+Shift+S</code> Split",
            esc(ruang_name)
        )
    };
    let wallpaper_css = load_wallpaper_css(data_dir);

    format!(
        r#"<!doctype html><!--launara-home--><html><head><meta charset="utf-8"><title>Launara</title><style>
*{{box-sizing:border-box}}
html,body{{margin:0;min-height:100vh;background:{bg};color:{text};font-family:"Segoe UI Variable Text","Segoe UI",system-ui,sans-serif;{wallpaper_css}}}
.wrap{{min-height:100vh;display:flex;flex-direction:column;align-items:center;justify-content:center;padding:32px 20px;gap:26px}}
.brand{{display:flex;align-items:center;gap:12px;letter-spacing:.02em}}
.brand svg{{width:34px;height:34px}}
.brand span{{font-size:26px;font-weight:700}}
.search{{width:100%;max-width:560px;display:flex;background:{field};border:1px solid {hover};border-radius:14px;padding:6px 8px 6px 16px;align-items:center;gap:8px;box-shadow:0 8px 28px rgba(0,0,0,.18)}}
.search input{{flex:1;background:transparent;border:0;outline:none;color:{text};font-size:15px;padding:8px 0}}
.search button{{background:{deep};color:#fff;border:1px solid {hover};border-radius:10px;padding:9px 18px;font-size:13.5px;font-weight:600;cursor:pointer;transition:background .12s}}
.search button:hover{{background:{hover}}}
.grid{{width:100%;max-width:560px;display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px}}
@media (max-width:460px){{.grid{{grid-template-columns:repeat(2,minmax(0,1fr))}}}}
.tile{{display:flex;flex-direction:column;align-items:center;gap:8px;padding:16px 10px;border-radius:12px;background:{field};border:1px solid {hover};text-decoration:none;color:{text};transition:transform .12s,border-color .12s}}
.tile:hover{{transform:translateY(-2px);border-color:{accent}}}
.ico{{width:38px;height:38px;border-radius:10px;background:{bar};display:grid;place-items:center;font-weight:700;font-size:16px}}
.lbl{{font-size:12.5px;max-width:100%;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;color:{dim}}}
.meta{{font-size:12px;color:{dim};text-align:center}}
code{{background:{field};padding:2px 6px;border-radius:5px;border:1px solid {hover};font-size:11px}}
</style></head><body><div class="wrap">
<div class="brand">
  <svg viewBox="0 0 32 32" fill="none" stroke="{text}" stroke-width="2.1" stroke-linecap="round">
    <circle cx="16" cy="16" r="7.5"/>
    <line x1="16" y1="8.5" x2="16" y2="23.5"/>
    <line x1="8.5" y1="16" x2="23.5" y2="16"/>
    <path d="M 19 4.5 A 12 12 0 1 0 27.5 13.5"/>
    <circle cx="25.5" cy="7.5" r="2.1" fill="{text}" stroke="none"/>
  </svg>
  <span>Launara</span>
</div>
<form class="search" action="{action_url}" method="GET" onsubmit="var v=this.querySelector('input').value.trim();if(!v)return false;if(!/\s/.test(v)&&(/^https?:\/\//i.test(v)||/^localhost(:\d+)?(\/|$)/i.test(v)||/^([a-z0-9-]+\.)+[a-z]{{2,}}(\/|$)/i.test(v))){{location.href=/^https?:\/\//i.test(v)?v:(/^localhost/i.test(v)?'http://'+v:'https://'+v);return false;}}">
  <input type="text" name="{q_param}" placeholder="{placeholder}" autofocus autocomplete="off">
  <button type="submit">{btn}</button>
</form>
<div class="grid">{tiles}</div>
<div class="meta">{stat_line}</div>
</div></body></html>"#,
        bg = hex(c.bar),
        bar = hex(c.bar),
        field = hex(c.field),
        hover = hex(c.hover),
        text = hex(c.text),
        dim = hex(c.dim),
        accent = hex(c.accent),
        deep = hex(c.deep),
        btn = if en { "Search" } else { "Cari" },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b64_dan_home_html() {
        assert_eq!(b64_encode(b"Launara"), "TGF1bmFyYQ==");
        let c = crate::theme::colors(0);
        let html = render_home_html(
            &c,
            true,
            SearchEngine::DuckDuckGo,
            "Personal",
            &[],
            12,
            None,
        );
        assert!(html.contains("Launara"));
        assert!(html.contains("Wikipedia"));
        assert!(html.contains("12"));
        assert!(html.contains("repeat(3,minmax(0,1fr))"));
    }
}
