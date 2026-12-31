//! Declarative single-axis flex container.

use rune::{El, col, row};

use super::stack::ItemsAlign;

/// Main-axis direction of a [`Flex`] container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FlexDirection {
    #[default]
    Row,
    Column,
}

/// Main-axis distribution of a [`Flex`] container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FlexJustify {
    #[default]
    Start,
    Center,
    End,
    Between,
    Around,
    Evenly,
}

impl FlexJustify {
    fn apply(self, el: El) -> El {
        match self {
            FlexJustify::Start => el.justify_start(),
            FlexJustify::Center => el.justify_center(),
            FlexJustify::End => el.justify_end(),
            FlexJustify::Between => el.justify_between(),
            FlexJustify::Around => el.justify_around(),
            FlexJustify::Evenly => el.justify_evenly(),
        }
    }
}

/// Flex row or column with direction, wrapping, gap, main-axis justification and cross-axis
/// alignment.
///
/// ```ignore
/// Flex::new()
///     .gap(12.0)
///     .wrap(true)
///     .justify(FlexJustify::Between)
///     .align(ItemsAlign::Center)
///     .children([a, b, c])
///     .build()
/// ```
pub struct Flex {
    direction: FlexDirection,
    gap: Option<f32>,
    wrap: bool,
    justify: FlexJustify,
    align: Option<ItemsAlign>,
    children: Vec<El>,
}

impl Flex {
    pub fn new() -> Self {
        Self {
            direction: FlexDirection::Row,
            gap: None,
            wrap: false,
            justify: FlexJustify::Start,
            align: None,
            children: Vec::new(),
        }
    }

    pub fn direction(mut self, direction: FlexDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn justify(mut self, justify: FlexJustify) -> Self {
        self.justify = justify;
        self
    }

    pub fn align(mut self, align: ItemsAlign) -> Self {
        self.align = Some(align);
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
            FlexDirection::Row => row(),
            FlexDirection::Column => col(),
        };
        if let Some(gap) = self.gap {
            el = el.gap(gap);
        }
        if self.wrap {
            el = el.flex_wrap();
        }
        el = self.justify.apply(el);
        if let Some(align) = self.align {
            el = align.apply(el);
        }
        el.children(self.children)
    }
}

impl Default for Flex {
    fn default() -> Self {
        Self::new()
    }
}
