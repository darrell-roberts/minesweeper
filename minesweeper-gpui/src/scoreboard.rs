//! Scoreboard view
use crate::{format_elapsed, theme::Theme};
use gpui::{
    App, ClickEvent, Entity, EventEmitter, SharedString, Window, div, prelude::*, px, relative, rgb,
};
use minesweeper::history::{Win, load_wins};

pub struct ScoreBoardEvent;

#[derive(Debug)]
struct WinView {
    win: SharedString,
    date: SharedString,
}

impl From<Win> for WinView {
    fn from(win: Win) -> Self {
        Self {
            win: format_elapsed(win.duration).into(),
            date: win.date.format("%v").to_string().into(),
        }
    }
}

#[derive(Debug)]
pub struct ScoreboardView {
    wins: Vec<WinView>,
}

impl ScoreboardView {
    /// Create a new scoreboard entity.
    pub fn new(app: &mut App) -> Entity<Self> {
        let wins = load_wins()
            .into_iter()
            .flat_map(|history| history.wins)
            .map(Into::into)
            .collect::<Vec<WinView>>();
        app.new(|_cx| Self { wins })
    }

    /// Reload wins
    pub fn update(&mut self) {
        let wins = load_wins()
            .into_iter()
            .flat_map(|history| history.wins)
            .map(Into::into)
            .collect::<Vec<WinView>>();
        self.wins = wins;
    }
}

impl EventEmitter<ScoreBoardEvent> for ScoreboardView {}

impl Render for ScoreboardView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme: Theme = window.appearance().into();

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .child(
                div()
                    .w(relative(0.6))
                    .h(relative(0.6))
                    .flex()
                    .flex_col()
                    // .items_center()
                    .gap_4()
                    .bg(rgb(0x2d2d2d))
                    .border_1()
                    .border_color(theme.board_bg())
                    .rounded(px(8.0))
                    // .justify_center()
                    .child(render_header(cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .children(self.wins.iter().map(render_win)),
                    ),
            )
    }
}

fn render_header(cx: &Context<ScoreboardView>) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .p_4()
        .gap_4()
        .justify_between()
        .child("Scoreboard")
        .child(
            div()
                .id("close")
                .cursor_pointer()
                .child(
                    div()
                        .bg(rgb(0x6666ff))
                        .pl_2()
                        .pr_2()
                        .rounded_md()
                        .child("Close"),
                )
                .on_click(cx.listener::<ClickEvent>(|_this, _, _, cx| {
                    cx.emit(ScoreBoardEvent);
                })),
        )
}

fn render_win(win: &WinView) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .gap_4()
        .child(win.win.clone())
        .child(win.date.clone())
}
