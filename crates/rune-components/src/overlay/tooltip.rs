//! Hover / focus tooltip built on the runtime's help overlay.

use rune::{El, Side, icon, row};
use rune_tokens::Theme;

/// Text tooltip shown after the pointer rests on a trigger (or focus, where supported by the
/// runtime's help overlay).
///
/// ```ignore
/// Tooltip::new("Copy link").shortcut("cmd+c").trigger(copy_button).build(&theme)
/// ```
pub struct Tooltip {
    text: String,
    trigger: Option<El>,
    side: Option<Side>,
    delay: Option<f64>,
    shortcut: Option<String>,
    open: Option<bool>,
}

impl Tooltip {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), trigger: None, side: None, delay: None, shortcut: None, open: None }
    }

    /// Element that owns the tooltip. Unset, a 16 pt info icon becomes the trigger.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Side of the trigger the tooltip prefers (`Side::Top`, `Bottom`, `Left`, `Right`).
    pub fn side(mut self, side: Side) -> Self {
        self.side = Some(side);
        self
    }

    /// Hover delay in seconds before the tooltip shows.
    pub fn delay(mut self, secs: f64) -> Self {
        self.delay = Some(secs);
        self
    }

    /// Keycaps drawn after the tooltip text, e.g. `"cmd+c"` or `"Ctrl+Shift+R"`.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Forces the tooltip open (e.g. briefly after a copy press) while `true`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let trigger = self.trigger.unwrap_or_else(|| {
            row()
                .key("tooltip-icon")
                .role("img")
                .label(self.text.clone())
                .size(16.0, 16.0)
                .center()
                .child(icon(&rune_icons::INFO, 14.0).color(t.colors.text_subtle))
        });
        let mut el = trigger.help(self.text);
        if let Some(side) = self.side {
            el = el.help_side(side);
        }
        if let Some(delay) = self.delay {
            el = el.help_delay(delay);
        }
        if let Some(shortcut) = &self.shortcut {
            el = el.help_keys(shortcut.split('+').map(str::trim));
        }
        if let Some(open) = self.open {
            el = el.help_open(open);
        }
        el
    }
}
