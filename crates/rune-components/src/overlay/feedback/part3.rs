
use super::*;

/// Corner notification card: like a toast but with a title, body copy and persistent styling.
pub struct Notification {
    pub(super) key: Option<String>,
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) tone: Tone,
    pub(super) icon: Option<&'static Icon>,
    pub(super) action: Option<(String, bool, Rc<dyn Fn(&mut Acts)>)>,
    pub(super) close: Option<Rc<dyn Fn(&mut Acts)>>,
    pub(super) closable: bool,
    pub(super) width: f32,
    pub(super) progress: Option<f32>,
}

impl Notification {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            key: None,
            title: title.into(),
            description: None,
            tone: Tone::Neutral,
            icon: None,
            action: None,
            closable: true,
            width: 340.0,
            progress: None,
            close: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn action<S: 'static>(mut self, label: impl Into<String>, primary: bool, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.action = Some((
            label.into(),
            primary,
            Rc::new(move |acts: &mut Acts| {
                let f = f.clone();
                acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, tx));
            }),
        ));
        self
    }

    /// Shows the close button with a handler.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.closable = true;
        self.close = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Drains a bottom timer track to `fraction` (0..=1).
    pub fn progress(mut self, fraction: f32) -> Self {
        self.progress = Some(if fraction.is_finite() { fraction.clamp(0.0, 1.0) } else { 0.0 });
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let tc = t.tone(self.tone);
        let default_icon: Option<&'static Icon> = match self.tone {
            Tone::Success => Some(&rune_icons::CHECK_CIRCLE),
            Tone::Warning => Some(&rune_icons::ALERT_TRIANGLE),
            Tone::Danger => Some(&rune_icons::ALERT_CIRCLE),
            Tone::Info | Tone::Accent => Some(&rune_icons::INFO),
            Tone::Neutral => None,
        };
        let icon = self.icon.or(default_icon);
        let mut content = row().key("content").w_full().gap(10.0).items_start().padding(12.0);
        if let Some(icon) = icon {
            content = content.child(
                el()
                    .size(26.0, 26.0)
                    .center()
                    .radius(Radius::FULL)
                    .fill(if self.tone == Tone::Neutral { c.surface_sunken } else { tc.bg })
                    .a11y_hidden()
                    .child(glyph(icon, 14.0, if self.tone == Tone::Neutral { c.text_muted } else { tc.fg })),
            );
        }
        let mut body = col().key("body").grow(1.0).min_w(0.0).gap(2.0);
        body = body.child(text(self.title.clone()).font(t.typography.ui_strong).color(c.text).wrap());
        if let Some(description) = &self.description {
            body = body.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
        }
        if let Some((label, primary, factory)) = &self.action {
            let mut acts = Acts::new();
            factory(&mut acts);
            body = body.child(
                row().pt(6.0).child(
                    Button::new(label.clone())
                        .variant(if *primary { ButtonVariant::Soft } else { ButtonVariant::Ghost })
                        .size(ControlSize::Small)
                        .with_acts(acts)
                        .build(t),
                ),
            );
        }
        content = content.child(body);
        if self.closable {
            let mut acts = Acts::new();
            if let Some(close) = &self.close {
                close(&mut acts);
            }
            content = content.child(
                IconButton::new(&rune_icons::X)
                    .label(t.labels.close.clone())
                    .variant(IconButtonVariant::Ghost)
                    .size(ControlSize::Small)
                    .with_acts(acts)
                    .build(t)
                    .key("close"),
            );
        }
        let mut card = col()
            .key("notification")
            .role("status")
            .w(self.width)
            .radius(t.radius.lg)
            .fill(c.overlay)
            .border(1.0, c.border)
            .clip_rounded(t.radius.lg)
            .live_region(rune::LiveRegion::Polite)
            .child(content);
        card = t.elevate(card, ElevationLevel::Floating);
        if let Some(fraction) = self.progress {
            card = card.child(
                row()
                    .key("progress")
                    .w_full()
                    .h(3.0)
                    .fill(c.surface_sunken)
                    .a11y_hidden()
                    .child(el().h(3.0).w_frac(fraction).fill(match self.tone {
                        Tone::Neutral => c.accent,
                        _ => tc.solid,
                    })),
            );
        }
        let key = self.key.unwrap_or_else(|| format!("notification-{}", key_slug(&self.title)));
        card.key(key).transition(Transition::offset(12.0, 0.0))
    }
}

/// Corner stack of [`Notification`]s (top-right by default).
pub struct NotificationRegion {
    pub(super) key: Option<String>,
    pub(super) label: Option<String>,
    pub(super) notifications: Vec<El>,
    pub(super) pin: (Option<f32>, Option<f32>, Option<f32>, Option<f32>),
}

impl NotificationRegion {
    pub fn new() -> Self {
        Self { key: None, label: None, notifications: Vec::new(), pin: (None, Some(24.0), Some(24.0), None) }
    }

    /// Accessible name of the notification landmark (defaults to `theme.labels.notifications`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn pin(mut self, left: Option<f32>, top: Option<f32>, right: Option<f32>, bottom: Option<f32>) -> Self {
        self.pin = (left, top, right, bottom);
        self
    }

    pub fn notification(mut self, notification: El) -> Self {
        self.notifications.push(notification);
        self
    }

    pub fn notifications(mut self, notifications: impl IntoIterator<Item = El>) -> Self {
        self.notifications.extend(notifications);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Builds the region using the default labels.
    pub fn build(self) -> El {
        self.build_with(&Theme::default())
    }

    /// Builds the region reading its accessible name from `t.labels`.
    pub fn build_with(self, t: &Theme) -> El {
        let (l, top, r, b) = self.pin;
        let label = self.label.unwrap_or_else(|| t.labels.notifications.clone());
        col()
            .key(self.key.unwrap_or_else(|| "notification-region".to_owned()))
            .role("region")
            .label(label)
            .gap(8.0)
            .pin(l, top, r, b)
            .children(self.notifications)
    }
}

impl Default for NotificationRegion {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================================
// Tour
// ============================================================================================
