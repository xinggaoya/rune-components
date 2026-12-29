
use super::*;

/// Token kind used by the built-in highlighter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Keyword,
    String,
    Comment,
    Number,
    Type,
    Function,
}

/// Highlights `code` with a compact, language-agnostic tokenizer and returns byte-range spans.
pub fn highlight_spans(code: &str, lang: Option<&str>, t: &Theme) -> Vec<Span> {
    let keywords: &[&str] = match lang.unwrap_or("").to_ascii_lowercase().as_str() {
        "rust" | "rs" => &[
            "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "fn", "for", "if", "impl",
            "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
            "trait", "type", "unsafe", "use", "where", "while", "true", "false",
        ],
        "js" | "javascript" | "ts" | "typescript" => &[
            "async", "await", "break", "case", "catch", "class", "const", "continue", "default", "else", "export", "extends", "false",
            "finally", "for", "from", "function", "if", "import", "in", "interface", "let", "new", "null", "of", "return", "switch",
            "this", "throw", "true", "try", "type", "typeof", "undefined", "var", "while",
        ],
        "py" | "python" => &[
            "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except", "False", "finally",
            "for", "from", "global", "if", "import", "in", "is", "lambda", "None", "nonlocal", "not", "or", "pass", "raise", "return",
            "True", "try", "while", "with", "yield",
        ],
        _ => &["true", "false", "null", "if", "else", "for", "while", "return", "function", "const", "let", "fn", "pub", "struct", "enum"],
    };
    let color_for = |kind: TokenKind| match kind {
        TokenKind::Keyword => t.colors.accent.mix(t.colors.text, if t.dark { 0.15 } else { 0.0 }),
        TokenKind::String => t.colors.success.fg,
        TokenKind::Comment => t.colors.text_subtle,
        TokenKind::Number => t.colors.warning.fg,
        TokenKind::Type => t.colors.info.fg,
        TokenKind::Function => t.colors.text,
    };
    let bytes = code.as_bytes();
    let mut spans = Vec::new();
    let mut i = 0usize;
    let comment_prefix: &[u8] = if matches!(lang.map(|l| l.to_ascii_lowercase()).as_deref(), Some("py" | "python" | "sh" | "bash" | "toml" | "yaml")) {
        b"#"
    } else {
        b"//"
    };
    while i < bytes.len() {
        let ch = bytes[i];
        if bytes[i..].starts_with(comment_prefix) {
            let end = bytes[i..].iter().position(|b| *b == b'\n').map_or(bytes.len(), |p| i + p);
            spans.push(Span::new(i, end).color(color_for(TokenKind::Comment)));
            i = end;
            continue;
        }
        if ch == b'"' || ch == b'\'' || ch == b'`' {
            let quote = ch;
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] != quote && bytes[j] != b'\n' {
                if bytes[j] == b'\\' {
                    j += 1;
                }
                j += 1;
            }
            let end = (j + 1).min(bytes.len());
            spans.push(Span::new(i, end).color(color_for(TokenKind::String)));
            i = end;
            continue;
        }
        if ch.is_ascii_digit() && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_') {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'.' || bytes[j] == b'_') {
                j += 1;
            }
            spans.push(Span::new(i, j).color(color_for(TokenKind::Number)));
            i = j;
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == b'_' {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            let word = &code[i..j];
            let kind = if keywords.contains(&word) {
                Some(TokenKind::Keyword)
            } else if bytes.get(j) == Some(&b'(') {
                Some(TokenKind::Function)
            } else if word.chars().next().is_some_and(|c| c.is_uppercase()) && word.chars().any(|c| c.is_lowercase()) {
                Some(TokenKind::Type)
            } else {
                None
            };
            if let Some(kind) = kind {
                let span = match kind {
                    TokenKind::Function => Span::new(i, j).weight(600.0).color(color_for(kind)),
                    _ => Span::new(i, j).color(color_for(kind)),
                };
                spans.push(span);
            }
            i = j;
            continue;
        }
        i += 1;
    }
    spans
}

/// Syntax-highlighted code block with an optional title bar, line numbers and a copy button.
///
/// ```ignore
/// CodeBlock::new("cargo add rune")
///     .language("bash")
///     .line_numbers(false)
///     .build(&theme)
/// ```
pub struct CodeBlock {
    pub(super) code: String,
    pub(super) language: Option<String>,
    pub(super) title: Option<String>,
    pub(super) line_numbers: bool,
    pub(super) wrap: bool,
    pub(super) max_height: Option<f32>,
    pub(super) key: Option<String>,
}

impl CodeBlock {
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into(), language: None, title: None, line_numbers: true, wrap: false, max_height: None, key: None }
    }

    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// Title shown in the header bar (defaults to the language name).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Caps the height and scrolls the code vertically.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(60.0));
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let code = self.code.trim_end_matches('\n').to_owned();
        let line_count = code.lines().count().max(1);
        let gutter_width = (line_count.to_string().len() as f32 * 7.5 + 18.0).max(34.0);
        let spans = highlight_spans(&code, self.language.as_deref(), t);
        let mut body = row().key("body").w_full().items_start().gap(0.0);
        if self.line_numbers {
            let mut gutter = col().key("gutter").w(gutter_width).py(12.0).pr(10.0).items_end().gap(0.0).fill(c.surface_sunken).a11y_hidden();
            for n in 1..=line_count {
                gutter = gutter.child(
                    text(n.to_string())
                        .font(t.typography.mono)
                        .color(c.text_subtle)
                        .h(t.typography.mono.line_px()),
                );
            }
            body = body.child(gutter);
        }
        let mut code_el = text(code.clone())
            .key("code")
            .font(t.typography.mono)
            .color(c.text)
            .spans(spans)
            .grow(1.0)
            .min_w(0.0)
            .padding(12.0);
        if self.wrap {
            code_el = code_el.wrap();
        }
        body = body.child(code_el);
        let block_key = self.key.unwrap_or_else(|| "code-block".to_owned());
        let scroll_key = format!("{block_key}-code");
        let body = if let Some(max_h) = self.max_height {
            let viewport = col().key(&scroll_key).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_x().child(body);
            with_scroll_bar(viewport, &scroll_key, ScrollAxis::Both, t).w_full().max_h(max_h)
        } else {
            let viewport = col().key(&scroll_key).scroll_x().child(body);
            with_scroll_bar(viewport, &scroll_key, ScrollAxis::Horizontal, t).w_full()
        };

        let mut block = col().key(block_key).w_full().radius(t.radius.lg).fill(c.surface).border(1.0, c.border_subtle).clip_rounded(t.radius.lg);
        let header_title = self.title.clone().or_else(|| self.language.clone());
        if header_title.is_some() || true {
            let mut header = row()
                .key("header")
                .w_full()
                .h(36.0)
                .px(12.0)
                .gap(8.0)
                .items_center()
                .fill(c.surface_sunken)
                .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
            if let Some(title) = header_title {
                header = header.child(text(title).font(t.typography.small_strong).color(c.text_muted).grow(1.0));
            } else {
                header = header.child(el().grow(1.0));
            }
            header = header.child(crate::style::copy_button(
                t,
                code.clone(),
                t.labels.copy.clone(),
                24.0,
                13.0,
                None,
            ));
            block = block.child(header);
        }
        block = block.child(body);
        block
    }
}

// ============================================================================================
// Markdown
// ============================================================================================
