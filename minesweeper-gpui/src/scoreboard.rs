//! Scoreboard view
use crate::{brighten, format_elapsed, svg_images::TROPHY, theme::Theme};
use gpui::{
    App, ClickEvent, Entity, EventEmitter, SharedString, Window, div, img, prelude::*, px, rems,
    rgb,
};
use minesweeper::history::{Win, load_wins};

// Signal close view to parent
pub struct ScoreBoardEvent;

#[derive(Debug)]
struct WinView {
    rank: SharedString,
    win: SharedString,
    date: SharedString,
}

impl WinView {
    fn new((win, rank): (Win, usize)) -> Self {
        Self {
            rank: rank.to_string().into(),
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
        app.new(|_cx| Self {
            wins: load_win_views(),
        })
    }

    /// Reload wins
    pub fn update(&mut self) {
        self.wins = load_win_views();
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
                    .flex()
                    .flex_col()
                    .bg(theme.scoreboard_bg())
                    .border_1()
                    .border_color(theme.board_bg())
                    .rounded(px(8.0))
                    .child(render_header(cx, theme))
                    .child(
                        div()
                            .p_2()
                            .items_center()
                            .children(self.wins.iter().map(render_win)),
                    )
                    .shadow_md(),
            )
    }
}

fn render_header(cx: &Context<ScoreboardView>, theme: Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .p_2()
        .justify_between()
        .child(
            div()
                .flex()
                .gap_1()
                .child(img(TROPHY.clone()).size(rems(1.5)))
                .child("Scoreboard"),
        )
        .child(
            div()
                .id("close")
                .cursor_pointer()
                .bg(theme.button())
                .pl_2()
                .pr_2()
                .rounded_md()
                .hover(|style| style.bg(brighten(rgb(0x6666ff).into(), 0.05)))
                .child("Close")
                .active(|style| style.bg(rgb(0x6666ff).alpha(0.8)))
                .on_click(cx.listener::<ClickEvent>(|_this, _, _, cx| {
                    cx.emit(ScoreBoardEvent);
                })),
        )
}

fn render_win(win: &WinView) -> impl IntoElement {
    div()
        .flex()
        .w_full()
        .gap_1()
        .child(div().w(rems(1.2)).child(win.rank.clone()))
        .child(div().flex_1().min_w_0().child(win.win.clone()))
        .child(
            div()
                .flex_none()
                .flex()
                .justify_end()
                .child(win.date.clone()),
        )
}

fn load_win_views() -> Vec<WinView> {
    load_wins()
        .into_iter()
        .flat_map(|history| history.wins)
        .zip(1..)
        .map(WinView::new)
        .collect()
}
