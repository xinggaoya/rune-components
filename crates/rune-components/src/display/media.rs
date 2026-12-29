//! Media and text display: carousel, watermark, syntax-highlighted code blocks and markdown.

use std::rc::Rc;

use rune::{Color, El, Span, TextStyle, Transition, Tx, col, el, row, text};
use rune_headless::Acts;
use rune_tokens::{Radius, Theme};

use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::glyph;

// ============================================================================================
// Carousel
// ============================================================================================

type IndexFn = Rc<dyn Fn(usize, &mut Acts)>;

/// Slide deck with previous/next arrows, dot indicators and a cross-fade between slides.
///
/// ```ignore
/// Carousel::new("gallery", slides, s.slide)
///     .height(220.0)
///     .on_change(|s: &mut App, index, _: &mut Tx| s.slide = index)
///     .build(&theme)
/// ```
pub struct Carousel {
    key: String,
    slides: Vec<El>,
    current: usize,
    height: f32,
    show_arrows: bool,
    show_dots: bool,
    on_change: Option<IndexFn>,
}

impl Carousel {
    pub fn new(key: impl Into<String>, slides: impl IntoIterator<Item = El>, current: usize) -> Self {
        Self {
            key: key.into(),
            slides: slides.into_iter().collect(),
            current,
            height: 220.0,
            show_arrows: true,
            show_dots: true,
            on_change: None,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(60.0);
        self
    }

    pub fn show_arrows(mut self, show: bool) -> Self {
        self.show_arrows = show;
        self
    }

    pub fn show_dots(mut self, show: bool) -> Self {
        self.show_dots = show;
        self
    }

    /// Called with the requested 0-based slide index.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_change = Some(Rc::new(move |index: usize, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, index, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let count = self.slides.len();
        let current = if count == 0 { 0 } else { self.current.min(count - 1) };
        let mut viewport = el()
            .key(format!("{}-viewport", self.key))
            .w_full()
            .h(self.height)
            .radius(t.radius.lg)
            .clip_rounded(t.radius.lg)
            .fill(c.surface_sunken);
        if let Some(slide) = self.slides.into_iter().nth(current) {
            viewport = viewport.child(
                slide
                    .key(format!("{}-slide-{current}", self.key))
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .transition(Transition::opacity()),
            );
        }
        let mut stage = el().key("stage").w_full().h(self.height).child(viewport);
        if self.show_arrows && count > 1 {
            let prev = if current == 0 { count - 1 } else { current - 1 };
            let next = (current + 1) % count;
            let prev_btn = {
                let mut acts = Acts::new();
                if let Some(change) = &self.on_change {
                    change(prev, &mut acts);
                }
                let button = row()
                    .key(format!("{}-prev", self.key))
                    .role("button")
                    .label(t.labels.previous.clone())
                    .size(32.0, 32.0)
                    .center()
                    .radius(Radius::FULL)
                    .fill(c.overlay)
                    .border(1.0, c.border)
                    .hover_fill(c.surface_hover)
                    .press_fill(c.surface_active)
                    .press_scale(0.94)
                    .child(glyph(&rune_icons::CHEVRON_LEFT, 14.0, c.text));
                t.focus(acts.apply(button.absolute(10.0, self.height * 0.5 - 16.0).focusable(true).press_on_return(), true))
            };
            let next_btn = {
                let mut acts = Acts::new();
                if let Some(change) = &self.on_change {
                    change(next, &mut acts);
                }
                let button = row()
                    .key(format!("{}-next", self.key))
                    .role("button")
                    .label(t.labels.next.clone())
                    .size(32.0, 32.0)
                    .center()
                    .radius(Radius::FULL)
                    .fill(c.overlay)
                    .border(1.0, c.border)
                    .hover_fill(c.surface_hover)
                    .press_fill(c.surface_active)
                    .press_scale(0.94)
                    .child(glyph(&rune_icons::CHEVRON_RIGHT, 14.0, c.text));
                let right = row().key(format!("{}-next-slot", self.key)).absolute(0.0, 0.0).w_full().justify_end().pr(10.0).pt(self.height * 0.5 - 16.0).child(acts.apply(button.focusable(true).press_on_return(), true));
                right
            };
            stage = stage.child(prev_btn).child(next_btn);
        }
        let mut root = col().key(format!("{}-carousel", self.key)).w_full().gap(8.0).child(stage);
        if self.show_dots && count > 1 {
            let mut dots = row().key(format!("{}-dots", self.key)).gap(6.0).items_center().justify_center().w_full();
            for index in 0..count {
                let active = index == current;
                let mut acts = Acts::new();
                if let Some(change) = &self.on_change {
                    if !active {
                        change(index, &mut acts);
                    }
                }
                let dot = el()
                    .key(format!("{}-dot-{index}", self.key))
                    .role("button")
                    .label(format!("Slide {}", index + 1))
                    .a11y_selected(active)
                    .h(8.0)
                    .animated_width(if active { 18.0 } else { 8.0 }, t.motion.disclosure)
                    .radius(Radius::FULL)
                    .fill(if active { c.accent } else { c.border_strong })
                    .hover_fill(if active { c.accent } else { c.text_muted });
                dots = dots.child(t.focus(acts.apply(dot.focusable(true).press_on_return(), true)));
            }
            root = root.child(dots);
        }
        root
    }
}

// ============================================================================================
// Watermark
// ============================================================================================

/// Tiled, rotated, translucent text watermark over its content (or standalone).
///
/// ```ignore
/// Watermark::new("Confidential").content(page_body).build(&theme)
/// ```
pub struct Watermark {
    key: Option<String>,
    text: String,
    color: Option<Color>,
    opacity: f32,
    font_size: f32,
    gap_x: f32,
    gap_y: f32,
    angle: f32,
    content: Option<El>,
}

impl Watermark {
    pub fn new(text: impl Into<String>) -> Self {
        Self { key: None, text: text.into(), color: None, opacity: 0.08, font_size: 14.0, gap_x: 140.0, gap_y: 96.0, angle: -0.35, content: None }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }

    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = size.clamp(8.0, 72.0);
        self
    }

    /// Horizontal and vertical tile spacing in points.
    pub fn gap(mut self, x: f32, y: f32) -> Self {
        self.gap_x = x.max(24.0);
        self.gap_y = y.max(24.0);
        self
    }

    /// Rotation in radians (default `-0.35`).
    pub fn angle(mut self, angle: f32) -> Self {
        self.angle = angle;
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let ink = self.color.unwrap_or(t.colors.text);
        let cols = 4usize;
        let rows = 4usize;
        let mut layer = col().key("watermark-layer").absolute(0.0, 0.0).w_full().h_full().gap(self.gap_y * 0.4).justify_center().a11y_hidden();
        for _ in 0..rows {
            let mut line = row().gap(self.gap_x).justify_center();
            for _ in 0..cols {
                line = line.child(
                    text(self.text.clone())
                        .font(TextStyle::new(self.font_size, 600.0))
                        .color(ink)
                        .opacity(self.opacity)
                        .rotate(self.angle),
                );
            }
            layer = layer.child(line);
        }
        let mut root = el().key(self.key.unwrap_or_else(|| "watermark".to_owned())).w_full().h_full();
        if let Some(content) = self.content {
            root = root.child(content).child(layer);
        } else {
            root = root.child(el().h(220.0).w_full().child(layer));
        }
        root
    }
}

// ============================================================================================
// CodeBlock
// ============================================================================================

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
    code: String,
    language: Option<String>,
    title: Option<String>,
    line_numbers: bool,
    wrap: bool,
    max_height: Option<f32>,
    key: Option<String>,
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
        let block_key = self.key.unwrap_or_else(|| "code-block".to_owned());
        let scroll_key = format!("{block_key}-code");
        let code_area = if let Some(max_h) = self.max_height {
            let viewport = col().key(&scroll_key).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_x().child(code_el);
            with_scroll_bar(viewport, &scroll_key, ScrollAxis::Both, t).grow(1.0).min_w(0.0).max_h(max_h)
        } else {
            let viewport = col().key(&scroll_key).scroll_x().child(code_el);
            with_scroll_bar(viewport, &scroll_key, ScrollAxis::Horizontal, t).grow(1.0).min_w(0.0)
        };
        body = body.child(code_area);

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

/// Options for [`Markdown`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkdownOptions {
    /// Render headings as larger text (default `true`).
    pub headings: bool,
    /// Render fenced code blocks through [`CodeBlock`] (default `true`).
    pub code_blocks: bool,
    /// Render GFM pipe tables (default `true`).
    pub tables: bool,
}

impl Default for MarkdownOptions {
    fn default() -> Self {
        Self { headings: true, code_blocks: true, tables: true }
    }
}

/// Renders a practical Markdown subset: ATX headings, paragraphs, bullet/ordered lists,
/// blockquotes, horizontal rules, fenced code blocks, GFM tables and inline `code`, **bold**,
/// *italic* and [links](url).
///
/// ```ignore
/// Markdown::new(s.readme.clone()).build(&theme)
/// ```
pub struct Markdown {
    source: String,
    options: MarkdownOptions,
    key: Option<String>,
}

impl Markdown {
    pub fn new(source: impl Into<String>) -> Self {
        Self { source: source.into(), options: MarkdownOptions::default(), key: None }
    }

    pub fn options(mut self, options: MarkdownOptions) -> Self {
        self.options = options;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let mut root = col().key(self.key.unwrap_or_else(|| "markdown".to_owned())).w_full().gap(10.0);
        let lines: Vec<&str> = self.source.lines().collect();
        let mut i = 0usize;
        while i < lines.len() {
            let line = lines[i];
            let trimmed = line.trim();
            if trimmed.is_empty() {
                i += 1;
                continue;
            }
            // Fenced code block.
            if let Some(rest) = trimmed.strip_prefix("```") {
                let lang = rest.trim().to_owned();
                i += 1;
                let mut code = String::new();
                while i < lines.len() && !lines[i].trim().starts_with("```") {
                    code.push_str(lines[i]);
                    code.push('\n');
                    i += 1;
                }
                i += 1;
                if self.options.code_blocks {
                    let mut block = CodeBlock::new(code).line_numbers(false).key(format!("md-code-{i}"));
                    if !lang.is_empty() {
                        block = block.language(lang);
                    }
                    root = root.child(block.build(t));
                } else {
                    root = root.child(text(code).font(t.typography.mono).color(t.colors.text));
                }
                continue;
            }
            // Heading.
            if self.options.headings {
                if let Some((level, content)) = parse_heading(trimmed) {
                    let style = match level {
                        1 => t.typography.title,
                        2 => t.typography.heading,
                        3 => t.typography.subheading,
                        _ => t.typography.body_strong,
                    };
                    root = root.child(inline_text(content, style, t).key(format!("h-{}", i)).pt(if level <= 2 { 8.0 } else { 4.0 }));
                    i += 1;
                    continue;
                }
            }
            // Horizontal rule.
            if matches!(trimmed, "---" | "***" | "___") {
                root = root.child(el().w_full().h(1.0).fill(t.colors.border_subtle).my(4.0));
                i += 1;
                continue;
            }
            // Table.
            if self.options.tables && trimmed.starts_with('|') && i + 1 < lines.len() && is_table_separator(lines[i + 1].trim()) {
                let header = split_table_row(trimmed);
                let table_start = i;
                i += 2;
                let mut rows: Vec<Vec<String>> = Vec::new();
                while i < lines.len() && lines[i].trim().starts_with('|') {
                    rows.push(split_table_row(lines[i].trim()));
                    i += 1;
                }
                root = root.child(render_table(t, &format!("md-table-{table_start}"), &header, &rows));
                continue;
            }
            // Blockquote.
            if trimmed.starts_with('>') {
                let mut body = String::new();
                let mut first = true;
                while i < lines.len() && lines[i].trim().starts_with('>') {
                    if !first {
                        body.push('\n');
                    }
                    body.push_str(lines[i].trim().trim_start_matches('>').trim_start());
                    first = false;
                    i += 1;
                }
                root = root.child(
                    row()
                        .key(format!("quote-{i}"))
                        .w_full()
                        .gap(10.0)
                        .items_start()
                        .child(el().w(3.0).radius(Radius::FULL).fill(t.colors.accent).min_h(18.0))
                        .child(inline_text(&body, t.typography.body, t).color(t.colors.text_muted).grow(1.0).min_w(0.0).wrap()),
                );
                continue;
            }
            // Lists (bullet or ordered).
            if let Some((ordered, _)) = list_marker(trimmed) {
                let mut list = col().key(format!("list-{i}")).w_full().gap(4.0);
                let mut item_no = 0usize;
                while i < lines.len() {
                    let current = lines[i].trim();
                    let Some((item_ordered, content)) = list_marker(current) else { break };
                    if item_ordered != ordered {
                        break;
                    }
                    item_no += 1;
                    let bullet = if ordered {
                        text(format!("{item_no}."))
                            .font(t.typography.body)
                            .color(t.colors.text_muted)
                            .min_w(18.0)
                    } else {
                        el().size(6.0, 6.0).radius(Radius::FULL).fill(t.colors.text_subtle).mt(8.0)
                    };
                    list = list.child(
                        row()
                            .key(format!("item-{i}"))
                            .w_full()
                            .gap(8.0)
                            .items_start()
                            .child(bullet)
                            .child(inline_text(content, t.typography.body, t).grow(1.0).min_w(0.0).wrap()),
                    );
                    i += 1;
                }
                root = root.child(list);
                continue;
            }
            // Paragraph: gather consecutive plain lines.
            let mut para = String::new();
            while i < lines.len() {
                let current = lines[i].trim();
                let boundary = current.is_empty()
                    || current.starts_with("```")
                    || current.starts_with('#')
                    || current.starts_with('>')
                    || current.starts_with('|')
                    || matches!(current, "---" | "***" | "___")
                    || list_marker(current).is_some();
                if boundary {
                    if !para.is_empty() {
                        break;
                    }
                    // A marker-like line that no block branch consumed (for example `#hashtag`
                    // or a piped line without a separator row) is plain paragraph text.
                    para.push_str(current);
                    i += 1;
                    break;
                }
                if !para.is_empty() {
                    para.push(' ');
                }
                para.push_str(current);
                i += 1;
            }
            if !para.is_empty() {
                root = root.child(inline_text(&para, t.typography.body, t).color(t.colors.text).wrap().w_full());
            }
        }
        root
    }
}

fn parse_heading(line: &str) -> Option<(usize, &str)> {
    let hashes = line.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
        Some((hashes, line[hashes..].trim()))
    } else {
        None
    }
}

fn list_marker(line: &str) -> Option<(bool, &str)> {
    if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        return Some((false, rest.trim()));
    }
    let digits = line.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 {
        let rest = &line[digits..];
        if let Some(content) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return Some((true, content.trim()));
        }
    }
    None
}

fn is_table_separator(line: &str) -> bool {
    line.starts_with('|') && line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

fn split_table_row(line: &str) -> Vec<String> {
    line.trim().trim_matches('|').split('|').map(|cell| cell.trim().to_owned()).collect()
}

fn render_table(t: &Theme, key: &str, header: &[String], rows: &[Vec<String>]) -> El {
    let c = &t.colors;
    let table = crate::display::Table::new(
        key,
        header.iter().map(|title| crate::display::TableColumn::new(title.clone(), title.clone())),
        rows.iter().enumerate().map(|(index, row)| {
            crate::display::TableRow::new(
                format!("r{index}"),
                row.iter().map(|cell| {
                    // Inline markdown in cells is rendered as plain text with the cell style.
                    crate::display::TableCell::text(cell.replace("**", "").replace('`', ""))
                }),
            )
        }),
    )
    .build(t);
    let _ = c;
    table
}

/// Splits inline Markdown into plain text (markers stripped) and its styled spans.
fn parse_inline(source: &str, t: &Theme) -> (String, usize, Vec<Span>) {
    let c = &t.colors;
    let mut plain = String::new();
    let mut spans: Vec<Span> = Vec::new();
    let bytes = source.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let rest = &source[i..];
        if let Some(after) = rest.strip_prefix('`') {
            if let Some(end) = after.find('`') {
                let start = plain.len();
                plain.push_str(&after[..end]);
                spans.push(Span::new(start, plain.len()).mono().color(c.accent));
                i += end + 2;
                continue;
            }
        }
        if let Some(after) = rest.strip_prefix("**") {
            if let Some(end) = after.find("**") {
                let start = plain.len();
                plain.push_str(&after[..end]);
                spans.push(Span::new(start, plain.len()).weight(700.0));
                i += end + 4;
                continue;
            }
        }
        if rest.starts_with('[') {
            if let Some(close) = rest.find("](") {
                if let Some(end) = rest[close + 2..].find(')') {
                    let start = plain.len();
                    plain.push_str(&rest[1..close]);
                    spans.push(Span::new(start, plain.len()).color(c.text_accent).underline(c.text_accent));
                    i += close + 2 + end + 1;
                    continue;
                }
            }
        }
        if rest.starts_with('*') && !rest.starts_with("**") {
            if let Some(end) = rest[1..].find('*') {
                let start = plain.len();
                plain.push_str(&rest[1..1 + end]);
                spans.push(Span::new(start, plain.len()).italic());
                i += end + 2;
                continue;
            }
        }
        let ch = rest.chars().next().unwrap_or(' ');
        plain.push(ch);
        i += ch.len_utf8();
    }
    (plain, 0, spans)
}

/// Builds a `text` element with spans for inline `code`, **bold**, *italic* and [links](url).
fn inline_text(source: &str, style: TextStyle, t: &Theme) -> El {
    let (plain, _, spans) = parse_inline(source, t);
    text(plain).font(style).color(t.colors.text).spans(spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_helpers_parse_headings_lists_and_tables() {
        assert_eq!(parse_heading("## Title"), Some((2, "Title")));
        assert_eq!(parse_heading("#hashtag"), None);
        assert_eq!(list_marker("- item"), Some((false, "item")));
        assert_eq!(list_marker("12. item"), Some((true, "item")));
        assert!(is_table_separator("| --- | :---: |"));
        assert_eq!(split_table_row("| a | b |"), vec!["a".to_owned(), "b".to_owned()]);
    }

    #[test]
    fn markdown_build_terminates_on_unrecognized_marker_lines() {
        let t = Theme::dark();
        let _ = Markdown::new("#hashtag\n\n| raw | pipe |\n\n###\n\nplain paragraph").build(&t);
        let options = MarkdownOptions { headings: false, code_blocks: true, tables: false };
        let _ = Markdown::new("# heading\n| cell |\nplain paragraph").options(options).build(&t);
    }
}

#[cfg(test)]
mod carousel_tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    struct Slides {
        current: usize,
    }

    fn carousel_view(s: &Slides, _: &mut Cx<Slides>) -> El {
        let t = Theme::dark();
        col().key("root").size(360.0, 220.0).padding(12.0).child(
            Carousel::new(
                "c",
                [el().key("s0").size(120.0, 60.0), el().key("s1").size(120.0, 60.0), el().key("s2").size(120.0, 60.0)],
                s.current,
            )
            .height(120.0)
            .on_change(|s: &mut Slides, i, _| s.current = i)
            .build(&t),
        )
    }

    #[test]
    fn carousel_active_dot_width_animates_between_slides() {
        let mut rt = Runtime::new(Slides { current: 0 }, carousel_view, (360.0, 220.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let mut t = 0.0;
        for _ in 0..3 {
            t += 1.0 / 60.0;
            rt.frame(t);
        }
        let d0 = rt.presented("c-dot-0").expect("dot 0").0;
        let d1 = rt.presented("c-dot-1").expect("dot 1").0;
        assert!((d0[2] - 18.0).abs() < 0.5 && (d1[2] - 8.0).abs() < 0.5, "active dot is a wide pill: {d0:?} {d1:?}");
        rt.click("c-next");
        let mid = rt.presented("c-dot-1").expect("dot 1").0;
        for _ in 0..50 {
            t += 1.0 / 60.0;
            rt.frame(t);
        }
        let d1_end = rt.presented("c-dot-1").expect("dot 1").0;
        let d0_end = rt.presented("c-dot-0").expect("dot 0").0;
        assert!((d1_end[2] - 18.0).abs() < 0.5, "new active dot widens: {d1_end:?}");
        assert!((d0_end[2] - 8.0).abs() < 0.5, "old active dot narrows: {d0_end:?}");
        assert!(
            mid[2] > 8.05 && mid[2] < 17.95,
            "dot is mid-flight right after the press: start {d1:?}, mid {mid:?}, end {d1_end:?}"
        );
    }
}
