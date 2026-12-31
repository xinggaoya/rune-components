//! Vertical flex stack with token spacing.

use rune::{El, col};
use rune_tokens::Spacing;

/// Cross-axis alignment of a [`Stack`] or [`Cluster`](crate::Cluster).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemsAlign {
    #[default]
    Stretch,
    Start,
    Center,
    End,
}

impl ItemsAlign {
    pub(crate) fn apply(self, el: El) -> El {
        match self {
            ItemsAlign::Stretch => el.items_stretch(),
            ItemsAlign::Start => el.items_start(),
            ItemsAlign::Center => el.items_center(),
            ItemsAlign::End => el.items_end(),
        }
    }
}

/// Vertical layout that spaces its children evenly (`col` + `gap`).
pub struct Stack {
    gap: f32,
    align: ItemsAlign,
    children: Vec<El>,
}

impl Stack {
    pub fn new() -> Self {
        Self { gap: Spacing::default().md, align: ItemsAlign::Stretch, children: Vec::new() }
    }

    /// Gap between children in points.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Cross-axis alignment of children (default stretch).
    pub fn align(mut self, align: ItemsAlign) -> Self {
        self.align = align;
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
        self.align.apply(col().gap(self.gap)).children(self.children)
    }
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}
