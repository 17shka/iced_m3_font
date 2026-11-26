//! The glyph styles of the Material Symbols family.

use iced::Font;

/// The glyph shape of a Material Symbols icon.
///
/// A variant exists only when its Cargo feature is enabled (`outlined` is on by
/// default); only enabled styles are subset and embedded. The variant name
/// matches the family suffix, so [`Style::font`] resolves as long as the font was
/// registered (see [`crate::fonts`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Style {
    /// `Material Symbols Outlined` (`outlined` feature, enabled by default).
    #[cfg(feature = "outlined")]
    Outlined,

    /// `Material Symbols Rounded` (`rounded` feature).
    #[cfg(feature = "rounded")]
    Rounded,

    /// `Material Symbols Sharp` (`sharp` feature).
    #[cfg(feature = "sharp")]
    Sharp,
}

impl Style {
    /// Every style enabled in this build.
    pub const ALL: &'static [Self] = &[
        #[cfg(feature = "outlined")]
        Self::Outlined,
        #[cfg(feature = "rounded")]
        Self::Rounded,
        #[cfg(feature = "sharp")]
        Self::Sharp,
    ];

    /// The font family name, e.g. `"Material Symbols Outlined"`.
    pub const fn family(self) -> &'static str {
        match self {
            #[cfg(feature = "outlined")]
            Self::Outlined => crate::icons::outlined::FAMILY,
            #[cfg(feature = "rounded")]
            Self::Rounded => crate::icons::rounded::FAMILY,
            #[cfg(feature = "sharp")]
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
            #[cfg(feature = "outlined")]
            Self::Outlined => crate::icons::outlined::FONT,
            #[cfg(feature = "rounded")]
            Self::Rounded => crate::icons::rounded::FONT,
            #[cfg(feature = "sharp")]
            Self::Sharp => crate::icons::sharp::FONT,
        }
    }

    /// Every glyph contained in [`Style::bytes`], sorted.
    ///
    /// Includes the private-use codepoints of the filled variants.
    pub fn glyphs(self) -> &'static [char] {
        match self {
            #[cfg(feature = "outlined")]
            Self::Outlined => crate::icons::outlined::__GLYPHS,
            #[cfg(feature = "rounded")]
            Self::Rounded => crate::icons::rounded::__GLYPHS,
            #[cfg(feature = "sharp")]
            Self::Sharp => crate::icons::sharp::__GLYPHS,
        }
    }

    /// Returns `true` if `glyph` was compiled into the subset font.
    pub fn contains(self, glyph: char) -> bool {
        self.glyphs().binary_search(&glyph).is_ok()
    }
}
