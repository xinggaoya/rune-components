//! Typography: semantic headings, text, paragraphs and blockquotes bound to theme type tokens.

use rune::{Color, El, col, text};
use rune_tokens::{Theme, Tone};

/// Heading scale for [`Title`], mapped onto the theme's type tokens from display down to UI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeadingLevel {
    #[default]
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
}

fn tone_ink(t: &Theme, tone: Option<Tone>) -> Color {
    match tone {
        None | Some(Tone::Neutral) => t.colors.text,
        Some(tone) => t.tone(tone).fg,
    }
}

/// Semantic heading (`h1`–`h6` scale from theme typography).
pub struct Title {
    content: String,
    level: HeadingLevel,
    tone: Option<Tone>,
    key: Option<String>,
}

impl Title {
    pub fn new(content: impl Into<String>) -> Self {
        Self { content: content.into(), level: HeadingLevel::H1, tone: None, key: None }
    }

    pub fn level(mut self, level: HeadingLevel) -> Self {
        self.level = level;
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

    pub fn build(self, t: &Theme) -> El {
        let font = match self.level {
            HeadingLevel::H1 => t.typography.display,
            HeadingLevel::H2 => t.typography.title,
            HeadingLevel::H3 => t.typography.heading,
            HeadingLevel::H4 => t.typography.subheading,
            HeadingLevel::H5 => t.typography.body_strong,
            HeadingLevel::H6 => t.typography.ui_strong,
        };
        let mut el = text(self.content).font(font).color(tone_ink(t, self.tone)).wrap();
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

/// Inline text with strong, code, italic and semantic tone options.
pub struct Text {
    content: String,
    strong: bool,
    code: bool,
    italic: bool,
    tone: Option<Tone>,
    key: Option<String>,
}

impl Text {
    pub fn new(content: impl Into<String>) -> Self {
        Self { content: content.into(), strong: false, code: false, italic: false, tone: None, key: None }
    }

    pub fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    /// Monospaced inline code style.
    pub fn code(mut self, code: bool) -> Self {
        self.code = code;
        self
    }

    pub fn italic(mut self, italic: bool) -> Self {
        self.italic = italic;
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

    pub fn build(self, t: &Theme) -> El {
        let base = if self.code {
            t.typography.mono
        } else if self.strong {
            t.typography.ui_strong
        } else {
            t.typography.ui
        };
        let font = if self.italic { base.italic() } else { base };
        let mut el = text(self.content).font(font).color(tone_ink(t, self.tone));
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

/// Wrapping body paragraph.
pub struct Paragraph {
    content: String,
    strong: bool,
    tone: Option<Tone>,
    key: Option<String>,
}

impl Paragraph {
    pub fn new(content: impl Into<String>) -> Self {
        Self { content: content.into(), strong: false, tone: None, key: None }
    }

    pub fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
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

    pub fn build(self, t: &Theme) -> El {
        let font = if self.strong { t.typography.body_strong } else { t.typography.body };
        let ink = self
            .tone
            .map(|tone| if tone == Tone::Neutral { t.colors.text } else { t.tone(tone).fg })
            .unwrap_or(t.colors.text);
        let mut el = text(self.content).font(font).color(ink).wrap().w_full();
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

/// Quoted passage with an accent bar and optional citation line.
pub struct Blockquote {
    content: String,
    cite: Option<String>,
    key: Option<String>,
}

impl Blockquote {
    pub fn new(content: impl Into<String>) -> Self {
        Self { content: content.into(), cite: None, key: None }
    }

    pub fn cite(mut self, cite: impl Into<String>) -> Self {
        self.cite = Some(cite.into());
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut root = col().gap(4.0).pl(12.0).border_sides([0.0, 0.0, 0.0, 3.0], c.accent);
        root = root.child(text(self.content).font(t.typography.body).color(c.text_muted).wrap());
        if let Some(cite) = self.cite {
            root = root.child(text(cite).font(t.typography.small).color(c.text_subtle));
        }
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root
    }
}
