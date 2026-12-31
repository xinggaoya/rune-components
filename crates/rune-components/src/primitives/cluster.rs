//! Horizontal wrapping cluster for chips, toolbars and inline groups.

use rune::{El, row};
use rune_tokens::Spacing;

use super::stack::ItemsAlign;

/// Main-axis distribution of a [`Cluster`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    Between,
}

impl Justify {
    pub(crate) fn apply(self, el: El) -> El {
        match self {
            Justify::Start => el.justify_start(),
            Justify::Center => el.justify_center(),
            Justify::End => el.justify_end(),
            Justify::Between => el.justify_between(),
        }
    }
}

/// Horizontal group that wraps onto new lines when it runs out of width.
pub struct Cluster {
    gap: f32,
    wrap: bool,
    align: ItemsAlign,
    justify: Justify,
    children: Vec<El>,
}

impl Cluster {
    pub fn new() -> Self {
        Self {
            gap: Spacing::default().sm,
            wrap: true,
            align: ItemsAlign::Center,
            justify: Justify::Start,
            children: Vec::new(),
        }
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Whether children wrap onto new lines (default `true`).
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
        let mut el = row().gap(self.gap);
        if self.wrap {
            el = el.flex_wrap();
        }
        self.justify.apply(self.align.apply(el)).children(self.children)
    }
}

impl Default for Cluster {
    fn default() -> Self {
        Self::new()
    }
}
