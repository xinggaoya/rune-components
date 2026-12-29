//! Single-value slider and dual-handle range slider.

use std::cell::Cell;
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::rc::Rc;

use rune::{Color, Curve, Easing, El, GridTrack, Live, Tx, col, el, row, runtime_slot, text};
use rune_headless::{RangeHandle, RangeSlider as HeadlessRangeSlider, Slider as HeadlessSlider};
use rune_tokens::{Radius, Theme};

/// Per-slider hover/press flags and bubble opacity that survive the view rebuilds a drag
/// triggers, keyed by slider key inside one runtime. Idle entries are dropped on rest.
struct BubbleEntry {
    hovering: Rc<Cell<bool>>,
    pressing: Rc<Cell<bool>>,
    opacity: Live<f32>,
}

#[derive(Default)]
struct BubbleStore {
    entries: HashMap<String, BubbleEntry>,
}

fn trim_bubbles(store: &mut BubbleStore, _commit_gen: u64) {
    store.entries.retain(|_, e| e.hovering.get() || e.pressing.get() || e.opacity.get() > 0.01);
}

fn bubble_entry(key: &str) -> (Rc<Cell<bool>>, Rc<Cell<bool>>, Live<f32>) {
    let slot = runtime_slot(BubbleStore::default, Some(trim_bubbles));
    let mut store = slot.borrow_mut();
    let entry = store.entries.entry(key.to_owned()).or_insert_with(|| BubbleEntry {
        hovering: Rc::new(Cell::new(false)),
        pressing: Rc::new(Cell::new(false)),
        opacity: Live::new(0.0),
    });
    (entry.hovering.clone(), entry.pressing.clone(), entry.opacity.clone())
}

fn fraction(value: f32, range: &RangeInclusive<f32>) -> f32 {
    let (min, max) = (*range.start(), *range.end());
    if !value.is_finite() || (max - min).abs() < f32::EPSILON {
        return 0.0;
    }
    ((value - min) / (max - min)).clamp(0.0, 1.0)
}

fn format_value(value: f32, step: Option<f32>) -> String {
    let decimals = match step {
        Some(s) if s > 0.0 && s.is_finite() => {
            let mut decimals = 0usize;
            let mut scaled = s;
            while decimals < 6 && (scaled - scaled.round()).abs() > 1e-6 {
                scaled *= 10.0;
                decimals += 1;
            }
            decimals
        }
        _ if value.fract().abs() < 0.005 => 0,
        _ => 2,
    };
    format!("{value:.decimals$}")
}

fn knob(t: &Theme, diameter: f32, mt: f32, disabled: bool) -> El {
    let c = &t.colors;
    let mut k = el()
        .size(diameter, diameter)
        .mt(mt)
        .radius(Radius::FULL)
        .fill(if disabled { c.surface_disabled } else { c.knob })
        .border(1.0, if disabled { c.border_disabled } else { c.border_strong })
        .a11y_hidden();
    if !disabled {
        k = k.shadow(1.0, 3.0, Color::BLACK.alpha(0.28));
    }
    k
}

fn track_el(t: &Theme, height: f32, mt: f32, disabled: bool) -> El {
    el()
        .h(height)
        .mt(mt)
        .w_full()
        .radius(Radius::FULL)
        .fill(if disabled { t.colors.surface_disabled } else { t.colors.track })
        .a11y_hidden()
}

/// Evenly spaced tick values for a slider: every step when there are at most 24, else 5.
fn tick_values(range: &RangeInclusive<f32>, step: Option<f32>) -> Vec<f32> {
    let (min, max) = (*range.start(), *range.end());
    if !max.partial_cmp(&min).is_some_and(|ordering| ordering.is_gt()) {
        return Vec::new();
    }
    if let Some(step) = step.filter(|s| *s > 0.0) {
        let steps = ((max - min) / step).floor() as usize;
        if (1..=24).contains(&steps) {
            return (0..=steps).map(|i| min + i as f32 * step).collect();
        }
    }
    (0..5).map(|i| min + (max - min) * i as f32 / 4.0).collect()
}

/// Tick dots drawn over the control, centred on each value's fraction along the track.
fn ticks_layer(t: &Theme, range: &RangeInclusive<f32>, values: &[f32], knob_d: f32, hit_h: f32, disabled: bool) -> El {
    let half = knob_d * 0.5;
    let dot_fill = if disabled { t.colors.border_disabled } else { t.colors.border_strong };
    let layer = el().key("ticks").absolute(0.0, 0.0).pin(Some(half), Some(0.0), Some(half), Some(0.0)).h(hit_h).a11y_hidden();
    layer.children(values.iter().map(|v| {
        el()
            .absolute_frac(fraction(*v, range), 0.0)
            .w(0.0)
            .h(hit_h)
            .center()
            .child(el().size(4.0, 4.0).radius(2.0).fill(dot_fill))
    }))
}

/// Row of labels below the track, centred on each mark's value.
fn marks_row(t: &Theme, range: &RangeInclusive<f32>, marks: &[(f32, String)], knob_d: f32, disabled: bool) -> El {
    let half = knob_d * 0.5;
    let ink = if disabled { t.colors.text_disabled } else { t.colors.text_subtle };
    let inner = el()
        .pin(Some(half), Some(0.0), Some(half), Some(0.0))
        .h(16.0)
        .children(marks.iter().map(|(value, label)| {
            el()
                .absolute_frac(fraction(*value, range), 0.0)
                .w(0.0)
                .h(16.0)
                .center()
                .child(text(label.clone()).font(t.typography.caption).color(ink))
        }));
    el().key("marks").w_full().h(16.0).child(inner)
}

/// Single-value slider with optional label and value readout.
///
/// `key` names the slider element and must be unique among its siblings.
///
/// ```ignore
/// Slider::new("volume", s.volume)
///     .range(0.0..=100.0)
///     .step(5.0)
///     .label("Volume")
///     .show_value()
///     .on_change(|s: &mut App, v, _committed| s.volume = v)
///     .build(&theme)
/// ```
pub struct Slider {
    inner: HeadlessSlider,
    range: RangeInclusive<f32>,
    step: Option<f32>,
    label: Option<String>,
    show_value: bool,
    width: Option<f32>,
    disabled: bool,
    show_ticks: bool,
    marks: Vec<(f32, String)>,
}

impl Slider {
    pub fn new(key: impl Into<String>, value: f32) -> Self {
        Self {
            inner: HeadlessSlider::new(key, value),
            range: 0.0..=1.0,
            step: None,
            label: None,
            show_value: false,
            width: None,
            disabled: false,
            show_ticks: false,
            marks: Vec::new(),
        }
    }

    /// Draws a tick dot for every step (or five evenly spaced dots when there are more than 24 steps).
    pub fn show_ticks(mut self) -> Self {
        self.show_ticks = true;
        self
    }

    /// Labelled marks below the track, each with a dot on the track at `(value, label)`.
    pub fn marks<I, S>(mut self, marks: I) -> Self
    where
        I: IntoIterator<Item = (f32, S)>,
        S: Into<String>,
    {
        self.marks = marks.into_iter().map(|(v, l)| (v, l.into())).collect();
        self
    }

    pub fn range(mut self, range: RangeInclusive<f32>) -> Self {
        self.range = range.clone();
        self.inner = self.inner.range(range);
        self
    }

    /// Quantisation step for drags and keyboard increments.
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self.inner = self.inner.step(step);
        self
    }

    /// Accessible name shown above the track.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows the formatted current value beside the label.
    pub fn show_value(mut self) -> Self {
        self.show_value = true;
        self
    }

    /// Human-readable value for assistive technology (e.g. `"50%"`).
    pub fn value_text(mut self, text: impl Into<String>) -> Self {
        self.inner = self.inner.value_text(text);
        self
    }

    /// Fixed width in points; unset or `None` fills the parent.
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called as the value changes: `(state, value, committed)`. `committed` is `true` on release,
    /// keyboard steps and assistive changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, bool) + 'static) -> Self {
        self.inner = self.inner.on_change(f);
        self
    }

    /// Like [`Slider::on_change`] with access to the commit transaction.
    pub fn on_change_tx<S: 'static>(mut self, f: impl Fn(&mut S, f32, bool, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_change_tx(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let key = self.inner.key().to_owned();
        let spec = self.inner.spec();
        let frac = spec.frac(spec.value);
        let knob_d = t.metrics.slider_thumb.max(12.0);
        let bar_h = t.metrics.slider_track.max(2.0);
        let hit_h = knob_d.max(20.0);
        let track_y = (hit_h - bar_h) * 0.5;
        let knob_y = (hit_h - knob_d) * 0.5;
        let disabled = self.disabled;

        let lead = frac * 2.0;
        let trail = (1.0 - frac).max(0.0) * 2.0;
        let track = track_el(t, bar_h, track_y, disabled).grid_place(0, 3, 0, 1);
        let fill = el()
            .grid_place(0, 2, 0, 1)
            .h(bar_h)
            .mt(track_y)
            .mr(knob_d * 0.5)
            .radius(Radius::FULL)
            .fill(if disabled { c.text_disabled } else { c.accent })
            .a11y_hidden();
        let knob_el = knob(t, knob_d, knob_y, disabled).grid_place(1, 1, 0, 1);

        let mut visual = el()
            .key("slider-control")
            .w_full()
            .h(hit_h)
            .grid_columns(&[GridTrack::new(0.0, lead), GridTrack::fixed(knob_d), GridTrack::new(0.0, trail)])
            .child(track)
            .child(fill)
            .child(knob_el);
        let mut tick_values = if self.show_ticks { tick_values(&self.range, self.step) } else { Vec::new() };
        for (value, _) in &self.marks {
            tick_values.push(*value);
        }
        tick_values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        tick_values.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        if !tick_values.is_empty() {
            visual = visual.child(ticks_layer(t, &self.range, &tick_values, knob_d, hit_h, disabled));
        }
        if !disabled {
            // Hovering or dragging shows the current value in a bubble above the knob. The entry
            // lives in a per-runtime slot so the bubble stays up across the rebuilds a drag causes.
            let (hovering, pressing, bubble_op) = bubble_entry(&key);
            if hovering.get() || pressing.get() {
                bubble_op.set(1.0);
            }
            let sync = {
                let (hovering, pressing, bubble) = (hovering.clone(), pressing.clone(), bubble_op.clone());
                move || bubble.set(if hovering.get() || pressing.get() { 1.0 } else { 0.0 })
            };
            let (hover, press, sync_hover, sync_press) = (hovering.clone(), pressing.clone(), sync.clone(), sync.clone());
            visual = visual
                .on_hover_change_any(move |inside, tx| {
                    tx.live_only();
                    hover.set(inside);
                    sync_hover();
                })
                .on_pressing_change_any(move |down, tx| {
                    tx.live_only();
                    press.set(down);
                    sync_press();
                });
            let bubble = row()
                .key(format!("{key}-bubble"))
                .h(20.0)
                .px(6.0)
                .items_center()
                .radius(t.radius.sm)
                .fill(c.text)
                .shadow(1.0, 3.0, Color::BLACK.alpha(0.25))
                .live_opacity(bubble_op.smooth_with(Curve::tween(0.1, Easing::EASE_OUT)))
                .a11y_hidden()
                .child(text(format_value(spec.value, self.step)).font(t.typography.caption).color(c.canvas));
            visual = visual.child(
                el().absolute_frac(frac, 0.0)
                    .size(0.0, 0.0)
                    .offset(knob_d * (0.5 - frac), -16.0)
                    .center()
                    .child(bubble),
            );
        }

        let mut inner = self.inner.knob_size(knob_d).disabled(disabled);
        if let Some(label) = &self.label {
            inner = inner.label(label.clone());
        }
        let control = inner.content(visual).build();
        let control = t.focus(control);

        let mut root = col().key(format!("{key}-root")).gap(6.0);
        root = match self.width {
            Some(w) => root.w(w),
            None => root.w_full(),
        };
        if self.label.is_some() || self.show_value {
            let mut header = row().key("header").w_full().items_center().gap(8.0);
            if let Some(label) = &self.label {
                header = header.child(
                    text(label.clone()).font(t.typography.small).color(if disabled { c.text_disabled } else { c.text }),
                );
            }
            header = header.child(el().grow(1.0));
            if self.show_value {
                header = header.child(
                    text(format_value(spec.value, self.step))
                        .font(t.typography.small_strong)
                        .color(if disabled { c.text_disabled } else { c.text_muted }),
                );
            }
            root = root.child(header);
        }
        root = root.child(control);
        if !self.marks.is_empty() {
            root = root.child(marks_row(t, &self.range, &self.marks, knob_d, disabled));
        }
        root
    }
}

/// Dual-handle range slider.
///
/// ```ignore
/// RangeSlider::new("price", s.low, s.high)
///     .range(0.0..=1000.0)
///     .step(10.0)
///     .label("Budget")
///     .on_change(|s: &mut App, handle, value, _committed| match handle {
///         RangeHandle::Low => s.low = value,
///         RangeHandle::High => s.high = value,
///     })
///     .build(&theme)
/// ```
pub struct RangeSlider {
    inner: HeadlessRangeSlider,
    range: RangeInclusive<f32>,
    step: Option<f32>,
    label: Option<String>,
    show_value: bool,
    width: Option<f32>,
    disabled: bool,
    show_ticks: bool,
    marks: Vec<(f32, String)>,
}

impl RangeSlider {
    pub fn new(key: impl Into<String>, low: f32, high: f32) -> Self {
        Self {
            inner: HeadlessRangeSlider::new(key, low, high),
            range: 0.0..=1.0,
            step: None,
            label: None,
            show_value: false,
            width: None,
            disabled: false,
            show_ticks: false,
            marks: Vec::new(),
        }
    }

    /// Draws a tick dot for every step (or five evenly spaced dots when there are more than 24 steps).
    pub fn show_ticks(mut self) -> Self {
        self.show_ticks = true;
        self
    }

    /// Labelled marks below the track, each with a dot on the track at `(value, label)`.
    pub fn marks<I, S>(mut self, marks: I) -> Self
    where
        I: IntoIterator<Item = (f32, S)>,
        S: Into<String>,
    {
        self.marks = marks.into_iter().map(|(v, l)| (v, l.into())).collect();
        self
    }

    pub fn range(mut self, range: RangeInclusive<f32>) -> Self {
        self.range = range.clone();
        self.inner = self.inner.range(range);
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self.inner = self.inner.step(step);
        self
    }

    /// Minimum separation kept between the two handles.
    pub fn min_gap(mut self, gap: f32) -> Self {
        self.inner = self.inner.min_gap(gap);
        self
    }

    /// Accessible name shown above the track.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows both formatted values beside the label.
    pub fn show_value(mut self) -> Self {
        self.show_value = true;
        self
    }

    pub fn low_label(mut self, label: impl Into<String>) -> Self {
        self.inner = self.inner.low_label(label);
        self
    }

    pub fn high_label(mut self, label: impl Into<String>) -> Self {
        self.inner = self.inner.high_label(label);
        self
    }

    /// Fixed width in points; unset or `None` fills the parent.
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called when either handle changes: `(state, handle, value, committed)`.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, RangeHandle, f32, bool) + 'static) -> Self {
        self.inner = self.inner.on_change(f);
        self
    }

    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, RangeHandle, f32, bool, &mut Tx) + 'static,
    ) -> Self {
        self.inner = self.inner.on_change_tx(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let key = self.inner.key().to_owned();
        let spec = self.inner.spec();
        let knob_d = t.metrics.slider_thumb.max(12.0);
        let half = knob_d * 0.5;
        let bar_h = t.metrics.slider_track.max(2.0);
        let hit_h = knob_d.max(20.0);
        let track_y = (hit_h - bar_h) * 0.5;
        let knob_y = (hit_h - knob_d) * 0.5;
        let disabled = self.disabled;

        let fl = fraction(spec.low, &self.range);
        let fh = fraction(spec.high, &self.range);
        let mid = 0.5 * (fl + fh);
        let (lo_before, lo_after) = if mid > 0.0 {
            ((fl / mid) * 2.0, ((mid - fl).max(0.0) / mid) * 2.0)
        } else {
            (0.0, 2.0)
        };
        let hi_rem = (1.0 - mid).max(0.0);
        let (hi_before, hi_after) = if hi_rem > 0.0 {
            (((fh - mid).max(0.0) / hi_rem) * 2.0, ((1.0 - fh).max(0.0) / hi_rem) * 2.0)
        } else {
            (2.0, 0.0)
        };

        let track = track_el(t, bar_h, track_y, disabled).grid_place(0, 4, 0, 1);
        let fill_track = el()
            .key("fill-track")
            .grid_place(1, 2, 0, 1)
            .h(hit_h)
            .grid_columns(&[
                GridTrack::new(0.0, fl * 2.0),
                GridTrack::new(0.0, (fh - fl).max(0.0) * 2.0),
                GridTrack::new(0.0, (1.0 - fh).max(0.0) * 2.0),
            ])
            .a11y_hidden()
            .child(
                el()
                    .key("fill")
                    .grid_place(1, 1, 0, 1)
                    .h(bar_h)
                    .mt(track_y)
                    .radius(Radius::FULL)
                    .fill(if disabled { c.text_disabled } else { c.accent })
                    .a11y_hidden(),
            );

        let handle_visual = |col: usize, before: f32, after: f32, knob_key: &'static str, justify_end: bool| {
            let mut anchor = row()
                .key(knob_key)
                .grid_place(1, 1, 0, 1)
                .h(hit_h)
                .a11y_hidden()
                .child(knob(t, knob_d, knob_y, disabled));
            if justify_end {
                anchor = anchor.justify_end();
            }
            el()
                .grid_place(col, 2, 0, 1)
                .grid_columns(&[GridTrack::new(0.0, before), GridTrack::fixed(half), GridTrack::new(0.0, after)])
                .h(hit_h)
                .child(anchor)
        };
        let low_visual = handle_visual(0, lo_before, lo_after, "low-knob", false);
        let high_visual = handle_visual(2, hi_before, hi_after, "high-knob", true);

        let mut container = el()
            .key("range-control")
            .grid_columns(&[
                GridTrack::fixed(half),
                GridTrack::new(0.0, mid * 2.0),
                GridTrack::new(0.0, (1.0 - mid).max(0.0) * 2.0),
                GridTrack::fixed(half),
            ])
            .min_w(knob_d)
            .h(hit_h)
            .child(track)
            .child(fill_track);
        if let Some(w) = self.width {
            container = container.w(w);
        } else {
            container = container.w_full();
        }
        let mut tick_values = if self.show_ticks { tick_values(&self.range, self.step) } else { Vec::new() };
        for (value, _) in &self.marks {
            tick_values.push(*value);
        }
        tick_values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        tick_values.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        if !tick_values.is_empty() {
            container = container.child(ticks_layer(t, &self.range, &tick_values, knob_d, hit_h, disabled));
        }

        let mut inner = self.inner.knob_size(knob_d).disabled(disabled).fallback_width(220.0);
        if let Some(label) = &self.label {
            inner = inner.label(label.clone());
        }
        let control = inner.container(container).low_handle(low_visual).high_handle(high_visual).build();
        let control = t.focus(control);

        let mut root = col().key(format!("{key}-root")).gap(6.0);
        root = match self.width {
            Some(w) => root.w(w),
            None => root.w_full(),
        };
        if self.label.is_some() || self.show_value {
            let mut header = row().key("header").w_full().items_center().gap(8.0);
            if let Some(label) = &self.label {
                header = header.child(
                    text(label.clone()).font(t.typography.small).color(if disabled { c.text_disabled } else { c.text }),
                );
            }
            header = header.child(el().grow(1.0));
            if self.show_value {
                let summary = format!("{} – {}", format_value(spec.low, self.step), format_value(spec.high, self.step));
                header = header.child(
                    text(summary).font(t.typography.small_strong).color(if disabled { c.text_disabled } else { c.text_muted }),
                );
            }
            root = root.child(header);
        }
        root = root.child(control);
        if !self.marks.is_empty() {
            root = root.child(marks_row(t, &self.range, &self.marks, knob_d, disabled));
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    struct Vol {
        value: f32,
    }

    fn view(s: &Vol, _: &mut Cx<Vol>) -> El {
        let t = Theme::dark();
        col().key("root").size(300.0, 140.0).padding(24.0).child(
            Slider::new("vol", s.value)
                .label("Volume")
                .show_value()
                .on_change(|s: &mut Vol, v, _| s.value = v)
                .build(&t),
        )
    }

    fn frames(rt: &mut Runtime<Vol>, t: &mut f64, n: usize) {
        for _ in 0..n {
            *t += 1.0 / 60.0;
            rt.frame(*t);
        }
    }

    #[test]
    fn slider_bubble_appears_on_hover_and_stays_up_while_dragging() {
        let mut rt = Runtime::new(Vol { value: 0.4 }, view, (300.0, 140.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        frames(&mut rt, &mut t, 2);
        let ctl = rt.presented("vol").expect("slider control").0;
        assert!(rt.presented("vol-bubble").expect("value bubble").1 < 0.05, "bubble hidden at rest");
        let (cx, cy) = (ctl[0] + ctl[2] * 0.5, ctl[1] + ctl[3] * 0.5);
        rt.pointer_move(cx, cy);
        frames(&mut rt, &mut t, 12);
        let (brect, hover) = rt.presented("vol-bubble").expect("value bubble");
        assert!(hover > 0.9, "hovering reveals the value bubble: {hover}");
        assert!(brect[1] + brect[3] <= ctl[1] + 1.0, "bubble floats above the control: bubble {brect:?}, control {ctl:?}");
        rt.pointer_move(4.0, 132.0);
        frames(&mut rt, &mut t, 14);
        assert!(rt.presented("vol-bubble").expect("value bubble").1 < 0.05, "bubble fades out when the pointer leaves");

        // Pressing jumps the value (the view rebuilds) yet the bubble stays up through the drag.
        rt.pointer_move(cx, cy);
        frames(&mut rt, &mut t, 2);
        rt.pointer_down(cx, cy);
        frames(&mut rt, &mut t, 10);
        assert!(rt.presented("vol-bubble").expect("value bubble").1 > 0.9, "bubble stays up while dragging");
        rt.pointer_move(cx - 40.0, cy);
        frames(&mut rt, &mut t, 10);
        assert!(rt.presented("vol-bubble").expect("value bubble").1 > 0.9, "bubble survives the rebuilds a drag causes");
        rt.pointer_up(cx - 40.0, cy);
        frames(&mut rt, &mut t, 2);
        assert!(rt.state.value < 0.4, "dragging left reduces the value: {}", rt.state.value);
    }

    #[test]
    fn labels_format_step_precision_and_ticks_stay_in_range() {
        assert_eq!(format_value(1.25, Some(0.25)), "1.25");
        assert_eq!(format_value(0.05, Some(0.05)), "0.05");
        assert_eq!(format_value(1.0, Some(1.0)), "1");
        let ticks = tick_values(&(0.0..=10.0), Some(4.0));
        assert_eq!(ticks, vec![0.0, 4.0, 8.0]);
        assert!(ticks.iter().all(|v| (0.0..=10.0).contains(v)));
    }
}
