//! A Cell view.
use crate::{
    svg_images::{BOMB, FLAG},
    theme::Theme,
};
use gpui::{
    Animation, AnimationExt, App, ClickEvent, Entity, EventEmitter, SharedString, black, bounce,
    div, ease_in_out, img, prelude::*, px, red, rems, rgb,
};
use minesweeper::model::{Cell, CellState, Pos};
use std::time::Duration;

enum CellAnimation {
    Open,
    Explode,
}

/// A Single Cell.
pub struct CellView {
    id: usize,
    cell: Cell,
    pos: Pos,
    label: Option<SharedString>,
    animate: Option<CellAnimation>,
    disabled: bool,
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
            animate: None,
            disabled: false,
        })
    }

    /// Update this view with the cell.
    pub fn update(&mut self, cell: Cell, disabled: bool) {
        self.label = create_label(&cell);
        self.cell = cell;
        self.animate = match cell.state {
            CellState::ExposedMine => Some(CellAnimation::Explode),
            CellState::Open => Some(CellAnimation::Open),
            CellState::Closed { .. } => None,
        };
        self.disabled = disabled;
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
            .bg(match self.cell.state {
                CellState::Open => black().into(),
                CellState::Closed { .. } => theme.cell_closed(),
                CellState::ExposedMine => red().into(),
            })
            .when(
                matches!(self.cell.state, CellState::Closed { .. }) && !self.disabled,
                |this| {
                    this.cursor_pointer()
                        .on_aux_click(cx.listener::<ClickEvent>(Self::handle_click))
                        .on_click(cx.listener::<ClickEvent>(Self::handle_click))
                        .hover(|style| {
                            style
                                .border_1()
                                .border_color(rgb(0x0099cc))
                                .bg(theme.cell_closed().alpha(0.8))
                        })
                },
            )
            .border_color(theme.cell_border())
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
                CellState::ExposedMine => this.child(img(BOMB.clone()).size(rems(1.25))),
                _ => this.when_some(self.label.as_ref(), |this, label| this.child(label.clone())),
            })
            .map(|this| match self.animate {
                Some(CellAnimation::Explode) => div()
                    .with_animation(
                        "bounce",
                        Animation::new(Duration::from_secs(1)).with_easing(bounce(ease_in_out)),
                        |el, val| el.top(px(val * 40.)),
                    )
                    .child(this)
                    .into_any_element(),
                Some(CellAnimation::Open) => div()
                    .with_animation(
                        "fade",
                        Animation::new(Duration::from_millis(500)).with_easing(ease_in_out),
                        |el, v| el.opacity(v),
                    )
                    .child(this)
                    .into_any_element(),
                None => this.into_any_element(),
            })
    }
}
