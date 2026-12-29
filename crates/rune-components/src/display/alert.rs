//! Inline status banners (Alert) and subtle callouts (Callout).

use rune::{El, Icon, Transition, Tx, col, el, row, text};
use rune_headless::Acts;
use rune_tokens::{Theme, Tone};

use crate::button::{IconButton, IconButtonVariant};
use crate::style::glyph;

/// Presentation of an [`Alert`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertAppearance {
    /// Tinted banner with border and status icon.
    #[default]
    Banner,
    /// Surface-tinted callout with a coloured rule on the leading edge.
    Callout,
}

/// Semantic status banner.
///
/// ```ignore
/// Alert::new("Storage almost full")
///     .tone(Tone::Warning)
///     .description("Free up space to keep syncing.")
///     .closable()
///     .on_close(|s: &mut App| s.banner = false)
///     .build(&theme)
/// ```
pub struct Alert {
    title: Option<String>,
    description: Option<String>,
    tone: Tone,
    appearance: AlertAppearance,
    icon: Option<Option<&'static Icon>>,
    closable: bool,
    close_label: Option<String>,
    actions: Vec<El>,
    children: Vec<El>,
    key: Option<String>,
    close_acts: Acts,
}

impl Alert {
    /// Creates an info banner with `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: Some(title.into()),
            description: None,
            tone: Tone::Info,
            appearance: AlertAppearance::Banner,
            icon: None,
            closable: false,
            close_label: None,
            actions: Vec::new(),
            children: Vec::new(),
            key: None,
            close_acts: Acts::new(),
        }
    }

    /// Creates a banner without a title; use [`Alert::description`] and [`Alert::child`] for content.
    pub fn plain() -> Self {
        let mut alert = Self::new("");
        alert.title = None;
        alert
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn appearance(mut self, appearance: AlertAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Overrides the leading icon; `None` hides it.
    pub fn icon(mut self, icon: Option<&'static Icon>) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows a trailing close button.
    pub fn closable(mut self) -> Self {
        self.closable = true;
        self
    }

    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// Pressing the close button also enables it.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.closable = true;
        self.close_acts.press(f);
        self
    }

    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.closable = true;
        self.close_acts.press_tx(f);
        self
    }

    /// Trailing action button(s) shown beside the text.
    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let tc = t.tone(self.tone);
        let default_icon: &'static Icon = match self.tone {
            Tone::Success => &rune_icons::CHECK_CIRCLE,
            Tone::Warning => &rune_icons::ALERT_TRIANGLE,
            Tone::Danger => &rune_icons::ALERT_CIRCLE,
            _ => &rune_icons::INFO,
        };
        let icon: Option<&'static Icon> = match self.icon {
            Some(override_icon) => override_icon,
            None => Some(default_icon),
        };
        let (fill, border, rule) = match self.appearance {
            AlertAppearance::Banner => (tc.bg, Some(tc.border), None),
            AlertAppearance::Callout => (t.colors.surface, Some(t.colors.border_subtle), Some(tc.solid)),
        };

        let urgent = matches!(self.tone, Tone::Danger | Tone::Warning);
        let mut root = row()
            .key("alert")
            .w_full()
            .items_start()
            .gap(10.0)
            .padding(12.0)
            .radius(t.radius.lg)
            .fill(fill)
            .clip_rounded(t.radius.lg)
            .role(if urgent { "alert" } else { "status" })
            .live_region(if urgent { rune::LiveRegion::Assertive } else { rune::LiveRegion::Polite })
            .transition(Transition::offset(0.0, -8.0));
        if let Some(border) = border {
            root = root.border(1.0, border);
        }
        if let Some(rule) = rule {
            root = root.pl(0.0).child(el().key("rule").w(3.0).self_stretch().min_h(24.0).radius(1.5).fill(rule).a11y_hidden());
        }
        if let Some(icon) = icon {
            root = root.child(el().pt(1.0).a11y_hidden().child(glyph(icon, 16.0, tc.fg)));
        }

        let mut body = col().grow(1.0).min_w(0.0).gap(3.0);
        if let Some(title) = self.title.filter(|s| !s.is_empty()) {
            body = body.child(text(title).font(t.typography.ui_strong).color(tc.fg).wrap());
        }
        if let Some(description) = self.description {
            body = body.child(text(description).font(t.typography.small).color(t.colors.text_muted).wrap());
        }
        for child in self.children {
            body = body.child(child);
        }
        if !self.actions.is_empty() {
            body = body.child(row().key("actions").gap(6.0).items_center().pt(4.0).children(self.actions));
        }
        root = root.child(body);

        if self.closable {
            let label = self.close_label.unwrap_or_else(|| t.labels.close.clone());
            let close = IconButton::new(&rune_icons::X)
                .label(label)
                .variant(IconButtonVariant::Ghost)
                .size(rune_tokens::ControlSize::Small)
                .key("close")
                .with_acts(self.close_acts)
                .build(t);
            root = root.child(close);
        }
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root
    }
}

/// Subtle callout panel with a coloured leading rule.
pub struct Callout {
    alert: Alert,
}

impl Callout {
    pub fn new(title: impl Into<String>) -> Self {
        Self { alert: Alert::new(title).appearance(AlertAppearance::Callout) }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.alert = self.alert.tone(tone);
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.alert = self.alert.description(description);
        self
    }

    pub fn icon(mut self, icon: Option<&'static Icon>) -> Self {
        self.alert = self.alert.icon(icon);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.alert = self.alert.child(child);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.alert = self.alert.key(key);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        self.alert.build(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    struct Banner {
        show: bool,
    }

    fn view(s: &Banner, _: &mut Cx<Banner>) -> El {
        let t = Theme::dark();
        col().key("root").size(420.0, 160.0).padding(16.0).gap(8.0).child(if s.show {
            Alert::new("Storage almost full").description("Free up space.").closable().key("banner").build(&t)
        } else {
            el().key("banner-slot").size(0.0, 0.0)
        })
    }

    #[test]
    fn alert_transitions_out_when_removed() {
        let mut rt = Runtime::new(Banner { show: true }, view, (420.0, 160.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        assert!(rt.presented("banner").is_some(), "alert starts shown");
        rt.update(|s, _| s.show = false);
        rt.frame(1.0 / 60.0);
        let exiting = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("banner"));
        assert!(
            exiting.as_ref().is_some_and(|e| e.exiting || e.opacity < 0.99),
            "removing the keyed alert starts its exit transition: {exiting:?}"
        );
        for _ in 0..60 {
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.presented("banner").is_none(), "the alert unmounts after the transition");
    }
}
