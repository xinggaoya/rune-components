//! Height-animated disclosure container.

use rune::{Anim, El, el};
use rune_tokens::Theme;

/// Declarative height animation between collapsed (0) and the child's intrinsic height.
///
/// The child stays mounted while collapsed and is clipped to zero height, so state inside it
/// survives toggling.
pub struct Collapse {
    open: bool,
    anim: Option<Anim>,
    child: Option<El>,
}

impl Collapse {
    pub fn new(open: bool) -> Self {
        Self { open, anim: None, child: None }
    }

    /// Curve for the height transition; defaults to the theme's `motion.disclosure` spring.
    pub fn anim(mut self, anim: impl Into<Anim>) -> Self {
        self.anim = Some(anim.into());
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let anim = self.anim.unwrap_or_else(|| t.motion.disclosure.into());
        let inner = self.child.unwrap_or_else(el);
        let inner = if self.open { inner } else { inner.disabled(true).a11y_hidden() };
        el().key("collapse").w_full().clip_y().animated_height_auto(self.open, anim).child(inner)
    }
}
