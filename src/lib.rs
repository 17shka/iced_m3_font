//! Material Symbols icons for iced, subsetted at build time.
//!
//! Undetected icons render blank; see the README for subsetting and font options.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod application;
mod icon;
mod style;

#[allow(clippy::unreadable_literal)]
pub mod icons;

pub use application::RegisterFonts;
pub use icon::Icon;
pub(crate) use style::Module as StyleModule;
pub use style::Style;

/// Supported values of the Material Symbols `wght` axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Weight {
    /// Weight 100.
    W100,
    /// Weight 200.
    W200,
    /// Weight 300.
    W300,
    /// Weight 400.
    W400,
    /// Weight 500.
    W500,
    /// Weight 600.
    W600,
    /// Weight 700.
    W700,
}

impl Weight {
    /// Every supported weight, in ascending order.
    pub const ALL: &'static [Self] = &[
        Self::W100,
        Self::W200,
        Self::W300,
        Self::W400,
        Self::W500,
        Self::W600,
        Self::W700,
    ];

    /// Numeric value used by the Material Symbols font.
    pub const fn value(self) -> u16 {
        match self {
            Self::W100 => 100,
            Self::W200 => 200,
            Self::W300 => 300,
            Self::W400 => 400,
            Self::W500 => 500,
            Self::W600 => 600,
            Self::W700 => 700,
        }
    }
}

/// Supported values of the Material Symbols `GRAD` axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Grade {
    /// Grade -25.
    Minus25,
    /// Grade 0.
    Zero,
    /// Grade 25.
    Plus25,
}

impl Grade {
    /// Every supported grade, in ascending order.
    pub const ALL: &'static [Self] = &[Self::Minus25, Self::Zero, Self::Plus25];

    /// Numeric value used by the Material Symbols font.
    pub const fn value(self) -> i16 {
        match self {
            Self::Minus25 => -25,
            Self::Zero => 0,
            Self::Plus25 => 25,
        }
    }
}

/// Supported values of the Material Symbols `opsz` axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OpticalSize {
    /// Optical size 20.
    Opsz20,
    /// Optical size 24.
    Opsz24,
    /// Optical size 40.
    Opsz40,
    /// Optical size 48.
    Opsz48,
}

impl OpticalSize {
    /// Every supported optical size, in ascending order.
    pub const ALL: &'static [Self] = &[Self::Opsz20, Self::Opsz24, Self::Opsz40, Self::Opsz48];

    /// Numeric value used by the Material Symbols font.
    pub const fn value(self) -> u8 {
        match self {
            Self::Opsz20 => 20,
            Self::Opsz24 => 24,
            Self::Opsz40 => 40,
            Self::Opsz48 => 48,
        }
    }
}

/// A supported Material Symbols variable-font configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Axes {
    pub(crate) weight: Weight,
    pub(crate) grade: Grade,
    pub(crate) optical_size: OpticalSize,
}

impl Axes {
    pub(crate) const DEFAULT: Self = Self {
        weight: Weight::W400,
        grade: Grade::Zero,
        optical_size: OpticalSize::Opsz24,
    };

    /// The numeric `(wght, GRAD, opsz)` triple the font is configured with.
    pub(crate) const fn values(self) -> (u16, i16, u8) {
        (
            self.weight.value(),
            self.grade.value(),
            self.optical_size.value(),
        )
    }

    pub(crate) const fn weight(self, value: Weight) -> Self {
        Self {
            weight: value,
            ..self
        }
    }
    pub(crate) const fn grade(self, value: Grade) -> Self {
        Self {
            grade: value,
            ..self
        }
    }
    pub(crate) const fn optical_size(self, value: OpticalSize) -> Self {
        Self {
            optical_size: value,
            ..self
        }
    }

    /// Weight axis value.
    pub const fn weight_value(self) -> Weight {
        self.weight
    }
    /// Grade axis value.
    pub const fn grade_value(self) -> Grade {
        self.grade
    }
    /// Optical size axis value.
    pub const fn optical_size_value(self) -> OpticalSize {
        self.optical_size
    }
}

/// Returns the subsetted fonts for all three Material Symbols styles.
///
/// Use [`Style::bytes`] to get the font for a single style.
pub fn fonts() -> Vec<&'static [u8]> {
    Style::ALL.iter().map(|style| style.bytes()).collect()
}
