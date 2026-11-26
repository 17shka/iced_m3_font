//! Material Symbols icons for iced, subsetted at build time.
//!
//! Undetected icons render blank; see the README for subsetting and font options.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod icon;
mod style;

#[allow(clippy::unreadable_literal)]
pub mod icons;

pub use icon::Icon;
pub use style::Style;

/// Returns the subsetted fonts for all styles enabled in this build.
///
/// Use [`Style::bytes`] to get the font for a single style.
pub fn fonts() -> Vec<&'static [u8]> {
    Style::ALL.iter().map(|style| style.bytes()).collect()
}
