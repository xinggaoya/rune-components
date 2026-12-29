//! Fixed aspect-ratio container.

use rune::{El, el};
use rune_tokens::Theme;

/// Container that keeps its child at a fixed width-over-height ratio (CSS `aspect-ratio`).
///
/// ```ignore
/// AspectRatio::new(16.0 / 9.0).width(320.0).child(preview).build(&theme)
/// ```
pub struct AspectRatio {
    ratio: f32,
    width: Option<f32>,
    height: Option<f32>,
    rounded: Option<f32>,
    child: Option<El>,
}

impl AspectRatio {
    /// `ratio` is width divided by height (for example `16.0 / 9.0`); non-positive values fall back to `1.0`.
    pub fn new(ratio: f32) -> Self {
        Self {
            ratio: if ratio.is_finite() && ratio > 0.0 { ratio } else { 1.0 },
            width: None,
            height: None,
            rounded: None,
            child: None,
        }
    }

    /// Fixes the width; the height follows from the ratio.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Fixes the height; the width follows from the ratio.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Clips the content to rounded corners.
    pub fn rounded(mut self, radius: f32) -> Self {
        self.rounded = Some(radius);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    pub fn build(self, _t: &Theme) -> El {
        let mut el = el().key("aspect-ratio").aspect_ratio(self.ratio).w_full();
        if let Some(w) = self.width {
            el = el.w(w);
        }
        if let Some(h) = self.height {
            el = el.h(h);
        }
        if let Some(radius) = self.rounded {
            el = el.clip_rounded(radius);
        }
        if let Some(child) = self.child {
            el = el.child(child);
        }
        el
    }
}
