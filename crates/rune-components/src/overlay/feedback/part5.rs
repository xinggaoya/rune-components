
use super::*;

impl LoadingOverlay {
    pub fn new(key: impl Into<String>, open: bool) -> Self {
        Self { key: key.into(), open, label: None, blur: true, scrim: None, delay_ms: 0 }
    }

    /// Text shown under the spinner (also the accessible busy label).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Blurs the content behind the overlay (default `true`).
    pub fn blur(mut self, blur: bool) -> Self {
        self.blur = blur;
        self
    }

    /// Scrim opacity 0..=1 (defaults to the theme's scrim).
    pub fn scrim(mut self, opacity: f32) -> Self {
        self.scrim = Some(opacity.clamp(0.0, 1.0));
        self
    }

    /// Keeps the overlay hidden for the first `ms` milliseconds after it opens so brief work
    /// does not flash a spinner.
    pub fn delay_ms(mut self, ms: u64) -> Self {
        self.delay_ms = ms;
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        if !self.open {
            return el().key(format!("{}-slot", self.key)).hidden(true);
        }
        let shade = match self.scrim {
            Some(opacity) => c.scrim.alpha(opacity),
            None => c.scrim.alpha(c.scrim.a * 0.6),
        };
        let mut scrim = el()
            .key(format!("{}-overlay", self.key))
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .fill(shade)
            .center()
            .role("status")
            .busy(true)
            .live_region(rune::LiveRegion::Polite)
            .transition(Transition::opacity());
        if self.delay_ms > 0 {
            scrim = scrim.enter_delay(self.delay_ms as f32 / 1000.0);
        }
        if self.blur {
            scrim = scrim.backdrop_blur(6.0);
        }
        let card = col()
            .key(format!("{}-card", self.key))
            .gap(10.0)
            .items_center()
            .padding(18.0)
            .radius(t.radius.lg)
            .fill(c.overlay)
            .border(1.0, c.border)
            .child(Spinner::new().size(24.0).build(t))
            .child(
                text(self.label.clone().unwrap_or_else(|| t.labels.loading.clone()))
                    .font(t.typography.small_strong)
                    .color(c.text),
            );
        let card = t.elevate(card, ElevationLevel::Floating);
        layer.push(scrim.child(card));
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}
