//! Text filled with a linear gradient.

use std::f32::consts::FRAC_PI_2;

use rune::{Color, El, Gradient, TextStyle, text};
use rune_tokens::Theme;

/// Fills its glyphs with a linear gradient mapped across the text box. Defaults to an
/// accent-to-info sweep from left to right.
///
/// ```ignore
/// GradientText::new("Build with confidence")
///     .font(t.typography.display)
///     .from_to(t.colors.accent, t.colors.info.solid)
///     .build(&theme)
/// ```
pub struct GradientText {
    key: Option<String>,
    content: String,
    font: Option<TextStyle>,
    stops: Vec<(f32, Color)>,
    angle: f32,
    wrap: bool,
}

impl GradientText {
    pub fn new(content: impl Into<String>) -> Self {
        Self { key: None, content: content.into(), font: None, stops: Vec::new(), angle: FRAC_PI_2, wrap: true }
    }

    pub fn font(mut self, font: TextStyle) -> Self {
        self.font = Some(font);
        self
    }

    /// Replaces the stops with a two-colour sweep from `0.0` to `1.0`.
    pub fn from_to(mut self, from: Color, to: Color) -> Self {
        self.stops = vec![(0.0, from), (1.0, to)];
        self
    }

    /// Custom `(position, colour)` stops (positions clamp to `0.0..=1.0`).
    pub fn stops(mut self, stops: impl IntoIterator<Item = (f32, Color)>) -> Self {
        self.stops = stops.into_iter().collect();
        self
    }

    /// Gradient angle in radians (CSS convention: `0` is bottom-to-top, `FRAC_PI_2` is
    /// left-to-right, the default).
    pub fn angle(mut self, angle: f32) -> Self {
        self.angle = angle;
        self
    }

    /// Whether the text wraps across lines (default `true`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let stops = if self.stops.is_empty() {
            vec![(0.0, t.colors.accent), (1.0, t.colors.info.solid)]
        } else {
            self.stops
        };
        let ink = stops.first().map(|(_, color)| *color).unwrap_or(t.colors.accent);
        let gradient = Gradient::linear(self.angle, stops);
        let mut el = text(self.content).font(self.font.unwrap_or(t.typography.title)).color(ink).text_gradient(gradient);
        if self.wrap {
            el = el.wrap();
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}
