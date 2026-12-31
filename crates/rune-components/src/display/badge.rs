//! Status badges and removable tags.

use rune::{Color, El, Icon, Tx, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton};
use rune_tokens::{Radius, Theme, Tone};

use crate::style::{glyph, hover_motion};

/// How a [`Badge`] fills its shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeVariant {
    /// Tinted background with matching text.
    #[default]
    Soft,
    /// Saturated background with contrasting text.
    Solid,
    /// Transparent with a tinted border.
    Outline,
}

/// Compact status label.
///
/// ```ignore
/// Badge::new("Active").tone(Tone::Success).dot().build(&theme)
/// ```
pub struct Badge {
    label: String,
    tone: Tone,
    variant: BadgeVariant,
    dot: bool,
    icon: Option<&'static Icon>,
    key: Option<String>,
    acts: Acts,
}

impl Badge {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            tone: Tone::Neutral,
            variant: BadgeVariant::Soft,
            dot: false,
            icon: None,
            key: None,
            acts: Acts::new(),
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Prepends a 6 pt status dot.
    pub fn dot(mut self) -> Self {
        self.dot = true;
        self
    }

    /// Prepends a 11 pt icon.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Makes the badge pressable (focusable button with hover/press feedback).
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    /// Press handler that also receives [`Tx`].
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let tc = t.tone(self.tone);
        let (fill, ink, border) = match self.variant {
            BadgeVariant::Soft => (tc.bg, tc.fg, None),
            BadgeVariant::Solid => (tc.solid, tc.on_solid, None),
            BadgeVariant::Outline => (Color::TRANSPARENT, tc.fg, Some(tc.border)),
        };
        let interactive = !self.acts.is_empty();
        let label = self.label.clone();
        let mut badge = row()
            .h(t.metrics.badge_height)
            .px(t.metrics.badge_padding_x)
            .gap(4.0)
            .items_center()
            .radius(Radius::FULL)
            .fill(fill);
        if interactive {
            badge = badge.hover_fill(t.colors.surface_hover).press_fill(t.colors.surface_active);
        }
        if let Some(border) = border {
            badge = badge.border(1.0, border);
        }
        if self.dot {
            badge = badge.child(el().size(6.0, 6.0).radius(3.0).fill(ink).a11y_hidden());
        }
        if let Some(icon) = self.icon {
            badge = badge.child(glyph(icon, 11.0, ink));
        }
        // 徽章文字是只读数据（表格里的险种 / 状态等），允许选中复制。
        badge = badge.child(text(self.label).font(t.typography.caption).color(ink).selectable(true));
        let badge = hover_motion(badge);
        let mut el = if interactive {
            let button = HeadlessButton::new(badge).label(label).with_acts(self.acts).build().role("button");
            t.focus(button)
        } else {
            badge
        };
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

/// Dismissible tag / chip.
///
/// ```ignore
/// Tag::new("Design").tone(Tone::Accent).on_remove(|s: &mut App| s.tags.retain(|x| x != "Design")).build(&theme)
/// ```
pub struct Tag {
    label: String,
    tone: Tone,
    icon: Option<&'static Icon>,
    disabled: bool,
    removable: bool,
    remove_label: Option<String>,
    key: Option<String>,
    acts: Acts,
}

impl Tag {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            tone: Tone::Neutral,
            icon: None,
            disabled: false,
            removable: false,
            remove_label: None,
            key: None,
            acts: Acts::new(),
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Leading icon.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the remove button.
    pub fn removable(mut self) -> Self {
        self.removable = true;
        self
    }

    /// Accessible name of the remove button; defaults to the theme's `labels.remove`.
    pub fn remove_label(mut self, label: impl Into<String>) -> Self {
        self.remove_label = Some(label.into());
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Pressing the remove button also enables it.
    pub fn on_remove<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.removable = true;
        self.acts.press(f);
        self
    }

    pub fn on_remove_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.removable = true;
        self.acts.press_tx(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let tc = if self.disabled {
            rune_tokens::ToneColors {
                fg: t.colors.text_disabled,
                bg: t.colors.surface_disabled,
                border: t.colors.border_disabled,
                solid: t.colors.surface_disabled,
                on_solid: t.colors.text_disabled,
            }
        } else {
            t.tone(self.tone)
        };
        let mut tag = row()
            .h(t.metrics.badge_height + 2.0)
            .pl(t.metrics.badge_padding_x + 1.5)
            .pr(if self.removable { 3.0 } else { t.metrics.badge_padding_x + 1.5 })
            .gap(4.0)
            .items_center()
            .radius(t.radius.sm)
            .fill(tc.bg);
        if let Some(icon) = self.icon {
            tag = tag.child(glyph(icon, 11.0, tc.fg));
        }
        tag = tag.child(
            text(self.label.clone())
                .font(t.typography.small)
                .color(tc.fg)
                .selectable(true),
        );
        if self.removable {
            let label = self.remove_label.clone().unwrap_or_else(|| t.labels.remove.clone());
            let side = t.metrics.badge_height - 2.0;
            let mut button = el()
                .key("remove")
                .size(side, side)
                .center()
                .radius(t.radius.xs)
                .child(glyph(&rune_icons::X, 10.0, tc.fg));
            if !self.disabled {
                button = button.hover_fill(t.colors.hover).press_fill(t.colors.surface_active);
            }
            let button = crate::style::hover_motion(button);
            let button = HeadlessButton::new(button)
                .label(label)
                .disabled(self.disabled)
                .with_acts(self.acts)
                .build();
            tag = tag.child(t.focus(button));
        }
        if let Some(key) = self.key {
            tag = tag.key(key);
        }
        tag
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col};

    struct BadgeState {
        clicks: usize,
    }

    fn badge_view(_s: &BadgeState, _: &mut Cx<BadgeState>) -> El {
        let t = Theme::dark();
        col().key("root").padding(20.0).child(
            Badge::new("Active")
                .tone(Tone::Success)
                .on_press(|s: &mut BadgeState| s.clicks += 1)
                .build(&t)
                .key("badge-button"),
        )
    }

    #[test]
    fn clickable_badge_is_focusable_and_fires_on_press() {
        let mut rt = Runtime::new(BadgeState { clicks: 0 }, badge_view, (240.0, 80.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.click("badge-button");
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.clicks, 1);
        let el = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("badge-button")).expect("badge element");
        assert!(el.focusable, "clickable badge participates in keyboard focus");
    }
}
