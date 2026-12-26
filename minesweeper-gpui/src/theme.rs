//! Light and dark theme colors
use gpui::{Global, Rgba, WindowAppearance, black, rgb};

/// Color theme
#[derive(Debug, Copy, Clone)]
pub enum Theme {
    Dark,
    Light,
}

impl Theme {
    pub fn board_bg(&self) -> Rgba {
        black().into()
    }

    pub fn hover(&self) -> Rgba {
        rgb(0x2a2a2a)
    }

    pub fn surface(&self) -> Rgba {
        rgb(0x1e1e1e)
    }

    pub fn border(&self) -> Rgba {
        rgb(0x3a3a3a)
    }

    pub fn text_color(&self) -> Rgba {
        rgb(0xe5e5e5)
    }

    pub fn popover_bg(&self) -> Rgba {
        rgb(0x808080)
    }

    pub fn title_bar_bg(&self) -> Rgba {
        rgb(0x262626)
    }

    pub fn cell_closed(&self) -> Rgba {
        rgb(0x5f8eed)
    }

    pub fn cell_border(&self) -> Rgba {
        rgb(0x252427)
    }

    pub fn cell_flagged(&self) -> Rgba {
        rgb(0x2c426d)
    }
}

impl Global for Theme {}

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
