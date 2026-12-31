//! Token-spaced horizontal or vertical groups.

use rune::{El, col, row};
use rune_tokens::Spacing;

use super::cluster::Justify;
use super::stack::ItemsAlign;

/// Main-axis direction of a [`Space`] group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpaceDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Convenience gap wrapper around a row or column: evenly spaced children without hand-written
/// flex setup. Use [`Flex`](super::Flex) for full alignment and wrapping control.
pub struct Space {
    direction: SpaceDirection,
    gap: f32,
    wrap: bool,
    align: ItemsAlign,
    justify: Justify,
    children: Vec<El>,
}

impl Space {
    pub fn new() -> Self {
        Self {
            direction: SpaceDirection::Horizontal,
            gap: Spacing::default().sm,
            wrap: false,
            align: ItemsAlign::Center,
            justify: Justify::Start,
            children: Vec::new(),
        }
    }

    pub fn horizontal(gap: f32) -> Self {
        Self::new().gap(gap)
    }

    pub fn vertical(gap: f32) -> Self {
        Self::new().direction(SpaceDirection::Vertical).gap(gap)
    }

    pub fn direction(mut self, direction: SpaceDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Whether children wrap onto new lines (horizontal only, default `false`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn align(mut self, align: ItemsAlign) -> Self {
        self.align = align;
        self
    }

    pub fn justify(mut self, justify: Justify) -> Self {
        self.justify = justify;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self) -> El {
        let mut el = match self.direction {
            SpaceDirection::Horizontal => row().gap(self.gap),
            SpaceDirection::Vertical => col().gap(self.gap),
        };
        if self.wrap && self.direction == SpaceDirection::Horizontal {
            el = el.flex_wrap();
        }
        el = self.justify.apply(self.align.apply(el));
        el.children(self.children)
    }
}

impl Default for Space {
    fn default() -> Self {
        Self::new()
    }
}
