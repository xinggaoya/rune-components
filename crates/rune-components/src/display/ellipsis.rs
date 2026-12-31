//! Single- and multi-line text ellipsis with optional caller-controlled expansion.

use rune::{Color, El, TextStyle, text};
use rune_tokens::{Theme, Tone};

/// Truncates overflowing text with an ellipsis (`max_lines` for multi-line clamps) and shows a
/// tooltip on hover when `.tooltip(…)` is set. Expansion is caller-controlled via `.expanded(bool)`.
///
/// ```ignore
/// Ellipsis::new(long_copy).lines(2).expanded(s.expanded).tooltip(long_copy.clone()).build(&theme)
/// ```
pub struct Ellipsis {
    key: Option<String>,
    content: String,
    lines: usize,
    font: Option<TextStyle>,
    tone: Option<Tone>,
    color: Option<Color>,
    expanded: bool,
    tooltip: Option<String>,
}

impl Ellipsis {
    pub fn new(content: impl Into<String>) -> Self {
        Self { key: None, content: content.into(), lines: 1, font: None, tone: None, color: None, expanded: false, tooltip: None }
    }

    /// Maximum visible lines before clamping (default `1`).
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = lines.max(1);
        self
    }

    pub fn font(mut self, font: TextStyle) -> Self {
        self.font = Some(font);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Shows the full text without clamping when `true`.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Hover tooltip text (typically the full string).
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let ink = self
            .color
            .or_else(|| self.tone.map(|tone| if tone == Tone::Neutral { t.colors.text } else { t.tone(tone).fg }))
            .unwrap_or(t.colors.text);
        let mut el = text(self.content).font(self.font.unwrap_or(t.typography.ui)).color(ink);
        el = if self.expanded {
            el.wrap()
        } else if self.lines <= 1 {
            el.truncate()
        } else {
            el.max_lines(self.lines)
        };
        if let Some(tip) = self.tooltip {
            el = el.help(tip);
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}
