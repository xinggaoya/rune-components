//! Continuously scrolling content strip.

use rune::{Easing, El, LoopSpec, el, row};
use rune_tokens::Theme;

/// Scroll direction of a [`Marquee`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarqueeDirection {
    /// Content travels right-to-left (default).
    #[default]
    Left,
    /// Content travels left-to-right.
    Right,
}

/// Seamlessly loops its children across a clipped viewport on the shared render clock. The item
/// factory is called once per repeated copy, so custom elements never need to be cloned.
///
/// ```ignore
/// Marquee::new("news", |t| vec![text("Release notes").font(t.typography.small).color(t.colors.text_muted)])
///     .duration(16.0)
///     .gap(32.0)
///     .build(&theme)
/// ```
pub struct Marquee {
    key: String,
    items: Box<dyn Fn(&Theme) -> Vec<El>>,
    duration: f64,
    direction: MarqueeDirection,
    gap: f32,
}

impl Marquee {
    pub fn new(key: impl Into<String>, items: impl Fn(&Theme) -> Vec<El> + 'static) -> Self {
        Self { key: key.into(), items: Box::new(items), duration: 14.0, direction: MarqueeDirection::Left, gap: 24.0 }
    }

    /// Seconds for one full content cycle (default `14`).
    pub fn duration(mut self, seconds: f64) -> Self {
        self.duration = if seconds.is_finite() && seconds > 0.0 { seconds } else { 14.0 };
        self
    }

    pub fn direction(mut self, direction: MarqueeDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Horizontal spacing between items and between loop copies (default `24`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        const COPIES: usize = 4;
        let mut reel = row().gap(0.0);
        for copy in 0..COPIES {
            let inner = row().gap(self.gap).items_center().children((self.items)(t));
            let mut unit = row().gap(0.0).child(inner).child(el().w(self.gap).a11y_hidden());
            if copy > 0 {
                unit = unit.a11y_hidden();
            }
            reel = reel.child(unit);
        }
        let fraction = 1.0 / COPIES as f32;
        let (from, to) = match self.direction {
            MarqueeDirection::Left => ([0.0, 0.0], [-fraction, 0.0]),
            MarqueeDirection::Right => ([-fraction, 0.0], [0.0, 0.0]),
        };
        let reel = reel.looping(LoopSpec::slide(self.duration, from, to).easing(Easing::LINEAR));
        row().key(format!("{}-viewport", self.key)).w_full().clip_rounded(0.0).child(reel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, text};

    fn view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::light();
        Marquee::new("news", |t| {
            vec![text("Release notes").font(t.typography.small).color(t.colors.text_muted)]
        })
        .duration(16.0)
        .build(&t)
    }

    #[test]
    fn marquee_renders_a_clipped_viewport() {
        let mut rt = Runtime::new((), view, (420.0, 120.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.elements().into_iter().any(|e| e.key.as_deref() == Some("news-viewport")));
    }
}
