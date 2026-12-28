//! Semantic Alder terminal palettes (charcoal dark, warm paper light, native terminal).

use ratatui::style::Color;

use crate::config::ThemeName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticRole {
    Background,
    Panel,
    Text,
    Muted,
    Border,
    Focus,
    Correct,
    Error,
    ErrorBackground,
    Warning,
    SelectedBackground,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    colors: [Color; 11],
}

impl Palette {
    #[must_use]
    pub const fn for_theme(theme: ThemeName) -> Self {
        match theme {
            ThemeName::Dark => Self::alder_dark(),
            ThemeName::Light => Self::alder_light(),
            ThemeName::Terminal => Self::terminal(),
        }
    }

    /// Alder charcoal: warm copper locates current action, sage marks correct, rose marks errors.
    #[must_use]
    pub const fn alder_dark() -> Self {
        Self {
            colors: [
                Color::Rgb(32, 30, 28),
                Color::Rgb(42, 40, 38),
                Color::Rgb(239, 235, 227),
                Color::Rgb(173, 167, 158),
                Color::Rgb(83, 80, 75),
                Color::Rgb(237, 160, 110),
                Color::Rgb(140, 203, 166),
                Color::Rgb(235, 149, 141),
                Color::Rgb(53, 39, 37),
                Color::Rgb(232, 194, 114),
                Color::Rgb(51, 41, 33),
            ],
        }
    }

    /// Alder paper: explicit warm light ground.
    #[must_use]
    pub const fn alder_light() -> Self {
        Self {
            colors: [
                Color::Rgb(247, 244, 237),
                Color::Rgb(253, 251, 246),
                Color::Rgb(29, 35, 32),
                Color::Rgb(86, 94, 87),
                Color::Rgb(195, 194, 188),
                Color::Rgb(154, 74, 30),
                Color::Rgb(47, 101, 72),
                Color::Rgb(150, 51, 41),
                Color::Rgb(240, 225, 217),
                Color::Rgb(133, 92, 14),
                Color::Rgb(241, 229, 218),
            ],
        }
    }

    /// Native terminal defaults.
    #[must_use]
    pub const fn terminal() -> Self {
        Self {
            colors: [Color::Reset; 11],
        }
    }

    #[must_use]
    pub const fn color(self, role: SemanticRole) -> Color {
        match role {
            SemanticRole::Background => self.colors[0],
            SemanticRole::Panel => self.colors[1],
            SemanticRole::Text => self.colors[2],
            SemanticRole::Muted => self.colors[3],
            SemanticRole::Border => self.colors[4],
            SemanticRole::Focus => self.colors[5],
            SemanticRole::Correct => self.colors[6],
            SemanticRole::Error => self.colors[7],
            SemanticRole::ErrorBackground => self.colors[8],
            SemanticRole::Warning => self.colors[9],
            SemanticRole::SelectedBackground => self.colors[10],
        }
    }
}
