pub mod types;

pub use types::{ActiveRoute, TitlebarAction, BAR_HEIGHT_LOGICAL};

#[cfg(target_os = "windows")]
mod layout;
#[cfg(target_os = "windows")]
mod paint;
#[cfg(target_os = "windows")]
mod wndproc;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::NativeTitlebar;

#[cfg(target_os = "windows")]
mod win_impl {
    use super::layout::{compute_hitboxes, HitId};
    use super::types::{ActiveRoute, BAR_HEIGHT_LOGICAL};
    use super::wndproc::{state_mut, wnd_proc, TitlebarState};
    use crate::app::AppEvent;
    use crate::config::BoardTheme;
    use std::ffi::c_void;
    use tao::event_loop::EventLoopProxy;
    use tao::platform::windows::WindowExtWindows;
    use tao::window::Window;
    use windows::Win32::Foundation::{COLORREF, HWND};
    use windows::Win32::Graphics::Gdi::{CreateSolidBrush, InvalidateRect, HFONT};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, MoveWindow, RegisterClassW, SetClassLongPtrW, SetWindowLongPtrW,
        CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, GCLP_HBRBACKGROUND, GWLP_USERDATA, HMENU, WNDCLASSW,
        WS_CHILD, WS_CLIPSIBLINGS, WS_VISIBLE,
    };
    use windows_core::w;

    pub struct NativeTitlebar {
        hwnd: HWND,
    }

    impl NativeTitlebar {
        pub fn new(
            window: &Window,
            maximized: bool,
            hide_elo: bool,
            muted: bool,
            board_theme: BoardTheme,
            proxy: EventLoopProxy<AppEvent>,
        ) -> Self {
            let parent_hwnd = window.hwnd();
            let width = window.inner_size().width;
            let scale = window.scale_factor();

            unsafe {
                let dark_bg = CreateSolidBrush(COLORREF(0x0018_1A1C));
                SetClassLongPtrW(
                    HWND(parent_hwnd as *mut c_void),
                    GCLP_HBRBACKGROUND,
                    dark_bg.0 as isize,
                );
                let hinst = GetModuleHandleW(None).unwrap_or_default();
                let class_name = w!("ChessRsNativeTitlebar");

                let wc = WNDCLASSW {
                    style: CS_DBLCLKS | CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(wnd_proc),
                    hInstance: hinst.into(),
                    lpszClassName: class_name,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);

                let bar_h = (BAR_HEIGHT_LOGICAL * scale).round().max(1.0) as i32;
                let hwnd = CreateWindowExW(
                    Default::default(),
                    class_name,
                    w!(""),
                    WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
                    0,
                    0,
                    width as i32,
                    bar_h,
                    HWND(parent_hwnd as *mut c_void),
                    HMENU::default(),
                    hinst,
                    None,
                )
                .expect("failed to create titlebar window");

                let mut state = Box::new(TitlebarState {
                    proxy,
                    scale,
                    active_route: ActiveRoute::Home,
                    maximized,
                    hide_elo,
                    muted,
                    board_theme,
                    hovered: HitId::None,
                    tracking_mouse: false,
                    hitboxes: Vec::with_capacity(14),
                    font_regular: HFONT::default(),
                    font_medium: HFONT::default(),
                });
                state.rebuild_fonts();
                compute_hitboxes(width as i32, bar_h, scale, &mut state.hitboxes);

                SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
                let _ = InvalidateRect(hwnd, None, false);

                Self { hwnd }
            }
        }

        pub fn resize(&self, width: u32, scale: f64) {
            unsafe {
                let bar_h = (BAR_HEIGHT_LOGICAL * scale).round().max(1.0) as i32;
                let _ = MoveWindow(self.hwnd, 0, 0, width as i32, bar_h, true);
                if let Some(st) = state_mut(self.hwnd) {
                    if (st.scale - scale).abs() > 0.01 {
                        st.scale = scale;
                        st.rebuild_fonts();
                    }
                    compute_hitboxes(width as i32, bar_h, scale, &mut st.hitboxes);
                }
                let _ = InvalidateRect(self.hwnd, None, false);
            }
        }

        pub fn set_active_route(&self, route: ActiveRoute) {
            self.update(|st| st.active_route = route);
        }

        pub fn set_maximized(&self, maximized: bool) {
            self.update(|st| st.maximized = maximized);
        }

        pub fn set_hide_elo(&self, hide_elo: bool) {
            self.update(|st| st.hide_elo = hide_elo);
        }

        pub fn set_muted(&self, muted: bool) {
            self.update(|st| st.muted = muted);
        }

        pub fn set_board_theme(&self, theme: BoardTheme) {
            self.update(|st| st.board_theme = theme);
        }

        fn update(&self, f: impl FnOnce(&mut TitlebarState)) {
            unsafe {
                if let Some(st) = state_mut(self.hwnd) {
                    f(st);
                    let _ = InvalidateRect(self.hwnd, None, false);
                }
            }
        }
    }
}

#[cfg(target_os = "windows")]
pub use win_impl::NativeTitlebar;
