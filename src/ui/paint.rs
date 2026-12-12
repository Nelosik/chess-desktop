use crate::config::BoardTheme;
use crate::ui::layout::{ActiveRoute, HitId};
use crate::ui::wndproc::TitlebarState;
use std::ffi::c_void;
use std::mem::size_of;
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, DrawTextW, SelectObject,
    SetBkMode, SetTextColor, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    DRAW_TEXT_FORMAT, DT_CENTER, DT_LEFT, DT_SINGLELINE, DT_VCENTER, HDC, SRCCOPY, TRANSPARENT,
};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

const PAWN_64: &[u8] = include_bytes!("../../assets/pawn_64.rgba");

#[derive(Clone, Copy)]
struct Rgb(u8, u8, u8);

impl Rgb {
    const fn to_colorref(self) -> COLORREF {
        COLORREF((self.0 as u32) | ((self.1 as u32) << 8) | ((self.2 as u32) << 16))
    }
}

struct Canvas<'a> {
    pixels: &'a mut [u8],
    w: i32,
    h: i32,
}

impl<'a> Canvas<'a> {
    fn clear(&mut self, c: Rgb) {
        for px in self.pixels.chunks_exact_mut(4) {
            px[0] = c.2;
            px[1] = c.1;
            px[2] = c.0;
            px[3] = 255;
        }
    }

    #[inline]
    fn blend(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.002 {
            return;
        }
        let a = a.min(1.0);
        let idx = ((y * self.w + x) * 4) as usize;
        let inv = 1.0 - a;
        self.pixels[idx] = (self.pixels[idx] as f32 * inv + c.2 as f32 * a + 0.5) as u8;
        self.pixels[idx + 1] = (self.pixels[idx + 1] as f32 * inv + c.1 as f32 * a + 0.5) as u8;
        self.pixels[idx + 2] = (self.pixels[idx + 2] as f32 * inv + c.0 as f32 * a + 0.5) as u8;
    }

    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.w);
        let y1 = (y + h).min(self.h);
        for py in y0..y1 {
            for px in x0..x1 {
                let idx = ((py * self.w + px) * 4) as usize;
                self.pixels[idx] = c.2;
                self.pixels[idx + 1] = c.1;
                self.pixels[idx + 2] = c.0;
            }
        }
    }

    fn round_rect(&mut self, r: RECT, rad: f32, c: Rgb) {
        let x0 = r.left as f32;
        let y0 = r.top as f32;
        let x1 = r.right as f32;
        let y1 = r.bottom as f32;
        let cx = (x0 + x1) * 0.5;
        let cy = (y0 + y1) * 0.5;
        let hx = (x1 - x0) * 0.5 - rad;
        let hy = (y1 - y0) * 0.5 - rad;

        let min_x = (r.left - 1).max(0);
        let max_x = (r.right + 1).min(self.w);
        let min_y = (r.top - 1).max(0);
        let max_y = (r.bottom + 1).min(self.h);

        for py in min_y..max_y {
            let fy = py as f32 + 0.5 - cy;
            let qy = fy.abs() - hy;
            for px in min_x..max_x {
                let fx = px as f32 + 0.5 - cx;
                let qx = fx.abs() - hx;
                let ox = qx.max(0.0);
                let oy = qy.max(0.0);
                let dist = (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - rad;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(px, py, c, cov);
                }
            }
        }
    }

    fn circle(&mut self, cx: f32, cy: f32, rad: f32, c: Rgb) {
        let min_x = (cx - rad - 1.5).floor() as i32;
        let max_x = (cx + rad + 1.5).ceil() as i32;
        let min_y = (cy - rad - 1.5).floor() as i32;
        let max_y = (cy + rad + 1.5).ceil() as i32;
        for py in min_y..=max_y {
            let dy = py as f32 + 0.5 - cy;
            for px in min_x..=max_x {
                let dx = px as f32 + 0.5 - cx;
                let dist = (dx * dx + dy * dy).sqrt() - rad;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(px, py, c, cov);
                }
            }
        }
    }

    fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, c: Rgb) {
        let half = thickness * 0.5;
        let pad = half + 1.5;
        let min_x = x1.min(x2) - pad;
        let max_x = x1.max(x2) + pad;
        let min_y = y1.min(y2) - pad;
        let max_y = y1.max(y2) + pad;

        let vx = x2 - x1;
        let vy = y2 - y1;
        let len2 = (vx * vx + vy * vy).max(1e-6);

        for py in (min_y.floor() as i32)..=(max_y.ceil() as i32) {
            let fy = py as f32 + 0.5;
            for px in (min_x.floor() as i32)..=(max_x.ceil() as i32) {
                let fx = px as f32 + 0.5;
                let t = (((fx - x1) * vx + (fy - y1) * vy) / len2).clamp(0.0, 1.0);
                let dx = fx - (x1 + vx * t);
                let dy = fy - (y1 + vy * t);
                let dist = (dx * dx + dy * dy).sqrt() - half;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(px, py, c, cov);
                }
            }
        }
    }

    fn reload_arc(&mut self, cx: f32, cy: f32, rad: f32, thickness: f32, c: Rgb) {
        let half = thickness * 0.5;
        let pad = rad + half + 2.0;
        let min_x = (cx - pad).floor() as i32;
        let max_x = (cx + pad).ceil() as i32;
        let min_y = (cy - pad).floor() as i32;
        let max_y = (cy + pad).ceil() as i32;

        for py in min_y..=max_y {
            let dy = py as f32 + 0.5 - cy;
            for px in min_x..=max_x {
                let dx = px as f32 + 0.5 - cx;
                let ang = dy.atan2(dx);
                if ang > -0.85 && ang < -0.05 {
                    continue;
                }
                let dist = ((dx * dx + dy * dy).sqrt() - rad).abs() - half;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(px, py, c, cov);
                }
            }
        }
        let tip_x = cx + rad * (-0.85f32).cos();
        let tip_y = cy + rad * (-0.85f32).sin();
        self.line(tip_x - thickness * 1.6, tip_y - thickness * 0.2, tip_x + thickness * 0.3, tip_y + thickness * 0.3, thickness, c);
        self.line(tip_x + thickness * 0.3, tip_y - thickness * 1.5, tip_x + thickness * 0.3, tip_y + thickness * 0.3, thickness, c);
    }

    fn blit_pawn(&mut self, dst_x: i32, dst_y: i32, dst_size: i32, tint: Rgb) {
        let src_sz = 64.0f32;
        let scale = src_sz / (dst_size.max(1) as f32);
        for dy in 0..dst_size {
            let sy0 = dy as f32 * scale;
            let sy1 = ((dy + 1) as f32 * scale).min(src_sz);
            let iy0 = sy0.floor() as usize;
            let iy1 = (sy1.ceil() as usize).min(64);
            for dx in 0..dst_size {
                let sx0 = dx as f32 * scale;
                let sx1 = ((dx + 1) as f32 * scale).min(src_sz);
                let ix0 = sx0.floor() as usize;
                let ix1 = (sx1.ceil() as usize).min(64);

                let mut acc_a = 0.0f32;
                let mut acc_w = 0.0f32;
                for sy in iy0..iy1 {
                    let wy = ((sy as f32 + 1.0).min(sy1) - (sy as f32).max(sy0)).max(0.0);
                    for sx in ix0..ix1 {
                        let wx = ((sx as f32 + 1.0).min(sx1) - (sx as f32).max(sx0)).max(0.0);
                        let w = wx * wy;
                        let a = PAWN_64[(sy * 64 + sx) * 4 + 3] as f32 / 255.0;
                        acc_a += a * w;
                        acc_w += w;
                    }
                }
                if acc_w > 0.0 {
                    let alpha = (acc_a / acc_w).clamp(0.0, 1.0);
                    if alpha > 0.01 {
                        self.blend(dst_x + dx, dst_y + dy, tint, alpha);
                    }
                }
            }
        }
    }
}

pub unsafe fn paint_titlebar(hwnd: HWND, hdc: HDC, st: &TitlebarState) {
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mem_dc = CreateCompatibleDC(hdc);
    let mut bits: *mut c_void = std::ptr::null_mut();
    let Ok(bmp) = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
        let _ = DeleteDC(mem_dc);
        return;
    };
    if bits.is_null() {
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem_dc);
        return;
    }

    let old_bmp = SelectObject(mem_dc, bmp);

    let bg_bar = Rgb(28, 26, 24);
    let bg_raised = Rgb(38, 36, 33);
    let bg_hover = Rgb(44, 41, 38);
    let hairline = Rgb(46, 43, 39);
    let top_hi = Rgb(58, 54, 49);
    let txt_pri = Rgb(239, 233, 222);
    let txt_sec = Rgb(170, 163, 152);
    let txt_mut = Rgb(138, 132, 122);
    let accent = Rgb(129, 182, 76);
    let close_red = Rgb(201, 60, 55);

    let sf = st.scale as f32;
    let s = |v: f64| (v * st.scale).round() as i32;
    let stroke = (1.45 * sf).max(1.1);
    let cy = h / 2;
    let cyf = h as f32 * 0.5;

    {
        let buf = std::slice::from_raw_parts_mut(bits as *mut u8, (w * h * 4) as usize);
        let mut cv = Canvas { pixels: buf, w, h };
        cv.clear(bg_bar);
        cv.fill_rect(0, h - 1, w, 1, hairline);

        let icon_sz = s(17.0);
        cv.blit_pawn(s(12.0), cy - icon_sz / 2, icon_sz, txt_pri);

        let sep1_x = s(12.0) + s(74.0) + s(8.0);
        cv.fill_rect(sep1_x, cy - s(8.0), 1, s(16.0), hairline);
        let sep2_x = sep1_x + s(8.0) + s(28.0) * 3 + s(4.0) * 3 + s(6.0);
        cv.fill_rect(sep2_x, cy - s(8.0), 1, s(16.0), hairline);
        let sep3_x = w - s(44.0) * 3 - s(8.0);
        cv.fill_rect(sep3_x, cy - s(8.0), 1, s(16.0), hairline);

        let rad = 6.0 * sf;
        for hb in &st.hitboxes {
            let hovered = st.hovered == hb.id;
            let r = hb.rect;
            let rcx = (r.left + r.right) as f32 * 0.5;
            let rcy = (r.top + r.bottom) as f32 * 0.5;

            match hb.id {
                HitId::Back | HitId::Forward | HitId::Reload => {
                    if hovered {
                        cv.round_rect(r, rad, bg_hover);
                    }
                    let col = if hovered { txt_pri } else { txt_mut };
                    let d = 3.8 * sf;
                    match hb.id {
                        HitId::Back => {
                            cv.line(rcx + d * 0.55, rcy - d, rcx - d * 0.55, rcy, stroke, col);
                            cv.line(rcx - d * 0.55, rcy, rcx + d * 0.55, rcy + d, stroke, col);
                        }
                        HitId::Forward => {
                            cv.line(rcx - d * 0.55, rcy - d, rcx + d * 0.55, rcy, stroke, col);
                            cv.line(rcx + d * 0.55, rcy, rcx - d * 0.55, rcy + d, stroke, col);
                        }
                        HitId::Reload => {
                            cv.reload_arc(rcx, rcy, 4.8 * sf, stroke, col);
                        }
                        _ => {}
                    }
                }
                HitId::Home | HitId::Analysis | HitId::Openings => {
                    let active = (hb.id == HitId::Home && st.active_route == ActiveRoute::Home)
                        || (hb.id == HitId::Analysis && st.active_route == ActiveRoute::Analysis)
                        || (hb.id == HitId::Openings && st.active_route == ActiveRoute::Openings);
                    if active {
                        cv.round_rect(r, rad, bg_raised);
                        cv.fill_rect(r.left + s(6.0), r.top, (r.right - r.left - s(12.0)).max(0), 1, top_hi);
                        cv.circle(r.left as f32 + 10.0 * sf, rcy, 2.7 * sf, accent);
                    } else if hovered {
                        cv.round_rect(r, rad, bg_hover);
                    }
                }
                HitId::BoardTheme => {
                    let active = st.board_theme != BoardTheme::Default;
                    if active {
                        cv.round_rect(r, rad, bg_raised);
                        cv.fill_rect(r.left + s(6.0), r.top, (r.right - r.left - s(12.0)).max(0), 1, top_hi);
                    } else if hovered {
                        cv.round_rect(r, rad, bg_hover);
                    }
                    let ((lr, lg, lb), (dr, dg, db)) = st.board_theme.swatch_colors();
                    let sw = s(6.0);
                    let sx = r.left + s(8.0);
                    let sy = cy - sw;
                    cv.fill_rect(sx, sy, sw, sw, Rgb(lr, lg, lb));
                    cv.fill_rect(sx + sw, sy, sw, sw, Rgb(dr, dg, db));
                    cv.fill_rect(sx, sy + sw, sw, sw, Rgb(dr, dg, db));
                    cv.fill_rect(sx + sw, sy + sw, sw, sw, Rgb(lr, lg, lb));
                }
                HitId::HideElo => {
                    if st.hide_elo {
                        cv.round_rect(r, rad, bg_raised);
                        cv.fill_rect(r.left + s(6.0), r.top, (r.right - r.left - s(12.0)).max(0), 1, top_hi);
                    } else if hovered {
                        cv.round_rect(r, rad, bg_hover);
                    }
                }
                HitId::Mute => {
                    if st.muted {
                        cv.round_rect(r, rad, bg_raised);
                        cv.fill_rect(r.left + s(6.0), r.top, (r.right - r.left - s(12.0)).max(0), 1, top_hi);
                    } else if hovered {
                        cv.round_rect(r, rad, bg_hover);
                    }
                    let col = if st.muted {
                        accent
                    } else if hovered {
                        txt_pri
                    } else {
                        txt_mut
                    };
                    cv.fill_rect(rcx as i32 - s(5.0), cy - s(2.0), s(3.0), s(4.0), col);
                    cv.line(rcx - 2.0 * sf, rcy - 2.0 * sf, rcx + 1.2 * sf, rcy - 4.8 * sf, stroke, col);
                    cv.line(rcx + 1.2 * sf, rcy - 4.8 * sf, rcx + 1.2 * sf, rcy + 4.8 * sf, stroke, col);
                    cv.line(rcx + 1.2 * sf, rcy + 4.8 * sf, rcx - 2.0 * sf, rcy + 2.0 * sf, stroke, col);
                    if st.muted {
                        cv.line(rcx + 3.2 * sf, rcy - 2.4 * sf, rcx + 7.2 * sf, rcy + 2.4 * sf, stroke, col);
                        cv.line(rcx + 7.2 * sf, rcy - 2.4 * sf, rcx + 3.2 * sf, rcy + 2.4 * sf, stroke, col);
                    } else {
                        cv.line(rcx + 4.2 * sf, rcy - 2.4 * sf, rcx + 4.2 * sf, rcy + 2.4 * sf, stroke, col);
                        cv.line(rcx + 7.0 * sf, rcy - 4.0 * sf, rcx + 7.0 * sf, rcy + 4.0 * sf, stroke, col);
                    }
                }
                HitId::Minimize => {
                    if hovered {
                        cv.fill_rect(r.left, r.top, r.right - r.left, r.bottom - r.top - 1, bg_hover);
                    }
                    let col = if hovered { txt_pri } else { txt_sec };
                    let d = 5.0 * sf;
                    cv.line(rcx - d, cyf, rcx + d, cyf, stroke, col);
                }
                HitId::Maximize => {
                    if hovered {
                        cv.fill_rect(r.left, r.top, r.right - r.left, r.bottom - r.top - 1, bg_hover);
                    }
                    let col = if hovered { txt_pri } else { txt_sec };
                    let d = 4.4 * sf;
                    if st.maximized {
                        let x0 = rcx - d;
                        let y0 = cyf - d + 1.5 * sf;
                        let x1 = x0 + d * 2.0 - 2.0 * sf;
                        let y1 = y0 + d * 2.0 - 2.0 * sf;
                        cv.line(x0, y0, x1, y0, stroke, col);
                        cv.line(x1, y0, x1, y1, stroke, col);
                        cv.line(x1, y1, x0, y1, stroke, col);
                        cv.line(x0, y1, x0, y0, stroke, col);
                        cv.line(rcx - d + 2.0 * sf, cyf - d - 0.5 * sf, rcx + d, cyf - d - 0.5 * sf, stroke, col);
                        cv.line(rcx + d, cyf - d - 0.5 * sf, rcx + d, cyf + d - 2.5 * sf, stroke, col);
                    } else {
                        let x0 = rcx - d;
                        let y0 = cyf - d;
                        let x1 = rcx + d;
                        let y1 = cyf + d;
                        cv.line(x0, y0, x1, y0, stroke, col);
                        cv.line(x1, y0, x1, y1, stroke, col);
                        cv.line(x1, y1, x0, y1, stroke, col);
                        cv.line(x0, y1, x0, y0, stroke, col);
                    }
                }
                HitId::Close => {
                    if hovered {
                        cv.fill_rect(r.left, r.top, r.right - r.left, r.bottom - r.top - 1, close_red);
                    }
                    let col = if hovered { Rgb(255, 255, 255) } else { txt_sec };
                    let d = 4.4 * sf;
                    cv.line(rcx - d, cyf - d, rcx + d, cyf + d, stroke, col);
                    cv.line(rcx + d, cyf - d, rcx - d, cyf + d, stroke, col);
                }
                HitId::Drag | HitId::None => {}
            }
        }
    }

    SetBkMode(mem_dc, TRANSPARENT);
    SelectObject(mem_dc, st.font_medium);
    SetTextColor(mem_dc, txt_pri.to_colorref());
    let mut brand_rc = RECT {
        left: s(34.0),
        top: 0,
        right: s(88.0),
        bottom: h - 1,
    };
    draw_text_str(mem_dc, "Chess", &mut brand_rc);

    for hb in &st.hitboxes {
        let hovered = st.hovered == hb.id;
        let r = hb.rect;
        match hb.id {
            HitId::Home | HitId::Analysis | HitId::Openings => {
                let active = (hb.id == HitId::Home && st.active_route == ActiveRoute::Home)
                    || (hb.id == HitId::Analysis && st.active_route == ActiveRoute::Analysis)
                    || (hb.id == HitId::Openings && st.active_route == ActiveRoute::Openings);
                SelectObject(mem_dc, if active { st.font_medium } else { st.font_regular });
                SetTextColor(
                    mem_dc,
                    if active || hovered {
                        txt_pri.to_colorref()
                    } else {
                        txt_sec.to_colorref()
                    },
                );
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
                SelectObject(mem_dc, st.font_regular);
                SetTextColor(
                    mem_dc,
                    if active || hovered {
                        txt_pri.to_colorref()
                    } else {
                        txt_mut.to_colorref()
                    },
                );
                let sw = s(6.0);
                let mut tr = RECT {
                    left: r.left + s(8.0) + sw * 2 + s(6.0),
                    top: r.top,
                    right: r.right - s(4.0),
                    bottom: r.bottom,
                };
                draw_text_str(mem_dc, st.board_theme.label(), &mut tr);
            }
            HitId::HideElo => {
                SelectObject(mem_dc, if st.hide_elo { st.font_medium } else { st.font_regular });
                SetTextColor(
                    mem_dc,
                    if st.hide_elo || hovered {
                        txt_pri.to_colorref()
                    } else {
                        txt_mut.to_colorref()
                    },
                );
                let mut tr = r;
                draw_text_centered(mem_dc, "Hide ELO", &mut tr);
            }
            _ => {}
        }
    }

    let _ = BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
    SelectObject(mem_dc, old_bmp);
    let _ = DeleteObject(bmp);
    let _ = DeleteDC(mem_dc);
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
