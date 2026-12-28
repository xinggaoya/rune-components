//! Focus containment and restoration for modal surfaces.

use rune::{El, el};

/// Wraps a subtree with optional focus trapping and focus restoration.
pub struct FocusScope {
    child: Option<El>,
    trap: bool,
    restore_to: Option<String>,
}

impl FocusScope {
    pub fn new(child: El) -> Self {
        Self { child: Some(child), trap: false, restore_to: None }
    }

    /// Keeps focus inside this subtree and makes the rest of the window inert while mounted
    /// (`El::modal_trap`).
    pub fn trap(mut self, trap: bool) -> Self {
        self.trap = trap;
        self
    }

    /// Key of the trigger that receives focus again when this scope unmounts
    /// (`El::focus_return`).
    pub fn restore_to(mut self, trigger_key: impl Into<String>) -> Self {
        self.restore_to = Some(trigger_key.into());
        self
    }

    pub fn build(self) -> El {
        let mut el = self.child.unwrap_or_else(el);
        if self.trap {
            el = el.modal_trap();
        }
        if let Some(key) = self.restore_to {
            el = el.focus_return(key);
        }
        el
    }
}
