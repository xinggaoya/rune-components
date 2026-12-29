//! Design tokens for `rune-components`: semantic colour roles, typography, radii, spacing,
//! elevation, motion, component metrics and copy, bundled as an immutable [`Theme`].
//!
//! Components only read `&Theme`. Build a custom theme from three seed colours with
//! [`Theme::from_palette`], start from [`Theme::light`] / [`Theme::dark`], or import an existing
//! `rune-kit` look with [`Theme::from_kit`] (feature `kit`).

mod color;
mod labels;
mod scale;
mod theme;
mod typography;

pub use color::{Palette, PaletteSeed, StatusPalette, Tone, ToneColors, readable_ink};
pub use labels::Labels;
pub use scale::{BySize, ControlSize, Elevation, ElevationLevel, Metrics, Motion, Radius, Spacing};
pub use theme::Theme;
pub use typography::Typography;
