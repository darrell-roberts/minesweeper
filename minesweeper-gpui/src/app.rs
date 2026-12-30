//! Main window
use crate::{
    cell::{Action, CellEvent, CellView},
    format_elapsed,
    rainbow_text::RainbowText,
    resize_window::resizing_window,
    scoreboard::ScoreboardView,
    svg_images::{CLOCK, EXPLODING_MINE, FLAG, MINE},
    theme::Theme,
    title_bar::{TitleBar, TitlebarEvent},
};
use gpui::{
    App, Entity, Render, SharedString, TextAlign, Window, deferred, div, img, prelude::*, rems, svg,
};
use log::error;
use minesweeper::{
    history::save_win,
    model::{Board, Cell, CellState, GameState, Pos},
};
use std::{
    collections::HashMap,
    num::NonZero,
    time::{Duration, Instant},
};

/// Main window view
pub struct MainWindow {
    title_bar: Entity<TitleBar>,
    board: Board,
    elapsed: Option<Duration>,
    start_time: Option<Instant>,
    cell_entities: CellEntities,
    total_mines: SharedString,
    total_flags: SharedString,
    total_opened: SharedString,
    time_label: Option<SharedString>,
    show_scoreboard: bool,
    scoreboard: Entity<ScoreboardView>,
    outcome: Option<SharedString>,
}

/// Cell Entities
pub struct CellEntities {
    entities: Vec<Entity<CellView>>,
    pos_view: HashMap<Pos, usize>,
    rows: Vec<Vec<usize>>,
}

impl CellEntities {
    /// Crate a new [`CellEntities`].
    pub fn new(app: &mut App, board: &Board) -> Self {
        let mut last_row = NonZero::new(1).unwrap();
        let mut row = Vec::new();
        let mut rows = Vec::new();
        let mut entities = Vec::new();
        let mut pos_view = HashMap::new();
        for (index, (pos, cell)) in board.positions().enumerate() {
            if pos.y != last_row {
                let old_row = std::mem::take(&mut row);
                rows.push(old_row);
                last_row = pos.y;
            }
            row.push(index);
            entities.push(CellView::new(app, index, *pos, *cell));
            pos_view.insert(*pos, index);
        }
        rows.push(row);
        Self {
            entities,
            pos_view,
            rows,
        }
    }

    /// View by position
    pub fn by_pos(&self, pos: Pos) -> &Entity<CellView> {
        &self.entities[self.pos_view[&pos]]
    }

    /// Views by rows
    pub fn to_rows(&self) -> impl Iterator<Item = Vec<Entity<CellView>>> {
        self.rows.iter().map(|row| {
            row.iter()
                .map(|index| self.entities[*index].clone())
                .collect()
        })
    }

    /// Replace cells in cell views with new board.
    fn replace(&mut self, board: &Board, cx: &mut Context<MainWindow>, disabled: bool) {
        for (pos, cell) in board.positions() {
            self.by_pos(*pos).update(cx, |cell_view, cx| {
                cell_view.update(*cell, disabled);
                // Let the animation run for one loop.
                if matches!(cell.state, CellState::ExposedMine) {
                    cx.spawn(async |this, cx| {
                        cx.background_executor()
                            // This time is best observed when building in --release
                            .timer(Duration::from_millis(2300))
                            .await;
                        if let Err(err) = this.update(cx, |this, cx| {
                            this.animating_explosing = false;
                            cx.notify();
                        }) {
                            let _err = err;
                        };
                    })
                    .detach();
                }

                cx.notify();
            })
        }
    }
}

impl MainWindow {
    /// Create the [`MainWindow`] view.
    pub fn new(window: &mut Window, app: &mut App) -> Entity<Self> {
        // pre-load the exploding mine animated gif.
        let _ = EXPLODING_MINE.clone().get_render_image(window, app);
        const COLUMNS: u8 = 40;
        const ROWS: u8 = 25;
        let board = Board::new(NonZero::new(COLUMNS).unwrap(), NonZero::new(ROWS).unwrap());
        let cell_entities = CellEntities::new(app, &board);
        let title_bar = TitleBar::new(window, app, "Minesweeper".into());
        let scoreboard = ScoreboardView::new(app);

        app.new(|cx| {
            for cell in &cell_entities.entities {
                cx.subscribe(cell, Self::handle_cell_event).detach();
            }

            cx.subscribe(&title_bar, |main_window, _title_bar_entity, event, cx| {
                match event {
                    TitlebarEvent::Restart => {
                        main_window.board =
                            Board::new(NonZero::new(COLUMNS).unwrap(), NonZero::new(ROWS).unwrap());
                        main_window
                            .cell_entities
                            .replace(&main_window.board, cx, false);
                        main_window.start_time = None;
                        main_window.elapsed = None;
                        main_window.total_flags = "0".into();
                        main_window.total_mines = "0".into();
                        main_window.time_label = None;
                        main_window.outcome = None;
                    }
                    TitlebarEvent::Scoreboard => {
                        main_window.show_scoreboard = true;
                    }
                }

                cx.notify();
            })
            .detach();

            cx.subscribe(
                &scoreboard,
                |main_window, _scoreboard_entity, _event, cx| {
                    main_window.show_scoreboard = false;
                    cx.notify();
                },
            )
            .detach();

            // Game clock.
            cx.spawn(async |this, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;

                    let Some(main_window_entity) = this.upgrade() else {
                        break;
                    };

                    main_window_entity.update(cx, |this, cx| {
                        if matches!(this.board.state(), GameState::Active)
                            && let Some(start_time) = this.start_time
                        {
                            let elapsed = start_time.elapsed();
                            this.elapsed = Some(elapsed);
                            this.time_label = Some(format_elapsed(elapsed.as_secs()).into());
                            cx.notify();
                        }
                    });
                }
            })
            .detach();

            Self {
                title_bar,
                board,
                cell_entities,
                elapsed: None,
                start_time: None,
                total_flags: "0".into(),
                total_mines: "0".into(),
                total_opened: "0".into(),
                time_label: None,
                show_scoreboard: false,
                scoreboard,
                outcome: None,
            }
        })
    }

    /// Open or flag a cell.
    fn handle_cell_event(
        &mut self,
        _cell_entity: Entity<CellView>,
        event: &CellEvent,
        cx: &mut Context<Self>,
    ) {
        match event.action {
            Action::Open => {
                let board_state = *self.board.state();
                if matches!(board_state, GameState::New) {
                    self.start_time = Some(Instant::now());
                }
                let opened_cells = self.board.open_cell(event.pos);

                // Mines are placed on first open.
                if matches!(board_state, GameState::New) {
                    self.total_mines = format!("{}", self.board.mined()).into();
                }

                let game_over = match self.board.state() {
                    GameState::New | GameState::Active => false,
                    GameState::Loss => true,
                    GameState::Win => {
                        self.outcome = Some("You Won!".into());
                        if let Some(duration) = self.elapsed
                            && let Err(err) = save_win(duration.as_secs())
                        {
                            error!("Failed to save win: {err}");
                        }
                        self.scoreboard.update(cx, |scoreboard, cx| {
                            scoreboard.update();
                            cx.notify();
                        });
                        true
                    }
                };

                if game_over {
                    // Replace all cells on the board to render exposed mines and disable input on cells.
                    self.cell_entities.replace(&self.board, cx, true);

                    // Allow mine explosion animation to complete then update the outcome.
                    if matches!(self.board.state(), GameState::Loss) {
                        cx.spawn(async |this, cx| {
                            cx.background_executor()
                                .timer(Duration::from_millis(2300))
                                .await;

                            let Some(this) = this.upgrade() else {
                                return;
                            };

                            this.update(cx, |this, cx| {
                                this.outcome = Some("Game Over. You Lose.".into());
                                cx.notify();
                            });
                        })
                        .detach();
                    }
                } else {
                    self.total_opened = self.board.opened().to_string().into();
                    self.update_cells(cx, opened_cells);
                }
            }
            Action::Flag => {
                if let Some(opened) = self.board.flag_cell(event.pos) {
                    self.update_cells(cx, [opened]);
                    self.total_flags = format!("{}", self.board.flagged()).into();
                }
            }
        }
    }

    /// Update the cell views with the modified cells.
    fn update_cells(
        &mut self,
        cx: &mut Context<'_, Self>,
        updated_cells: impl IntoIterator<Item = (Pos, Cell)>,
    ) {
        for (pos, cell) in updated_cells {
            let cell_entity = self.cell_entities.by_pos(pos);
            cell_entity.update(cx, |cell_view, cx| {
                cell_view.update(cell, false);
                cx.notify();
            });
        }
    }

    fn render_header(&self, theme: Theme) -> impl IntoElement {
        let header_part = || {
            div()
                .flex()
                .bg(theme.header_section())
                .rounded_md()
                .items_center()
                .p_1()
                .gap_1()
        };

        div()
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .justify_between()
            .pl_2()
            .pr_2()
            // Put this first so the left and right chilren get painted over
            // the center allowing them to still be shown.
            .when_some(self.outcome.as_ref(), |this, outcome| {
                let mk_skull = || {
                    svg()
                        .data(include_bytes!("../../svg/skull.svg"))
                        .text_color(theme.text_color())
                        .size(rems(1.0))
                };
                this.child(
                    header_part()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .items_center()
                        .justify_center()
                        .bg(theme.board_bg())
                        .when(matches!(self.board.state(), GameState::Loss), |this| {
                            this.child(mk_skull())
                        })
                        .child(
                            RainbowText::new("outcome", outcome.clone())
                                .period(Duration::from_secs(2)),
                        )
                        .when(matches!(self.board.state(), GameState::Loss), |this| {
                            this.child(mk_skull())
                        }),
                )
            })
            .child(
                header_part()
                    .child(img(MINE.clone()).size(rems(1.25)))
                    .child(self.total_mines.clone())
                    .child(img(FLAG.clone()).size(rems(1.25)))
                    .child(self.total_flags.clone())
                    .child(
                        svg()
                            .data(include_bytes!("../../svg/opened-cells.svg"))
                            .size(rems(1.25))
                            .text_color(theme.text_color()),
                    )
                    .child(self.total_opened.clone()),
            )
            .child(
                header_part()
                    .child(img(CLOCK.clone()).size(rems(1.25)))
                    .when_some(self.time_label.as_ref(), |this, elapsed| {
                        this.child(
                            div()
                                .text_align(TextAlign::Right)
                                .text_sm()
                                .child(elapsed.clone()),
                        )
                    }),
            )
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut gpui::Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme: Theme = window.appearance().into();

        resizing_window().child(
            div()
                .size_full()
                .bg(theme.board_bg())
                .text_color(theme.text_color())
                .flex()
                .flex_col()
                .gap_2()
                .when(self.show_scoreboard, |this| {
                    this.child(deferred(self.scoreboard.clone()))
                })
                .child(self.title_bar.clone())
                .child(self.render_header(theme))
                .child(
                    div().flex().flex_col().items_center().children(
                        self.cell_entities
                            .to_rows()
                            .map(|row| div().flex().flex_row().children(row)),
                    ),
                ),
        )
    }
}
