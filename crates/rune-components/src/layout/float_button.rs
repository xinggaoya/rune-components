//! Floating action button pinned to a window corner.

use std::rc::Rc;

use rune::{Color, El, Icon, Transition, Tx, el, row, text};
use rune_headless::Acts;
use rune_tokens::{ElevationLevel, Radius, Theme, Tone};

use crate::style::glyph;

/// Corner where a [`FloatButton`] is pinned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FloatButtonPlacement {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

/// Circular or pill-shaped floating action button anchored to a window corner.
///
/// ```ignore
/// // in the overlay layer
/// FloatButton::new("create", &icons::PLUS)
///     .label("New project")
///     .tooltip("Create a new project")
///     .on_press(|s: &mut App, _: &mut Tx| s.create_project())
///     .build(&theme, &mut layer);
/// ```
pub struct FloatButton {
    key: String,
    icon: &'static Icon,
    label: Option<String>,
    tooltip: Option<String>,
    placement: FloatButtonPlacement,
    inset: (f32, f32),
    tone: Tone,
    visible: bool,
    on_press: Option<Rc<dyn Fn(&mut Acts)>>,
    scroll_to: Option<String>,
}

impl FloatButton {
    pub fn new(key: impl Into<String>, icon: &'static Icon) -> Self {
        Self {
            key: key.into(),
            icon,
            label: None,
            tooltip: None,
            placement: FloatButtonPlacement::BottomRight,
            inset: (24.0, 24.0),
            tone: Tone::Accent,
            visible: true,
            on_press: None,
            scroll_to: None,
        }
    }

    /// Visible text next to the icon; turns the circular button into a pill.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Hover tooltip (also used as the accessible name when no visible label is set).
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn placement(mut self, placement: FloatButtonPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Distance from the window's horizontal and vertical edges (default 24, 24).
    pub fn inset(mut self, horizontal: f32, vertical: f32) -> Self {
        self.inset = (horizontal, vertical);
        self
    }

    /// Fill tone: `Accent` (default) or `Neutral`; other tones use the matching status solid.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_press = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, tx));
        }));
        self
    }

    /// Pressing the button glides the scroll viewport keyed `key` back to the top.
    pub fn scroll_to(mut self, key: impl Into<String>) -> Self {
        self.scroll_to = Some(key.into());
        self
    }

    /// Pushes the pinned button into `layer` and returns a hidden placeholder.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        if !self.visible {
            return el().key(format!("{}-slot", self.key)).hidden(true);
        }
        let (fill, hover, press, ink, border) = match self.tone {
            Tone::Accent => (c.accent, c.accent_hover, c.accent_active, c.text_on_accent, None),
            Tone::Neutral => (c.overlay, c.surface_hover, c.surface_active, c.text, Some(c.border)),
            other => {
                let tc = t.tone(other);
                let hover = if t.dark { fill_mix(tc.solid, Color::WHITE) } else { fill_mix(tc.solid, Color::BLACK) };
                (tc.solid, hover, hover, tc.on_solid, None)
            }
        };
        let label = self.label.clone();
        let accessible = self.tooltip.clone().or_else(|| label.clone()).unwrap_or_default();
        let mut acts = Acts::new();
        if let Some(press_handler) = &self.on_press {
            press_handler(&mut acts);
        } else if let Some(key) = self.scroll_to.clone() {
            acts.press_tx_any(move |tx: &mut Tx| tx.scroll_to(key.clone(), 0.0, 0.0));
        }
        let mut visual = if let Some(text_label) = &label {
            row().h(44.0).px(16.0).gap(8.0).items_center().radius(Radius::FULL).child(glyph(self.icon, 18.0, ink)).child(
                text(text_label.clone()).font(t.typography.ui_strong).color(ink),
            )
        } else {
            row().size(44.0, 44.0).center().radius(Radius::FULL).child(glyph(self.icon, 18.0, ink))
        };
        visual = visual
            .key(self.key.clone())
            .role("button")
            .label(accessible)
            .fill(fill)
            .hover_fill(hover)
            .press_fill(press)
            .press_scale(0.94);
        if let Some(border) = border {
            visual = visual.border(1.0, border);
        }
        if let Some(tip) = self.tooltip {
            visual = visual.help(tip);
        }
        let button = t.focus(acts.apply(visual, true));
        let elevated = t.elevate(button, ElevationLevel::Floating).transition(Transition::scale(0.9));
        let (ix, iy) = self.inset;
        let pinned = match self.placement {
            FloatButtonPlacement::BottomRight => el().pin(None, None, Some(ix), Some(iy)),
            FloatButtonPlacement::BottomLeft => el().pin(Some(ix), None, None, Some(iy)),
            FloatButtonPlacement::TopRight => el().pin(None, Some(iy), Some(ix), None),
            FloatButtonPlacement::TopLeft => el().pin(Some(ix), Some(iy), None, None),
        };
        layer.push(pinned.child(elevated));
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}

fn fill_mix(color: Color, toward: Color) -> Color {
    color.mix(toward, 0.14)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col};

    struct ClickState {
        clicks: usize,
        visible: bool,
    }

    fn view(s: &ClickState, _: &mut Cx<ClickState>) -> El {
        let t = Theme::light();
        let mut layer = Vec::new();
        let slot = FloatButton::new("fab", &rune_icons::PLUS)
            .label("Create")
            .visible(s.visible)
            .on_press(|s: &mut ClickState, _| s.clicks += 1)
            .build(&t, &mut layer);
        col().key("root").child(slot).children(layer)
    }

    #[test]
    fn pressing_fires_callback_and_hidden_renders_no_button() {
        let mut rt = Runtime::new(ClickState { clicks: 0, visible: true }, view, (400.0, 400.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.click("fab");
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.clicks, 1);

        let mut hidden = Runtime::new(ClickState { clicks: 0, visible: false }, view, (400.0, 400.0), Env::new(true, 1.0));
        hidden.frame(0.0);
        assert!(!hidden.elements().into_iter().any(|e| e.key.as_deref() == Some("fab")));
    }
}
