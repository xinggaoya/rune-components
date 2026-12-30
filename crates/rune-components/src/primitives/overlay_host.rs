//! Mounts overlay layers above the base view in a single root.

use rune::{El, el};

use crate::style::hover_motion_within;

/// Full-window root that stacks overlays (dialogs, popovers, menus, toasts) above `base` in
/// paint and hit order.
pub struct OverlayHost {
    key: String,
    base: Option<El>,
    overlays: Vec<El>,
}

impl OverlayHost {
    pub fn new(base: El) -> Self {
        Self { key: "rc-root".to_owned(), base: Some(base), overlays: Vec::new() }
    }

    /// Root element key (default `"rc-root"`).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Adds an overlay above the base view, in order (later overlays draw on top).
    pub fn overlay(mut self, overlay: El) -> Self {
        self.overlays.push(overlay);
        self
    }

    pub fn overlays(mut self, overlays: impl IntoIterator<Item = El>) -> Self {
        self.overlays.extend(overlays);
        self
    }

    pub fn build(self) -> El {
        let mut root = hover_motion_within(el().key(self.key).w_full().h_full());
        if let Some(base) = self.base {
            root = root.child(base.w_full().h_full());
        }
        root.children(self.overlays)
    }
}

/// Convenience wrapper: mounts `base` and every overlay in `overlays` above it.
pub fn overlay_root(base: El, overlays: impl IntoIterator<Item = El>) -> El {
    OverlayHost::new(base).overlays(overlays).build()
}
