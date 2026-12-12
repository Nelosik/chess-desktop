use crate::config::BoardTheme;
use crate::ui::layout::{ActiveRoute, HitId};
use crate::ui::wndproc::TitlebarState;
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreatePen, CreateSolidBrush, DeleteDC,
    DeleteObject, DrawTextW, Ellipse, FillRect, GetStockObject, LineTo, MoveToEx, RoundRect,
    SelectObject, SetBkMode, SetTextColor, DRAW_TEXT_FORMAT, DT_CENTER, DT_LEFT, DT_SINGLELINE,
    DT_VCENTER, HBRUSH, HDC, HPEN, NULL_BRUSH, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

pub unsafe fn paint_titlebar(hwnd: HWND, hdc: HDC, st: &TitlebarState) {
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    let mem_dc = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem_dc, bmp);

    let bg_bar = rgb(28, 26, 24);
    let bg_raised = rgb(38, 36, 33);
    let bg_hover = rgb(43, 40, 37);
    let hairline = rgb(46, 43, 39);
    let top_hi = rgb(58, 54, 49);
    let txt_pri = rgb(239, 233, 222);
    let txt_sec = rgb(170, 163, 152);
    let txt_mut = rgb(138, 132, 122);
    let accent = rgb(129, 182, 76);
    let close_red = rgb(201, 60, 55);

    let s = |v: f64| (v * st.scale).round() as i32;
    let stroke_px = (1.4 * st.scale).round().max(1.0) as i32;

    let br_bg = CreateSolidBrush(bg_bar);
    FillRect(mem_dc, &rc, br_bg);
    let _ = DeleteObject(br_bg);

    draw_line(mem_dc, 0, h - 1, w, h - 1, hairline, 1);
    SetBkMode(mem_dc, TRANSPARENT);

    let brand_x = s(14.0);
    let cy = h / 2;
    draw_pawn_emblem(mem_dc, brand_x + s(6.0), cy, st.scale, txt_pri);

    SelectObject(mem_dc, st.font_medium);
    SetTextColor(mem_dc, txt_pri);
    let mut brand_rc = RECT {
        left: brand_x + s(20.0),
        top: 0,
        right: brand_x + s(74.0),
        bottom: h - 1,
    };
    draw_text_str(mem_dc, "Chess", &mut brand_rc);

    let sep1_x = s(12.0) + s(74.0) + s(8.0);
    draw_line(mem_dc, sep1_x, cy - s(8.0), sep1_x, cy + s(8.0), hairline, 1);

    let sep2_x = sep1_x + s(8.0) + s(28.0) * 3 + s(4.0) * 3 + s(6.0);
    draw_line(mem_dc, sep2_x, cy - s(8.0), sep2_x, cy + s(8.0), hairline, 1);

    let sep3_x = w - s(44.0) * 3 - s(8.0);
    draw_line(mem_dc, sep3_x, cy - s(8.0), sep3_x, cy + s(8.0), hairline, 1);

    let rad = s(6.0);
    for hb in &st.hitboxes {
        let hovered = st.hovered == hb.id;
        let r = hb.rect;
        let rcx = (r.left + r.right) / 2;
        let rcy = (r.top + r.bottom) / 2;

        match hb.id {
            HitId::Back | HitId::Forward | HitId::Reload => {
                if hovered {
                    fill_round_rect(mem_dc, r, rad, bg_hover, bg_hover);
                }
                let col = if hovered { txt_pri } else { txt_mut };
                let d = s(4.0);
                match hb.id {
                    HitId::Back => {
                        draw_line(mem_dc, rcx + d / 2, rcy - d, rcx - d / 2, rcy, col, stroke_px);
                        draw_line(mem_dc, rcx - d / 2, rcy, rcx + d / 2, rcy + d, col, stroke_px);
                    }
                    HitId::Forward => {
                        draw_line(mem_dc, rcx - d / 2, rcy - d, rcx + d / 2, rcy, col, stroke_px);
                        draw_line(mem_dc, rcx + d / 2, rcy, rcx - d / 2, rcy + d, col, stroke_px);
                    }
                    HitId::Reload => {
                        let rr = s(5.0);
                        draw_circle_outline(mem_dc, rcx, rcy, rr, col, stroke_px);
                        draw_line(
                            mem_dc,
                            rcx + rr - s(2.0),
                            rcy - rr,
                            rcx + rr + s(1.0),
                            rcy - s(1.0),
                            col,
                            stroke_px,
                        );
                    }
                    _ => {}
                }
            }
            HitId::Home | HitId::Analysis | HitId::Openings => {
                let active = (hb.id == HitId::Home && st.active_route == ActiveRoute::Home)
                    || (hb.id == HitId::Analysis && st.active_route == ActiveRoute::Analysis)
                    || (hb.id == HitId::Openings && st.active_route == ActiveRoute::Openings);
                if active {
                    fill_round_rect(mem_dc, r, rad, bg_raised, bg_raised);
                    draw_line(mem_dc, r.left + rad, r.top, r.right - rad, r.top, top_hi, 1);
                    draw_filled_circle(mem_dc, r.left + s(10.0), rcy, s(2.5), accent);
                } else if hovered {
                    fill_round_rect(mem_dc, r, rad, bg_hover, bg_hover);
                }
                SelectObject(mem_dc, if active { st.font_medium } else { st.font_regular });
                SetTextColor(mem_dc, if active || hovered { txt_pri } else { txt_sec });
                let mut tr = RECT {
                    left: r.left + if active { s(18.0) } else { s(10.0) },
                    top: r.top,
                    right: r.right,
                    bottom: r.bottom,
                };
                let label = match hb.id {
                    HitId::Home => "Home",
                    HitId::Analysis => "Analysis",
                    _ => "Openings",
                };
                draw_text_str(mem_dc, label, &mut tr);
            }
            HitId::BoardTheme => {
                let active = st.board_theme != BoardTheme::Default;
                if active {
                    fill_round_rect(mem_dc, r, rad, bg_raised, bg_raised);
                    draw_line(mem_dc, r.left + rad, r.top, r.right - rad, r.top, top_hi, 1);
                } else if hovered {
                    fill_round_rect(mem_dc, r, rad, bg_hover, bg_hover);
                }
                let ((lr, lg, lb), (dr, dg, db)) = st.board_theme.swatch_colors();
                let sw = s(6.0);
                let sx = r.left + s(8.0);
                let sy = rcy - sw;
                fill_solid_rect(mem_dc, sx, sy, sw, sw, rgb(lr, lg, lb));
                fill_solid_rect(mem_dc, sx + sw, sy, sw, sw, rgb(dr, dg, db));
                fill_solid_rect(mem_dc, sx, sy + sw, sw, sw, rgb(dr, dg, db));
                fill_solid_rect(mem_dc, sx + sw, sy + sw, sw, sw, rgb(lr, lg, lb));

                SelectObject(mem_dc, st.font_regular);
                SetTextColor(mem_dc, if active || hovered { txt_pri } else { txt_mut });
                let mut tr = RECT {
                    left: sx + sw * 2 + s(6.0),
                    top: r.top,
                    right: r.right - s(4.0),
                    bottom: r.bottom,
                };
                draw_text_str(mem_dc, st.board_theme.label(), &mut tr);
            }
            HitId::HideElo => {
                if st.hide_elo {
                    fill_round_rect(mem_dc, r, rad, bg_raised, bg_raised);
                    draw_line(mem_dc, r.left + rad, r.top, r.right - rad, r.top, top_hi, 1);
                } else if hovered {
                    fill_round_rect(mem_dc, r, rad, bg_hover, bg_hover);
                }
                SelectObject(mem_dc, if st.hide_elo { st.font_medium } else { st.font_regular });
                SetTextColor(mem_dc, if st.hide_elo || hovered { txt_pri } else { txt_mut });
                let mut tr = r;
                draw_text_centered(mem_dc, "Hide ELO", &mut tr);
            }
            HitId::Mute => {
                if st.muted {
                    fill_round_rect(mem_dc, r, rad, bg_raised, bg_raised);
                    draw_line(mem_dc, r.left + rad, r.top, r.right - rad, r.top, top_hi, 1);
                } else if hovered {
                    fill_round_rect(mem_dc, r, rad, bg_hover, bg_hover);
                }
                let col = if st.muted {
                    accent
                } else if hovered {
                    txt_pri
                } else {
                    txt_mut
                };
                fill_solid_rect(mem_dc, rcx - s(5.0), rcy - s(2.0), s(3.0), s(4.0), col);
                draw_line(mem_dc, rcx - s(2.0), rcy - s(2.0), rcx + s(1.0), rcy - s(5.0), col, stroke_px);
                draw_line(mem_dc, rcx + s(1.0), rcy - s(5.0), rcx + s(1.0), rcy + s(5.0), col, stroke_px);
                draw_line(mem_dc, rcx + s(1.0), rcy + s(5.0), rcx - s(2.0), rcy + s(2.0), col, stroke_px);
                if st.muted {
                    draw_line(mem_dc, rcx + s(3.0), rcy - s(2.5), rcx + s(7.0), rcy + s(2.5), col, stroke_px);
                    draw_line(mem_dc, rcx + s(7.0), rcy - s(2.5), rcx + s(3.0), rcy + s(2.5), col, stroke_px);
                } else {
                    draw_line(mem_dc, rcx + s(4.0), rcy - s(2.5), rcx + s(4.0), rcy + s(2.5), col, stroke_px);
                    draw_line(mem_dc, rcx + s(7.0), rcy - s(4.0), rcx + s(7.0), rcy + s(4.0), col, stroke_px);
                }
            }
            HitId::Minimize => {
                if hovered {
                    fill_solid_rect(mem_dc, r.left, r.top, r.right - r.left, r.bottom - r.top - 1, bg_hover);
                }
                let col = if hovered { txt_pri } else { txt_sec };
                let d = s(5.0);
                draw_line(mem_dc, rcx - d, rcy, rcx + d, rcy, col, stroke_px);
            }
            HitId::Maximize => {
                if hovered {
                    fill_solid_rect(mem_dc, r.left, r.top, r.right - r.left, r.bottom - r.top - 1, bg_hover);
                }
                let col = if hovered { txt_pri } else { txt_sec };
                let d = s(4.5);
                if st.maximized {
                    draw_rect_outline(
                        mem_dc,
                        rcx - d,
                        rcy - d + s(1.5),
                        d * 2 - s(2.0),
                        d * 2 - s(2.0),
                        col,
                        stroke_px,
                    );
                    draw_line(mem_dc, rcx - d + s(2.0), rcy - d - s(0.5), rcx + d, rcy - d - s(0.5), col, stroke_px);
                    draw_line(mem_dc, rcx + d, rcy - d - s(0.5), rcx + d, rcy + d - s(2.5), col, stroke_px);
                } else {
                    draw_rect_outline(mem_dc, rcx - d, rcy - d, d * 2, d * 2, col, stroke_px);
                }
            }
            HitId::Close => {
                if hovered {
                    fill_solid_rect(mem_dc, r.left, r.top, r.right - r.left, r.bottom - r.top - 1, close_red);
                }
                let col = if hovered { rgb(255, 255, 255) } else { txt_sec };
                let d = s(4.5);
                draw_line(mem_dc, rcx - d, rcy - d, rcx + d, rcy + d, col, stroke_px);
                draw_line(mem_dc, rcx + d, rcy - d, rcx - d, rcy + d, col, stroke_px);
            }
            HitId::Drag | HitId::None => {}
        }
    }

    let _ = BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
    SelectObject(mem_dc, old_bmp);
    let _ = DeleteObject(bmp);
    let _ = DeleteDC(mem_dc);
}

unsafe fn draw_pawn_emblem(hdc: HDC, cx: i32, cy: i32, scale: f64, col: COLORREF) {
    let s = |v: f64| (v * scale).round() as i32;
    draw_filled_circle(hdc, cx, cy - s(4.5), s(3.0), col);
    fill_solid_rect(hdc, cx - s(3.5), cy - s(1.5), s(7.0), s(2.0), col);
    fill_solid_rect(hdc, cx - s(2.5), cy + s(0.5), s(5.0), s(4.0), col);
    fill_solid_rect(hdc, cx - s(5.0), cy + s(4.0), s(10.0), s(2.5), col);
}

unsafe fn draw_line(hdc: HDC, x1: i32, y1: i32, x2: i32, y2: i32, col: COLORREF, width: i32) {
    let pen: HPEN = CreatePen(PS_SOLID, width, col);
    let old = SelectObject(hdc, pen);
    let _ = MoveToEx(hdc, x1, y1, None);
    let _ = LineTo(hdc, x2, y2);
    SelectObject(hdc, old);
    let _ = DeleteObject(pen);
}

unsafe fn fill_solid_rect(hdc: HDC, x: i32, y: i32, w: i32, h: i32, col: COLORREF) {
    let br: HBRUSH = CreateSolidBrush(col);
    let r = RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    };
    FillRect(hdc, &r, br);
    let _ = DeleteObject(br);
}

unsafe fn fill_round_rect(hdc: HDC, r: RECT, radius: i32, fill: COLORREF, border: COLORREF) {
    let br = CreateSolidBrush(fill);
    let pen = CreatePen(PS_SOLID, 1, border);
    let old_b = SelectObject(hdc, br);
    let old_p = SelectObject(hdc, pen);
    let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius * 2, radius * 2);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    let _ = DeleteObject(br);
    let _ = DeleteObject(pen);
}

unsafe fn draw_filled_circle(hdc: HDC, cx: i32, cy: i32, r: i32, col: COLORREF) {
    let br = CreateSolidBrush(col);
    let pen = CreatePen(PS_SOLID, 1, col);
    let old_b = SelectObject(hdc, br);
    let old_p = SelectObject(hdc, pen);
    let _ = Ellipse(hdc, cx - r, cy - r, cx + r + 1, cy + r + 1);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    let _ = DeleteObject(br);
    let _ = DeleteObject(pen);
}

unsafe fn draw_circle_outline(hdc: HDC, cx: i32, cy: i32, r: i32, col: COLORREF, width: i32) {
    let pen = CreatePen(PS_SOLID, width, col);
    let old_p = SelectObject(hdc, pen);
    let null_br = GetStockObject(NULL_BRUSH);
    let old_b = SelectObject(hdc, null_br);
    let _ = Ellipse(hdc, cx - r, cy - r, cx + r, cy + r);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    let _ = DeleteObject(pen);
}

unsafe fn draw_rect_outline(hdc: HDC, x: i32, y: i32, w: i32, h: i32, col: COLORREF, width: i32) {
    draw_line(hdc, x, y, x + w, y, col, width);
    draw_line(hdc, x + w, y, x + w, y + h, col, width);
    draw_line(hdc, x + w, y + h, x, y + h, col, width);
    draw_line(hdc, x, y + h, x, y, col, width);
}

unsafe fn draw_text_str(hdc: HDC, text: &str, rc: &mut RECT) {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    let _ = DrawTextW(
        hdc,
        &mut wide,
        rc,
        DRAW_TEXT_FORMAT(DT_LEFT.0 | DT_VCENTER.0 | DT_SINGLELINE.0),
    );
}

unsafe fn draw_text_centered(hdc: HDC, text: &str, rc: &mut RECT) {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    let _ = DrawTextW(
        hdc,
        &mut wide,
        rc,
        DRAW_TEXT_FORMAT(DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0),
    );
}
