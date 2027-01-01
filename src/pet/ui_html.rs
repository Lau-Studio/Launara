//! HTML popover pendamping Launara Pet (`popover_mode = 6`).
//! - Tab 0: Fokus Pomodoro + Pengingat (update hitung mundur via JS tanpa reset input!)
//! - Tab 1: Smart Papan Klip 0ms (URL/Hex Swatch/Kalkulator + Pin persisten + Cari + Quick AI BYOK) & Scratchpad auto-save
//! - Tab 2: Karakter Pet, Ukuran (`Ctrl+Scroll` / slider mulus), Parkir Edge-Peek, & Folder Skin Custom

use crate::app::App;
use crate::pet::{detect_smart_clip, SmartClipKind};
use crate::store;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn rgb_hex(c: u32) -> String {
    format!("#{:06x}", c & 0x00FF_FFFF)
}

fn accent_fg_hex(c: u32) -> &'static str {
    let r = ((c >> 16) & 0xFF) as f32;
    let g = ((c >> 8) & 0xFF) as f32;
    let b = (c & 0xFF) as f32;
    let luma = 0.299 * r + 0.587 * g + 0.114 * b;
    if luma >= 150.0 {
        "#111116"
    } else {
        "#ffffff"
    }
}

pub fn format_remaining(trigger_unix: u64, now_unix: u64, id_lang: bool) -> String {
    if trigger_unix <= now_unix {
        return if id_lang {
            "Selesai".to_string()
        } else {
            "Done".to_string()
        };
    }
    let rem = trigger_unix - now_unix;
    if id_lang {
        if rem >= 3600 {
            format!("{}j {}m", rem / 3600, (rem % 3600) / 60)
        } else if rem >= 60 {
            format!("{}m {}d", rem / 60, rem % 60)
        } else {
            format!("{}d", rem)
        }
    } else if rem >= 3600 {
        format!("{}h {}m", rem / 3600, (rem % 3600) / 60)
    } else if rem >= 60 {
        format!("{}m {}s", rem / 60, rem % 60)
    } else {
        format!("{}s", rem)
    }
}

pub fn render_pet_popover_html(app: &App) -> String {
    let t = app.active_colors();
    let id_lang = !app.language.is_en();
    let now = store::now_unix();
    let tab = app.pet.active_popover_tab;

    let bg = rgb_hex(t.bar);
    let bg_card = rgb_hex(t.field);
    let fg = rgb_hex(t.text);
    let muted = rgb_hex(t.dim);
    let accent = rgb_hex(t.accent);
    let accent_fg = accent_fg_hex(t.accent);
    let border = rgb_hex(t.border_subtle);

    let tab_rem_lbl = if id_lang {
        "Fokus & Timer"
    } else {
        "Focus & Timer"
    };
    let tab_clip_lbl = if id_lang {
        "Klip & Catatan"
    } else {
        "Clip & Notes"
    };
    let tab_pet_lbl = "Pet";

    let body = match tab {
        1 => {
            let active_burn = app.tabs.get(app.active).is_some_and(|tb| tb.burn);
            let mut list = String::new();
            if app.pet.clipboard.is_empty() {
                list.push_str(&format!(
                    "<div class='empty'>{}</div>",
                    if id_lang {
                        "Belum ada salinan lokal. InPrivate, Burn Tab, & password manager tidak direkam."
                    } else {
                        "No local clipboard history yet. InPrivate, Burn Tabs, & password managers are excluded."
                    }
                ));
            } else {
                for (i, item) in app.pet.clipboard.iter().enumerate() {
                    let pin_cls = if item.pinned {
                        "btn primary"
                    } else {
                        "btn ghost"
                    };
                    let pin_icon = if item.pinned { "★" } else { "☆" };
                    let (smart_prefix, smart_btn) = match detect_smart_clip(&item.text) {
                        SmartClipKind::HexColor(hex) => (
                            format!("<span class='swatch' style='background:{hex}'></span>"),
                            String::new(),
                        ),
                        SmartClipKind::MathResult(val) => (
                            String::new(),
                            format!(
                                "<button class='btn primary' style='padding:4px 7px' onclick=\"send('pet:clip:copy_val:{}')\" title='{}'>= {}</button>",
                                esc(&val),
                                if id_lang { "Salin hasil" } else { "Copy result" },
                                esc(&val)
                            ),
                        ),
                        SmartClipKind::Url(_) => (
                            String::new(),
                            format!(
                                "<button class='btn ghost' style='padding:4px 7px' onclick=\"send('pet:clip:open:{i}')\" title='{}'>↗</button>",
                                if id_lang { "Buka tab" } else { "Open tab" }
                            ),
                        ),
                        SmartClipKind::Plain => (String::new(), String::new()),
                    };
                    list.push_str(&format!(
                        "<div class='row clip-item' data-q='{}'>\
                           {smart_prefix}<div class='txt' title='{}'>{}</div>\
                           {smart_btn}\
                           <button class='{pin_cls}' style='padding:4px 7px' onclick=\"send('pet:clip:pin:{i}')\" title='Pin'>{pin_icon}</button>\
                           <button class='btn' onclick=\"send('pet:clip:copy:{i}')\">{}</button>\
                         </div>",
                        esc(&item.preview.to_lowercase()),
                        esc(&item.preview),
                        esc(&item.preview),
                        if id_lang { "Salin" } else { "Copy" }
                    ));
                }
            }
            let search_ph = if id_lang {
                "Cari papan klip..."
            } else {
                "Search clipboard..."
            };
            let note_block = if app.is_private {
                format!(
                    "<div class='meta'>{}</div>",
                    if id_lang {
                        "Catatan cepat & AI dinonaktifkan di Mode InPrivate."
                    } else {
                        "Scratchpad & AI are disabled in InPrivate mode."
                    }
                )
            } else {
                let note_lbl = if id_lang {
                    "Catatan Cepat (auto-simpan lokal):"
                } else {
                    "Quick Scratchpad (local auto-save):"
                };
                let note_ph = if id_lang {
                    "Tulis catatan singkat di sini..."
                } else {
                    "Jot down a quick note..."
                };
                let ai_block = if !active_burn && crate::ai_byok::has_api_key() {
                    let ai_btn = if app.pet.ai_loading {
                        if id_lang {
                            "Berpikir..."
                        } else {
                            "Thinking..."
                        }
                    } else if id_lang {
                        "✦ Ringkas Klip Terakhir (AI)"
                    } else {
                        "✦ Summarize Latest Clip (AI)"
                    };
                    let ai_out = if app.pet.ai_reply.is_empty() {
                        String::new()
                    } else {
                        format!("<div class='ai-out'>{}</div>", esc(&app.pet.ai_reply))
                    };
                    format!(
                        "<div style='margin-top:6px'>\
                           <button class='btn primary' style='width:100%' onclick=\"send('pet:ai:summarize')\">{ai_btn}</button>\
                           {ai_out}\
                         </div>"
                    )
                } else {
                    String::new()
                };
                format!(
                    "<div class='sec-head' style='margin-top:8px'><span>{note_lbl}</span></div>\
                     <textarea id='pnote' rows='2' placeholder='{note_ph}' oninput='debouncedNote(this.value)' onblur='flushNote(this.value)'>{}</textarea>{ai_block}",
                    esc(&app.pet.data.note)
                )
            };
            format!(
                "<div class='sec-head'><span>{} ({})</span><button class='btn ghost' onclick=\"send('pet:clip:clear')\">{}</button></div>\
                 <input type='text' placeholder='{search_ph}' oninput='filterClips(this.value)' style='width:100%;margin-bottom:6px' />\
                 <div class='list' style='max-height:132px'>{list}</div>\
                 {note_block}",
                if id_lang {
                    "Smart Klip Lokal"
                } else {
                    "Smart Local Clip"
                },
                app.pet.clipboard.len(),
                if id_lang { "Bersihkan" } else { "Clear" }
            )
        }
        2 => {
            let calm_lbl = if app.pet.calm_mode {
                if id_lang {
                    "Mode Tenang: Aktif"
                } else {
                    "Calm Mode: On"
                }
            } else if id_lang {
                "Mode Tenang: Mati"
            } else {
                "Calm Mode: Off"
            };
            let hide_lbl = if id_lang {
                "Sembunyikan Pet"
            } else {
                "Hide Pet"
            };
            let stats_lbl = if id_lang {
                format!(
                    "Sesi fokus: {} · Pengingat: {} · Drop file ke Pet untuk buka tab",
                    app.pet.data.pattern.focus_sessions, app.pet.data.pattern.reminders_completed
                )
            } else {
                format!(
                    "Focus: {} · Reminders: {} · Drop any file onto Pet to open",
                    app.pet.data.pattern.focus_sessions, app.pet.data.pattern.reminders_completed
                )
            };
            let pct = (app.pet.data.pet_scale * 100.0).round() as i32;
            let skin = app.pet.data.skin;
            let skin_lbl = if id_lang {
                "Ganti Karakter Pet:"
            } else {
                "Switch Pet Character:"
            };
            let size_prefix = if id_lang { "Ukuran Pet" } else { "Pet Size" };
            let size_hint = if id_lang {
                "Ctrl+Scroll di Pet"
            } else {
                "Ctrl+Scroll on Pet"
            };
            let ledge_lbl = if id_lang {
                "Posisi & Parkir:"
            } else {
                "Position & Dock:"
            };
            let btn_floor = if id_lang {
                "Lantai Bawah"
            } else {
                "Bottom Floor"
            };
            let btn_spaces = if id_lang {
                "Garis Spaces"
            } else {
                "Spaces Line"
            };
            let btn_peek = if app.pet.edge_peek != 0 {
                if id_lang {
                    "Keluar Tepi"
                } else {
                    "Unpeek"
                }
            } else if id_lang {
                "Parkir Tepi"
            } else {
                "Edge Peek"
            };
            let btn_skin_dir = if id_lang {
                "Folder Skin Custom"
            } else {
                "Custom Skin Folder"
            };
            let s_cls = |idx: u8| if skin == idx { "chip on" } else { "chip" };
            format!(
                "<div class='card'>\
                   <div class='meta' style='padding:0 0 6px 0'>{skin_lbl}</div>\
                   <div class='presets' style='margin:0;flex-wrap:wrap'>\
                     <button class='{s0}' onclick=\"send('pet:skin:0')\">Sora</button>\
                     <button class='{s1}' onclick=\"send('pet:skin:1')\">Ren</button>\
                     <button class='{s2}' onclick=\"send('pet:skin:2')\">Kai</button>\
                     <button class='{s3}' onclick=\"send('pet:skin:3')\">Sera</button>\
                     <button class='{s4}' onclick=\"send('pet:skin:4')\">Noel</button>\
                   </div>\
                 </div>\
                 <div class='card'>\
                   <div class='meta' style='padding:0 0 6px 0'>{size_prefix} (<span id='spct'>{pct}%</span>) · {size_hint}</div>\
                   <input id='srange' type='range' min='70' max='200' step='5' value='{pct}' style='width:100%' oninput=\"document.getElementById('spct').textContent=this.value+'%';send('pet:scale:'+(this.value/100))\" onchange=\"send('pet:scale_commit:'+(this.value/100))\" />\
                   <div class='presets' style='margin:6px 0 0 0'>\
                     <button class='chip' onclick=\"setScaleBtn(80)\">S</button>\
                     <button class='chip' onclick=\"setScaleBtn(100)\">M</button>\
                     <button class='chip' onclick=\"setScaleBtn(130)\">L</button>\
                     <button class='chip' onclick=\"setScaleBtn(160)\">XL</button>\
                     <button class='chip' onclick=\"setScaleBtn(190)\">XXL</button>\
                   </div>\
                 </div>\
                 <div class='card'>\
                   <div class='meta' style='padding:0 0 6px 0'>{ledge_lbl}</div>\
                   <div class='presets' style='margin:0'>\
                     <button class='chip' onclick=\"send('pet:ledge:0')\">{btn_floor}</button>\
                     <button class='chip' onclick=\"send('pet:ledge:1')\">{btn_spaces}</button>\
                     <button class='chip' onclick=\"send('pet:peek:toggle')\">{btn_peek}</button>\
                   </div>\
                 </div>\
                 <div class='meta' style='padding:0 2px 6px 2px'>{stats_lbl}</div>\
                 <div class='actions' style='margin-bottom:6px'>\
                   <button class='btn primary' onclick=\"send('pet:calm:toggle')\">{calm_lbl}</button>\
                   <button class='btn ghost' onclick=\"send('pet:open_skin_dir')\">{btn_skin_dir}</button>\
                 </div>\
                 <div class='actions'>\
                   <button class='btn ghost' onclick=\"send('pet:hide')\">{hide_lbl}</button>\
                 </div>",
                s0 = s_cls(0),
                s1 = s_cls(1),
                s2 = s_cls(2),
                s3 = s_cls(3),
                s4 = s_cls(4),
            )
        }
        _ => {
            let pomo_block = if app.pet.pomodoro_end_unix > now {
                let rem = format_remaining(app.pet.pomodoro_end_unix, now, id_lang);
                format!(
                    "<div class='card' style='display:flex;align-items:center;justify-content:space-between;gap:8px'>\
                       <span>🍅 <b>{}</b> (<span id='pomo_rem'>{rem}</span>)</span>\
                       <button class='btn ghost' onclick=\"send('pet:pomo:stop')\">{}</button>\
                     </div>",
                    if id_lang {
                        "Fokus Aktif"
                    } else {
                        "Focus Active"
                    },
                    if id_lang { "Hentikan" } else { "Stop" }
                )
            } else {
                "<div class='card' style='display:flex;align-items:center;justify-content:space-between;gap:6px'>\
                   <span style='font-weight:600'>🍅 Pomodoro</span>\
                   <div style='display:flex;gap:5px'>\
                     <button class='btn primary' onclick=\"send('pet:pomo:25')\">25m</button>\
                     <button class='btn' onclick=\"send('pet:pomo:5')\">5m</button>\
                   </div>\
                 </div>"
                    .to_string()
            };
            let mut list = String::new();
            if app.pet.data.reminders.is_empty() {
                list.push_str(&format!(
                    "<div class='empty'>{}</div>",
                    if id_lang {
                        "Belum ada pengingat aktif. Pilih preset cepat atau tambah sendiri."
                    } else {
                        "No active reminders. Pick a quick preset or add one below."
                    }
                ));
            } else {
                for r in app.pet.data.reminders.iter().rev() {
                    let rem_str = if r.fired {
                        if id_lang {
                            "Selesai".to_string()
                        } else {
                            "Done".to_string()
                        }
                    } else {
                        format_remaining(r.trigger_unix, now, id_lang)
                    };
                    list.push_str(&format!(
                        "<div class='row'><div class='txt'><b>{}</b> <span class='badge'>{rem_str}</span></div><button class='btn ghost' onclick=\"send('pet:timer:del:{}')\">×</button></div>",
                        esc(&r.title),
                        r.id
                    ));
                }
            }
            let ph_title = if id_lang {
                "Judul pengingat..."
            } else {
                "Reminder title..."
            };
            let add_lbl = if id_lang { "Tambah" } else { "Add" };
            let p5 = if id_lang { "Istirahat 5m" } else { "Break 5m" };
            let p15 = if id_lang { "Fokus 15m" } else { "Focus 15m" };
            let p60 = if id_lang { "Istirahat 1j" } else { "1h Break" };
            format!(
                "{pomo_block}\
                 <div class='presets'>\
                   <button class='chip' onclick=\"send('pet:timer:add:5:{p5}')\">5m</button>\
                   <button class='chip' onclick=\"send('pet:timer:add:15:{p15}')\">15m</button>\
                   <button class='chip' onclick=\"send('pet:timer:add:60:{p60}')\">1h</button>\
                 </div>\
                 <form class='form' onsubmit='return addRem(event)'>\
                   <input id='rt' type='text' maxlength='80' placeholder='{ph_title}' required />\
                   <input id='rm' type='number' min='1' max='1440' value='10' style='width:54px' />\
                   <button class='btn primary' type='submit'>{add_lbl}</button>\
                 </form>\
                 <div class='list'>{list}</div>"
            )
        }
    };

    format!(
        "<!doctype html><html><head><meta charset='utf-8'><style>\
         *{{box-sizing:border-box;font-family:'Segoe UI',sans-serif}}\
         body{{margin:0;padding:12px;background:{bg};color:{fg};font-size:12.5px;user-select:none}}\
         .tabs{{display:flex;gap:6px;margin-bottom:10px}}\
         .tab{{flex:1;padding:6px 6px;border-radius:8px;border:1px solid {border};background:transparent;color:{muted};cursor:pointer;font-weight:600;font-size:11.5px}}\
         .tab.on{{background:{accent};color:{accent_fg};border-color:{accent}}}\
         .presets{{display:flex;gap:6px;margin-bottom:8px}}\
         .chip{{flex:1;padding:5px 0;border-radius:7px;border:1px solid {border};background:{bg_card};color:{fg};cursor:pointer;font-weight:600;font-size:11.5px}}\
         .chip:hover{{border-color:{accent}}}\
         .chip.on{{background:{accent};color:{accent_fg};border-color:{accent}}}\
         .form{{display:flex;gap:6px;margin-bottom:8px}}\
         input,textarea{{padding:6px 8px;border-radius:7px;border:1px solid {border};background:{bg_card};color:{fg};font-size:12px;outline:none;min-width:0;flex:1;font-family:'Segoe UI',sans-serif}}\
         textarea{{width:100%;resize:none;user-select:text}}\
         input:focus,textarea:focus{{border-color:{accent}}}\
         .list{{max-height:152px;overflow-y:auto;display:flex;flex-direction:column;gap:5px}}\
         .row{{display:flex;align-items:center;justify-content:space-between;gap:6px;padding:6px 8px;border-radius:8px;background:{bg_card};border:1px solid {border}}}\
         .swatch{{width:14px;height:14px;border-radius:4px;border:1px solid rgba(255,255,255,0.35);flex-shrink:0}}\
         .txt{{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;flex:1;min-width:0}}\
         .badge{{font-size:11px;color:{muted};margin-left:6px}}\
         .btn{{padding:5px 9px;border-radius:7px;border:1px solid {border};background:{bg_card};color:{fg};cursor:pointer;font-size:11.5px;font-weight:600}}\
         .btn.primary{{background:{accent};color:{accent_fg};border-color:{accent}}}\
         .btn.ghost{{background:transparent}}\
         .sec-head{{display:flex;justify-content:space-between;align-items:center;margin-bottom:5px;font-weight:600}}\
         .empty,.meta{{color:{muted};font-size:11.5px;line-height:1.4;padding:6px 4px}}\
         .card{{padding:9px;border-radius:8px;background:{bg_card};border:1px solid {border};margin-bottom:8px}}\
         .ai-out{{margin-top:6px;padding:7px 9px;border-radius:7px;background:{bg_card};border:1px solid {border};font-size:11.5px;line-height:1.45;max-height:76px;overflow-y:auto;user-select:text;white-space:pre-wrap}}\
         .actions{{display:flex;gap:8px}}\
         .actions .btn{{flex:1;padding:7px}}\
         </style></head><body>\
         <div class='tabs'>\
           <button class='tab {t0}' onclick=\"send('pet:tab:0')\">{tab_rem_lbl}</button>\
           <button class='tab {t1}' onclick=\"send('pet:tab:1')\">{tab_clip_lbl}</button>\
           <button class='tab {t2}' onclick=\"send('pet:tab:2')\">{tab_pet_lbl}</button>\
         </div>\
         {body}\
         <script>\
         function send(m){{if(window.chrome&&window.chrome.webview)window.chrome.webview.postMessage(m);}}\
         function addRem(e){{e.preventDefault();var t=document.getElementById('rt').value.trim();var m=parseInt(document.getElementById('rm').value,10)||10;if(t)send('pet:timer:add:'+m+':'+t);return false;}}\
         function setScaleBtn(pct){{var r=document.getElementById('srange');if(r)r.value=pct;var s=document.getElementById('spct');if(s)s.textContent=pct+'%';send('pet:scale_commit:'+(pct/100));}}\
         function filterClips(q){{q=(q||'').toLowerCase();document.querySelectorAll('.clip-item').forEach(function(el){{el.style.display=!q||(el.dataset.q||'').indexOf(q)>=0?'':'none';}});}}\
         var _nt=null;function debouncedNote(v){{clearTimeout(_nt);_nt=setTimeout(function(){{send('pet:note:'+v);}},420);}}function flushNote(v){{clearTimeout(_nt);send('pet:note:'+v);}}\
         window.__petPomo=function(txt){{var el=document.getElementById('pomo_rem');if(el)el.textContent=txt;}};\
         </script></body></html>",
        t0 = if tab == 0 { "on" } else { "" },
        t1 = if tab == 1 { "on" } else { "" },
        t2 = if tab == 2 { "on" } else { "" },
    )
}
