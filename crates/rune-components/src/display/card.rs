//! Surface card with optional header, accent bar and footer.

use rune::{Color, El, Icon, col, row, text};
use rune_tokens::{ElevationLevel, Theme};

use crate::style::glyph;

/// Card container: title, description, header actions, body and footer on a bordered surface.
pub struct Card {
    title: Option<String>,
    description: Option<String>,
    icon: Option<&'static Icon>,
    accent: Option<Color>,
    actions: Vec<El>,
    children: Vec<El>,
    footer: Option<El>,
    padded: bool,
    elevated: bool,
    key: Option<String>,
}

impl Card {
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            icon: None,
            accent: None,
            actions: Vec::new(),
            children: Vec::new(),
            footer: None,
            padded: true,
            elevated: false,
            key: None,
        }
    }

    /// Header title; implies a header row.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Secondary line under the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Leading header icon, drawn inside a tinted tile.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 3 pt accent bar along the top edge, tinting the header icon.
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    /// Header trailing element (button, badge, menu…).
    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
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

    /// Footer element drawn under a hairline divider.
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Body padding (default `true`).
    pub fn padded(mut self, padded: bool) -> Self {
        self.padded = padded;
        self
    }

    /// Adds the floating elevation shadow.
    pub fn elevated(mut self, elevated: bool) -> Self {
        self.elevated = elevated;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let has_header = self.title.is_some() || self.description.is_some() || self.icon.is_some() || !self.actions.is_empty();
        let pad: f32 = if self.padded { 16.0 } else { 0.0 };

        let mut card = col().key("card").w_full().fill(c.surface).border(1.0, c.border_subtle).radius(t.radius.xl).clip_rounded(t.radius.xl);
        if self.elevated {
            card = t.elevate(card, ElevationLevel::Raised);
        }
        if let Some(accent) = self.accent {
            card = card.child(rune::el().key("accent").w_full().h(3.0).fill(accent));
        }
        if has_header {
            let mut header = row().key("header").w_full().px(pad.max(12.0)).pt(pad.max(12.0)).gap(10.0).items_center();
            if let Some(icon) = self.icon {
                let tint = self.accent.unwrap_or(c.accent);
                header = header.child(
                    rune::el()
                        .size(32.0, 32.0)
                        .center()
                        .radius(t.radius.md)
                        .fill(tint.alpha(0.14))
                        .a11y_hidden()
                        .child(glyph(icon, 16.0, tint)),
                );
            }
            if self.title.is_some() || self.description.is_some() {
                let mut titles = col().grow(1.0).min_w(0.0).gap(1.0);
                if let Some(title) = self.title {
                    titles = titles.child(text(title).font(t.typography.subheading).color(c.text).truncate());
                }
                if let Some(description) = self.description {
                    titles = titles.child(text(description).font(t.typography.small).color(c.text_muted).wrap());
                }
                header = header.child(titles);
            } else {
                header = header.child(rune::el().grow(1.0));
            }
            if !self.actions.is_empty() {
                header = header.child(row().key("actions").gap(6.0).items_center().children(self.actions));
            }
            card = card.child(header);
        }

        if !self.children.is_empty() {
            let top = if has_header { 12.0 } else { pad };
            let bottom = if self.footer.is_some() { 12.0 } else { pad };
            let mut body = col().key("body").w_full().px(pad).pt(top).pb(bottom).gap(10.0);
            body = body.children(self.children);
            card = card.child(body);
        }

        if let Some(footer) = self.footer {
            card = card
                .child(rune::el().key("footer-rule").w_full().h(1.0).fill(c.border_subtle))
                .child(rune::col().key("footer").w_full().px(pad.max(12.0)).py(10.0).child(footer));
        }
        if let Some(key) = self.key {
            card = card.key(key);
        }
        card
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}
