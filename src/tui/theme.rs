//! Sanzo Wada / Strop / Alder terminal palettes.
//!
//! Exact RGB values aligned with `strop.dev` and `wada_copper.toml`
//! (Wada plates 263 & 343) across 6 built-in themes: Copper, Copper Light,
//! Hone, Kiln, Slate, and native Terminal.

use ratatui::style::Color;

use crate::config::ThemeName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticRole {
    Background,
    Panel,
    Raised,
    Text,
    Secondary,
    Muted,
    Faint,
    Guide,
    Focus,
    OnFocus,
    Correct,
    Mist,
    Olive,
    Warning,
    Error,
    ErrorBackground,
    SelectedBackground,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    colors: [Color; 17],
}

impl Palette {
    /// Preview swatch roles rendered inline in Settings.
    pub const SWATCH_ROLES: [SemanticRole; 5] = [
        SemanticRole::Background,
        SemanticRole::Focus,
        SemanticRole::Correct,
        SemanticRole::Mist,
        SemanticRole::Error,
    ];

    #[must_use]
    pub const fn for_theme(theme: ThemeName) -> Self {
        match theme {
            ThemeName::Copper => Self::copper(),
            ThemeName::CopperLight => Self::copper_light(),
            ThemeName::Hone => Self::hone(),
            ThemeName::Kiln => Self::kiln(),
            ThemeName::Slate => Self::slate(),
            ThemeName::Terminal => Self::terminal(),
        }
    }

    /// Wada Copper Dark (`#201e1c` warm charcoal + `#e8985f` copper + `#a4d3bd` sage).
    #[must_use]
    pub const fn copper() -> Self {
        Self {
            colors: [
                Color::Rgb(32, 30, 28),    // Background (#201e1c)
                Color::Rgb(42, 40, 38),    // Panel (#2a2826)
                Color::Rgb(53, 50, 47),    // Raised (#35322f)
                Color::Rgb(239, 235, 227), // Text (#efebe3)
                Color::Rgb(208, 202, 191), // Secondary (#d0cabf)
                Color::Rgb(150, 143, 133), // Muted (#968f85)
                Color::Rgb(98, 93, 87),    // Faint (#625d57)
                Color::Rgb(64, 61, 57),    // Guide (#403d39)
                Color::Rgb(232, 152, 95),  // Focus (#e8985f)
                Color::Rgb(31, 19, 11),    // OnFocus (#1f130b)
                Color::Rgb(164, 211, 189), // Correct (#a4d3bd)
                Color::Rgb(169, 195, 207), // Mist (#a9c3cf)
                Color::Rgb(185, 207, 155), // Olive (#b9cf9b)
                Color::Rgb(238, 180, 128), // Warning (#eeb480)
                Color::Rgb(239, 149, 132), // Error (#ef9584)
                Color::Rgb(59, 38, 35),    // ErrorBackground (#3b2623)
                Color::Rgb(50, 67, 74),    // SelectedBackground (#32434a)
            ],
        }
    }

    /// Alder Paper / Copper Light (`#f7f4ed` warm paper + `#9a4a1e` copper).
    #[must_use]
    pub const fn copper_light() -> Self {
        Self {
            colors: [
                Color::Rgb(247, 244, 237), // Background (#f7f4ed)
                Color::Rgb(239, 235, 225), // Panel (#efebe1)
                Color::Rgb(226, 221, 209), // Raised (#e2ddd1)
                Color::Rgb(29, 35, 32),    // Text (#1d2320)
                Color::Rgb(70, 77, 71),    // Secondary (#464d47)
                Color::Rgb(99, 107, 100),  // Muted (#636b64)
                Color::Rgb(163, 159, 150), // Faint (#a39f96)
                Color::Rgb(203, 198, 186), // Guide (#cbc6ba)
                Color::Rgb(154, 74, 30),   // Focus (#9a4a1e)
                Color::Rgb(255, 255, 255), // OnFocus (#ffffff)
                Color::Rgb(47, 101, 72),   // Correct (#2f6548)
                Color::Rgb(59, 99, 118),   // Mist (#3b6376)
                Color::Rgb(86, 109, 52),   // Olive (#566d34)
                Color::Rgb(140, 90, 18),   // Warning (#8c5a12)
                Color::Rgb(156, 51, 41),   // Error (#9c3329)
                Color::Rgb(242, 221, 214), // ErrorBackground (#f2ddd6)
                Color::Rgb(229, 210, 190), // SelectedBackground (#e5d2be)
            ],
        }
    }

    /// Hone (`#15171c` graphite + `#e8a848` amber).
    #[must_use]
    pub const fn hone() -> Self {
        Self {
            colors: [
                Color::Rgb(21, 23, 28),    // Background
                Color::Rgb(28, 31, 37),    // Panel
                Color::Rgb(35, 39, 47),    // Raised
                Color::Rgb(230, 225, 214), // Text
                Color::Rgb(195, 198, 206), // Secondary
                Color::Rgb(133, 140, 154), // Muted
                Color::Rgb(74, 81, 96),    // Faint
                Color::Rgb(47, 53, 66),    // Guide
                Color::Rgb(232, 168, 72),  // Focus
                Color::Rgb(21, 23, 28),    // OnFocus
                Color::Rgb(142, 199, 168), // Correct
                Color::Rgb(142, 181, 214), // Mist
                Color::Rgb(180, 200, 135), // Olive
                Color::Rgb(232, 184, 90),  // Warning
                Color::Rgb(229, 131, 120), // Error
                Color::Rgb(54, 34, 37),    // ErrorBackground
                Color::Rgb(48, 64, 90),    // SelectedBackground
            ],
        }
    }

    /// Kiln (`#141312` deep charcoal + `#dc7a59` terracotta).
    #[must_use]
    pub const fn kiln() -> Self {
        Self {
            colors: [
                Color::Rgb(20, 19, 18),    // Background
                Color::Rgb(28, 27, 25),    // Panel
                Color::Rgb(38, 36, 33),    // Raised
                Color::Rgb(242, 238, 230), // Text
                Color::Rgb(196, 191, 179), // Secondary
                Color::Rgb(146, 141, 131), // Muted
                Color::Rgb(90, 86, 79),    // Faint
                Color::Rgb(54, 51, 47),    // Guide
                Color::Rgb(220, 122, 89),  // Focus
                Color::Rgb(20, 19, 18),    // OnFocus
                Color::Rgb(157, 201, 168), // Correct
                Color::Rgb(153, 183, 201), // Mist
                Color::Rgb(185, 200, 139), // Olive
                Color::Rgb(229, 170, 107), // Warning
                Color::Rgb(234, 134, 120), // Error
                Color::Rgb(54, 32, 30),    // ErrorBackground
                Color::Rgb(63, 66, 102),   // SelectedBackground
            ],
        }
    }

    /// Slate (`#1a1c20` low-chroma dark + `#c9b27e` brass).
    #[must_use]
    pub const fn slate() -> Self {
        Self {
            colors: [
                Color::Rgb(26, 28, 32),    // Background
                Color::Rgb(32, 35, 41),    // Panel
                Color::Rgb(39, 43, 50),    // Raised
                Color::Rgb(220, 217, 210), // Text
                Color::Rgb(174, 177, 183), // Secondary
                Color::Rgb(133, 138, 147), // Muted
                Color::Rgb(84, 89, 98),    // Faint
                Color::Rgb(52, 57, 66),    // Guide
                Color::Rgb(201, 178, 126), // Focus
                Color::Rgb(26, 28, 32),    // OnFocus
                Color::Rgb(150, 191, 168), // Correct
                Color::Rgb(150, 176, 196), // Mist
                Color::Rgb(176, 190, 142), // Olive
                Color::Rgb(216, 181, 120), // Warning
                Color::Rgb(216, 139, 130), // Error
                Color::Rgb(53, 37, 39),    // ErrorBackground
                Color::Rgb(52, 58, 69),    // SelectedBackground
            ],
        }
    }

    /// Native terminal ANSI defaults (accessible / NO_COLOR friendly).
    #[must_use]
    pub const fn terminal() -> Self {
        Self {
            colors: [
                Color::Reset,    // Background
                Color::Reset,    // Panel
                Color::Reset,    // Raised
                Color::Reset,    // Text
                Color::Reset,    // Secondary
                Color::DarkGray, // Muted
                Color::DarkGray, // Faint
                Color::DarkGray, // Guide
                Color::Yellow,   // Focus
                Color::Black,    // OnFocus
                Color::Green,    // Correct
                Color::Cyan,     // Mist
                Color::Green,    // Olive
                Color::Yellow,   // Warning
                Color::Red,      // Error
                Color::Reset,    // ErrorBackground
                Color::DarkGray, // SelectedBackground
            ],
        }
    }

    #[must_use]
    pub const fn color(self, role: SemanticRole) -> Color {
        match role {
            SemanticRole::Background => self.colors[0],
            SemanticRole::Panel => self.colors[1],
            SemanticRole::Raised => self.colors[2],
            SemanticRole::Text => self.colors[3],
            SemanticRole::Secondary => self.colors[4],
            SemanticRole::Muted => self.colors[5],
            SemanticRole::Faint => self.colors[6],
            SemanticRole::Guide => self.colors[7],
            SemanticRole::Focus => self.colors[8],
            SemanticRole::OnFocus => self.colors[9],
            SemanticRole::Correct => self.colors[10],
            SemanticRole::Mist => self.colors[11],
            SemanticRole::Olive => self.colors[12],
            SemanticRole::Warning => self.colors[13],
            SemanticRole::Error => self.colors[14],
            SemanticRole::ErrorBackground => self.colors[15],
            SemanticRole::SelectedBackground => self.colors[16],
        }
    }
}
