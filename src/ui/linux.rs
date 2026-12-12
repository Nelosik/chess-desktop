use crate::app::AppEvent;
use crate::config::BoardTheme;
use crate::ui::types::{ActiveRoute, TitlebarAction};
use gtk::prelude::*;
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use tao::event_loop::EventLoopProxy;
use tao::platform::unix::WindowExtUnix;
use tao::window::Window;

const TITLEBAR_CSS: &str = "
.chess-bar {
    background-color: #1c1a18;
    border-bottom: 1px solid #2b2926;
    min-height: 40px;
    padding: 0 0 0 12px;
}
.chess-brand {
    color: #efe9de;
    font-weight: 600;
    font-size: 13px;
    margin-right: 12px;
}
.chess-btn {
    background-image: none;
    background-color: transparent;
    border: none;
    border-radius: 6px;
    color: #a8a299;
    font-size: 12px;
    font-weight: 500;
    padding: 4px 10px;
    min-height: 26px;
    min-width: 24px;
    margin: 5px 2px;
    box-shadow: none;
    text-shadow: none;
}
.chess-btn:hover {
    background-color: #2c2926;
    color: #efe9de;
}
.chess-btn.active,
.chess-btn.on {
    background-color: #262421;
    color: #efe9de;
}
.chess-nav {
    padding: 4px 8px;
}
.chess-win {
    background-image: none;
    background-color: transparent;
    border: none;
    border-radius: 0;
    color: #a8a299;
    font-size: 13px;
    padding: 0 14px;
    min-height: 40px;
    min-width: 38px;
    box-shadow: none;
    text-shadow: none;
}
.chess-win:hover {
    background-color: #2c2926;
    color: #efe9de;
}
.chess-close:hover {
    background-color: #c42b1c;
    color: #ffffff;
}
.chess-sep {
    background-color: #2b2926;
    min-width: 1px;
    margin: 11px 8px;
}
";

pub struct NativeTitlebar {
    home_btn: gtk::Button,
    home_label: gtk::Label,
    analysis_btn: gtk::Button,
    analysis_label: gtk::Label,
    openings_btn: gtk::Button,
    openings_label: gtk::Label,
    board_label: gtk::Label,
    board_swatch: gtk::DrawingArea,
    board_theme: Rc<Cell<BoardTheme>>,
    elo_btn: gtk::Button,
    mute_btn: gtk::Button,
    mute_label: gtk::Label,
    max_label: gtk::Label,
    content_box: gtk::Box,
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
        let provider = gtk::CssProvider::new();
        let _ = provider.load_from_data(TITLEBAR_CSS.as_bytes());
        if let Some(screen) = gtk::gdk::Screen::default() {
            gtk::StyleContext::add_provider_for_screen(
                &screen,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        let bar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        bar.style_context().add_class("chess-bar");
        bar.set_size_request(-1, 40);

        let brand_box = gtk::EventBox::new();
        brand_box.set_visible_window(false);
        let brand_label = gtk::Label::new(Some("Chess"));
        brand_label.style_context().add_class("chess-brand");
        brand_box.add(&brand_label);
        attach_drag(&brand_box, proxy.clone());
        bar.pack_start(&brand_box, false, false, 0);

        let back_btn = make_nav_btn("‹", TitlebarAction::Back, proxy.clone());
        let fwd_btn = make_nav_btn("›", TitlebarAction::Forward, proxy.clone());
        let reload_btn = make_nav_btn("↻", TitlebarAction::Reload, proxy.clone());
        bar.pack_start(&back_btn, false, false, 0);
        bar.pack_start(&fwd_btn, false, false, 0);
        bar.pack_start(&reload_btn, false, false, 0);

        let sep = gtk::Box::new(gtk::Orientation::Vertical, 0);
        sep.style_context().add_class("chess-sep");
        bar.pack_start(&sep, false, false, 0);

        let (home_btn, home_label) = make_route_btn(
            "Home",
            TitlebarAction::NavHome,
            TitlebarAction::HomeReset,
            proxy.clone(),
        );
        let (analysis_btn, analysis_label) = make_route_btn(
            "Analysis",
            TitlebarAction::NavAnalysis,
            TitlebarAction::AnalysisReset,
            proxy.clone(),
        );
        let (openings_btn, openings_label) = make_route_btn(
            "Openings",
            TitlebarAction::NavOpenings,
            TitlebarAction::OpeningsReset,
            proxy.clone(),
        );
        bar.pack_start(&home_btn, false, false, 0);
        bar.pack_start(&analysis_btn, false, false, 0);
        bar.pack_start(&openings_btn, false, false, 0);

        let drag_spacer = gtk::EventBox::new();
        drag_spacer.set_visible_window(false);
        drag_spacer.set_hexpand(true);
        attach_drag(&drag_spacer, proxy.clone());
        bar.pack_start(&drag_spacer, true, true, 0);

        let theme_cell = Rc::new(Cell::new(board_theme));
        let board_btn = gtk::Button::new();
        board_btn.style_context().add_class("chess-btn");
        board_btn.set_can_focus(false);
        let board_inner = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let board_swatch = gtk::DrawingArea::new();
        board_swatch.set_size_request(10, 10);
        board_swatch.set_valign(gtk::Align::Center);
        let draw_theme = theme_cell.clone();
        board_swatch.connect_draw(move |_, cr| {
            let (l, d) = draw_theme.get().swatch_colors();
            let lf = (l.0 as f64 / 255.0, l.1 as f64 / 255.0, l.2 as f64 / 255.0);
            let df = (d.0 as f64 / 255.0, d.1 as f64 / 255.0, d.2 as f64 / 255.0);
            cr.set_source_rgb(lf.0, lf.1, lf.2);
            cr.rectangle(0.0, 0.0, 5.0, 5.0);
            cr.rectangle(5.0, 5.0, 5.0, 5.0);
            let _ = cr.fill();
            cr.set_source_rgb(df.0, df.1, df.2);
            cr.rectangle(5.0, 0.0, 5.0, 5.0);
            cr.rectangle(0.0, 5.0, 5.0, 5.0);
            let _ = cr.fill();
            gtk::glib::Propagation::Proceed
        });
        let board_label = gtk::Label::new(Some(board_theme_text(board_theme)));
        board_inner.pack_start(&board_swatch, false, false, 0);
        board_inner.pack_start(&board_label, false, false, 0);
        board_btn.add(&board_inner);
        {
            let p = proxy.clone();
            board_btn.connect_clicked(move |_| {
                let _ = p.send_event(AppEvent::Titlebar(TitlebarAction::CycleBoardTheme));
            });
        }
        bar.pack_start(&board_btn, false, false, 0);

        let elo_btn = gtk::Button::with_label("Hide ELO");
        elo_btn.style_context().add_class("chess-btn");
        elo_btn.set_can_focus(false);
        {
            let p = proxy.clone();
            elo_btn.connect_clicked(move |_| {
                let _ = p.send_event(AppEvent::Titlebar(TitlebarAction::ToggleElo));
            });
        }
        bar.pack_start(&elo_btn, false, false, 0);

        let mute_btn = gtk::Button::new();
        mute_btn.style_context().add_class("chess-btn");
        mute_btn.style_context().add_class("chess-nav");
        mute_btn.set_can_focus(false);
        let mute_label = gtk::Label::new(Some(if muted { "Muted" } else { "Sound" }));
        mute_btn.add(&mute_label);
        {
            let p = proxy.clone();
            mute_btn.connect_clicked(move |_| {
                let _ = p.send_event(AppEvent::Titlebar(TitlebarAction::ToggleMute));
            });
        }
        bar.pack_start(&mute_btn, false, false, 0);

        let min_btn = make_win_btn("─", false, TitlebarAction::Minimize, proxy.clone());
        let max_btn = gtk::Button::new();
        max_btn.style_context().add_class("chess-win");
        max_btn.set_can_focus(false);
        let max_label = gtk::Label::new(Some(if maximized { "❐" } else { "□" }));
        max_btn.add(&max_label);
        {
            let p = proxy.clone();
            max_btn.connect_clicked(move |_| {
                let _ = p.send_event(AppEvent::Titlebar(TitlebarAction::Maximize));
            });
        }
        let close_btn = make_win_btn("✕", true, TitlebarAction::Close, proxy);

        bar.pack_start(&min_btn, false, false, 0);
        bar.pack_start(&max_btn, false, false, 0);
        bar.pack_start(&close_btn, false, false, 0);

        let content_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content_box.set_hexpand(true);
        content_box.set_vexpand(true);

        if let Some(vbox) = window.default_vbox() {
            vbox.pack_start(&bar, false, false, 0);
            vbox.pack_start(&content_box, true, true, 0);
            vbox.show_all();
        }

        let this = Self {
            home_btn,
            home_label,
            analysis_btn,
            analysis_label,
            openings_btn,
            openings_label,
            board_label,
            board_swatch,
            board_theme: theme_cell,
            elo_btn,
            mute_btn,
            mute_label,
            max_label,
            content_box,
        };
        this.set_active_route(ActiveRoute::Home);
        this.set_hide_elo(hide_elo);
        this.set_muted(muted);
        this
    }

    pub fn content_box(&self) -> &gtk::Box {
        &self.content_box
    }

    pub fn resize(&self, _width: u32, _scale: f64) {}

    pub fn set_active_route(&self, route: ActiveRoute) {
        update_route_btn(&self.home_btn, &self.home_label, "Home", route == ActiveRoute::Home);
        update_route_btn(
            &self.analysis_btn,
            &self.analysis_label,
            "Analysis",
            route == ActiveRoute::Analysis,
        );
        update_route_btn(
            &self.openings_btn,
            &self.openings_label,
            "Openings",
            route == ActiveRoute::Openings,
        );
    }

    pub fn set_maximized(&self, maximized: bool) {
        self.max_label.set_text(if maximized { "❐" } else { "□" });
    }

    pub fn set_hide_elo(&self, hide_elo: bool) {
        let ctx = self.elo_btn.style_context();
        if hide_elo {
            ctx.add_class("on");
        } else {
            ctx.remove_class("on");
        }
    }

    pub fn set_muted(&self, muted: bool) {
        let ctx = self.mute_btn.style_context();
        if muted {
            ctx.add_class("on");
            self.mute_label.set_text("Muted");
        } else {
            ctx.remove_class("on");
            self.mute_label.set_text("Sound");
        }
    }

    pub fn set_board_theme(&self, theme: BoardTheme) {
        self.board_theme.set(theme);
        self.board_label.set_text(board_theme_text(theme));
        self.board_swatch.queue_draw();
    }
}

fn board_theme_text(theme: BoardTheme) -> &'static str {
    if theme == BoardTheme::Default {
        "Board"
    } else {
        theme.label()
    }
}

fn update_route_btn(btn: &gtk::Button, label: &gtk::Label, text: &str, active: bool) {
    let ctx = btn.style_context();
    if active {
        ctx.add_class("active");
        label.set_markup(&format!(
            "<span foreground='#81B64C'>&#9679;</span>  {text}"
        ));
    } else {
        ctx.remove_class("active");
        label.set_text(text);
    }
}

fn make_nav_btn(text: &str, action: TitlebarAction, proxy: EventLoopProxy<AppEvent>) -> gtk::Button {
    let btn = gtk::Button::with_label(text);
    btn.style_context().add_class("chess-btn");
    btn.style_context().add_class("chess-nav");
    btn.set_can_focus(false);
    btn.connect_clicked(move |_| {
        let _ = proxy.send_event(AppEvent::Titlebar(action));
    });
    btn
}

fn make_route_btn(
    text: &str,
    click_action: TitlebarAction,
    reset_action: TitlebarAction,
    proxy: EventLoopProxy<AppEvent>,
) -> (gtk::Button, gtk::Label) {
    let btn = gtk::Button::new();
    btn.style_context().add_class("chess-btn");
    btn.set_can_focus(false);
    let label = gtk::Label::new(Some(text));
    btn.add(&label);
    let last_click = Cell::new(Option::<Instant>::None);
    btn.connect_clicked(move |_| {
        let now = Instant::now();
        let is_double = last_click
            .get()
            .map(|prev| now.duration_since(prev) <= Duration::from_millis(400))
            .unwrap_or(false);
        if is_double {
            last_click.set(None);
            let _ = proxy.send_event(AppEvent::Titlebar(reset_action));
        } else {
            last_click.set(Some(now));
            let _ = proxy.send_event(AppEvent::Titlebar(click_action));
        }
    });
    (btn, label)
}

fn make_win_btn(
    text: &str,
    is_close: bool,
    action: TitlebarAction,
    proxy: EventLoopProxy<AppEvent>,
) -> gtk::Button {
    let btn = gtk::Button::with_label(text);
    btn.style_context().add_class("chess-win");
    if is_close {
        btn.style_context().add_class("chess-close");
    }
    btn.set_can_focus(false);
    btn.connect_clicked(move |_| {
        let _ = proxy.send_event(AppEvent::Titlebar(action));
    });
    btn
}

fn attach_drag(ev: &gtk::EventBox, proxy: EventLoopProxy<AppEvent>) {
    ev.connect_button_press_event(move |_, event| {
        if event.button() == 1 {
            if event.event_type() == gtk::gdk::EventType::DoubleButtonPress {
                let _ = proxy.send_event(AppEvent::Titlebar(TitlebarAction::Maximize));
            } else {
                let _ = proxy.send_event(AppEvent::Titlebar(TitlebarAction::Drag));
            }
        }
        gtk::glib::Propagation::Proceed
    });
}
