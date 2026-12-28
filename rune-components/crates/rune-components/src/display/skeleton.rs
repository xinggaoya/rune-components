//! Skeleton placeholders for loading content.

use rune::{El, col, el, row};
use rune_tokens::{Radius, Theme};

/// A single placeholder shape.
pub struct Skeleton {
    width: Option<f32>,
    height: f32,
    radius: Option<f32>,
    key: Option<String>,
}

impl Skeleton {
    pub fn new() -> Self {
        Self { width: None, height: 14.0, radius: None, key: None }
    }

    /// Width in points; unset stretches to the parent's width.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Height in points (default 14).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Corner radius; defaults to `min(height / 2, radius.sm)`.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Makes a circle of `diameter` points.
    pub fn circle(diameter: f32) -> Self {
        Self { width: Some(diameter), height: diameter, radius: Some(Radius::FULL), key: None }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let radius = self.radius.unwrap_or_else(|| (self.height * 0.5).min(t.radius.sm));
        let mut el = el()
            .key("skeleton")
            .h(self.height)
            .radius(radius)
            .fill(t.colors.surface_hover)
            .a11y_hidden();
        el = match self.width {
            Some(w) => el.w(w),
            None => el.w_full(),
        };
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

/// Multi-line text placeholder with an optional avatar circle.
pub struct SkeletonGroup {
    lines: usize,
    avatar: bool,
    gap: f32,
    width: Option<f32>,
    key: Option<String>,
}

impl SkeletonGroup {
    pub fn new() -> Self {
        Self { lines: 3, avatar: false, gap: 8.0, width: None, key: None }
    }

    /// Number of text lines (default 3).
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = lines.max(1);
        self
    }

    /// Prepends a circular avatar placeholder.
    pub fn avatar(mut self, avatar: bool) -> Self {
        self.avatar = avatar;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let mut lines = col().key("lines").grow(1.0).min_w(0.0).gap(self.gap);
        for i in 0..self.lines {
            let width = if i + 1 == self.lines && self.lines > 1 { 0.62 } else { 1.0 };
            lines = lines.child(
                el()
                    .w_full()
                    .h(12.0)
                    .gap(0.0)
                    .child(el().h(12.0).w_frac(width).radius(t.radius.sm).fill(t.colors.surface_hover)),
            );
        }
        let mut root = row().key("skeleton-group").w_full().gap(12.0).items_start().a11y_hidden();
        if self.avatar {
            root = root.child(Skeleton::circle(36.0).build(t));
        }
        root = root.child(lines);
        if let Some(width) = self.width {
            root = root.w(width);
        }
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root
    }
}

impl Default for SkeletonGroup {
    fn default() -> Self {
        Self::new()
    }
}
