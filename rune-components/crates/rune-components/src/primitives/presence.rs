//! Keeps an element's enter/exit transition when it is shown or hidden.

use rune::{El, Transition, el};

/// Renders `child` while `visible`, letting Rune run its enter/exit transition when the child
/// mounts and unmounts after the first frame.
pub struct Presence {
    visible: bool,
    transition: Option<Transition>,
    child: Option<El>,
}

impl Presence {
    pub fn new(visible: bool) -> Self {
        Self { visible, transition: None, child: None }
    }

    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    /// Explicit enter/exit transition (`Transition::opacity()`, `.scale(0.96)`, …). Defaults to
    /// the runtime's standard fade.
    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = Some(transition);
        self
    }

    pub fn build(self) -> El {
        match (self.visible, self.child) {
            (true, Some(child)) => match self.transition {
                Some(transition) => child.transition(transition),
                None => child,
            },
            _ => el().key("presence-empty").hidden(true),
        }
    }
}
