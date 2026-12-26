//! Window Header.
use super::{clock, flag, format_elapsed, mine};
use iced::{
    Element, Length,
    widget::{Column, container, row, text},
};
use minesweeper::model::Board;

/// Header view.
pub struct Header {
    elapsed_seconds: u64,
    opened: usize,
    flagged: usize,
    mined: usize,
}

impl Header {
    /// Create the header view.
    pub fn new(board: &Board, elapsed_seconds: u64) -> Self {
        Self {
            elapsed_seconds,
            opened: board.opened(),
            flagged: board.flagged(),
            mined: board.mined(),
        }
    }
}

impl Header {
    /// Render header
    pub fn view<'a, Message>(&self) -> Element<'a, Message>
    where
        Message: 'a,
    {
        let column = Column::new().push(
            container(
                row![
                    text!("Opened: {}", self.opened),
                    row![flag(), text!("{}", self.flagged)],
                    row![
                        container(mine()).width(25).height(25),
                        text!("{}", self.mined)
                    ],
                    row![clock(), text!(" {}", format_elapsed(self.elapsed_seconds))]
                ]
                .spacing(20),
            )
            .width(Length::Fill)
            .center_x(Length::Fill),
        );

        container(column)
            .padding(10)
            .width(Length::Fill)
            .center_x(Length::Fill)
            .into()
    }
}
