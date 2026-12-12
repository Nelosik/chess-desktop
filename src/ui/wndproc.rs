use crate::app::AppEvent;
use crate::config::BoardTheme;
use crate::ui::layout::{hit_test, ActiveRoute, HitBox, HitId, TitlebarAction};
use crate::ui::paint::paint_titlebar;
use tao::event_loop::EventLoopProxy;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, DeleteObject, EndPaint, InvalidateRect, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, FF_SWISS, FW_MEDIUM, FW_NORMAL, HFONT,
    OUT_DEFAULT_PRECIS, PAINTSTRUCT,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, GetWindowLongPtrW, LoadCursorW, SetCursor, SetWindowLongPtrW, GWLP_USERDATA,
    IDC_ARROW, IDC_HAND, WM_ERASEBKGND, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_NCDESTROY, WM_PAINT, WM_SETCURSOR,
};
use windows_core::w;

const WM_MOUSELEAVE: u32 = 0x02A3;

pub struct TitlebarState {
    pub proxy: EventLoopProxy<AppEvent>,
    pub scale: f64,
    pub active_route: ActiveRoute,
    pub maximized: bool,
    pub hide_elo: bool,
    pub muted: bool,
    pub board_theme: BoardTheme,
    pub hovered: HitId,
    pub tracking_mouse: bool,
    pub hitboxes: Vec<HitBox>,
    pub font_regular: HFONT,
    pub font_medium: HFONT,
}

impl TitlebarState {
    pub fn rebuild_fonts(&mut self) {
        unsafe {
            if !self.font_regular.0.is_null() {
                let _ = DeleteObject(self.font_regular);
            }
            if !self.font_medium.0.is_null() {
                let _ = DeleteObject(self.font_medium);
            }
            let h = -(13.5 * self.scale).round() as i32;
            self.font_regular = make_font(h, FW_NORMAL.0 as i32);
            self.font_medium = make_font(h, FW_MEDIUM.0 as i32);
        }
    }
}

pub unsafe fn state_mut<'a>(hwnd: HWND) -> Option<&'a mut TitlebarState> {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TitlebarState;
    if ptr.is_null() {
        None
    } else {
        Some(&mut *ptr)
    }
}

unsafe fn make_font(height: i32, weight: i32) -> HFONT {
    CreateFontW(
        height,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
        w!("Segoe UI"),
    )
}

pub unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_SETCURSOR => {
            if let Some(st) = state_mut(hwnd) {
                let cursor_id = match st.hovered {
                    HitId::None | HitId::Drag => IDC_ARROW,
                    _ => IDC_HAND,
                };
                if let Ok(cur) = LoadCursorW(None, cursor_id) {
                    SetCursor(cur);
                    return LRESULT(1);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEMOVE => {
            if let Some(st) = state_mut(hwnd) {
                if !st.tracking_mouse {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                    st.tracking_mouse = true;
                }
                let px = (lparam.0 & 0xFFFF) as i16 as i32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let hit = hit_test(&st.hitboxes, px, py);
                if hit != st.hovered {
                    st.hovered = hit;
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            if let Some(st) = state_mut(hwnd) {
                st.tracking_mouse = false;
                if st.hovered != HitId::None {
                    st.hovered = HitId::None;
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            if let Some(st) = state_mut(hwnd) {
                let px = (lparam.0 & 0xFFFF) as i16 as i32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let action = match hit_test(&st.hitboxes, px, py) {
                    HitId::Drag => Some(TitlebarAction::Drag),
                    HitId::Minimize => Some(TitlebarAction::Minimize),
                    HitId::Maximize => Some(TitlebarAction::Maximize),
                    HitId::Close => Some(TitlebarAction::Close),
                    HitId::Back => Some(TitlebarAction::Back),
                    HitId::Forward => Some(TitlebarAction::Forward),
                    HitId::Reload => Some(TitlebarAction::Reload),
                    HitId::Home => Some(TitlebarAction::NavHome),
                    HitId::Analysis => Some(TitlebarAction::NavAnalysis),
                    HitId::Openings => Some(TitlebarAction::NavOpenings),
                    HitId::BoardTheme => Some(TitlebarAction::CycleBoardTheme),
                    HitId::HideElo => Some(TitlebarAction::ToggleElo),
                    HitId::Mute => Some(TitlebarAction::ToggleMute),
                    HitId::None => None,
                };
                if let Some(act) = action {
                    let _ = st.proxy.send_event(AppEvent::Titlebar(act));
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDBLCLK => {
            if let Some(st) = state_mut(hwnd) {
                let px = (lparam.0 & 0xFFFF) as i16 as i32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let action = match hit_test(&st.hitboxes, px, py) {
                    HitId::Drag => Some(TitlebarAction::Maximize),
                    HitId::Home => Some(TitlebarAction::HomeReset),
                    HitId::Analysis => Some(TitlebarAction::AnalysisReset),
                    HitId::Openings => Some(TitlebarAction::OpeningsReset),
                    _ => None,
                };
                if let Some(act) = action {
                    let _ = st.proxy.send_event(AppEvent::Titlebar(act));
                }
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            if let Some(st) = state_mut(hwnd) {
                paint_titlebar(hwnd, hdc, st);
            }
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_NCDESTROY => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TitlebarState;
            if !ptr.is_null() {
                let st = Box::from_raw(ptr);
                if !st.font_regular.0.is_null() {
                    let _ = DeleteObject(st.font_regular);
                }
                if !st.font_medium.0.is_null() {
                    let _ = DeleteObject(st.font_medium);
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
