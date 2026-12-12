pub mod adblock;
pub mod inject;

use crate::app::AppEvent;
use crate::config::data_dir;
use crate::ui::NativeTitlebar;
use std::path::PathBuf;
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::{PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Home = 0,
    Analysis = 1,
}

impl Tab {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn initial_url(self, username: &str) -> String {
        match self {
            Tab::Home => "https://www.chess.com/home".to_string(),
            Tab::Analysis => chessigma_url(username),
        }
    }

    pub fn background(self) -> (u8, u8, u8, u8) {
        match self {
            Tab::Home => (48, 46, 43, 255),
            Tab::Analysis => (22, 21, 19, 255),
        }
    }
}

pub fn configure_browser_flags() {
    #[cfg(target_os = "windows")]
    std::env::set_var(
        "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
        "--enable-gpu-rasterization --enable-zero-copy --enable-accelerated-2d-canvas --process-per-site --renderer-process-limit=2 --disable-background-networking --disable-default-apps --disable-sync --disable-component-update --disable-features=Translate,OptimizationHints,BackForwardCache --enable-features=IntensiveWakeUpThrottling --disk-cache-size=67108864 --media-cache-size=16777216 --js-flags=--max-old-space-size=128",
    );
}

pub fn profile_dir() -> PathBuf {
    let dir = data_dir().join("webview_profile");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn chessigma_url(username: &str) -> String {
    let name = username.trim();
    if name.is_empty() {
        "https://www.chessigma.com/".to_string()
    } else {
        format!("https://www.chessigma.com/games?username={name}")
    }
}

#[allow(unused_variables)]
pub fn build_tab(
    tab: Tab,
    visible: bool,
    bounds: Rect,
    username: &str,
    muted: bool,
    web_context: &mut WebContext,
    window: &Window,
    titlebar: &NativeTitlebar,
    proxy: &EventLoopProxy<AppEvent>,
) -> Result<WebView, wry::Error> {
    let ipc_proxy = proxy.clone();
    let load_proxy = proxy.clone();
    let url = tab.initial_url(username);

    let builder = WebViewBuilder::with_web_context(web_context)
        .with_visible(visible)
        .with_background_color(tab.background())
        .with_devtools(false)
        .with_user_agent(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
        .with_initialization_script(inject::INIT_SCRIPT)
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(AppEvent::ContentIpc(req.into_body()));
        })
        .with_on_page_load_handler(move |event, _| {
            if matches!(event, PageLoadEvent::Finished) {
                let _ = load_proxy.send_event(AppEvent::ContentLoaded(tab));
            }
        })
        .with_url(&url);

    #[cfg(target_os = "windows")]
    let view = builder.with_bounds(bounds).build_as_child(window)?;

    #[cfg(target_os = "linux")]
    let view = {
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(titlebar.content_box())?
    };

    adblock::install_network_adblock(&view);
    if tab == Tab::Home && muted {
        adblock::set_muted(&view, true);
    }

    Ok(view)
}
