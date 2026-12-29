//! Copy-to-clipboard button with a brief check-mark confirmation.

use rune::{El, Tx, TxHandler, row};
use rune_tokens::{ControlSize, Theme};

use crate::style::{copy_button, glyph};

/// Icon button that copies `text` to the clipboard. On press the copy glyph cross-fades to a
/// check mark for a moment, then returns; pair with [`CopyButton::on_copy`] to raise a toast or
/// update state.
///
/// ```ignore
/// CopyButton::new(s.token.clone())
///     .size(ControlSize::Small)
///     .on_copy(|s: &mut App, _: &mut Tx| s.last_action = "Copied".into())
///     .build(&theme)
/// ```
pub struct CopyButton {
    text: String,
    label: Option<String>,
    help: Option<String>,
    size: ControlSize,
    disabled: bool,
    key: Option<String>,
    on_copy: Option<TxHandler>,
}

impl CopyButton {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), label: None, help: None, size: ControlSize::Regular, disabled: false, key: None, on_copy: None }
    }

    /// Accessible name (defaults to `theme.labels.copy`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Tooltip text (defaults to the accessible name).
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Called after the value was written to the clipboard.
    pub fn on_copy<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_copy = Some(TxHandler::new(f));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let label = self.label.unwrap_or_else(|| t.labels.copy.clone());
        let side = t.icon_button_size(self.size);
        let glyph_size = t.icon_size(self.size);
        let mut el = if self.disabled {
            row()
                .role("button")
                .label(label.clone())
                .aria_disabled(true)
                .size(side, side)
                .center()
                .radius(t.radius.sm)
                .child(glyph(&rune_icons::COPY, glyph_size, t.colors.text_disabled))
        } else {
            copy_button(t, self.text, label.clone(), side, glyph_size, self.on_copy)
        };
        el = el.help(self.help.unwrap_or(label));
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}
