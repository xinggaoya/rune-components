//! Real-time countdown state and display.

use std::time::Duration;

use rune::{El, TextStyle, Tx, text};
use rune_tokens::{Theme, Tone};

use crate::overlay::Timeout;

/// Countdown clock for [`Countdown`] views. Drive it from `AppSpec::poll`:
///
/// ```ignore
/// fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
///     s.countdown.poll(now, tx)
/// }
/// ```
///
/// `poll` wakes at the next displayed-second boundary and returns `true` when the visible value
/// changes or the countdown finishes, so the runtime knows to rebuild the view.
#[derive(Clone, Debug, Default)]
pub struct CountdownState {
    timeout: Timeout,
    shown: Option<i64>,
}

impl CountdownState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts (or restarts) the countdown from `now` for `duration`.
    pub fn start(&mut self, now: f64, duration: Duration) {
        self.timeout.start(now, duration);
        self.shown = None;
    }

    pub fn pause(&mut self, now: f64) {
        self.timeout.pause(now);
    }

    pub fn resume(&mut self, now: f64) {
        self.timeout.resume(now);
    }

    pub fn stop(&mut self) {
        self.timeout.cancel();
        self.shown = None;
    }

    pub fn is_running(&self) -> bool {
        self.timeout.is_running()
    }

    /// Seconds left at clock time `now`.
    pub fn remaining(&self, now: f64) -> f32 {
        self.timeout.remaining(now)
    }

    /// Call from `AppSpec::poll`: arms the per-second wake timer and reports whether the
    /// displayed value changed (or the countdown just finished).
    pub fn poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        if self.timeout.due().is_none() {
            return false;
        }
        let remaining = self.timeout.remaining(now) as f64;
        if self.timeout.poll(now, tx) {
            self.shown = Some(0);
            return true;
        }
        let shown = remaining.ceil().max(1.0) as i64;
        let changed = self.shown != Some(shown);
        self.shown = Some(shown);
        let to_next = (remaining - (shown as f64 - 1.0)).clamp(0.001, 1.0);
        tx.wake_at(now + to_next);
        changed
    }
}

/// Live countdown display (`HH:MM:SS`, or `Dd HH:MM:SS` with days) bound to a [`CountdownState`].
///
/// ```ignore
/// Countdown::new("launch", &s.countdown, s.now).build(&theme)
/// ```
pub struct Countdown {
    key: String,
    remaining: f32,
    font: Option<TextStyle>,
    tone: Option<Tone>,
    show_days: bool,
    prefix: Option<String>,
    suffix: Option<String>,
}

/// Formats `remaining` seconds (rounded up) as `HH:MM:SS` or `Dd HH:MM:SS`.
pub(crate) fn format_remaining(remaining: f32, show_days: bool) -> String {
    let total = if remaining.is_finite() { remaining.max(0.0).ceil() as u64 } else { 0 };
    let days = total / 86_400;
    let hours = (total % 86_400) / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if days > 0 && show_days {
        format!("{days}d {hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{:02}:{minutes:02}:{seconds:02}", days * 24 + hours)
    }
}

impl Countdown {
    /// Captures the remaining seconds from `state` at clock time `now`.
    pub fn new(key: impl Into<String>, state: &CountdownState, now: f64) -> Self {
        Self {
            key: key.into(),
            remaining: state.remaining(now),
            font: None,
            tone: None,
            show_days: true,
            prefix: None,
            suffix: None,
        }
    }

    pub fn font(mut self, font: TextStyle) -> Self {
        self.font = Some(font);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// Whether durations of a day or more render as `Dd HH:MM:SS` (default `true`).
    pub fn show_days(mut self, show_days: bool) -> Self {
        self.show_days = show_days;
        self
    }

    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let ink = match self.tone {
            None | Some(Tone::Neutral) => t.colors.text,
            Some(tone) => t.tone(tone).fg,
        };
        let font = self.font.unwrap_or(t.typography.title).features("'tnum' 1");
        let mut label = String::new();
        if let Some(prefix) = &self.prefix {
            label.push_str(prefix);
        }
        label.push_str(&format_remaining(self.remaining, self.show_days));
        if let Some(suffix) = &self.suffix {
            label.push_str(suffix);
        }
        text(label).font(font).color(ink).key(self.key).role("timer")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_counts_down_and_formats_labels() {
        let mut state = CountdownState::new();
        state.start(100.0, Duration::from_secs(90));
        assert!((state.remaining(100.0) - 90.0).abs() < 0.01);
        assert!((state.remaining(130.0) - 60.0).abs() < 0.01);
        state.pause(130.0);
        assert!((state.remaining(200.0) - 60.0).abs() < 0.01);
        state.resume(200.0);
        assert!((state.remaining(230.0) - 30.0).abs() < 0.01);
        assert_eq!(format_remaining(90.0, true), "00:01:30");
        assert_eq!(format_remaining(90_061.2, true), "1d 01:01:02");
        assert_eq!(format_remaining(90_061.2, false), "25:01:02");
    }
}
