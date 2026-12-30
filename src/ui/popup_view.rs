//! Popover menu Ruang, autocomplete alamat, dan tooltip.

use super::*;

/// Elemen apa di titik lokal jendela popover (menu Ruang atau autocomplete).
pub fn popup_hit_test(app: &App, x: i32, y: i32) -> Hit {
    let lay = layout(app);
    if !app.ruang_menu_open && !app.suggestions.is_empty() {
        for (i, row) in &lay.suggest_items {
            if contains(row, x, y) {
                return Hit::Suggestion(*i);
            }
        }
        return Hit::None;
    }
    for (id, row, del) in &lay.ruang_items {
        if contains(del, x, y) && app.ruangs.len() > 1 {
            return Hit::RuangDelete(*id);
        }
        if contains(row, x, y) {
            return Hit::RuangItem(*id);
        }
    }
    if let Some(r) = lay.ruang_new {
        if contains(&r, x, y) {
            return Hit::RuangNew;
        }
    }
    Hit::RuangMenu
}

pub fn draw_popup(p: &mut Painter, app: &App) {
    let c: Colors = theme::colors(app.theme);
    let st = theme::style(app.theme);
    p.set_theme_shape(st.shape);
    let lay = layout(app);
    let s = |v: i32| app.scale(v);
    if !app.ruang_menu_open && app.suggestions.is_empty() {
        if let Some((ref text, _)) = app.tooltip {
            let (tw, th) = tooltip_size(app, text);
            let box_r = rect(0, 0, tw, th);
            p.clear(c.field);
            p.round_fill(&box_r, st.r(6.0), c.field);
            p.round_outline(
                &rect(0, 0, tw - 1, th - 1),
                st.r(6.0),
                c.border_subtle,
                st.border_w,
            );
            p.text(text, &box_r, c.text, 12.5, Weight::Normal, Align::Center);
            return;
        }
    }
    if !app.ruang_menu_open && !app.suggestions.is_empty() {
        let Some(menu) = lay.suggest_menu else {
            return;
        };
        p.clear(c.bar);
        p.round_fill(&menu, st.r(8.0), c.bar);
        p.round_outline(
            &rect(menu.left, menu.top, menu.right - 1, menu.bottom - 1),
            st.r(8.0),
            c.border_subtle,
            st.border_w,
        );
        for (i, row) in &lay.suggest_items {
            let Some(item) = app.suggestions.get(*i) else {
                continue;
            };
            let selected = app.suggestion_sel == Some(*i);
            let hover = app.hover == Hit::Suggestion(*i);
            if selected || hover {
                p.round_fill_alpha(row, 6.0, c.hover, if selected { 0.9 } else { 0.55 });
            }
            let ic = if item.is_bookmark {
                Icon::Star
            } else {
                Icon::Search
            };
            p.icon(
                ic,
                row.left + s(14),
                (row.top + row.bottom) / 2,
                12.5,
                if item.is_bookmark { c.accent } else { c.dim },
            );
            let title_r = rect(
                row.left + s(28),
                row.top + s(3),
                row.right - s(8),
                row.top + s(20),
            );
            let url_r = rect(
                row.left + s(28),
                row.top + s(20),
                row.right - s(8),
                row.bottom - s(2),
            );
            p.text(
                &item.title,
                &title_r,
                c.text,
                12.5,
                Weight::SemiBold,
                Align::Left,
            );
            p.text(&item.url, &url_r, c.dim, 11.0, Weight::Normal, Align::Left);
        }
        return;
    }
    let Some(menu) = lay.ruang_menu else {
        return;
    };
    p.clear(c.bar);
    p.round_fill(&menu, st.r(6.0), c.bar);
    p.round_outline(
        &rect(menu.left, menu.top, menu.right - 1, menu.bottom - 1),
        st.r(6.0),
        c.border_subtle,
        st.border_w,
    );
    for (id, row, del) in &lay.ruang_items {
        let aktif = *id == app.active_ruang;
        if aktif || app.hover == Hit::RuangItem(*id) {
            p.round_fill_alpha(row, 6.0, c.hover, if aktif { 0.85 } else { 0.55 });
        }
        if aktif {
            p.icon(
                Icon::Check,
                row.left + s(14),
                (row.top + row.bottom) / 2,
                13.0,
                c.accent,
            );
        }
        let name = app
            .ruangs
            .iter()
            .find(|r| r.id == *id)
            .map(|r| r.name.as_str())
            .unwrap_or("?");
        let jumlah = app.tabs.iter().filter(|t| t.ruang == *id).count();
        let label = rect(row.left + s(28), row.top, del.left - s(44), row.bottom);
        p.text(
            name,
            &label,
            if aktif { c.text } else { c.dim },
            13.0,
            if aktif {
                Weight::SemiBold
            } else {
                Weight::Normal
            },
            Align::Left,
        );
        let count = rect(del.left - s(44), row.top, del.left - s(6), row.bottom);
        p.text(
            &format!("{jumlah} tab"),
            &count,
            c.dim,
            12.0,
            Weight::Normal,
            Align::Right,
        );
        if app.ruangs.len() > 1 {
            if app.confirm_delete_ruang == Some(*id) {
                p.round_fill(del, 6.0, c.deep);
                p.text(
                    if app.language.is_en() {
                        "Delete?"
                    } else {
                        "Hapus?"
                    },
                    del,
                    0xffffff,
                    12.0,
                    Weight::SemiBold,
                    Align::Center,
                );
            } else {
                let (cx, cy) = center(del);
                // Tombol hapus kecil di ujung kanan baris.
                let x_rect = rect(del.right - s(26), del.top, del.right, del.bottom);
                let (xcx, xcy) = center(&x_rect);
                let _ = (cx, cy);
                p.icon(
                    Icon::Close,
                    xcx,
                    xcy,
                    11.0,
                    if app.hover == Hit::RuangDelete(*id) {
                        c.text
                    } else {
                        c.dim
                    },
                );
            }
        }
    }
    if let Some(new_row) = lay.ruang_new {
        p.round_fill(
            &new_row,
            6.0,
            if app.edit_mode == EditMode::NewRuang || app.hover == Hit::RuangNew {
                c.hover
            } else {
                c.field
            },
        );
        if app.edit_mode != EditMode::NewRuang {
            p.icon(
                Icon::Plus,
                new_row.left + s(14),
                (new_row.top + new_row.bottom) / 2,
                13.0,
                c.dim,
            );
            let label = rect(
                new_row.left + s(28),
                new_row.top,
                new_row.right - s(8),
                new_row.bottom,
            );
            p.text(
                tr(app, "Ruang baru", "New space"),
                &label,
                c.dim,
                13.0,
                Weight::Normal,
                Align::Left,
            );
        }
    }
}
