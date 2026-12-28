//! Centres a single child on both axes.

use rune::{El, el};

/// Centres its child horizontally and vertically, filling the available width.
pub struct Center {
    child: Option<El>,
    min_height: Option<f32>,
}

impl Center {
    pub fn new() -> Self {
        Self { child: None, min_height: None }
    }

    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    /// Minimum height in points.
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = Some(height);
        self
    }

    pub fn build(self) -> El {
        let mut root = el().w_full().center();
        if let Some(h) = self.min_height {
            root = root.min_h(h);
        }
        match self.child {
            Some(c) => root.child(c),
            None => root,
        }
    }
}

impl Default for Center {
    fn default() -> Self {
        Self::new()
    }
}
