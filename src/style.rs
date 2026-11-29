//! The glyph styles of the Material Symbols family.

use iced::Font;

use crate::Axes;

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

    /// The generated module that holds this style's subset font and glyph maps.
    pub(crate) const fn module(self) -> &'static Module {
        match self {
            Self::Outlined => &crate::icons::outlined::MODULE,
            Self::Rounded => &crate::icons::rounded::MODULE,
            Self::Sharp => &crate::icons::sharp::MODULE,
        }
    }

    /// The font family name, e.g. `"Material Symbols Outlined"`.
    pub const fn family(self) -> &'static str {
        self.module().family
    }

    /// Builds an [`iced::Font`] pointing at this style.
    ///
    /// The font must be registered with iced, otherwise the glyph renders blank.
    pub const fn font(self) -> Font {
        Font::with_name(self.family())
    }

    /// The subsetted font, ready for `iced::application(..).font(..)`.
    pub fn bytes(self) -> &'static [u8] {
        (self.module().font)()
    }

    /// The original variable font, for browsing the whole catalogue.
    ///
    /// Large: prefer [`Style::bytes`] unless every glyph is needed.
    pub fn source_font(self) -> &'static [u8] {
        (self.module().source_font)()
    }

    /// Every glyph contained in [`Style::bytes`], sorted.
    ///
    /// Includes the private-use codepoints of the filled variants.
    pub fn glyphs(self) -> &'static [char] {
        (self.module().glyphs)()
    }

    /// Returns `true` if `glyph` was compiled into the subset font.
    pub fn contains(self, glyph: char) -> bool {
        self.glyphs().binary_search(&glyph).is_ok()
    }

    /// Every icon of Google's catalogue for this style, sorted by name.
    ///
    /// Most of these require [`Style::source_font`]; only [`Style::glyphs`] are
    /// present in the subset font.
    pub fn catalogue(self) -> &'static [(&'static str, crate::Icon)] {
        (self.module().catalogue)()
    }

    /// Looks up a catalogue icon by its Google name, ignoring ASCII case.
    pub fn find(self, name: &str) -> Option<crate::Icon> {
        self.catalogue()
            .iter()
            .find(|(icon, _)| icon.eq_ignore_ascii_case(name))
            .map(|(_, icon)| *icon)
    }

    pub(crate) fn filled_glyph(self, glyph: char) -> Option<char> {
        (self.module().filled)(glyph)
    }

    pub(crate) fn variant_glyph(
        self,
        glyph: char,
        filled: Option<char>,
        is_filled: bool,
        axes: Axes,
    ) -> char {
        (self.module().variant)(glyph, filled, is_filled, axes)
    }
}

/// A `match`-free view of one generated style module.
///
/// The build script emits a `MODULE` constant of this shape per style, so
/// [`Style`] can dispatch with a single lookup instead of repeating the same
/// three-arm `match` for every accessor.
pub(crate) struct Module {
    pub(crate) family: &'static str,
    pub(crate) font: fn() -> &'static [u8],
    pub(crate) source_font: fn() -> &'static [u8],
    pub(crate) glyphs: fn() -> &'static [char],
    pub(crate) catalogue: fn() -> &'static [(&'static str, crate::Icon)],
    pub(crate) filled: fn(char) -> Option<char>,
    pub(crate) variant: fn(char, Option<char>, bool, Axes) -> char,
}
