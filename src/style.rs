//! The glyph styles of the Material Symbols family.

use iced::Font;

/// The glyph shape of a Material Symbols icon.
///
/// Register the font with iced using [`crate::fonts`] before drawing icons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Style {
    /// `Material Symbols Outlined`.
    Outlined,

    /// `Material Symbols Rounded`.
    Rounded,

    /// `Material Symbols Sharp`.
    Sharp,
}

impl Style {
    /// All three Material Symbols styles.
    pub const ALL: &'static [Self] = &[Self::Outlined, Self::Rounded, Self::Sharp];

    /// The font family name, e.g. `"Material Symbols Outlined"`.
    pub const fn family(self) -> &'static str {
        match self {
            Self::Outlined => crate::icons::outlined::FAMILY,
            Self::Rounded => crate::icons::rounded::FAMILY,
            Self::Sharp => crate::icons::sharp::FAMILY,
        }
    }

    /// Builds an [`iced::Font`] pointing at this style.
    ///
    /// The font must be registered with iced, otherwise the glyph renders blank.
    pub const fn font(self) -> Font {
        Font::with_name(self.family())
    }

    /// The subsetted font, ready for `iced::application(..).font(..)`.
    pub fn bytes(self) -> &'static [u8] {
        match self {
            Self::Outlined => crate::icons::outlined::FONT,
            Self::Rounded => crate::icons::rounded::FONT,
            Self::Sharp => crate::icons::sharp::FONT,
        }
    }

    /// Every glyph contained in [`Style::bytes`], sorted.
    ///
    /// Includes the private-use codepoints of the filled variants.
    pub fn glyphs(self) -> &'static [char] {
        match self {
            Self::Outlined => crate::icons::outlined::__GLYPHS,
            Self::Rounded => crate::icons::rounded::__GLYPHS,
            Self::Sharp => crate::icons::sharp::__GLYPHS,
        }
    }

    /// Returns `true` if `glyph` was compiled into the subset font.
    pub fn contains(self, glyph: char) -> bool {
        self.glyphs().binary_search(&glyph).is_ok()
    }

    pub(crate) const fn filled_glyph(self, glyph: char) -> Option<char> {
        match self {
            Self::Outlined => crate::icons::outlined::__filled_glyph(glyph),
            Self::Rounded => crate::icons::rounded::__filled_glyph(glyph),
            Self::Sharp => crate::icons::sharp::__filled_glyph(glyph),
        }
    }

    pub(crate) const fn variant_glyph(
        self,
        glyph: char,
        filled: Option<char>,
        is_filled: bool,
        axes: crate::Axes,
    ) -> char {
        match self {
            Self::Outlined => {
                crate::icons::outlined::__variant_glyph(glyph, filled, is_filled, axes)
            }
            Self::Rounded => crate::icons::rounded::__variant_glyph(glyph, filled, is_filled, axes),
            Self::Sharp => crate::icons::sharp::__variant_glyph(glyph, filled, is_filled, axes),
        }
    }
}
