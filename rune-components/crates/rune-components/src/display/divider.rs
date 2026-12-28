//! Horizontal and vertical dividers, optionally with a centred label.

use rune::{El, col, el, row, text};
use rune_tokens::Theme;

/// Orientation of a [`Divider`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Thin rule separating content.
pub struct Divider {
    orientation: DividerOrientation,
    label: Option<String>,
    inset: f32,
    key: Option<String>,
}

impl Divider {
    pub fn horizontal() -> Self {
        Self { orientation: DividerOrientation::Horizontal, label: None, inset: 0.0, key: None }
    }

    pub fn vertical() -> Self {
        Self { orientation: DividerOrientation::Vertical, label: None, inset: 0.0, key: None }
    }

    /// Centred label interrupting a horizontal rule.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self.orientation = DividerOrientation::Horizontal;
        self
    }

    /// Leading/trailing inset in points for a horizontal rule.
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let line = t.colors.border_subtle;
        let mut el = match self.orientation {
            DividerOrientation::Vertical => {
                el().key("divider").w(1.0).min_h(16.0).self_stretch().fill(line).a11y_hidden()
            }
            DividerOrientation::Horizontal => match self.label {
                Some(label) => {
                    let rule_left = el().grow(1.0).h(1.0).fill(line).a11y_hidden();
                    let rule_right = el().grow(1.0).h(1.0).fill(line).a11y_hidden();
                    row()
                        .key("divider")
                        .w_full()
                        .px(self.inset)
                        .items_center()
                        .gap(10.0)
                        .child(rule_left)
                        .child(text(label).font(t.typography.caption).color(t.colors.text_subtle))
                        .child(rule_right)
                }
                None => {
                    if self.inset > 0.0 {
                        col().key("divider").w_full().px(self.inset).child(
                            el().w_full().h(1.0).fill(line).a11y_hidden(),
                        )
                    } else {
                        el().key("divider").w_full().h(1.0).fill(line).a11y_hidden()
                    }
                }
            },
        };
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

impl Default for Divider {
    fn default() -> Self {
        Self::horizontal()
    }
}
