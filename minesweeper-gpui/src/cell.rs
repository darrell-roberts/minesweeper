//! A Cell view.
use crate::{
    svg_images::{EXPLODING_MINE, FLAG, MINE},
    theme::Theme,
};
use gpui::{
    Animation, AnimationExt, App, ClickEvent, Entity, EventEmitter, SharedString, black, div,
    ease_in_out, img, prelude::*, rems, rgb,
};
use minesweeper::model::{Cell, CellState, Pos};
use std::time::Duration;

/// A Single Cell.
pub struct CellView {
    id: usize,
    cell: Cell,
    pos: Pos,
    label: Option<SharedString>,
    disabled: bool,
    pub animating_explosing: bool,
    explosion_id: usize,
}

/// Cell Event
pub struct CellEvent {
    pub action: Action,
    pub pos: Pos,
}

/// Cell event action
pub enum Action {
    Open,
    Flag,
}

/// Create a label if we have an opened cell with a number of
/// adjacent mines
fn create_label(cell: &Cell) -> Option<SharedString> {
    matches!(cell.state, CellState::Open if cell.adjacent_mines > 0)
        .then(|| SharedString::from(format!("{}", cell.adjacent_mines)))
}

impl CellView {
    /// Crate a new [`CellView`] entity.
    pub fn new(app: &mut App, id: usize, pos: Pos, cell: Cell) -> Entity<Self> {
        app.new(|_cx| Self {
            id,
            cell,
            pos,
            label: create_label(&cell),
            disabled: false,
            animating_explosing: false,
            explosion_id: 0,
        })
    }

    /// Update this view with the cell.
    pub fn update(&mut self, cell: Cell, disabled: bool) {
        self.label = create_label(&cell);
        self.cell = cell;
        self.disabled = disabled;
        self.animating_explosing = matches!(cell.state, CellState::ExposedMine);
        if self.animating_explosing {
            self.explosion_id += 1;
        }
    }

    /// Click callback handler for left and right click.
    /// Left opens the cell and right toggles flagging a cell.
    fn handle_click(
        &mut self,
        event: &ClickEvent,
        _window: &mut gpui::Window,
        cx: &mut Context<'_, CellView>,
    ) {
        let pos = self.pos;
        match self.cell.state {
            CellState::Closed { flagged, .. } => {
                let action = if event.is_right_click() {
                    Some(Action::Flag)
                } else if !flagged {
                    Some(Action::Open)
                } else {
                    None
                };
                if let Some(action) = action {
                    cx.emit(CellEvent { action, pos });
                }
            }
            CellState::Open | CellState::ExposedMine => {}
        }
    }
}

impl EventEmitter<CellEvent> for CellView {}

impl Render for CellView {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme: Theme = window.appearance().into();

        div()
            .id(self.id)
            .size(rems(2.0))
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(theme.cell_border())
            .map(|this| match self.cell.state {
                CellState::Open => this.bg(black()),
                CellState::Closed { flagged, .. } => this.bg(if flagged {
                    theme.cell_flagged()
                } else {
                    theme.cell_closed().alpha(0.8)
                }),
                CellState::ExposedMine => this,
            })
            .when(
                matches!(self.cell.state, CellState::Closed { .. }) && !self.disabled,
                |this| {
                    this.cursor_pointer()
                        .on_aux_click(cx.listener::<ClickEvent>(Self::handle_click))
                        .on_click(cx.listener::<ClickEvent>(Self::handle_click))
                        .active(|style| style.bg(theme.cell_closed().alpha(0.5)))
                        .hover(|style| {
                            style
                                .border_1()
                                .border_color(rgb(0x0099cc))
                                .bg(theme.cell_closed().alpha(1.0))
                        })
                },
            )
            .text_color(match self.cell.adjacent_mines {
                1 => rgb(0x0099ff),
                2 => rgb(0xffff99),
                3..=5 => rgb(0xcc0052),
                _ => rgb(0xffffff),
            })
            .map(|this| match self.cell.state {
                CellState::Closed { flagged, .. } if flagged => {
                    this.child(img(FLAG.clone()).size(rems(1.25)))
                }
                CellState::ExposedMine => this.child(if self.animating_explosing {
                    img(EXPLODING_MINE.clone())
                        .id(self.explosion_id)
                        .size(rems(2.0))
                } else {
                    img(MINE.clone()).id("bomb").size(rems(1.25))
                }),
                _ => this.when_some(self.label.as_ref(), |this, label| this.child(label.clone())),
            })
            .map(|this| match self.cell.state {
                CellState::Open => this
                    .with_animation(
                        "fade",
                        Animation::new(Duration::from_millis(500)).with_easing(ease_in_out),
                        |this, value| this.opacity(value),
                    )
                    .into_any_element(),
                _ => this.into_any_element(),
            })
    }
}
