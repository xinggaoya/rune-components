//! Empty-state placeholder: icon, title, description and an optional action.

use rune::{Align, El, Icon, col, el, text};
use rune_tokens::Theme;

use crate::style::glyph;

/// Empty state shown when a list, table or search has nothing to display.
pub struct Empty {
    icon: Option<&'static Icon>,
    title: Option<String>,
    description: Option<String>,
    action: Option<El>,
    compact: bool,
    key: Option<String>,
}

impl Empty {
    pub fn new() -> Self {
        Self { icon: None, title: None, description: None, action: None, compact: false, key: None }
    }

    /// Leading icon inside a tinted circle; defaults to an inbox.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Title; defaults to `theme.labels.empty_title`.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Supporting line; defaults to `theme.labels.empty_description`.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Primary action button below the copy.
    pub fn action(mut self, action: El) -> Self {
        self.action = Some(action);
        self
    }

    /// Tighter vertical padding for small containers.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let icon = self.icon.unwrap_or(&rune_icons::INBOX);
        let title = self.title.unwrap_or_else(|| t.labels.empty_title.clone());
        let description = self.description.unwrap_or_else(|| t.labels.empty_description.clone());
        let pad = if self.compact { 20.0 } else { 36.0 };

        let mut body = col().key("empty").w_full().items_center().gap(4.0).py(pad).px(16.0);
        body = body
            .child(
                el()
                    .size(44.0, 44.0)
                    .center()
                    .radius(22.0)
                    .fill(c.surface_sunken)
                    .a11y_hidden()
                    .child(glyph(icon, 20.0, c.text_subtle)),
            )
            .child(text(title).font(t.typography.body_strong).color(c.text).align(Align::Center).wrap())
            .child(
                text(description)
                    .font(t.typography.small)
                    .color(c.text_muted)
                    .align(Align::Center)
                    .wrap()
                    .max_w(340.0),
            );
        if let Some(action) = self.action {
            body = body.child(el().pt(8.0).child(action));
        }
        if let Some(key) = self.key {
            body = body.key(key);
        }
        body
    }
}

impl Default for Empty {
    fn default() -> Self {
        Self::new()
    }
}
