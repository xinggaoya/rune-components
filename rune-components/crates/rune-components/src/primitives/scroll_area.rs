//! Themed scroll viewport with optional edge fade.

use rune::{El, ScrollSpec, col, row};
use rune_tokens::Theme;

/// Scroll axis of a [`ScrollArea`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollAxis {
    #[default]
    Vertical,
    Horizontal,
    Both,
}

/// A scroll viewport over one child.
///
/// The viewport needs a bounded height (or width for horizontal scrolling): set one on the
/// parent or on the returned element with `.h(..)` / `.grow(1.0)` inside a bounded column.
pub struct ScrollArea {
    axis: ScrollAxis,
    stick_bottom: bool,
    fade: f32,
    child: Option<El>,
}

impl ScrollArea {
    pub fn new(axis: ScrollAxis) -> Self {
        Self { axis, stick_bottom: false, fade: 0.0, child: None }
    }

    pub fn vertical() -> Self {
        Self::new(ScrollAxis::Vertical)
    }

    pub fn horizontal() -> Self {
        Self::new(ScrollAxis::Horizontal)
    }

    pub fn both() -> Self {
        Self::new(ScrollAxis::Both)
    }

    /// Keep the bottom pinned to the end of the content while it grows (`ScrollSpec::stick_bottom`).
    pub fn stick_bottom(mut self, on: bool) -> Self {
        self.stick_bottom = on;
        self
    }

    /// Width in points of the content fade at the scrolling edges (`El::scroll_edge_fade`).
    pub fn edge_fade(mut self, width: f32) -> Self {
        self.fade = width.max(0.0);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    pub fn build(self, _t: &Theme) -> El {
        // Vertical viewports must be columns: a flex row stretches its single child to the
        // viewport height, which caps the content and stops the viewport from overflowing.
        let mut el = match self.axis {
            ScrollAxis::Vertical => col().key("scroll-area").scroll(ScrollSpec { stick_bottom: self.stick_bottom }),
            ScrollAxis::Horizontal => row().key("scroll-area").scroll_x(),
            ScrollAxis::Both => col().key("scroll-area").scroll_xy(),
        };
        if self.fade > 0.0 {
            el = el.scroll_edge_fade(self.fade);
        }
        if let Some(child) = self.child {
            el = el.child(child);
        }
        el
    }
}
