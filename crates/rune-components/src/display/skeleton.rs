//! Skeleton placeholders for loading content.

use rune::{Color, El, LoopSpec, col, el, row};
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
        let sheen = Color::WHITE.alpha(if t.dark { 0.055 } else { 0.6 });
        let mut el = el()
            .key("skeleton")
            .h(self.height)
            .radius(radius)
            .fill(t.colors.surface_hover)
            .clip_rounded(radius)
            .a11y_hidden()
            .child(
                el().key("shimmer")
                    .h_full()
                    .w_frac(0.42)
                    .fill(sheen)
                    .looping(LoopSpec::slide(1.5, [-1.15, 0.0], [2.8, 0.0])),
            );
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
                Skeleton::new()
                    .height(12.0)
                    .radius(t.radius.sm)
                    .key(format!("line-{i}"))
                    .build(t)
                    .w_frac(width),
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

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    fn view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        col().key("root").size(240.0, 80.0).padding(12.0).child(Skeleton::new().height(16.0).key("sk").build(&t))
    }

    #[test]
    fn skeleton_shimmer_sweeps_across_the_placeholder() {
        let mut rt = Runtime::new((), view, (240.0, 80.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(0.2);
        let a = rt.presented("shimmer").expect("shimmer sheen").0;
        rt.frame(1.0);
        let b = rt.presented("shimmer").expect("shimmer sheen").0;
        assert!((a[0] - b[0]).abs() > 5.0, "shimmer sweeps across the skeleton: {a:?} -> {b:?}");
        assert!(rt.elements().into_iter().any(|e| e.key.as_deref() == Some("shimmer") && e.loop_phase.is_some()), "shimmer runs a loop");
    }
}
