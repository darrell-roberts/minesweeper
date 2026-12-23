//! Minesweeper using GPUI
use app::MainWindow;
use gpui::{WindowDecorations, WindowKind, WindowOptions, point, px};
use gpui_platform::application;

mod app;
mod cell;
mod resize_window;
mod scoreboard;
mod svg_images;
mod theme;
mod title_bar;

fn main() {
    application().run(|app| {
        app.open_window(
            WindowOptions {
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Minesweeper".into()),
                    traffic_light_position: Some(point(px(9.), px(9.))),
                    appears_transparent: true,
                }),
                window_decorations: Some(WindowDecorations::Client),
                // window_min_size: Some(size(px(400.), px(800.))),
                is_movable: true,
                // window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                //     None,
                //     size(px(1024.0), px(768.0)),
                //     app,
                // ))),
                show: true,
                focus: true,
                kind: WindowKind::Normal,
                app_id: Some("io.github.darrellroberts.minesweeper".into()),
                ..Default::default()
            },
            MainWindow::new,
        )
        .detach();
    });
}

/// Displayable elapsed time.
fn format_elapsed(seconds: u64) -> String {
    match seconds {
        0..=59 => format!("{seconds} seconds"),
        60..=3599 => format!(
            "{} minute(s) {} seconds",
            seconds.div_euclid(60),
            seconds.rem_euclid(60)
        ),
        3600.. => format!("{} hours", seconds.div_euclid(3600)),
    }
}
