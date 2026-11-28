//! One-call font registration for iced applications.

use std::borrow::Cow;

use iced::application::Application;
use iced::{Program, Settings};

use crate::Style;

/// Adds Material Symbols fonts to an [`Application`] or to [`Settings`].
///
/// ```no_run
/// use iced_m3_font::RegisterFonts;
///
/// fn main() -> iced::Result {
///     iced::application(|| (), |_: &mut (), _: ()| {}, view)
///         .theme(iced::Theme::Dark)
///         .register_material_fonts()
///         .run()
/// }
///
/// fn view(_: &()) -> iced::Element<'_, ()> {
///     iced::widget::text("hi").into()
/// }
/// ```
///
/// To register a subset of styles, use [`register_material_styles`] or
/// [`Application::font`].
///
/// [`register_material_styles`]: RegisterFonts::register_material_styles
pub trait RegisterFonts: Sized {
    /// Registers the fonts of every [`Style`].
    fn register_material_fonts(self) -> Self;

    /// Registers the font of the given `styles`.
    fn register_material_styles(self, styles: impl IntoIterator<Item = Style>) -> Self;
}

impl<P: Program> RegisterFonts for Application<P> {
    fn register_material_fonts(self) -> Self {
        self.register_material_styles(Style::ALL.iter().copied())
    }

    fn register_material_styles(self, styles: impl IntoIterator<Item = Style>) -> Self {
        styles
            .into_iter()
            .fold(self, |application, style| application.font(style.bytes()))
    }
}

impl RegisterFonts for Settings {
    fn register_material_fonts(self) -> Self {
        self.register_material_styles(Style::ALL.iter().copied())
    }

    fn register_material_styles(self, styles: impl IntoIterator<Item = Style>) -> Self {
        Self {
            fonts: self
                .fonts
                .into_iter()
                .chain(styles.into_iter().map(|style| Cow::Borrowed(style.bytes())))
                .collect(),
            ..self
        }
    }
}
