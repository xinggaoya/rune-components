//! Linear and circular progress indicators and the loading spinner.

use rune::{Color, El, LineCap, LoopSpec, Shape, col, el, icon, row, text};
use rune_tokens::{Radius, Theme, Tone};

fn unit(value: f32) -> f32 {
    if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 }
}

/// Determinate (or indeterminate) linear progress bar with optional label and value readout.
pub struct Progress {
    value: Option<f32>,
    label: Option<String>,
    show_value: bool,
    height: Option<f32>,
    tone: Tone,
    key: Option<String>,
}

impl Progress {
    /// `Some(value)` in `0..=1` for determinate progress, `None` for indeterminate.
    pub fn new(value: Option<f32>) -> Self {
        Self { value, label: None, show_value: false, height: None, tone: Tone::Accent, key: None }
    }

    /// Visible label above the track (also names the progress bar for assistive technology).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows a percentage readout beside the label.
    pub fn show_value(mut self) -> Self {
        self.show_value = true;
        self
    }

    /// Track thickness in points (default 8).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(2.0));
        self
    }

    /// Colour tone (default accent).
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let height = self.height.unwrap_or(8.0);
        let ink = match self.tone {
            Tone::Accent => c.accent,
            Tone::Neutral => c.text_muted,
            other => t.tone(other).solid,
        };
        let fraction = self.value.map(unit);
        let ratio = fraction.unwrap_or(0.35);
        let root_key = self.key.clone().unwrap_or_else(|| "progress".to_owned());

        let mut track = row()
            .key("track")
            .w_full()
            .h(height)
            .radius(Radius::FULL)
            .fill(if self.tone == Tone::Accent { c.surface_sunken } else { t.tone(self.tone).bg })
            .clip_rounded(Radius::FULL);
        match fraction {
            Some(ratio) => {
                if ratio > 0.0 {
                    track = track.child(el().key(format!("{root_key}-fill")).h(height).w_frac(ratio).radius(Radius::FULL).fill(ink));
                }
            }
            None => {
                // Indeterminate: a soft segment sweeps across the clipped track on the shared clock.
                let segment = el()
                    .key(format!("{root_key}-indeterminate"))
                    .h(height)
                    .w_frac(0.36)
                    .radius(Radius::FULL)
                    .fill(ink.alpha(0.75))
                    .looping(LoopSpec::slide(1.35, [-1.1, 0.0], [2.9, 0.0]).essential(true));
                track = track.child(segment);
            }
        }

        let mut root = col().key(root_key.clone()).w_full().gap(6.0);
        if fraction.is_some() {
            root = root
                .role("progressbar")
                .range_value(f64::from(fraction.unwrap_or(0.0)), 0.0, 1.0)
                .a11y_value(format!("{}%", (ratio * 100.0).round()));
        } else {
            root = root.role("progressbar").a11y_value(t.labels.loading.clone());
        }
        if let Some(label) = &self.label {
            root = root.label(label.clone());
        }
        if self.label.is_some() || self.show_value {
            let mut header = row().key("header").w_full().items_center().gap(8.0);
            if let Some(label) = &self.label {
                header = header.child(text(label.clone()).font(t.typography.small).color(c.text));
            }
            header = header.child(el().grow(1.0));
            if self.show_value && let Some(f) = fraction {
                header = header.child(
                    text(format!("{}%", (f * 100.0).round())).font(t.typography.small_strong).color(c.text_muted),
                );
            }
            root = root.child(header);
        }
        root = root.child(track);
        root
    }
}

/// Circular progress ring filling clockwise from 12 o'clock.
pub struct ProgressCircle {
    value: f32,
    size: f32,
    thickness: Option<f32>,
    tone: Tone,
    color: Option<Color>,
    label: Option<String>,
    show_value: bool,
    key: Option<String>,
}

impl ProgressCircle {
    /// `value` in `0..=1`.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            size: 32.0,
            thickness: None,
            tone: Tone::Accent,
            color: None,
            label: None,
            show_value: false,
            key: None,
        }
    }

    /// Outer box size in points (default 32).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(8.0);
        self
    }

    /// Stroke thickness in points (default `size / 8`).
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = Some(thickness.max(1.0));
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Explicit indicator colour, overriding `tone`.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Accessible name ("Upload").
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Draws the percentage in the centre.
    pub fn show_value(mut self) -> Self {
        self.show_value = true;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let v = unit(self.value);
        let ink = self.color.unwrap_or(match self.tone {
            Tone::Accent => c.accent,
            Tone::Neutral => c.text_muted,
            other => t.tone(other).solid,
        });
        let track_color = c.surface_sunken.mix(ink, 0.18);
        let size = self.size;
        let stroke = self.thickness.unwrap_or(size / 8.0).min(size * 7.0 / 16.0);
        let radius = size * 7.0 / 16.0 - stroke * 0.5;
        let center = [size * 0.5, size * 0.5];
        let segments = 72usize;

        let mut shape = Shape::with_capacity(2);
        let ring = |fraction: f32, closed: bool| -> Vec<[f32; 2]> {
            let steps = if closed { segments } else { ((fraction * segments as f32).ceil() as usize).clamp(1, segments) };
            let sweep = if closed { std::f32::consts::TAU } else { fraction * std::f32::consts::TAU };
            let count = if closed { steps } else { steps + 1 };
            (0..count)
                .map(|i| {
                    let angle = -std::f32::consts::FRAC_PI_2 + sweep * (i as f32 / steps as f32);
                    [center[0] + radius * angle.cos(), center[1] + radius * angle.sin()]
                })
                .collect()
        };
        shape = shape.stroke_with(ring(1.0, true), true, stroke, LineCap::Round, track_color);
        if v > 0.0 {
            let closed = v >= 1.0;
            shape = shape.stroke_with(ring(v, closed), closed, stroke, LineCap::Round, ink);
        }

        let mut root = el().key("progress-circle").size(size, size).role("progressbar").range_value(f64::from(v), 0.0, 1.0).a11y_value(format!("{}%", (v * 100.0).round())).shape(shape);
        if let Some(label) = &self.label {
            root = root.label(label.clone());
        }
        if self.show_value {
            root = root.child(
                el()
                    .absolute(0.0, 0.0)
                    .size(size, size)
                    .center()
                    .a11y_hidden()
                    .child(text(format!("{}%", (v * 100.0).round())).font(t.typography.caption).color(c.text)),
            );
        }
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root
    }
}

/// Alias of [`Spinner`], matching the `Loader` name used in the component catalog.
pub type Loader = Spinner;

/// Loading spinner.
pub struct Spinner {
    size: f32,
    tone: Tone,
    color: Option<Color>,
    label: Option<String>,
    key: Option<String>,
}

impl Spinner {
    pub fn new() -> Self {
        Self { size: 16.0, tone: Tone::Accent, color: None, label: None, key: None }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(8.0);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Accessible name; defaults to `theme.labels.loading`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let ink = self.color.unwrap_or(match self.tone {
            Tone::Accent => c.accent,
            Tone::Neutral => c.text_muted,
            other => t.tone(other).solid,
        });
        let label = self.label.unwrap_or_else(|| t.labels.loading.clone());
        let mut el = el()
            .key("spinner")
            .role("status")
            .label(label)
            .size(self.size, self.size)
            .center()
            .a11y_value(t.labels.loading.clone())
            .looping(LoopSpec::rotation(0.85).essential(true))
            .child(icon(&rune_icons::LOADER, self.size).color(ink));
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    fn progress_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        col()
            .key("root")
            .size(320.0, 160.0)
            .padding(16.0)
            .gap(16.0)
            .child(Progress::new(None).label("Loading").key("load").build(&t))
            .child(Spinner::new().size(20.0).key("spin").build(&t))
    }

    fn phase_of(rt: &Runtime<()>, key: &str) -> Option<f64> {
        rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).and_then(|e| e.loop_phase)
    }

    #[test]
    fn spinner_rotates_and_indeterminate_progress_sweeps() {
        let mut rt = Runtime::new((), progress_view, (320.0, 160.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(0.25);
        let p1 = phase_of(&rt, "spin").expect("spinner runs a rotation loop");
        let s1 = phase_of(&rt, "load-indeterminate").expect("indeterminate segment runs a slide loop");
        rt.frame(0.6);
        let p2 = phase_of(&rt, "spin").expect("spinner loop");
        let s2 = phase_of(&rt, "load-indeterminate").expect("segment loop");
        assert!((p1 - p2).abs() > 0.05, "spinner phase advances: {p1} -> {p2}");
        assert!((s1 - s2).abs() > 0.05, "indeterminate segment phase advances: {s1} -> {s2}");
        let a = rt.presented("load-indeterminate").expect("segment drawn").0;
        rt.frame(1.0);
        let b = rt.presented("load-indeterminate").expect("segment drawn").0;
        assert!((a[0] - b[0]).abs() > 1.0, "indeterminate segment slides across the track: {a:?} -> {b:?}");
    }
}
