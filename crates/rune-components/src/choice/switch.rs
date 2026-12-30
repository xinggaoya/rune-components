//! Toggle switch.

use rune::{Color, El, Tx, col, el, row, text};
use rune_headless::{Acts, Switch as HeadlessSwitch};
use rune_tokens::{Radius, Theme};

/// Switch (toggle) with label and optional description.
///
/// ```ignore
/// Switch::new(s.dark)
///     .label("Dark mode")
///     .description("Follow the system theme")
///     .on_toggle(|s: &mut App| s.dark = !s.dark)
///     .build(&theme)
/// ```
pub struct Switch {
    checked: bool,
    label: String,
    description: Option<String>,
    hide_label: bool,
    disabled: bool,
    label_leading: bool,
    key: Option<String>,
    acts: Acts,
}

impl Switch {
    pub fn new(checked: bool) -> Self {
        Self {
            checked,
            label: String::new(),
            description: None,
            hide_label: false,
            disabled: false,
            label_leading: true,
            key: None,
            acts: Acts::new(),
        }
    }

    /// Accessible name and visible label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Secondary line under the label (also the accessible description).
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Keeps the label for assistive technology only.
    pub fn hide_label(mut self) -> Self {
        self.hide_label = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Places the track before the label (default) or after it.
    pub fn label_leading(mut self, leading: bool) -> Self {
        self.label_leading = leading;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let width = t.metrics.switch_width;
        let height = t.metrics.switch_height;
        let knob = t.metrics.switch_knob;
        let pad = ((height - knob) * 0.5).max(1.0);
        let track_fill = if self.checked { c.accent } else { c.track };
        let track_border = if self.checked { c.accent } else if self.disabled { c.border_disabled } else { c.border_strong };

        let travel = (width - 2.0 * pad - knob).max(0.0);
        let thumb_color: Color = if self.checked { c.knob } else if t.dark { c.text_muted.mix(c.knob, 0.25) } else { c.knob };
        let mut thumb = el()
            .key("knob")
            .size(knob, knob)
            .radius(Radius::FULL)
            .fill(thumb_color)
            .shadow(1.0, 2.0, Color::BLACK.alpha(0.28));
        if !self.checked && !t.dark {
            thumb = thumb.border(1.0, c.border);
        }
        // A keyed spacer swells on the shared spring so the knob glides between the ends without
        // rebuilding or hand-tracking a live offset.
        let mut track = row()
            .key("track")
            .size(width, height)
            .padding(pad)
            .items_center()
            .radius(Radius::FULL)
            .fill(track_fill)
            .border(1.0, track_border)
            .a11y_hidden();
        if !self.disabled {
            track = track.group_border(if self.checked { c.accent_hover } else { c.accent });
        }
        let track = track
            .child(el().key("spacer").h(1.0).w(0.0).animated_width(if self.checked { travel } else { 0.0 }, t.motion.control))
            .child(thumb);

        let label = self.visible_label(t);
        let mut visual = row().key("control").items_center().gap(10.0);
        if self.label_leading {
            if let Some(label) = label {
                visual = visual.child(label);
            }
            visual = visual.child(track);
        } else {
            visual = visual.child(track);
            if let Some(label) = label {
                visual = visual.child(label);
            }
        }

        let mut el = HeadlessSwitch::new(self.checked, visual)
            .label(self.label.clone())
            .disabled(self.disabled)
            .with_acts(self.acts)
            .build();
        if let Some(description) = self.description {
            el = el.description(description);
        }
        if self.disabled {
            el = el.opacity(0.6);
        } else {
            el = el.hover_group();
        }
        el = crate::style::hover_motion_within(el);
        el = t.focus(el);
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }

    fn visible_label(&self, t: &Theme) -> Option<El> {
        if self.hide_label || (self.label.is_empty() && self.description.is_none()) {
            return None;
        }
        let c = &t.colors;
        let mut copy = col().gap(1.0);
        if !self.hide_label && !self.label.is_empty() {
            copy = copy.child(
                text(self.label.clone()).font(t.typography.ui).color(if self.disabled { c.text_disabled } else { c.text }),
            );
        }
        if let Some(description) = &self.description {
            copy = copy.child(
                text(description.clone()).font(t.typography.small).color(if self.disabled { c.text_disabled } else { c.text_muted }),
            );
        }
        Some(copy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    struct Sw {
        on: bool,
    }

    fn view(s: &Sw, _: &mut Cx<Sw>) -> El {
        let t = Theme::dark();
        col().key("root").size(240.0, 80.0).padding(12.0).child(
            Switch::new(s.on).label("Wi-Fi").key("sw").on_toggle(|s: &mut Sw| s.on = !s.on).build(&t),
        )
    }

    #[test]
    fn switch_knob_glides_between_ends() {
        let mut rt = Runtime::new(Sw { on: false }, view, (240.0, 80.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let mut t = 0.0;
        for _ in 0..4 {
            t += 1.0 / 60.0;
            rt.frame(t);
        }
        let off = rt.presented("knob").expect("knob").0;
        rt.click("sw");
        let mid = rt.presented("knob").expect("knob").0;
        for _ in 0..60 {
            t += 1.0 / 60.0;
            rt.frame(t);
        }
        let on = rt.presented("knob").expect("knob").0;
        assert!(on[0] > off[0] + 10.0, "knob travels to the on end: {off:?} -> {on:?}");
        assert!(
            mid[0] > off[0] + 0.05 && mid[0] < on[0] - 0.05,
            "knob is mid-flight just after the press: off {off:?}, mid {mid:?}, on {on:?}"
        );
    }
}
