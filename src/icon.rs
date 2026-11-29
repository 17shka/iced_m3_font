//! A single Material Symbols icon, convertible into an iced widget.

use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::widget::text::{Catalog as TextCatalog, StyleFn as TextStyleFn};

use iced::widget::text::Shaping;
use iced::widget::Text;
use iced::{Color, Element, Font, Pixels};

use crate::{Axes, Grade, OpticalSize, Style, Weight};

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
    axes: Axes,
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
            axes: Axes::DEFAULT,
        }
    }

    /// Creates an icon whose filled variant is embedded too.
    ///
    /// Generated constants use this where a variant exists; call
    /// [`Icon::filled`] to select it.
    pub const fn with_fill(glyph: char, filled: char, style: Style) -> Self {
        Self {
            filled: Some(filled),
            ..Self::new(glyph, style)
        }
    }

    /// Draws the filled variant, if this icon has one embedded.
    ///
    /// Filled variants are embedded for the build's default axes only; with a
    /// different configuration this is a no-op — see [`Icon::is_fillable`].
    pub const fn filled(self) -> Self {
        Self { fill: true, ..self }
    }

    /// Draws the unfilled variant.
    pub const fn unfilled(self) -> Self {
        Self {
            fill: false,
            ..self
        }
    }

    /// Selects the outlined icon family.
    pub fn outlined(self) -> Self {
        self.with_style(Style::Outlined)
    }
    /// Selects the rounded icon family.
    pub fn rounded(self) -> Self {
        self.with_style(Style::Rounded)
    }
    /// Selects the sharp icon family.
    pub fn sharp(self) -> Self {
        self.with_style(Style::Sharp)
    }

    /// Selects an icon family, retaining fill and other settings.
    pub fn with_style(self, style: Style) -> Self {
        Self {
            style,
            filled: style.filled_glyph(self.glyph),
            ..self
        }
    }

    /// Selects the variable-font axes at once.
    ///
    /// Unlike the `wght_*`/`grad_*`/`opsz_*` builders this does not re-resolve
    /// the filled variant; prefer those when drawing filled icons.
    pub const fn set_axes(self, axes: Axes) -> Self {
        Self { axes, ..self }
    }

    /// Selects a supported weight.
    pub const fn weight(self, weight: Weight) -> Self {
        self.set_axes(self.axes.weight(weight))
    }

    /// Selects a supported grade.
    pub const fn grade(self, grade: Grade) -> Self {
        self.set_axes(self.axes.grade(grade))
    }

    /// Selects a supported optical size.
    pub const fn optical_size(self, size: OpticalSize) -> Self {
        self.set_axes(self.axes.optical_size(size))
    }

    /// Selects grade -25.
    pub const fn grad_minus_25(self) -> Self {
        self.grade(Grade::Minus25)
    }
    /// Selects weight 100. The corresponding outline is embedded when this
    /// variant is used by the application.
    pub const fn wght_100(self) -> Self {
        self.weight(Weight::W100)
    }
    /// Selects weight 200.
    pub const fn wght_200(self) -> Self {
        self.weight(Weight::W200)
    }
    /// Selects weight 300.
    pub const fn wght_300(self) -> Self {
        self.weight(Weight::W300)
    }
    /// Selects weight 400.
    pub const fn wght_400(self) -> Self {
        self.weight(Weight::W400)
    }
    /// Selects weight 500.
    pub const fn wght_500(self) -> Self {
        self.weight(Weight::W500)
    }
    /// Selects weight 600.
    pub const fn wght_600(self) -> Self {
        self.weight(Weight::W600)
    }
    /// Selects weight 700.
    pub const fn wght_700(self) -> Self {
        self.weight(Weight::W700)
    }

    /// Selects grade -25. Alias of [`Icon::grad_minus_25`].
    pub const fn grad_n25(self) -> Self {
        self.grad_minus_25()
    }
    /// Selects grade 0.
    pub const fn grad_0(self) -> Self {
        self.grade(Grade::Zero)
    }
    /// Selects grade 25.
    pub const fn grad_25(self) -> Self {
        self.grade(Grade::Plus25)
    }

    /// Selects optical size 20.
    pub const fn opsz_20(self) -> Self {
        self.optical_size(OpticalSize::Opsz20)
    }
    /// Selects optical size 24.
    pub const fn opsz_24(self) -> Self {
        self.optical_size(OpticalSize::Opsz24)
    }
    /// Selects optical size 40.
    pub const fn opsz_40(self) -> Self {
        self.optical_size(OpticalSize::Opsz40)
    }
    /// Selects optical size 48.
    pub const fn opsz_48(self) -> Self {
        self.optical_size(OpticalSize::Opsz48)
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
    ///
    /// Not `const`: resolving a variant is a table lookup in the generated
    /// style module.
    pub fn render_glyph(self) -> char {
        self.style
            .variant_glyph(self.glyph, self.filled, self.fill, self.axes)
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

    /// The selected variable-font axes.
    ///
    /// Use [`Icon::set_axes`] to change them.
    pub const fn axes(self) -> Axes {
        self.axes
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
