//! Formatted civil date/time display with relative-day phrasing.

use rune::{El, TextStyle, text};
use rune_tokens::{Theme, Tone};

use crate::input::{Date, TimeValue};
use crate::style::fill_template;

/// What a [`Time`] renders when no custom `.format(…)` is set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimeKind {
    /// Localized date followed by the time when one is given (default).
    #[default]
    DateTime,
    /// Localized date only.
    Date,
    /// Time only (`24h` or `use_24h(false)` 12-hour form).
    Time,
    /// Relative day phrase against [`Time::relative_to`] (`Today`, `Yesterday`, `3 days ago`, …).
    Relative,
}

/// Displays a civil date / time using theme labels, with optional pattern formatting.
///
/// ```ignore
/// Time::new(Date::new(2026, 12, 31).unwrap()).time(TimeValue::new(14, 30)).build(&theme)
/// Time::new(due).kind(TimeKind::Relative).relative_to(today).build(&theme)
/// Time::new(date).format("yyyy-MM-dd HH:mm").build(&theme)
/// ```
pub struct Time {
    key: Option<String>,
    date: Date,
    time: Option<TimeValue>,
    kind: TimeKind,
    format: Option<String>,
    use_24h: bool,
    relative_to: Option<Date>,
    font: Option<TextStyle>,
    tone: Option<Tone>,
}

impl Time {
    pub fn new(date: Date) -> Self {
        Self {
            key: None,
            date,
            time: None,
            kind: TimeKind::DateTime,
            format: None,
            use_24h: true,
            relative_to: None,
            font: None,
            tone: None,
        }
    }

    pub fn time(mut self, time: TimeValue) -> Self {
        self.time = Some(time);
        self
    }

    pub fn kind(mut self, kind: TimeKind) -> Self {
        self.kind = kind;
        self
    }

    /// Custom pattern with `yyyy`, `MM`/`M`, `dd`/`d`, `HH`/`H`, `mm`, `ss` tokens; other
    /// characters are copied literally.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Whether `TimeKind::Time` / `DateTime` uses a 24-hour clock (default `true`).
    pub fn use_24h(mut self, use_24h: bool) -> Self {
        self.use_24h = use_24h;
        self
    }

    /// Reference "today" for [`TimeKind::Relative`].
    pub fn relative_to(mut self, reference: Date) -> Self {
        self.relative_to = Some(reference);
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

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    fn date_text(&self, t: &Theme) -> String {
        let year = self.date.year.to_string();
        let month = t.labels.month(self.date.month);
        let day = self.date.day.to_string();
        fill_template(&t.labels.date_label, &[("{year}", &year), ("{month}", month), ("{day}", &day)])
    }

    fn relative_text(&self, t: &Theme) -> Option<String> {
        let reference = self.relative_to?;
        let days = self.date.days_since_epoch() - reference.days_since_epoch();
        Some(match days {
            0 => t.labels.today.clone(),
            -1 => t.labels.yesterday.clone(),
            1 => t.labels.tomorrow.clone(),
            d if d < 0 => fill_template(&t.labels.days_ago, &[("{n}", &(-d).to_string())]),
            d => fill_template(&t.labels.in_days, &[("{n}", &d.to_string())]),
        })
    }

    fn pattern_text(&self, pattern: &str) -> String {
        let (hour, minute) = self.time.map(|tv| (tv.hour, tv.minute)).unwrap_or((0, 0));
        let mut out = String::new();
        let mut rest = pattern;
        while !rest.is_empty() {
            let token = ["yyyy", "yy", "MM", "M", "dd", "d", "HH", "H", "mm", "ss"]
                .into_iter()
                .find(|token| rest.starts_with(token));
            match token {
                Some("yyyy") => out.push_str(&format!("{:04}", self.date.year)),
                Some("yy") => out.push_str(&format!("{:02}", self.date.year.rem_euclid(100))),
                Some("MM") => out.push_str(&format!("{:02}", self.date.month)),
                Some("M") => out.push_str(&self.date.month.to_string()),
                Some("dd") => out.push_str(&format!("{:02}", self.date.day)),
                Some("d") => out.push_str(&self.date.day.to_string()),
                Some("HH") => out.push_str(&format!("{hour:02}")),
                Some("H") => out.push_str(&hour.to_string()),
                Some("mm") => out.push_str(&format!("{minute:02}")),
                Some("ss") => out.push_str("00"),
                _ => {}
            }
            if let Some(tok) = token {
                rest = &rest[tok.len()..];
            } else {
                let ch = rest.chars().next().unwrap_or_default();
                out.push(ch);
                rest = &rest[ch.len_utf8()..];
            }
        }
        out
    }

    fn content(&self, t: &Theme) -> String {
        if let Some(pattern) = &self.format {
            return self.pattern_text(pattern);
        }
        match self.kind {
            TimeKind::Date => self.date_text(t),
            TimeKind::Time => self.time.map(|tv| tv.label_with(&t.labels, self.use_24h)).unwrap_or_default(),
            TimeKind::Relative => self.relative_text(t).unwrap_or_else(|| self.date_text(t)),
            TimeKind::DateTime => match self.time {
                Some(tv) => format!("{} {}", self.date_text(t), tv.label_with(&t.labels, self.use_24h)),
                None => self.date_text(t),
            },
        }
    }

    pub fn build(self, t: &Theme) -> El {
        let content = self.content(t);
        let ink = match self.tone {
            None | Some(Tone::Neutral) => t.colors.text,
            Some(tone) => t.tone(tone).fg,
        };
        let font = self.font.unwrap_or(t.typography.ui).features("'tnum' 1");
        let mut el = text(content.clone()).font(font).color(ink);
        if let Some(key) = self.key {
            el = el.key(key);
        } else {
            el = el.key(format!("time-{}", content.replace([' ', ':', ',', '.'], "-").to_lowercase()));
        }
        el.a11y_value(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date() -> Date {
        Date::new(2026, 12, 31).unwrap()
    }

    #[test]
    fn formats_patterns_and_relative_days() {
        let time = TimeValue::new(9, 5);
        let formatted = Time::new(date()).time(time).format("yyyy-MM-dd HH:mm");
        assert_eq!(formatted.pattern_text("yyyy-MM-dd HH:mm"), "2026-12-31 09:05");
        assert_eq!(formatted.pattern_text("d/M/yy H:mm"), "31/12/26 9:05");
        let theme = Theme::light();
        let today = Time::new(date()).kind(TimeKind::Relative).relative_to(date());
        assert_eq!(today.relative_text(&theme).as_deref(), Some("Today"));
        let tomorrow = Time::new(date()).kind(TimeKind::Relative).relative_to(date().add_days(-1));
        assert_eq!(tomorrow.relative_text(&theme).as_deref(), Some("Tomorrow"));
        let past = Time::new(date().add_days(-3)).kind(TimeKind::Relative).relative_to(date());
        assert_eq!(past.relative_text(&theme).as_deref(), Some("3 days ago"));
    }
}
