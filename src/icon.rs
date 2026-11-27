//! A single Material Symbols icon, convertible into an iced widget.

use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::widget::text::{Catalog as TextCatalog, StyleFn as TextStyleFn};

use iced::widget::text::Shaping;
use iced::widget::Text;
use iced::{Color, Element, Font, Pixels};

use crate::Style;

/// A cheap, copyable Material Symbols icon. Constants are in [`crate::icons`].
///
/// Every glyph occupies a `size × size` box. Register the icon's [`Style`] font
/// with iced — see [`crate::fonts`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Icon {
    glyph: char,
    filled: Option<char>,
    fill: bool,
    style: Style,
    size: Option<f32>,
    color: Option<Color>,
}

impl Icon {
    /// Creates an icon from a raw codepoint.
    ///
    /// Prefer the constants in [`crate::icons`]; this is for codepoints that come
    /// from data. The glyph is only drawn if the registered font contains it, so
    /// a codepoint missing from the subset font renders blank.
    pub const fn new(glyph: char, style: Style) -> Self {
        Self {
            glyph,
            filled: None,
            fill: false,
            style,
            size: None,
            color: None,
        }
    }

    /// Creates an icon whose filled variant is embedded too.
    ///
    /// Generated constants use this where a variant exists; call
    /// [`Icon::filled`] to select it.
    pub const fn with_fill(glyph: char, filled: char, style: Style) -> Self {
        Self {
            glyph,
            filled: Some(filled),
            fill: false,
            style,
            size: None,
            color: None,
        }
    }

    /// Draws the filled variant, if this icon has one embedded.
    ///
    /// A no-op for icons without a variant — see [`Icon::is_fillable`].
    pub const fn filled(self) -> Self {
        Self { fill: true, ..self }
    }

    /// Draws the outlined variant.
    pub const fn outlined(self) -> Self {
        Self {
            fill: false,
            ..self
        }
    }

    /// Sets the size in logical pixels. Defaults to the surrounding text size.
    pub fn size(self, size: impl Into<Pixels>) -> Self {
        Self {
            size: Some(size.into().0),
            ..self
        }
    }

    /// Sets the color. Defaults to the theme's text color.
    pub fn color(self, color: impl Into<Color>) -> Self {
        Self {
            color: Some(color.into()),
            ..self
        }
    }

    /// The canonical (outline) codepoint of the icon.
    ///
    /// This is Google's codepoint, regardless of [`Icon::is_filled`]; see
    /// [`Icon::render_glyph`] for the one actually drawn.
    pub const fn glyph(self) -> char {
        self.glyph
    }

    /// The codepoint actually drawn: the filled variant when [`Icon::is_filled`],
    /// otherwise [`Icon::glyph`].
    pub const fn render_glyph(self) -> char {
        match self.filled {
            Some(filled) if self.fill => filled,
            _ => self.glyph,
        }
    }

    /// The codepoint of the filled variant, if this icon has one embedded.
    pub const fn filled_glyph(self) -> Option<char> {
        self.filled
    }

    /// Returns `true` if the filled variant of this icon is embedded.
    pub const fn is_fillable(self) -> bool {
        self.filled.is_some()
    }

    /// Returns `true` if the icon currently draws its filled variant.
    pub const fn is_filled(self) -> bool {
        self.fill && self.filled.is_some()
    }

    /// The size set with [`Icon::size`], if any.
    pub const fn size_px(self) -> Option<f32> {
        self.size
    }

    /// The glyph style of the icon.
    pub const fn style(self) -> Style {
        self.style
    }

    /// The font of the icon, i.e. [`Style::font`].
    pub fn font(self) -> Font {
        self.style.font()
    }

    /// Builds the underlying [`Text`] widget.
    ///
    /// The line height is pinned to `1.0` so the icon does not inherit the
    /// (much taller) line height of regular text.
    pub fn text<'a, Theme, Renderer>(self) -> Text<'a, Theme, Renderer>
    where
        Theme: TextCatalog + 'a,
        <Theme as TextCatalog>::Class<'a>: From<TextStyleFn<'a, Theme>>,
        Renderer: TextRenderer,
        Renderer::Font: From<Font>,
    {
        let text = Text::new(self.render_glyph())
            .font(self.style.font())
            .line_height(1.0)
            .shaping(Shaping::Basic);

        match (self.size, self.color) {
            (Some(size), Some(color)) => text.size(size).color(color),
            (Some(size), None) => text.size(size),
            (None, Some(color)) => text.color(color),
            (None, None) => text,
        }
    }
}

impl<'a, Theme, Renderer> From<Icon> for Text<'a, Theme, Renderer>
where
    Theme: TextCatalog + 'a,
    <Theme as TextCatalog>::Class<'a>: From<TextStyleFn<'a, Theme>>,
    Renderer: TextRenderer,
    Renderer::Font: From<Font>,
{
    fn from(icon: Icon) -> Self {
        icon.text()
    }
}

impl<'a, Message, Theme, Renderer> From<Icon> for Element<'a, Message, Theme, Renderer>
where
    Theme: TextCatalog + 'a,
    <Theme as TextCatalog>::Class<'a>: From<TextStyleFn<'a, Theme>>,
    Renderer: TextRenderer + 'a,
    Renderer::Font: From<Font>,
{
    fn from(icon: Icon) -> Self {
        Element::from(icon.text())
    }
}
