//! Top-of-window slim loading bar.

use rune::{El, LoopSpec, el, row};
use rune_tokens::{Radius, Theme, Tone};

/// A slim progress bar pinned to the top edge of the window when pushed into an overlay layer.
///
/// ```ignore
/// // in the overlay layer
/// LoadingBar::new("top-loading").progress(s.upload_progress).visible(s.uploading).build(&theme, &mut layer);
/// ```
pub struct LoadingBar {
    key: String,
    visible: bool,
    progress: Option<f32>,
    tone: Tone,
    height: f32,
}

impl LoadingBar {
    /// Creates an indeterminate bar (call [`LoadingBar::progress`] for a determinate value).
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into(), visible: true, progress: None, tone: Tone::Accent, height: 3.0 }
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Sets a determinate progress value in `0.0..=1.0`.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(if progress.is_finite() { progress.clamp(0.0, 1.0) } else { 0.0 });
        self
    }

    /// Switches back to an indeterminate looping bar.
    pub fn indeterminate(mut self) -> Self {
        self.progress = None;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Bar thickness in points (default `3`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = if height.is_finite() { height.max(1.0) } else { 3.0 };
        self
    }

    /// Pushes the pinned bar into `layer` and returns a hidden placeholder.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        if !self.visible {
            return el().key(format!("{}-slot", self.key)).hidden(true);
        }
        let ink = match self.tone {
            Tone::Accent => c.accent,
            Tone::Neutral => c.text_muted,
            other => t.tone(other).solid,
        };
        let mut bar = row()
            .key(self.key.clone())
            .w_full()
            .h(self.height)
            .clip_rounded(Radius::FULL)
            .fill(c.surface_sunken.alpha(0.65))
            .role("progressbar");
        match self.progress {
            Some(progress) => {
                bar = bar.range_value(f64::from(progress), 0.0, 1.0).a11y_value(format!("{}%", (progress * 100.0).round()));
                if progress > 0.0 {
                    bar = bar.child(
                        el().key(format!("{}-fill", self.key)).h(self.height).w_frac(progress).radius(Radius::FULL).fill(ink),
                    );
                }
            }
            None => {
                let segment = el()
                    .key(format!("{}-indeterminate", self.key))
                    .h(self.height)
                    .w_frac(0.32)
                    .radius(Radius::FULL)
                    .fill(ink.alpha(0.85))
                    .looping(LoopSpec::slide(1.35, [-1.1, 0.0], [2.9, 0.0]).essential(true));
                bar = bar.a11y_value(t.labels.loading.clone()).child(segment);
            }
        }
        layer.push(el().pin(Some(0.0), Some(0.0), Some(0.0), None).child(bar));
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col};

    fn view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::light();
        let mut layer = Vec::new();
        let slot = LoadingBar::new("top-loading").progress(0.5).build(&t, &mut layer);
        col().key("root").child(slot).children(layer)
    }

    #[test]
    fn determinate_bar_renders_progress_fill() {
        let mut rt = Runtime::new((), view, (400.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let keys: Vec<_> = rt.elements().into_iter().filter_map(|e| e.key).collect();
        assert!(keys.iter().any(|k| k == "top-loading"));
        assert!(keys.iter().any(|k| k == "top-loading-fill"));
    }
}
