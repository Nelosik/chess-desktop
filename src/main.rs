#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod config;
mod shortcut;
mod ui;
mod webview;

use app::{App, AppEvent};
use config::AppConfig;
use tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
#[cfg(target_os = "windows")]
use tao::platform::windows::WindowBuilderExtWindows;
use tao::window::{Icon, WindowBuilder};

const PAWN_ICON_RGBA: &[u8] = include_bytes!("../assets/pawn_64.rgba");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    shortcut::ensure_start_menu_shortcut();
    webview::configure_browser_flags();

    let config = AppConfig::load();
    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let icon = Icon::from_rgba(PAWN_ICON_RGBA.to_vec(), 64, 64).ok();

    let mut builder = WindowBuilder::new()
        .with_title("Chess")
        .with_inner_size(PhysicalSize::new(config.width, config.height))
        .with_min_inner_size(LogicalSize::new(760.0, 520.0))
        .with_decorations(false)
        .with_resizable(true)
        .with_maximized(config.maximized)
        .with_window_icon(icon.clone());

    #[cfg(target_os = "windows")]
    {
        builder = builder
            .with_undecorated_shadow(true)
            .with_taskbar_icon(icon);
    }

    if let (Some(x), Some(y)) = (config.x, config.y) {
        if (-3000..=10000).contains(&x) && (-3000..=10000).contains(&y) {
            builder = builder.with_position(PhysicalPosition::new(x, y));
        }
    }

    let window = builder.build(&event_loop)?;
    let mut app = App::new(window, config, proxy)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                app.save_geometry();
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(size),
                ..
            } => app.on_resize(size),
            Event::WindowEvent {
                event: WindowEvent::Moved(pos),
                ..
            } => app.on_moved(pos),
            Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { scale_factor, .. },
                ..
            } => app.on_scale_changed(scale_factor),
            Event::UserEvent(AppEvent::PreloadAnalysis) => app.preload_analysis(),
            Event::UserEvent(AppEvent::SuspendAnalysisIfHidden) => {
                app.suspend_analysis_if_hidden()
            }
            Event::UserEvent(AppEvent::ContentLoaded(tab)) => app.on_content_loaded(tab),
            Event::UserEvent(AppEvent::ContentIpc(msg)) => app.on_content_ipc(&msg),
            Event::UserEvent(AppEvent::Titlebar(action)) => {
                if app.on_titlebar_action(action) {
                    *control_flow = ControlFlow::Exit;
                }
            }
            _ => {}
        }
    });
}
