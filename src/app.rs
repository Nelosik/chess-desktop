use crate::config::{AppConfig, BoardTheme};
use crate::ui::{ActiveRoute, NativeTitlebar, TitlebarAction, BAR_HEIGHT_LOGICAL};
use crate::webview::{adblock, build_tab, chessigma_url, inject, profile_dir, Tab};

const CHESSIGMA_OPENINGS_URL: &str = "https://www.chessigma.com/openings";

#[derive(Clone, Copy, PartialEq, Eq)]
enum SigmaPage {
    Games,
    Openings,
}
use std::thread;
use std::time::Duration;
use tao::dpi::{PhysicalPosition, PhysicalSize};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::dpi::{Position, Size};
use wry::{Rect, WebContext, WebView};

#[derive(Debug)]
pub enum AppEvent {
    Titlebar(TitlebarAction),
    ContentIpc(String),
    ContentLoaded(Tab),
    PreloadAnalysis,
    SuspendAnalysisIfHidden,
}

pub struct App {
    window: Window,
    titlebar: NativeTitlebar,
    web_context: WebContext,
    tabs: [Option<WebView>; 2],
    active_tab: Tab,
    sigma_page: SigmaPage,
    config: AppConfig,
    proxy: EventLoopProxy<AppEvent>,
    is_minimized: bool,
    analysis_user: String,
}

impl App {
    pub fn new(
        window: Window,
        config: AppConfig,
        proxy: EventLoopProxy<AppEvent>,
    ) -> Result<Self, wry::Error> {
        let size = window.inner_size();
        let scale = window.scale_factor();

        let titlebar = NativeTitlebar::new(
            &window,
            window.is_maximized(),
            config.hide_elo,
            config.muted,
            config.board_theme,
            proxy.clone(),
        );

        let mut web_context = WebContext::new(Some(profile_dir()));
        let rect = content_rect(size, scale);
        let home = build_tab(
            Tab::Home,
            true,
            rect,
            &config.username,
            config.muted,
            &mut web_context,
            &window,
            &titlebar,
            &proxy,
        )?;

        let analysis_user = config.username.clone();
        let preload_proxy = proxy.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(1200));
            let _ = preload_proxy.send_event(AppEvent::PreloadAnalysis);
        });

        Ok(Self {
            window,
            titlebar,
            web_context,
            tabs: [Some(home), None],
            active_tab: Tab::Home,
            sigma_page: SigmaPage::Games,
            config,
            proxy,
            is_minimized: false,
            analysis_user,
        })
    }

    pub fn on_resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width == 0 || new_size.height == 0 {
            if !self.is_minimized {
                self.is_minimized = true;
                if let Some(home) = &self.tabs[Tab::Home.index()] {
                    adblock::set_memory_low(home);
                }
                if let Some(analysis) = &self.tabs[Tab::Analysis.index()] {
                    adblock::suspend(analysis);
                }
            }
            return;
        }

        if self.is_minimized {
            self.is_minimized = false;
            if let Some(view) = &self.tabs[self.active_tab.index()] {
                match self.active_tab {
                    Tab::Home => adblock::set_memory_normal(view),
                    Tab::Analysis => adblock::resume(view),
                }
            }
        }

        let scale = self.window.scale_factor();
        self.titlebar.resize(new_size.width, scale);
        #[cfg(target_os = "windows")]
        {
            let rect = content_rect(new_size, scale);
            for view in self.tabs.iter().flatten() {
                let _ = view.set_bounds(rect);
            }
        }

        let maximized = self.window.is_maximized();
        self.config.maximized = maximized;
        self.titlebar.set_maximized(maximized);
        if !maximized && new_size.width >= 760 && new_size.height >= 520 {
            self.config.width = new_size.width;
            self.config.height = new_size.height;
        }
    }

    pub fn on_moved(&mut self, pos: PhysicalPosition<i32>) {
        if !self.window.is_maximized() && pos.x > -3000 && pos.y > -3000 {
            self.config.x = Some(pos.x);
            self.config.y = Some(pos.y);
        }
    }

    pub fn on_scale_changed(&mut self, scale: f64) {
        let size = self.window.inner_size();
        self.titlebar.resize(size.width, scale);
        #[cfg(target_os = "windows")]
        {
            let rect = content_rect(size, scale);
            for view in self.tabs.iter().flatten() {
                let _ = view.set_bounds(rect);
            }
        }
    }

    pub fn preload_analysis(&mut self) {
        if self.tabs[Tab::Analysis.index()].is_some() {
            return;
        }
        let rect = content_rect(self.window.inner_size(), self.window.scale_factor());
        if let Ok(view) = build_tab(
            Tab::Analysis,
            false,
            rect,
            &self.config.username,
            self.config.muted,
            &mut self.web_context,
            &self.window,
            &self.titlebar,
            &self.proxy,
        ) {
            self.analysis_user = self.config.username.clone();
            self.tabs[Tab::Analysis.index()] = Some(view);
        }
    }

    pub fn suspend_analysis_if_hidden(&self) {
        if self.active_tab != Tab::Analysis {
            if let Some(view) = &self.tabs[Tab::Analysis.index()] {
                adblock::suspend(view);
            }
        }
    }

    pub fn on_content_loaded(&self, tab: Tab) {
        if tab == Tab::Home {
            if let Some(home) = &self.tabs[Tab::Home.index()] {
                if self.config.hide_elo {
                    let _ = home.evaluate_script(inject::HIDE_ELO_ON_JS);
                }
                if self.config.muted {
                    adblock::set_muted(home, true);
                }
                if self.config.board_theme != BoardTheme::Default {
                    let js = inject::board_theme_js(self.config.board_theme);
                    let _ = home.evaluate_script(&js);
                }
            }
        }

        if tab == Tab::Analysis && self.active_tab != Tab::Analysis {
            let proxy = self.proxy.clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(1500));
                let _ = proxy.send_event(AppEvent::SuspendAnalysisIfHidden);
            });
        }
    }

    pub fn on_content_ipc(&mut self, message: &str) {
        if let Some(raw_user) = message.strip_prefix("user:") {
            let clean: String = raw_user
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            if !clean.is_empty() && clean != self.config.username {
                self.config.username = clean.clone();
                self.config.save();
                if let Some(analysis) = &self.tabs[Tab::Analysis.index()] {
                    if self.sigma_page == SigmaPage::Games && self.analysis_user != clean {
                        self.analysis_user = clean.clone();
                        adblock::resume(analysis);
                        let _ = analysis.load_url(&chessigma_url(&clean));
                    }
                }
            }
            return;
        }

        if let Some(url) = message.strip_prefix("open:external:") {
            if url.starts_with("https://") || url.starts_with("http://") {
                open_in_external_browser(url);
            }
            return;
        }

        match message {
            "open:chessigma" => {
                self.open_sigma_page(SigmaPage::Games, false);
                if let Some(analysis) = &self.tabs[Tab::Analysis.index()] {
                    let _ = analysis.evaluate_script(inject::REFRESH_CHESSIGMA_JS);
                }
            }
            "game:finished" => {
                if self.sigma_page == SigmaPage::Games {
                    if let Some(analysis) = &self.tabs[Tab::Analysis.index()] {
                        adblock::resume(analysis);
                        let _ = analysis.evaluate_script(inject::REFRESH_CHESSIGMA_JS);
                        if self.active_tab != Tab::Analysis {
                            let proxy = self.proxy.clone();
                            thread::spawn(move || {
                                thread::sleep(Duration::from_millis(4500));
                                let _ = proxy.send_event(AppEvent::SuspendAnalysisIfHidden);
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn on_titlebar_action(&mut self, action: TitlebarAction) -> bool {
        match action {
            TitlebarAction::Drag => {
                let _ = self.window.drag_window();
            }
            TitlebarAction::Minimize => {
                self.window.set_minimized(true);
            }
            TitlebarAction::Maximize => {
                let next = !self.window.is_maximized();
                self.window.set_maximized(next);
                self.config.maximized = next;
                self.titlebar.set_maximized(next);
            }
            TitlebarAction::Close => {
                self.save_geometry();
                return true;
            }
            TitlebarAction::Back => {
                if let Some(view) = &self.tabs[self.active_tab.index()] {
                    let _ = view.evaluate_script("window.history.back();");
                }
            }
            TitlebarAction::Forward => {
                if let Some(view) = &self.tabs[self.active_tab.index()] {
                    let _ = view.evaluate_script("window.history.forward();");
                }
            }
            TitlebarAction::Reload => {
                if let Some(view) = &self.tabs[self.active_tab.index()] {
                    let _ = view.evaluate_script("window.location.reload();");
                }
            }
            TitlebarAction::NavHome => {
                self.switch_tab(Tab::Home);
            }
            TitlebarAction::HomeReset => {
                self.switch_tab(Tab::Home);
                if let Some(home) = &self.tabs[Tab::Home.index()] {
                    let _ = home.load_url("https://www.chess.com/home");
                }
            }
            TitlebarAction::NavAnalysis => {
                self.open_sigma_page(SigmaPage::Games, false);
            }
            TitlebarAction::AnalysisReset => {
                self.open_sigma_page(SigmaPage::Games, true);
            }
            TitlebarAction::NavOpenings => {
                self.open_sigma_page(SigmaPage::Openings, false);
            }
            TitlebarAction::OpeningsReset => {
                self.open_sigma_page(SigmaPage::Openings, true);
            }
            TitlebarAction::CycleBoardTheme => {
                self.config.board_theme = self.config.board_theme.next();
                self.config.save();
                self.titlebar.set_board_theme(self.config.board_theme);
                if let Some(home) = &self.tabs[Tab::Home.index()] {
                    let js = inject::board_theme_js(self.config.board_theme);
                    let _ = home.evaluate_script(&js);
                }
            }
            TitlebarAction::ToggleElo => {
                self.config.hide_elo = !self.config.hide_elo;
                self.config.save();
                self.titlebar.set_hide_elo(self.config.hide_elo);
                if let Some(home) = &self.tabs[Tab::Home.index()] {
                    let js = if self.config.hide_elo {
                        inject::HIDE_ELO_ON_JS
                    } else {
                        inject::HIDE_ELO_OFF_JS
                    };
                    let _ = home.evaluate_script(js);
                }
            }
            TitlebarAction::ToggleMute => {
                self.config.muted = !self.config.muted;
                self.config.save();
                self.titlebar.set_muted(self.config.muted);
                if let Some(home) = &self.tabs[Tab::Home.index()] {
                    adblock::set_muted(home, self.config.muted);
                }
            }
        }
        false
    }

    pub fn save_geometry(&mut self) {
        self.config.maximized = self.window.is_maximized();
        if !self.config.maximized {
            let sz = self.window.inner_size();
            if sz.width >= 760 && sz.height >= 520 {
                self.config.width = sz.width;
                self.config.height = sz.height;
            }
            if let Ok(pos) = self.window.outer_position() {
                self.config.x = Some(pos.x);
                self.config.y = Some(pos.y);
            }
        }
        self.config.save();
    }

    fn open_sigma_page(&mut self, page: SigmaPage, force_reload: bool) {
        let needs_nav = force_reload || self.sigma_page != page;
        self.sigma_page = page;
        self.switch_tab(Tab::Analysis);

        if needs_nav {
            if let Some(view) = &self.tabs[Tab::Analysis.index()] {
                match page {
                    SigmaPage::Games => {
                        self.analysis_user = self.config.username.clone();
                        let _ = view.load_url(&chessigma_url(&self.config.username));
                    }
                    SigmaPage::Openings => {
                        let _ = view.load_url(CHESSIGMA_OPENINGS_URL);
                    }
                }
            }
        }
    }

    fn switch_tab(&mut self, target: Tab) {
        let rect = content_rect(self.window.inner_size(), self.window.scale_factor());

        if self.tabs[target.index()].is_none() {
            if let Ok(view) = build_tab(
                target,
                true,
                rect,
                &self.config.username,
                self.config.muted,
                &mut self.web_context,
                &self.window,
                &self.titlebar,
                &self.proxy,
            ) {
                if target == Tab::Analysis {
                    self.analysis_user = self.config.username.clone();
                }
                self.tabs[target.index()] = Some(view);
            }
        } else if let Some(view) = &self.tabs[target.index()] {
            match target {
                Tab::Home => adblock::set_memory_normal(view),
                Tab::Analysis => adblock::resume(view),
            }
            #[cfg(target_os = "windows")]
            let _ = view.set_bounds(rect);
            let _ = view.set_visible(true);
            let _ = view.focus();

            if target == Tab::Analysis
                && self.sigma_page == SigmaPage::Games
                && !self.config.username.is_empty()
                && self.analysis_user != self.config.username
            {
                self.analysis_user = self.config.username.clone();
                let _ = view.load_url(&chessigma_url(&self.config.username));
            }
        }

        if self.active_tab != target {
            if let Some(current) = &self.tabs[self.active_tab.index()] {
                let _ = current.set_visible(false);
                match self.active_tab {
                    Tab::Home => adblock::set_memory_low(current),
                    Tab::Analysis => adblock::suspend(current),
                }
            }
        }

        self.active_tab = target;
        let route = match target {
            Tab::Home => ActiveRoute::Home,
            Tab::Analysis => match self.sigma_page {
                SigmaPage::Games => ActiveRoute::Analysis,
                SigmaPage::Openings => ActiveRoute::Openings,
            },
        };
        self.titlebar.set_active_route(route);
    }
}

fn content_rect(size: PhysicalSize<u32>, scale: f64) -> Rect {
    let bar_h = (BAR_HEIGHT_LOGICAL * scale).round().max(1.0) as u32;
    let width = size.width.max(1);
    let height = size.height.saturating_sub(bar_h).max(1);

    Rect {
        position: Position::Physical(PhysicalPosition::new(0, bar_h as i32)),
        size: Size::Physical(PhysicalSize::new(width, height)),
    }
}

fn open_in_external_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows_core::{w, HSTRING, PCWSTR};
        let url_w = HSTRING::from(url);
        unsafe {
            let _ = ShellExecuteW(
                None,
                w!("open"),
                PCWSTR(url_w.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        }
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}
