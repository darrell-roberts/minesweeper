//! Light and dark theme colors
use gpui::{Rgba, WindowAppearance, rgb};

/// Color theme
#[derive(Debug, Copy, Clone)]
pub enum Theme {
    Dark,
    Light,
}

impl Theme {
    pub fn board_bg(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0x0,
            Theme::Light => 0xf9f7ec,
        })
    }

    pub fn hover(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0x2A2A2A,
            Theme::Light => 0xD0DEBA,
        })
    }

    pub fn border(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0x3A3A3A,
            Theme::Light => 0x3A3A3A,
        })
    }

    pub fn text_color(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0xE5E5E5,
            Theme::Light => 0x0,
        })
    }

    pub fn popover_bg(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0x808080,
            Theme::Light => 0x808080,
        })
    }

    pub fn title_bar_bg(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0x262626,
            Theme::Light => 0xF2F2F2,
        })
    }

    pub fn cell_closed(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0x5F8EED,
            Theme::Light => 0x5F8EED,
        })
    }

    pub fn cell_border(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0x252427,
            Theme::Light => 0xf2f2f2,
        })
    }

    pub fn cell_flagged(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0x2C426D,
            Theme::Light => 0x2C426D,
        })
    }

    pub fn header_section(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0x4A494F,
            Theme::Light => 0x99CCFF,
        })
    }

    pub fn adjacent_mines(&self, mines: u8) -> Rgba {
        rgb(match (self, mines) {
            (Theme::Dark, 1) => 0x0099ff,
            (Theme::Dark, 2) => 0xffff99,
            (Theme::Dark, 3..=5) => 0xcc0052,
            (Theme::Light, 1) => 0x808080,
            (Theme::Light, 2) => 0xe68a00,
            (Theme::Light, 3..=5) => 0x800000,
            _ => return self.text_color(),
        })
    }

    pub fn scoreboard_bg(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0x2d2d2d,
            Theme::Light => 0xf0e3a8,
        })
    }

    pub fn button(&self) -> Rgba {
        rgb(match self {
            Theme::Dark => 0x6666ff,
            Theme::Light => 0x99ccff,
        })
    }
}

impl From<WindowAppearance> for Theme {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light => Self::Light,
            WindowAppearance::VibrantLight => Self::Light,
            WindowAppearance::Dark => Self::Dark,
            WindowAppearance::VibrantDark => Self::Dark,
        }
    }
}
