
use super::*;

/// Horizontal toolbar strip above page content.
pub struct Toolbar {
    pub(super) key: Option<String>,
    pub(super) children: Vec<El>,
    pub(super) label: Option<String>,
}

impl Toolbar {
    pub fn new() -> Self {
        Self { key: None, children: Vec::new(), label: None }
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Accessible name of the toolbar.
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
        let mut bar = row()
            .key(self.key.unwrap_or_else(|| "toolbar".to_owned()))
            .role("toolbar")
            .w_full()
            .h(48.0)
            .px(16.0)
            .gap(8.0)
            .items_center()
            .fill(c.canvas)
            .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
        if let Some(label) = self.label {
            bar = bar.label(label);
        }
        bar.children(self.children)
    }
}

impl Default for Toolbar {
    fn default() -> Self {
        Self::new()
    }
}

/// Page header: title, description and trailing actions, followed by the page body.
pub struct Page {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) actions: Option<El>,
    pub(super) children: Vec<El>,
    pub(super) max_width: Option<f32>,
}

impl Page {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), description: None, actions: None, children: Vec::new(), max_width: Some(1080.0) }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn actions(mut self, actions: El) -> Self {
        self.actions = Some(actions);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Content max width in points (`None` fills the width; default 1080).
    pub fn max_width(mut self, max_width: Option<f32>) -> Self {
        self.max_width = max_width;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut header = row().key("page-header").w_full().gap(12.0).items_start();
        let mut titles = col().gap(4.0).grow(1.0).min_w(0.0);
        titles = titles.child(text(self.title.clone()).font(t.typography.display).color(c.text));
        if let Some(description) = &self.description {
            titles = titles.child(text(description.clone()).font(t.typography.body).color(c.text_muted).wrap());
        }
        header = header.child(titles);
        if let Some(actions) = self.actions {
            header = header.child(row().key("page-actions").gap(8.0).items_center().child(actions));
        }
        let mut body = col().key("page").w_full().gap(20.0).child(header).children(self.children);
        if let Some(max_width) = self.max_width {
            body = body.max_w(max_width);
        }
        body
    }
}

// ============================================================================================
// SplitView
// ============================================================================================
