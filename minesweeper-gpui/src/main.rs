//! Minesweeper using GPUI
use app::MainWindow;
use gpui::{Hsla, WindowDecorations, WindowKind, WindowOptions, point, px};
use gpui_platform::application;

mod app;
mod cell;
mod rainbow_text;
mod resize_window;
mod scoreboard;
mod svg_images;
mod theme;
mod title_bar;

fn main() {
    env_logger::init();

    application().run(|app| {
        app.open_window(
            WindowOptions {
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Minesweeper".into()),
                    traffic_light_position: Some(point(px(9.), px(9.))),
                    appears_transparent: true,
                }),
                window_decorations: Some(WindowDecorations::Client),
                is_movable: true,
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

/// Brighten color
fn brighten(color: Hsla, amount: f32) -> Hsla {
    Hsla {
        l: (color.l + amount).clamp(0.0, 1.0),
        ..color
    }
}
