//! Transient toast notifications and their corner region.

use std::rc::Rc;

use rune::{BoolHandler, El, Icon, StateAccess, Transition, Tx, col, el, row, text};
use rune_headless::Acts;
use rune_tokens::{ControlSize, ElevationLevel, Radius, Theme, Tone};

use crate::button::{Button, ButtonVariant, IconButton, IconButtonVariant};
use crate::style::{glyph, key_slug};

enum ToastIcon {
    Default,
    Hidden,
    Custom(&'static Icon),
}

/// Transient feedback message with optional icon, action and close button.
///
/// ```ignore
/// Toast::new("Task deleted")
///     .description("Ship the release notes")
///     .tone(Tone::Danger)
///     .action("Undo", false, |s: &mut App, _: &mut Tx| s.undo())
///     .on_close(|s: &mut App| s.notice = None)
///     .build(&theme)
/// ```
pub struct Toast {
    key: Option<String>,
    title: String,
    description: Option<String>,
    tone: Tone,
    icon: ToastIcon,
    action: Option<(String, bool, Rc<dyn Fn(&mut Acts)>)>,
    close: Option<Rc<dyn Fn(&mut Acts)>>,
    on_hover: Option<Rc<dyn Fn(bool) -> rune::TxHandler>>,
    closable: bool,
    width: f32,
    progress: Option<f32>,
}

impl Toast {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            key: None,
            title: title.into(),
            description: None,
            tone: Tone::Neutral,
            icon: ToastIcon::Default,
            action: None,
            close: None,
            on_hover: None,
            closable: false,
            width: 360.0,
            progress: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Semantic colour of the icon tile.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Overrides the icon; `None` hides it.
    pub fn icon(mut self, icon: Option<&'static Icon>) -> Self {
        self.icon = match icon {
            Some(icon) => ToastIcon::Custom(icon),
            None => ToastIcon::Hidden,
        };
        self
    }

    /// Adds an inline action button.
    pub fn action<S: 'static>(
        mut self,
        label: impl Into<String>,
        primary: bool,
        f: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> Self {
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

    /// Shows the close button without a handler.
    pub fn closable(mut self) -> Self {
        self.closable = true;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Fills the bottom timer track to `fraction` (0..=1); pass the remaining share of a
    /// `Timeout` so the bar drains as the toast counts down.
    pub fn progress(mut self, fraction: f32) -> Self {
        self.progress = Some(if fraction.is_finite() { fraction.clamp(0.0, 1.0) } else { 0.0 });
        self
    }

    /// Called with the hover state of the toast (use it to pause a `Timeout` while hovered).
    pub fn on_hover_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_hover = Some(Rc::new(move |hovered: bool| {
            let f = f.clone();
            rune::TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, hovered, tx))
        }));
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
        let icon = match self.icon {
            ToastIcon::Default => default_icon,
            ToastIcon::Hidden => None,
            ToastIcon::Custom(icon) => Some(icon),
        };
        let tint = match self.tone {
            Tone::Neutral => t.colors.text_muted,
            _ => tc.fg,
        };

        let mut body = col().key("body").grow(1.0).min_w(0.0).gap(2.0);
        body = body.child(text(self.title.clone()).font(t.typography.ui_strong).color(c.text).wrap());
        if let Some(description) = &self.description {
            body = body.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
        }

        let mut toast = row()
            .key("toast-body")
            .w_full()
            .gap(10.0)
            .items_start()
            .padding(12.0);

        if let Some(icon) = icon {
            let tile_fill = match self.tone {
                Tone::Neutral => c.surface_sunken,
                _ => tc.bg,
            };
            toast = toast.child(
                el()
                    .size(26.0, 26.0)
                    .center()
                    .radius(Radius::FULL)
                    .fill(tile_fill)
                    .a11y_hidden()
                    .child(glyph(icon, 14.0, tint)),
            );
        }
        toast = toast.child(body);

        if let Some((label, primary, acts_factory)) = self.action {
            let mut acts = Acts::new();
            acts_factory(&mut acts);
            let variant = if primary { ButtonVariant::Soft } else { ButtonVariant::Ghost };
            toast = toast.child(
                Button::new(label)
                    .variant(variant)
                    .size(ControlSize::Small)
                    .with_acts(acts)
                    .build(t)
                    .key("action"),
            );
        }
        if self.closable {
            let mut acts = Acts::new();
            if let Some(close) = &self.close {
                close(&mut acts);
            }
            toast = toast.child(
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
            .key("toast")
            .role("status")
            .w(self.width)
            .radius(t.radius.lg)
            .fill(c.overlay)
            .border(1.0, c.border)
            .clip_rounded(t.radius.lg)
            .live_region(rune::LiveRegion::Polite)
            .child(toast);
        card = t.elevate(card, ElevationLevel::Floating);
        if let Some(fraction) = self.progress {
            card = card.child(
                row()
                    .key("progress")
                    .w_full()
                    .h(3.0)
                    .fill(c.surface_sunken)
                    .a11y_hidden()
                    .child(el().h(3.0).w_frac(fraction).fill(c.accent)),
            );
        }
        if let Some(factory) = &self.on_hover {
            let factory = factory.clone();
            let handler = BoolHandler::from_erased(move |state: StateAccess<'_>, hovered: bool, tx: &mut Tx| {
                factory(hovered).call(state, tx);
            });
            card = card.on_hover_change_handler(handler);
        }
        let key = self.key.unwrap_or_else(|| format!("toast-{}", key_slug(&self.title)));
        card.key(key).transition(Transition::offset(0.0, 12.0))
    }
}

/// Corner stack of toasts pinned to the window.
///
/// ```ignore
/// if let Some(notice) = &s.notice {
///     layer.push(ToastRegion::new().toast(notice.build(&theme)).build());
/// }
/// ```
pub struct ToastRegion {
    key: Option<String>,
    toasts: Vec<El>,
    left: Option<f32>,
    top: Option<f32>,
    right: Option<f32>,
    bottom: Option<f32>,
}

impl ToastRegion {
    /// Bottom-right corner, 24 pt from the window edges.
    pub fn new() -> Self {
        Self { key: None, toasts: Vec::new(), left: None, top: None, right: Some(24.0), bottom: Some(24.0) }
    }

    /// Pins the region to explicit window edges (points); `None` leaves an edge free.
    pub fn pin(mut self, left: Option<f32>, top: Option<f32>, right: Option<f32>, bottom: Option<f32>) -> Self {
        self.left = left;
        self.top = top;
        self.right = right;
        self.bottom = bottom;
        self
    }

    pub fn toast(mut self, toast: El) -> Self {
        self.toasts.push(toast);
        self
    }

    pub fn toasts(mut self, toasts: impl IntoIterator<Item = El>) -> Self {
        self.toasts.extend(toasts);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self) -> El {
        let mut region = col().key(self.key.unwrap_or_else(|| "toast-region".to_owned())).gap(8.0);
        region = region.pin(self.left, self.top, self.right, self.bottom).children(self.toasts);
        region
    }
}

impl Default for ToastRegion {
    fn default() -> Self {
        Self::new()
    }
}

/// Countdown helper for transient UI such as toasts: start it when the toast shows, pause and
/// resume it from hover handlers, render its remaining share as [`Toast::progress`], and drive
/// it from `AppSpec::poll`:
///
/// ```ignore
/// fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
///     if s.timeout.poll(now, tx) {
///         s.notice = None;
///         return true;
///     }
///     false
/// }
/// ```
#[derive(Clone, Debug, Default)]
pub struct Timeout {
    due: Option<f64>,
    duration: f64,
    paused_left: Option<f64>,
}

impl Timeout {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts (or restarts) a countdown of `duration` from clock time `now`.
    pub fn start(&mut self, now: f64, duration: std::time::Duration) {
        self.duration = duration.as_secs_f64().max(0.0);
        self.due = Some(now + self.duration);
        self.paused_left = None;
    }

    /// Stops the countdown and resets it.
    pub fn cancel(&mut self) {
        self.due = None;
        self.paused_left = None;
        self.duration = 0.0;
    }

    /// Whether a countdown is running or paused.
    pub fn is_running(&self) -> bool {
        self.due.is_some() || self.paused_left.is_some()
    }

    /// Freezes the countdown, remembering the time left.
    pub fn pause(&mut self, now: f64) {
        if let Some(due) = self.due.take() {
            self.paused_left = Some((due - now).max(0.0));
        }
    }

    /// Resumes a paused countdown from the remaining time.
    pub fn resume(&mut self, now: f64) {
        if let Some(left) = self.paused_left.take() {
            self.due = Some(now + left);
        }
    }

    /// Deadline on the `Tx::clock` timeline, when armed.
    pub fn due(&self) -> Option<f64> {
        self.due
    }

    /// Seconds left until the deadline (`0` when elapsed, paused or idle).
    pub fn remaining(&self, now: f64) -> f32 {
        let secs = match (self.due, self.paused_left) {
            (Some(due), _) => (due - now).max(0.0),
            (None, Some(left)) => left,
            _ => 0.0,
        };
        secs as f32
    }

    /// Share of the countdown still left, `0.0..=1.0`.
    pub fn remaining_fraction(&self, now: f64) -> f32 {
        if self.duration <= 0.0 {
            return 0.0;
        }
        (self.remaining(now) / self.duration as f32).clamp(0.0, 1.0)
    }

    /// Share of the countdown elapsed, `0.0..=1.0`.
    pub fn elapsed(&self, now: f64) -> f32 {
        1.0 - self.remaining_fraction(now)
    }

    /// Call from `AppSpec::poll`: arms the wake timer while counting down and returns `true`
    /// once the deadline has passed (resetting the countdown).
    pub fn poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        match self.due {
            Some(due) if now >= due => {
                self.cancel();
                true
            }
            Some(due) => {
                tx.wake_at(due);
                false
            }
            None => false,
        }
    }
}
