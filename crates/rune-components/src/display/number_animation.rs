//! Animated number display: value swaps roll vertically into place.

use rune::{Edge, El, TextStyle, Transition, el, text};
use rune_tokens::{Theme, Tone};

/// Displays a formatted number and rolls the digits vertically whenever the value changes.
///
/// ```ignore
/// NumberAnimation::new("revenue", s.revenue).decimals(2).prefix("¥").build(&theme)
/// ```
pub struct NumberAnimation {
    key: String,
    value: f64,
    decimals: Option<usize>,
    separator: bool,
    prefix: Option<String>,
    suffix: Option<String>,
    font: Option<TextStyle>,
    tone: Option<Tone>,
    animated: bool,
}

impl NumberAnimation {
    pub fn new(key: impl Into<String>, value: f64) -> Self {
        Self {
            key: key.into(),
            value,
            decimals: None,
            separator: true,
            prefix: None,
            suffix: None,
            font: None,
            tone: None,
            animated: true,
        }
    }

    /// Fixed decimal places; unset keeps whole numbers bare and otherwise shows two decimals.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = Some(decimals);
        self
    }

    /// Group thousands with commas (default `true`).
    pub fn separator(mut self, separator: bool) -> Self {
        self.separator = separator;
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

    pub fn font(mut self, font: TextStyle) -> Self {
        self.font = Some(font);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// Enables the vertical roll transition on value changes (default `true`).
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    fn format(&self) -> String {
        let value = if self.value.is_finite() { self.value } else { 0.0 };
        let decimals = self.decimals.unwrap_or(if (value - value.round()).abs() < 1e-9 { 0 } else { 2 });
        let negative = value < 0.0;
        let raw = format!("{:.decimals$}", value.abs());
        let (int, frac) = match raw.split_once('.') {
            Some((int, frac)) => (int, Some(frac)),
            None => (raw.as_str(), None),
        };
        let grouped = if self.separator { group_thousands(int) } else { int.to_owned() };
        let mut out = String::new();
        if negative {
            out.push('-');
        }
        if let Some(prefix) = &self.prefix {
            out.push_str(prefix);
        }
        out.push_str(&grouped);
        if let Some(frac) = frac {
            out.push('.');
            out.push_str(frac);
        }
        if let Some(suffix) = &self.suffix {
            out.push_str(suffix);
        }
        out
    }

    pub fn build(self, t: &Theme) -> El {
        let formatted = self.format();
        let ink = match self.tone {
            None | Some(Tone::Neutral) => t.colors.text,
            Some(tone) => t.tone(tone).fg,
        };
        let font = self.font.unwrap_or(t.typography.display).features("'tnum' 1");
        let mut value_el = text(formatted.clone()).font(font).color(ink).key(format!("{}-{}", self.key, formatted));
        if self.animated {
            value_el = value_el.transition(Transition::roll(Edge::Bottom));
        }
        el().key(self.key).child(value_el)
    }
}

fn group_thousands(digits: &str) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_grouping_precision_and_affixes() {
        let n = NumberAnimation::new("n", 1234567.5).decimals(2).prefix("¥").suffix(" / 月");
        assert_eq!(n.format(), "¥1,234,567.50 / 月");
        let m = NumberAnimation::new("m", -1250.0);
        assert_eq!(m.format(), "-1,250");
        assert_eq!(group_thousands("1234567"), "1,234,567");
    }
}
