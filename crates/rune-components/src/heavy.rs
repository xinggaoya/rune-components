//! Heavy and editor components: code editor, rich text editor, kanban, event calendar, gantt,
//! node graph, timeline editor, media viewer, diff view and ANSI log.

use std::cell::Cell;
use std::rc::Rc;

use rune::shape::Shape;
use rune::{Block, Color, DragHandler, El, Icon, Key, KeyEvent, Mark, Phase, RichStyle, Span, StateAccess, TextEdit, Transition, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, EditActs, TextField};
use rune_tokens::{Radius, Theme, Tone};

use crate::display::highlight_spans;
use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::{glyph, key_slug};
use crate::{CalendarState, Date, TimeValue, encode_qr};

fn tone_color(t: &Theme, tone: Tone) -> Color {
    t.tone(tone).solid
}

// ============================================================================================
// DiffView
// ============================================================================================

/// Unified or split diff viewer for `git diff`-style text.
///
/// ```ignore
/// DiffView::new(s.diff.clone()).line_numbers(true).build(&theme)
/// ```
pub struct DiffView {
    diff: String,
    line_numbers: bool,
    wrap: bool,
    max_height: Option<f32>,
    key: Option<String>,
}

impl DiffView {
    pub fn new(diff: impl Into<String>) -> Self {
        Self { diff: diff.into(), line_numbers: true, wrap: false, max_height: None, key: None }
    }

    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(80.0));
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut body = col().key("lines").w_full().gap(0.0);
        let mut old_no = 0usize;
        let mut new_no = 0usize;
        let mut in_hunk = false;
        for (index, line) in self.diff.lines().enumerate() {
            let (kind, old_label, new_label) = if line.starts_with("@@") {
                // Parse `@@ -a,b +c,d @@`.
                let mut old_start = 0usize;
                let mut new_start = 0usize;
                for part in line.split_whitespace() {
                    if let Some(rest) = part.strip_prefix('-') {
                        old_start = rest.split(',').next().and_then(|v| v.parse().ok()).unwrap_or(0);
                    } else if let Some(rest) = part.strip_prefix('+') {
                        new_start = rest.split(',').next().and_then(|v| v.parse().ok()).unwrap_or(0);
                    }
                }
                old_no = old_start.saturating_sub(1);
                new_no = new_start.saturating_sub(1);
                in_hunk = true;
                ('h', String::new(), String::new())
            } else if !in_hunk
                && (line.starts_with("+++ ")
                    || line.starts_with("--- ")
                    || line.starts_with("diff ")
                    || line.starts_with("index "))
            {
                ('m', String::new(), String::new())
            } else if line.strip_prefix('+').is_some() {
                new_no += 1;
                ('+', String::new(), new_no.to_string())
            } else if let Some(rest) = line.strip_prefix('-') {
                let _ = rest;
                old_no += 1;
                ('-', old_no.to_string(), String::new())
            } else if line.starts_with(' ') || line.is_empty() {
                old_no += 1;
                new_no += 1;
                (' ', old_no.to_string(), new_no.to_string())
            } else {
                ('m', String::new(), String::new())
            };
            let (fill, ink, marker, content) = match kind {
                '+' => (c.success.bg, c.success.fg, "+", line.strip_prefix('+').unwrap_or(line)),
                '-' => (c.danger.bg, c.danger.fg, "-", line.strip_prefix('-').unwrap_or(line)),
                'h' => (c.accent_soft, c.text_accent, "@", line),
                'm' => (c.surface_sunken, c.text_muted, " ", line),
                _ => (Color::TRANSPARENT, c.text, " ", line.strip_prefix(' ').unwrap_or(line)),
            };
            let mut line_el = row()
                .key(format!("line-{index}"))
                .w_full()
                .min_h(22.0)
                .items_start()
                .fill(fill);
            if self.line_numbers {
                let num_style = t.typography.caption;
                line_el = line_el
                    .child(
                        text(old_label)
                            .font(num_style)
                            .color(c.text_subtle)
                            .w(38.0)
                            .pr(6.0)
                            .align(rune::Align::End),
                    )
                    .child(
                        text(new_label)
                            .font(num_style)
                            .color(c.text_subtle)
                            .w(38.0)
                            .pr(6.0)
                            .align(rune::Align::End),
                    );
            }
            let mut code = text(format!("{marker} {content}")).font(t.typography.mono).color(ink).padding(0.0).pl(6.0).pr(10.0).grow(1.0).min_w(0.0);
            if self.wrap {
                code = code.wrap();
            }
            line_el = line_el.child(code);
            body = body.child(line_el);
        }
        let block_key = self.key.unwrap_or_else(|| "diff-view".to_owned());
        let scroll_key = format!("{block_key}-scroll");
        let viewport = col().key(&scroll_key).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_x().child(body);
        let mut scroll = with_scroll_bar(viewport, &scroll_key, ScrollAxis::Both, t).w_full();
        if let Some(max_h) = self.max_height {
            scroll = scroll.max_h(max_h);
        }
        col()
            .key(block_key)
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg)
            .child(scroll)
    }
}

// ============================================================================================
// AnsiLog
// ============================================================================================

/// Parses ANSI SGR escape sequences in one line into styled byte-range spans.
pub fn ansi_spans(line: &str, t: &Theme) -> (String, Vec<Span>) {
    #[derive(Clone, Copy)]
    struct Style {
        bold: bool,
        color: Option<Color>,
    }
    let mut out = String::new();
    let mut spans = Vec::new();
    let mut chars = line.chars().peekable();
    let mut open: Option<(usize, Style)> = None;
    let mut style = Style { bold: false, color: None };
    let ansi = |code: u32| -> Option<Color> {
        Some(match code {
            30 | 90 => t.colors.text_subtle,
            31 | 91 => t.colors.danger.fg,
            32 | 92 => t.colors.success.fg,
            33 | 93 => t.colors.warning.fg,
            34 | 94 => t.colors.info.fg,
            35 | 95 => t.colors.accent,
            36 | 96 => t.colors.info.fg,
            37 | 97 => t.colors.text,
            _ => return None,
        })
    };
    let close = |open: &mut Option<(usize, Style)>, end: usize, spans: &mut Vec<Span>| {
        if let Some((start, style)) = open.take() {
            if end > start {
                let mut span = Span::new(start, end);
                if style.bold {
                    span = span.bold();
                }
                if let Some(color) = style.color {
                    span = span.color(color);
                }
                spans.push(span);
            }
        }
    };
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            let mut params = String::new();
            let mut terminator = None;
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    terminator = Some(c);
                    break;
                }
                params.push(c);
            }
            if terminator == Some('m') {
                close(&mut open, out.len(), &mut spans);
                let parts: Vec<&str> = params.split(';').collect();
                if params.trim().is_empty() {
                    style = Style { bold: false, color: None };
                } else {
                    for part in parts {
                        let code = part.trim().parse::<u32>().unwrap_or(0);
                        match code {
                            0 => style = Style { bold: false, color: None },
                            1 => style.bold = true,
                            22 => style.bold = false,
                            39 => style.color = None,
                            other => {
                                if let Some(color) = ansi(other) {
                                    style.color = Some(color);
                                }
                            }
                        }
                    }
                }
                open = Some((out.len(), style));
            }
            continue;
        }
        out.push(ch);
    }
    close(&mut open, out.len(), &mut spans);
    (out, spans)
}

/// Terminal log viewer: ANSI colours, line numbers and an optional level filter.
///
/// ```ignore
/// AnsiLog::new(log_text).max_height(260.0).build(&theme)
/// ```
pub struct AnsiLog {
    text: String,
    line_numbers: bool,
    wrap: bool,
    max_height: Option<f32>,
    key: Option<String>,
}

impl AnsiLog {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), line_numbers: true, wrap: true, max_height: None, key: None }
    }

    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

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
        let mut body = col().key("lines").w_full().gap(0.0).padding(10.0);
        let mut current: Option<(String, Vec<Span>)> = None;
        for (index, line) in self.text.lines().enumerate() {
            let (plain, mut spans) = ansi_spans(line, t);
            // Carry spans to the flush closure by storing in the pending slot.
            if let Some((prev_plain, prev_spans)) = current.take() {
                let mut line_el = row().w_full().gap(8.0).items_start();
                if self.line_numbers {
                    line_el = line_el.child(text(index.to_string()).font(t.typography.caption).color(c.text_subtle).w(28.0).align(rune::Align::End));
                }
                let mut content = text(prev_plain).font(t.typography.mono).color(c.text).spans(prev_spans).grow(1.0).min_w(0.0);
                if self.wrap {
                    content = content.wrap();
                }
                body = body.child(line_el.child(content));
            }
            let _ = &mut spans;
            current = Some((plain, spans));
        }
        if let Some((plain, spans)) = current.take() {
            let mut line_el = row().w_full().gap(8.0).items_start();
            if self.line_numbers {
                let line_no = self.text.lines().count();
                line_el = line_el.child(text(line_no.to_string()).font(t.typography.caption).color(c.text_subtle).w(28.0).align(rune::Align::End));
            }
            let mut content = text(plain).font(t.typography.mono).color(c.text).spans(spans).grow(1.0).min_w(0.0);
            if self.wrap {
                content = content.wrap();
            }
            body = body.child(line_el.child(content));
        }
        let block_key = self.key.unwrap_or_else(|| "ansi-log".to_owned());
        let scroll_key = format!("{block_key}-scroll");
        let viewport = col().key(&scroll_key).scroll(rune::ScrollSpec { stick_bottom: false }).child(body);
        let mut scroll = with_scroll_bar(viewport, &scroll_key, ScrollAxis::Vertical, t).w_full();
        if let Some(max_h) = self.max_height {
            scroll = scroll.max_h(max_h);
        }
        col()
            .key(block_key)
            .w_full()
            .radius(t.radius.lg)
            .fill(if t.dark { c.canvas } else { c.surface_sunken })
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg)
            .child(scroll)
    }
}

// ============================================================================================
// CodeEditor
// ============================================================================================

/// Syntax-highlighted multi-line code editor bound to a [`TextEdit`] in app state.
///
/// With [`CodeEditor::on_edit`] bound, Enter keeps the current line's indentation (and expands
/// `{}` / `()` / `[]` into an indented block), Tab inserts the indent unit or indents selected
/// lines, Shift+Tab outdents them, and typing an opening `(` `[` `{` `"` closes the pair (or wraps
/// the selection); typing a closer right before its twin steps over it.
///
/// ```ignore
/// CodeEditor::new("script", &s.script, "rust")
///     .height(280.0)
///     .indent(4)
///     .on_edit(|s: &mut App| &mut s.script)
///     .build(&theme)
/// ```
pub struct CodeEditor<'a> {
    key: String,
    edit: &'a TextEdit,
    language: Option<String>,
    height: f32,
    line_numbers: bool,
    read_only: bool,
    label: Option<String>,
    indent: Rc<Cell<usize>>,
    edits: EditActs,
}

impl<'a> CodeEditor<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, language: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            edit,
            language: Some(language.into()),
            height: 260.0,
            line_numbers: true,
            read_only: false,
            label: None,
            indent: Rc::new(Cell::new(4)),
            edits: EditActs::new(),
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(80.0);
        self
    }

    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    /// Spaces per indent level used by Enter, Tab and Shift+Tab (default 4, clamped to 1–8).
    pub fn indent(self, spaces: usize) -> Self {
        self.indent.set(spaces.clamp(1, 8));
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens_edit = lens.clone();
        self.edits.edit(move |s: &mut S| lens_edit(s));
        let indent = self.indent.clone();
        self.edits.key(move |s: &mut S, key: &KeyEvent, _tx: &mut Tx| code_key(lens(s), key, indent.get()));
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let code = self.edit.text.clone();
        let spans = highlight_spans(&code, self.language.as_deref(), t);
        let line_count = code.split('\n').count().max(1);
        let style = t.typography.mono;
        let line_h = style.line_px();
        let mut gutter = col().key("gutter").w(42.0).py(12.0).pr(8.0).items_end().gap(0.0).fill(c.surface_sunken).a11y_hidden();
        for n in 1..=line_count {
            gutter = gutter.child(text(n.to_string()).font(style).color(c.text_subtle).h(line_h));
        }
        let raw = text_input(self.edit, style)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(c.text)
            .placeholder(" ", c.text_subtle)
            .caret(c.text, c.selection)
            .spans(spans)
            .padding(12.0);
        let field = TextField::wrap(raw)
            .multiline(true)
            .label_opt(self.label.clone().or_else(|| Some("Code editor".to_owned())))
            .read_only(self.read_only)
            .with_edits(self.edits)
            .build();
        let mut body = row().key("body").w_full().items_start().gap(0.0);
        if self.line_numbers {
            body = body.child(gutter);
        }
        let scroll_key = format!("{}-code-scroll", self.key);
        let viewport = col().key(&scroll_key).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_x().child(field);
        body = body.child(with_scroll_bar(viewport, &scroll_key, ScrollAxis::Both, t).grow(1.0).min_w(0.0).min_h(0.0));
        col()
            .key(self.key.clone())
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border)
            .clip_rounded(t.radius.lg)
            .focus_within_ring(1.0, -1.0, c.border_focus)
            .child(body)
            .h(self.height)
            .overflow_hidden_or_clip()
    }
}

fn code_line_start(text: &str, pos: usize) -> usize {
    text[..pos].rfind('\n').map_or(0, |i| i + 1)
}

fn code_leading_ws(line: &str) -> &str {
    let n = line.len() - line.trim_start_matches([' ', '\t']).len();
    &line[..n]
}

fn code_outdent_line(edit: &mut TextEdit, unit_len: usize) {
    let a = edit.range().0;
    let text = edit.text.clone();
    let start = code_line_start(&text, a);
    let line = &text[start..];
    let remove = if line.starts_with('\t') {
        1
    } else {
        line.bytes().take(unit_len).take_while(|&c| c == b' ').count()
    };
    if remove == 0 {
        return;
    }
    let caret = a.saturating_sub(remove).max(start);
    edit.set_selection(start, start + remove);
    edit.insert("");
    edit.set_caret(caret);
}

fn code_indent_lines(edit: &mut TextEdit, unit: &str, outdent: bool) -> bool {
    let (a, b) = edit.range();
    let text = edit.text.clone();
    let start = code_line_start(&text, a);
    let last_line_pos = if b > a && text[..b].ends_with('\n') { b - 1 } else { b };
    let end = text[last_line_pos..].find('\n').map_or(text.len(), |i| last_line_pos + i);
    let block = &text[start..end];
    let mut changed = false;
    let mut new_lines: Vec<String> = Vec::with_capacity(block.matches('\n').count() + 1);
    for line in block.split('\n') {
        if outdent {
            if let Some(rest) = line.strip_prefix('\t') {
                changed = true;
                new_lines.push(rest.to_owned());
            } else {
                let n = line.bytes().take(unit.len()).take_while(|&c| c == b' ').count();
                if n > 0 {
                    changed = true;
                    new_lines.push(line[n..].to_owned());
                } else {
                    new_lines.push(line.to_owned());
                }
            }
        } else if line.is_empty() {
            new_lines.push(String::new());
        } else {
            changed = true;
            new_lines.push(format!("{unit}{line}"));
        }
    }
    if !changed {
        return true;
    }
    let new_block = new_lines.join("\n");
    let tail = new_block.len();
    edit.set_selection(start, end);
    edit.insert(&new_block);
    edit.set_selection(start, start + tail);
    true
}

fn code_newline(edit: &mut TextEdit, unit: &str) {
    let (a, b) = edit.range();
    let text = edit.text.clone();
    let start = code_line_start(&text, a);
    let before = &text[start..a];
    let indent = if before.chars().all(|c| c == ' ' || c == '\t') { before } else { code_leading_ws(&text[start..]) };
    if a == b {
        let prev = text[..a].chars().next_back();
        let next = text[a..].chars().next();
        if let (Some(p), Some(n)) = (prev, next)
            && matches!((p, n), ('{', '}') | ('(', ')') | ('[', ']'))
        {
            let inner = format!("{indent}{unit}");
            edit.insert(&format!("\n{inner}\n{indent}"));
            edit.set_caret(a + 1 + inner.len());
            return;
        }
    }
    edit.insert(&format!("\n{indent}"));
}

fn code_text(edit: &mut TextEdit, typed: &str) -> bool {
    let mut chars = typed.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else { return false; };
    let (a, b) = edit.range();
    let pair = match c {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        _ => None,
    };
    if let Some(close) = pair {
        if a == b {
            if edit.text[a..].starts_with(close) {
                edit.set_caret(a + close.len_utf8());
                return true;
            }
            edit.insert(&format!("{c}{close}"));
            edit.set_caret(a + c.len_utf8());
            return true;
        }
        let selected = edit.selected().to_owned();
        edit.insert(&format!("{c}{selected}{close}"));
        let inner = a + c.len_utf8();
        edit.set_selection(inner, inner + selected.len());
        return true;
    }
    if a == b && matches!(c, ')' | ']' | '}') && edit.text[a..].starts_with(c) {
        edit.set_caret(a + c.len_utf8());
        return true;
    }
    false
}

fn code_key(edit: &mut TextEdit, key: &KeyEvent, indent: usize) -> bool {
    if key.mods.cmd || key.mods.ctrl || key.mods.alt {
        return false;
    }
    let unit = " ".repeat(indent);
    match &key.key {
        Key::Enter => {
            code_newline(edit, &unit);
            true
        }
        Key::Tab => {
            let (a, b) = edit.range();
            if key.mods.shift {
                if a == b {
                    code_outdent_line(edit, indent);
                    true
                } else {
                    code_indent_lines(edit, &unit, true)
                }
            } else if a == b {
                edit.insert(&unit);
                true
            } else {
                code_indent_lines(edit, &unit, false)
            }
        }
        Key::Text(typed) => code_text(edit, typed),
        _ => false,
    }
}

trait ClipHelper {
    fn overflow_hidden_or_clip(self) -> Self;
}

impl ClipHelper for El {
    fn overflow_hidden_or_clip(self) -> Self {
        self.clip_y()
    }
}

// ============================================================================================
// RichTextEditor
// ============================================================================================

/// Toolbar commands of a [`RichTextEditor`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RichTextAction {
    Bold,
    Italic,
    Underline,
    Code,
    Heading,
    Quote,
    BulletList,
    NumberedList,
}

impl RichTextAction {
    pub fn label(self) -> &'static str {
        match self {
            RichTextAction::Bold => "Bold",
            RichTextAction::Italic => "Italic",
            RichTextAction::Underline => "Underline",
            RichTextAction::Code => "Inline code",
            RichTextAction::Heading => "Heading",
            RichTextAction::Quote => "Quote",
            RichTextAction::BulletList => "Bulleted list",
            RichTextAction::NumberedList => "Numbered list",
        }
    }

    fn icon(self) -> &'static Icon {
        match self {
            RichTextAction::Bold => &rune_icons::BOLD,
            RichTextAction::Italic => &rune_icons::ITALIC,
            RichTextAction::Underline => &rune_icons::UNDERLINE,
            RichTextAction::Code => &rune_icons::CODE,
            RichTextAction::Heading => &rune_icons::FILE_TEXT,
            RichTextAction::Quote => &rune_icons::QUOTE,
            RichTextAction::BulletList => &rune_icons::LIST,
            RichTextAction::NumberedList => &rune_icons::SORT,
        }
    }

    fn mark(self) -> Option<Mark> {
        match self {
            RichTextAction::Bold => Some(Mark::Bold),
            RichTextAction::Italic => Some(Mark::Italic),
            RichTextAction::Underline => Some(Mark::Underline),
            RichTextAction::Code => Some(Mark::Code),
            _ => None,
        }
    }

    fn block(self) -> Option<Block> {
        match self {
            RichTextAction::Heading => Some(Block::Heading(2)),
            RichTextAction::Quote => Some(Block::Quote),
            RichTextAction::BulletList => Some(Block::Bullet(0)),
            RichTextAction::NumberedList => Some(Block::Numbered(0)),
            _ => None,
        }
    }

    /// Applies this command to the selection (an inline mark) or the current paragraph (a block).
    pub fn apply(self, edit: &mut TextEdit) {
        if let Some(mark) = self.mark() {
            edit.toggle_mark(mark);
        } else if let Some(block) = self.block() {
            edit.toggle_block(block);
        }
    }

    /// Whether the current selection or paragraph already carries this format.
    pub fn is_active(self, edit: &TextEdit) -> bool {
        if let Some(mark) = self.mark() {
            return edit.active_marks().iter().any(|m| m.same_kind(&mark));
        }
        let current = edit.current_block();
        match self {
            RichTextAction::Heading => current.heading_level().is_some(),
            RichTextAction::Quote => current == Block::Quote,
            RichTextAction::BulletList => matches!(current, Block::Bullet(_)),
            RichTextAction::NumberedList => matches!(current, Block::Numbered(_)),
            _ => false,
        }
    }
}

/// What-you-see-is-what-you-get rich text editor backed by Rune's rich [`TextEdit`] model: bold,
/// italic, underline and inline code are stored as marks and headings, quotes and lists as
/// paragraph blocks, and rendered inline (no markup characters in the text).
///
/// Initialize the bound edit as rich: `TextEdit::new(..).rich()` or `TextEdit::from_html(..)`.
/// The editor's `rich()` mode also handles `Cmd/Ctrl+B`, `I` and `U`, and pasting HTML keeps
/// formatting. Toolbar buttons highlight the format active at the caret.
///
/// ```ignore
/// RichTextEditor::new("notes", &s.notes)
///     .min_height(220.0)
///     .on_edit(|s: &mut App| &mut s.notes)
///     .on_change(|s: &mut App, _: &mut Tx| s.dirty = true)
///     .build(&theme)
/// ```
pub struct RichTextEditor<'a> {
    key: String,
    edit: &'a TextEdit,
    label: Option<String>,
    placeholder: Option<String>,
    min_height: f32,
    toolbar: bool,
    read_only: bool,
    edits: EditActs,
    apply: Option<Rc<dyn Fn(RichTextAction) -> TxHandler>>,
}

impl<'a> RichTextEditor<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self { key: key.into(), edit, label: None, placeholder: None, min_height: 200.0, toolbar: true, read_only: false, edits: EditActs::new(), apply: None }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = height.max(96.0);
        self
    }

    pub fn toolbar(mut self, toolbar: bool) -> Self {
        self.toolbar = toolbar;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Binds the editor; toolbar commands mutate this `TextEdit` directly.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens_edit = lens.clone();
        self.edits.edit(move |s: &mut S| lens_edit(s));
        self.apply = Some(Rc::new(move |action: RichTextAction| {
            let lens = lens.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                action.apply(lens(s));
                tx.instant();
            })
        }));
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.blur(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut root = col()
            .key(self.key.clone())
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border)
            .clip_rounded(t.radius.lg)
            .focus_within_ring(1.0, -1.0, c.border_focus);
        if self.toolbar && !self.read_only {
            let actions = [
                RichTextAction::Bold,
                RichTextAction::Italic,
                RichTextAction::Underline,
                RichTextAction::Code,
                RichTextAction::Heading,
                RichTextAction::Quote,
                RichTextAction::BulletList,
                RichTextAction::NumberedList,
            ];
            let mut bar = row()
                .key("toolbar")
                .w_full()
                .h(38.0)
                .px(6.0)
                .gap(2.0)
                .items_center()
                .fill(c.surface_sunken)
                .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
            for action in actions {
                let active = self.apply.is_some() && action.is_active(self.edit);
                let button = row()
                    .key(format!("{}-{}", self.key, key_slug(action.label())))
                    .role("button")
                    .label(action.label())
                    .size(28.0, 28.0)
                    .center()
                    .radius(t.radius.sm)
                    .fill(if active { c.accent_soft } else { Color::TRANSPARENT })
                    .hover_fill(if active { c.accent_soft_hover } else { c.surface_hover })
                    .press_fill(if active { c.accent_soft_hover } else { c.surface_active })
                    .child(glyph(action.icon(), 14.0, if active { c.text_accent } else { c.text_muted }))
                    .help(action.label());
                // Toolbar buttons act on press without stealing focus from the editor.
                let mut button = button.key(format!("{}-{}", self.key, key_slug(action.label())));
                if let Some(apply) = &self.apply {
                    button = button.preserve_focus_on_press(true).focusable(true).press_on_return().chain_on_press(apply(action));
                    button = t.focus(button);
                } else {
                    button = button.disabled(true).opacity(0.45);
                }
                bar = bar.child(button);
            }
            root = root.child(bar);
        }
        let placeholder = self.placeholder.clone().unwrap_or_else(|| "Write something…".to_owned());
        let rich_style = RichStyle {
            code_fg: Some(c.text_accent),
            code_bg: c.accent_soft,
            code_block_bg: c.surface_sunken,
            link: c.text_accent,
            quote_bar: c.border_strong,
            marker: Some(c.text_subtle),
        };
        let raw = text_input(self.edit, t.typography.body)
            .key("input")
            .color(c.text)
            .placeholder(placeholder.clone(), c.text_subtle)
            .caret(c.text, c.selection)
            .wrap()
            .rich_style(rich_style);
        let field = TextField::wrap(raw)
            .multiline(true)
            .label_opt(self.label.clone().or_else(|| Some("Rich text editor".to_owned())))
            .placeholder_text(placeholder)
            .read_only(self.read_only)
            .with_edits(self.edits)
            .build();
        root = root.child(col().key("body").w_full().min_h(self.min_height).padding(12.0).child(field));
        let _ = (TimeValue::new(0, 0), encode_qr(""), CalendarState::new(Date { year: 2026, month: 1, day: 1 }));
        root
    }
}

// ============================================================================================
// Kanban
// ============================================================================================

/// One card of a [`Kanban`] column.
#[derive(Clone, Debug)]
pub struct KanbanCard {
    id: String,
    title: String,
    description: Option<String>,
    tags: Vec<String>,
    tone: Tone,
}

impl KanbanCard {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), description: None, tags: Vec::new(), tone: Tone::Neutral }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Accent colour of the card's leading strip.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// One column (lane) of a [`Kanban`] board.
#[derive(Clone, Debug)]
pub struct KanbanColumn {
    id: String,
    title: String,
    cards: Vec<KanbanCard>,
    limit: Option<usize>,
}

impl KanbanColumn {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), cards: Vec::new(), limit: None }
    }

    pub fn card(mut self, card: KanbanCard) -> Self {
        self.cards.push(card);
        self
    }

    pub fn cards(mut self, cards: impl IntoIterator<Item = KanbanCard>) -> Self {
        self.cards.extend(cards);
        self
    }

    /// Work-in-progress limit; the column header shows `n / limit`.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn card_count(&self) -> usize {
        self.cards.len()
    }

    /// Position of the card with `card_id`, if present.
    pub fn cards_pos(&self, card_id: &str) -> Option<usize> {
        self.cards.iter().position(|card| card.id == card_id)
    }

    /// Removes and returns the card at `index`.
    pub fn cards_remove(&mut self, index: usize) -> KanbanCard {
        self.cards.remove(index)
    }

    /// Inserts a card at `index` (clamped to the end).
    pub fn cards_insert(&mut self, index: usize, card: KanbanCard) {
        self.cards.insert(index.min(self.cards.len()), card);
    }

    /// Appends a card at the end of the column.
    pub fn cards_push(&mut self, card: KanbanCard) {
        self.cards.push(card);
    }
}

type MoveFn = Rc<dyn Fn(&str, &str, Option<usize>) -> TxHandler>;

/// Kanban board: drag cards vertically to reorder within a column, or use the arrow buttons to
/// move a card to the previous/next column.
///
/// ```ignore
/// Kanban::new("board", &s.kanban_columns)
///     .on_move(|s: &mut App, card, to_column, to_index, _: &mut Tx| s.move_card(card, to_column, to_index))
///     .build(&theme)
/// ```
pub struct Kanban<'a> {
    key: String,
    columns: &'a [KanbanColumn],
    on_move: Option<MoveFn>,
}

impl<'a> Kanban<'a> {
    pub fn new(key: impl Into<String>, columns: &'a [KanbanColumn]) -> Self {
        Self { key: key.into(), columns, on_move: None }
    }

    /// Called with `(card_id, to_column_id, to_index)` when a card is dropped in a new slot or
    /// moved with the column arrows (`to_index = None` moves it to the end of the target column).
    pub fn on_move<S: 'static>(mut self, f: impl Fn(&mut S, &str, &str, Option<usize>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_move = Some(Rc::new(move |card: &str, column: &str, index: Option<usize>| {
            let f = f.clone();
            let card = card.to_owned();
            let column = column.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &card, &column, index, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let count = self.columns.len();
        let mut board = row().key(self.key.clone()).w_full().gap(12.0).items_start();
        for (col_index, column) in self.columns.iter().enumerate() {
            let over_limit = column.limit.is_some_and(|limit| column.cards.len() > limit);
            let mut lane = col()
                .key(format!("{}-col-{}", self.key, key_slug(&column.id)))
                .grow(1.0)
                .min_w(180.0)
                .gap(8.0)
                .padding(8.0)
                .radius(t.radius.lg)
                .fill(c.surface_sunken);
            let mut head = row().key("head").w_full().items_center().gap(6.0).px(4.0).child(
                text(column.title.clone()).font(t.typography.small_strong).color(c.text).grow(1.0),
            );
            let counter = match column.limit {
                Some(limit) => format!("{} / {limit}", column.cards.len()),
                None => column.cards.len().to_string(),
            };
            head = head.child(
                text(counter)
                    .font(t.typography.caption)
                    .color(if over_limit { c.danger.fg } else { c.text_subtle }),
            );
            lane = lane.child(head);
            let card_count = column.cards.len();
            for (card_index, card) in column.cards.iter().enumerate() {
                let strip = tone_color(t, card.tone);
                let mut card_el = col()
                    .key(format!("{}-card-{}", self.key, key_slug(&card.id)))
                    .w_full()
                    .gap(4.0)
                    .padding(10.0)
                    .radius(t.radius.md)
                    .fill(c.surface)
                    .border(1.0, c.border_subtle)
                    .hover_border(c.border_strong)
                    .child(
                        row()
                            .items_center()
                            .gap(6.0)
                            .child(el().size(6.0, 14.0).radius(Radius::FULL).fill(strip).a11y_hidden())
                            .child(text(card.title.clone()).font(t.typography.ui_strong).color(c.text).grow(1.0).wrap()),
                    );
                if let Some(description) = &card.description {
                    card_el = card_el.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
                }
                if !card.tags.is_empty() {
                    let mut tags = row().key("tags").gap(4.0).flex_wrap();
                    for tag in &card.tags {
                        tags = tags.child(
                            el()
                                .h(18.0)
                                .px(6.0)
                                .center()
                                .radius(Radius::FULL)
                                .fill(c.accent_soft)
                                .child(text(tag.clone()).font(t.typography.caption).color(c.text_accent)),
                        );
                    }
                    card_el = card_el.child(tags);
                }
                if self.on_move.is_some() {
                    // Move buttons to the previous / next column + drag to reorder within the lane.
                    let mut controls = row().key("controls").gap(4.0).items_center().justify_end();
                    if col_index > 0 {
                        let prev_col = &self.columns[col_index - 1].id;
                        let mut acts = Acts::new();
                        if let Some(on_move) = &self.on_move {
                            acts.press_handler(on_move(&card.id, prev_col, None));
                        }
                        let button = row()
                            .key(format!("{}-{}-prev", self.key, key_slug(&card.id)))
                            .role("button")
                            .label(format!("Move {} left", card.title))
                            .size(22.0, 22.0)
                            .center()
                            .radius(t.radius.xs)
                            .hover_fill(c.surface_hover)
                            .press_fill(c.surface_active)
                            .press_scale(0.92)
                            .child(glyph(&rune_icons::ARROW_LEFT, 12.0, c.text_muted));
                        controls = controls.child(t.focus(acts.apply(button.focusable(true).press_on_return(), true)));
                    }
                    if col_index + 1 < count {
                        let next_col = &self.columns[col_index + 1].id;
                        let mut acts = Acts::new();
                        if let Some(on_move) = &self.on_move {
                            acts.press_handler(on_move(&card.id, next_col, None));
                        }
                        let button = row()
                            .key(format!("{}-{}-next", self.key, key_slug(&card.id)))
                            .role("button")
                            .label(format!("Move {} right", card.title))
                            .size(22.0, 22.0)
                            .center()
                            .radius(t.radius.xs)
                            .hover_fill(c.surface_hover)
                            .press_fill(c.surface_active)
                            .press_scale(0.92)
                            .child(glyph(&rune_icons::ARROW_RIGHT, 12.0, c.text_muted));
                        controls = controls.child(t.focus(acts.apply(button.focusable(true).press_on_return(), true)));
                    }
                    card_el = card_el.child(controls);

                    // Vertical drag: reorder within the column once released over another card slot.
                    let offset = rune::Live::<[f32; 2]>::new([0.0, 0.0]);
                    let live = offset.clone();
                    let factory = self.on_move.clone();
                    let card_id = card.id.clone();
                    let col_id = column.id.clone();
                    let drag = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| match d.phase {
                        Phase::Down => {}
                        Phase::Move => {
                            if d.dy.abs() < 6.0 && d.dx.abs() < 6.0 {
                                return;
                            }
                            live.set([0.0, d.dy]);
                            tx.live_only();
                        }
                        Phase::Up => {
                            let moved = d.dy.abs() >= 6.0;
                            if !moved {
                                return;
                            }
                            live.snap([0.0, 0.0]);
                            let pitch = (d.h + 8.0).max(1.0);
                            let delta = (d.dy / pitch).round() as i32;
                            if delta != 0 {
                                let target = (card_index as i32 + delta).clamp(0, card_count.saturating_sub(1) as i32) as usize;
                                if target != card_index {
                                    if let Some(factory) = &factory {
                                        factory(&card_id, &col_id, Some(target)).call(state, tx);
                                    }
                                } else {
                                    tx.live_only();
                                }
                            } else {
                                tx.live_only();
                            }
                        }
                    });
                    card_el = card_el.live_offset(&offset).on_drag_handler(drag).claims_drag_axis(false).touch_drag_axis(false);
                }
                lane = lane.child(card_el);
            }
            if column.cards.is_empty() {
                lane = lane.child(
                    el()
                        .key(format!("{}-empty", key_slug(&column.id)))
                        .w_full()
                        .h(52.0)
                        .center()
                        .radius(t.radius.md)
                        .border(1.0, c.border_subtle)
                        .border_dash(5.0, 4.0)
                        .child(text(t.labels.no_data.clone()).font(t.typography.caption).color(c.text_subtle)),
                );
            }
            board = board.child(lane);
        }
        board
    }
}

// ============================================================================================
// EventCalendar
// ============================================================================================

/// One event shown in an [`EventCalendar`] month grid.
#[derive(Clone, Debug)]
pub struct CalendarEvent {
    id: String,
    date: Date,
    title: String,
    time: Option<String>,
    tone: Tone,
}

impl CalendarEvent {
    pub fn new(id: impl Into<String>, date: Date, title: impl Into<String>) -> Self {
        Self { id: id.into(), date, title: title.into(), time: None, tone: Tone::Accent }
    }

    pub fn time(mut self, time: impl Into<String>) -> Self {
        self.time = Some(time.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

type EventFn = Rc<dyn Fn(&str) -> TxHandler>;
type DayFn = Rc<dyn Fn(Date) -> TxHandler>;
type MonthAction = Rc<dyn Fn(&mut Acts)>;

/// Month calendar with events: clicking an event chip selects it, clicking a day picks the date.
///
/// ```ignore
/// EventCalendar::new("schedule", &s.cal, today, &s.events)
///     .on_state(|s: &mut App| &mut s.cal)
///     .on_event(|s: &mut App, id, _: &mut Tx| s.open_event(id))
///     .on_day(|s: &mut App, date, _: &mut Tx| s.new_event(date))
///     .build(&theme)
/// ```
pub struct EventCalendar<'a> {
    key: String,
    state: &'a CalendarState,
    today: Date,
    events: &'a [CalendarEvent],
    max_per_day: usize,
    actions: Option<(MonthAction, MonthAction, DayFn)>,
    on_event: Option<EventFn>,
}

impl<'a> EventCalendar<'a> {
    pub fn new(key: impl Into<String>, state: &'a CalendarState, today: Date, events: &'a [CalendarEvent]) -> Self {
        Self { key: key.into(), state, today, events, max_per_day: 2, actions: None, on_event: None }
    }

    /// Maximum event chips shown per day before `+N` (default 2).
    pub fn max_per_day(mut self, max: usize) -> Self {
        self.max_per_day = max.max(1);
        self
    }

    /// Binds [`CalendarState`] in app state so month navigation and day picks update it.
    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut CalendarState + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut CalendarState> = Rc::new(f);
        let p = f.clone();
        let prev = Rc::new(move |acts: &mut Acts| {
            let p = p.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                p(s).prev_month();
                tx.instant();
            });
        });
        let n = f.clone();
        let next = Rc::new(move |acts: &mut Acts| {
            let n = n.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                n(s).next_month();
                tx.instant();
            });
        });
        let k = f.clone();
        let pick = Rc::new(move |date: Date| {
            let k = k.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                k(s).select(date);
                tx.instant();
            })
        });
        self.actions = Some((prev, next, pick));
        self
    }

    /// Called with the event id when a chip is pressed.
    pub fn on_event<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_event = Some(Rc::new(move |id: &str| {
            let f = f.clone();
            let id = id.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let months = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        let view_month = self.state.view_month.clamp(1, 12);
        let title = format!("{} {}", months[(view_month - 1) as usize], self.state.view_year);
        let nav = |icon: &'static Icon, label: String, act: Option<&MonthAction>, suffix: &str| -> El {
            let mut acts = Acts::new();
            if let Some(act) = act {
                act(&mut acts);
            }
            let button = row()
                .key(format!("{}-{suffix}", self.key))
                .role("button")
                .label(label)
                .size(28.0, 28.0)
                .center()
                .radius(t.radius.sm)
                .hover_fill(c.surface_hover)
                .press_fill(c.surface_active)
                .child(glyph(icon, 14.0, c.text_muted));
            t.focus(acts.apply(button.focusable(true).press_on_return(), true))
        };
        let header = row()
            .w_full()
            .items_center()
            .gap(4.0)
            .child(nav(&rune_icons::CHEVRON_LEFT, t.labels.prev_month.clone(), self.actions.as_ref().map(|a| &a.0), "prev"))
            .child(text(title).key(format!("{}-title", self.key)).font(t.typography.ui_strong).color(c.text).grow(1.0).justify_center())
            .child(nav(&rune_icons::CHEVRON_RIGHT, t.labels.next_month.clone(), self.actions.as_ref().map(|a| &a.1), "next"));

        let mut weekdays = row().gap(4.0).w_full();
        for day in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"] {
            weekdays = weekdays.child(el().grow(1.0).h(22.0).center().child(text(day).font(t.typography.caption).color(c.text_subtle)));
        }
        let first = Date { year: self.state.view_year, month: self.state.view_month, day: 1 };
        let grid_start = first.add_days(-(first.weekday() as i64));
        let mut grid = col().gap(4.0).w_full();
        for week in 0..6 {
            let mut week_row = row().key(format!("week-{week}")).gap(4.0).w_full();
            for day in 0..7 {
                let date = grid_start.add_days(week * 7 + day);
                let outside = date.month != view_month;
                let is_today = date == self.today;
                let selected = self.state.selected() == Some(date);
                let day_events: Vec<&CalendarEvent> = self.events.iter().filter(|e| e.date == date).collect();
                let mut cell = col()
                    .key(format!("{}-daycell-{}", self.key, date.iso()))
                    .grow(1.0)
                    .min_w(0.0)
                    .min_h(96.0)
                    .gap(3.0)
                    .padding(5.0)
                    .radius(t.radius.sm)
                    .fill(if selected { c.accent_soft } else if outside { c.surface_sunken } else { c.surface })
                    .border(1.0, if is_today { c.accent } else { c.border_subtle })
                    .child(
                        text(date.day.to_string())
                            .font(t.typography.caption)
                            .color(if selected { c.text_accent } else if outside { c.text_subtle } else { c.text_muted }),
                    );
                for event in day_events.iter().take(self.max_per_day) {
                    let tone = tone_color(t, event.tone);
                    let label = match &event.time {
                        Some(time) => format!("{time} {}", event.title),
                        None => event.title.clone(),
                    };
                    let event_key = format!("event-{}-{}", key_slug(&event.id), date.iso());
                    let chip = row()
                        .key(format!("chip-{event_key}"))
                        .w_full()
                        .h(18.0)
                        .px(5.0)
                        .gap(4.0)
                        .items_center()
                        .radius(t.radius.xs)
                        .fill(tone.alpha(0.16))
                        .child(el().size(5.0, 5.0).radius(2.5).fill(tone).a11y_hidden())
                        .child(text(label).font(t.typography.caption).color(tone.mix(c.text, 0.35)).truncate());
                    if let Some(on_event) = &self.on_event {
                        let button = rune_headless::Button::new(chip).label(event.title.clone()).build();
                        cell = cell.child(t.focus(button.chain_on_press(on_event(&event.id))).key(event_key));
                    } else {
                        cell = cell.child(chip);
                    }
                }
                if day_events.len() > self.max_per_day {
                    cell = cell.child(
                        text(format!("+{} more", day_events.len() - self.max_per_day))
                            .font(t.typography.caption)
                            .color(c.text_subtle),
                    );
                }
                if let Some(actions) = &self.actions {
                    let mut acts = Acts::new();
                    acts.press_handler((actions.2)(date));
                    let button = rune_headless::Button::new(cell).label(date.label()).with_acts(acts).build();
                    week_row = week_row.child(t.focus(button).key(format!("{}-day-{}", self.key, date.iso())));
                } else {
                    week_row = week_row.child(cell);
                }
            }
            grid = grid.child(week_row);
        }
        col().key(self.key.clone()).w_full().gap(8.0).child(header).child(weekdays).child(grid)
    }
}

// ============================================================================================
// Gantt
// ============================================================================================

/// One task bar of a [`Gantt`] chart (day offsets from the timeline start).
#[derive(Clone, Debug)]
pub struct GanttTask {
    id: String,
    label: String,
    start: i32,
    end: i32,
    progress: f32,
    tone: Tone,
}

impl GanttTask {
    /// `start` and `end` are inclusive day offsets from the timeline's first day.
    pub fn new(id: impl Into<String>, label: impl Into<String>, start: i32, end: i32) -> Self {
        Self { id: id.into(), label: label.into(), start, end: end.max(start), progress: 0.0, tone: Tone::Accent }
    }

    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress.clamp(0.0, 1.0);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// Timeline bar chart: task rows on the left, day columns with progress bars on the right.
pub struct Gantt {
    key: String,
    tasks: Vec<GanttTask>,
    day_width: f32,
    label_width: f32,
    row_height: f32,
    today: Option<i32>,
}

impl Gantt {
    pub fn new(key: impl Into<String>, tasks: impl IntoIterator<Item = GanttTask>) -> Self {
        Self { key: key.into(), tasks: tasks.into_iter().collect(), day_width: 26.0, label_width: 160.0, row_height: 36.0, today: None }
    }

    pub fn day_width(mut self, width: f32) -> Self {
        self.day_width = width.clamp(12.0, 64.0);
        self
    }

    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = width.clamp(80.0, 320.0);
        self
    }

    /// Highlights today's column at this day offset with a vertical marker line.
    pub fn today(mut self, day_offset: Option<i32>) -> Self {
        self.today = day_offset;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let max_end = self.tasks.iter().map(|task| task.end).max().unwrap_or(0).max(0);
        let days = max_end + 2;
        let timeline_width = days as f32 * self.day_width;
        let total_width = self.label_width + timeline_width + 16.0;

        // Header: day ticks.
        let mut header = row().key("header").h(28.0).items_center().w(self.label_width + timeline_width);
        header = header.child(el().w(self.label_width).px(10.0).child(text("Task".to_owned()).font(t.typography.caption).color(c.text_subtle)));
        let mut ticks = row().gap(0.0);
        for day in 0..days {
            ticks = ticks.child(
                el()
                    .w(self.day_width)
                    .justify_center()
                    .child(text(format!("{}", day + 1)).font(t.typography.caption).color(c.text_subtle)),
            );
        }
        header = header.child(ticks);

        let mut rows = col().key("rows").w_full().gap(0.0);
        let bar_h = (self.row_height * 0.5).clamp(12.0, 24.0);
        let today = self.today;
        let day_w = self.day_width;
        for (index, task) in self.tasks.iter().enumerate() {
            let color = tone_color(t, task.tone);
            let track = c.surface_sunken;
            let today_color = c.danger.solid;
            let grid = c.border_subtle;
            let start = task.start.max(0);
            let clipped_end = task.end;
            let visible = clipped_end >= start;
            let span = (clipped_end - start + 1).max(0);
            let progress = task.progress;
            let timeline = el()
                .key(format!("bar-{}", key_slug(&task.id)))
                .w(timeline_width)
                .h(self.row_height)
                .shape_with(move |[w, h], _| {
                    let mut shape = Shape::new();
                    for d in 0..=days {
                        shape = shape.rect([d as f32 * day_w, 0.0, 1.0, h], grid);
                    }
                    if visible {
                        let x = start as f32 * day_w + 3.0;
                        let bw = span as f32 * day_w - 6.0;
                        let y = (h - bar_h) * 0.5;
                        shape = shape.rounded_rect([x, y, bw, bar_h], bar_h * 0.5, track);
                        if progress > 0.0 {
                            shape = shape.rounded_rect([x, y, (bw * progress).max(bar_h), bar_h], bar_h * 0.5, color);
                        } else {
                            shape = shape.rounded_rect([x, y, bw, bar_h], bar_h * 0.5, color.alpha(0.22));
                        }
                    }
                    if let Some(today) = today {
                        let tx = today as f32 * day_w + day_w * 0.5;
                        shape = shape.rect([tx - 1.0, 0.0, 2.0, h], today_color.alpha(0.7));
                    }
                    let _ = w;
                    shape
                });
            let row_el = row()
                .key(format!("{}-row-{}", self.key, key_slug(&task.id)))
                .w(self.label_width + timeline_width)
                .h(self.row_height)
                .items_center()
                .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
                .child(
                    el()
                        .w(self.label_width)
                        .px(10.0)
                        .child(text(task.label.clone()).font(t.typography.small).color(c.text).truncate()),
                )
                .child(timeline)
                .label(format!("{}: day {} to {}, {}% done", task.label, task.start + 1, task.end + 1, (task.progress * 100.0).round()));
            let _ = index;
            rows = rows.child(row_el);
        }
        let content = col().key("content").gap(0.0).w(total_width).child(header).child(rows);
        let scroll_key = format!("{}-scroll", self.key);
        let viewport = row().key(&scroll_key).scroll_x().child(content);
        with_scroll_bar(viewport, &scroll_key, ScrollAxis::Horizontal, t)
            .key(self.key.clone())
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg)
    }
}

// ============================================================================================
// NodeGraph
// ============================================================================================

/// A node of a [`NodeGraph`] canvas (coordinates in canvas points).
#[derive(Clone, Debug)]
pub struct GraphNode {
    id: String,
    title: String,
    subtitle: Option<String>,
    x: f32,
    y: f32,
    tone: Tone,
}

impl GraphNode {
    pub fn new(id: impl Into<String>, title: impl Into<String>, x: f32, y: f32) -> Self {
        Self { id: id.into(), title: title.into(), subtitle: None, x, y, tone: Tone::Neutral }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// A directed connection between two node ids.
#[derive(Clone, Debug)]
pub struct GraphEdge {
    from: String,
    to: String,
}

impl GraphEdge {
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self { from: from.into(), to: to.into() }
    }
}

type NodeSelectFn = Rc<dyn Fn(&str) -> TxHandler>;
type NodeMoveFn = Rc<dyn Fn(&str, f32, f32) -> TxHandler>;

/// Node graph canvas: nodes are draggable cards connected by edges.
///
/// ```ignore
/// NodeGraph::new("flow", &s.nodes, &s.edges)
///     .selected(s.selected_node.as_deref())
///     .on_select(|s: &mut App, id, _: &mut Tx| s.selected_node = Some(id.to_owned()))
///     .on_move(|s: &mut App, id, x, y, _: &mut Tx| s.move_node(id, x, y))
///     .build(&theme)
/// ```
pub struct NodeGraph<'a> {
    key: String,
    nodes: &'a [GraphNode],
    edges: &'a [GraphEdge],
    selected: Option<String>,
    width: f32,
    height: f32,
    node_width: f32,
    node_height: f32,
    on_select: Option<NodeSelectFn>,
    on_move: Option<NodeMoveFn>,
}

impl<'a> NodeGraph<'a> {
    pub fn new(key: impl Into<String>, nodes: &'a [GraphNode], edges: &'a [GraphEdge]) -> Self {
        Self {
            key: key.into(),
            nodes,
            edges,
            selected: None,
            width: 0.0,
            height: 320.0,
            node_width: 148.0,
            node_height: 56.0,
            on_select: None,
            on_move: None,
        }
    }

    pub fn selected(mut self, selected: Option<&str>) -> Self {
        self.selected = selected.map(str::to_owned);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(120.0);
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |id: &str| {
            let f = f.clone();
            let id = id.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, tx))
        }));
        self
    }

    pub fn on_move<S: 'static>(mut self, f: impl Fn(&mut S, &str, f32, f32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_move = Some(Rc::new(move |id: &str, x: f32, y: f32| {
            let f = f.clone();
            let id = id.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, x, y, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let node_w = self.node_width;
        let node_h = self.node_height;
        let edges: Vec<(String, String)> = self.edges.iter().map(|e| (e.from.clone(), e.to.clone())).collect();
        let layout: Vec<(String, f32, f32)> = self.nodes.iter().map(|n| (n.id.clone(), n.x, n.y)).collect();
        let line_color = c.border_strong;
        let selected_id = self.selected.clone();
        let canvas = el()
            .key(format!("{}-edges", self.key))
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .shape_with(move |[w, h], _| {
                let mut shape = Shape::new();
                for (from_id, to_id) in &edges {
                    let from = layout.iter().find(|n| &n.0 == from_id);
                    let to = layout.iter().find(|n| &n.0 == to_id);
                    if let (Some(a), Some(b)) = (from, to) {
                        let (ax, ay) = (a.1, a.2);
                        let (bx, by) = (b.1, b.2);
                        let start = [ax + node_w, ay + node_h * 0.5];
                        let end = [bx, by + node_h * 0.5];
                        if bx + node_w < ax {
                            // Back edge: route below the nodes.
                            let mid_y = (ay.max(by) + node_h + 18.0).min(h - 6.0);
                            let pts = vec![
                                [ax + node_w * 0.5, ay + node_h],
                                [ax + node_w * 0.5, mid_y],
                                [bx + node_w * 0.5, mid_y],
                                [bx + node_w * 0.5, by + node_h],
                            ];
                            shape = shape.stroke(pts, 1.75, line_color);
                        } else {
                            let dx = ((end[0] - start[0]).abs() * 0.5).max(30.0);
                            let pts = vec![start, [start[0] + dx, start[1]], [end[0] - dx, end[1]], end];
                            shape = shape.stroke(pts, 1.75, line_color);
                        }
                    }
                }
                let _ = w;
                shape
            });

        let mut graph = el().key(format!("{}-graph", self.key)).w_full().h(self.height).child(canvas);
        for node in self.nodes {
            let selected = selected_id.as_deref() == Some(node.id.as_str());
            let strip = tone_color(t, node.tone);
            let mut card = col()
                .key(format!("{}-node-{}", self.key, key_slug(&node.id)))
                .absolute(node.x, node.y)
                .w(node_w)
                .min_h(node_h)
                .gap(2.0)
                .padding(8.0)
                .radius(t.radius.md)
                .fill(c.surface)
                .border(if selected { 2.0 } else { 1.0 }, if selected { c.accent } else { c.border })
                .hover_border(c.border_strong)
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(el().size(6.0, 12.0).radius(Radius::FULL).fill(strip).a11y_hidden())
                        .child(text(node.title.clone()).font(t.typography.ui_strong).color(c.text).grow(1.0).truncate()),
                );
            if let Some(subtitle) = &node.subtitle {
                card = card.child(text(subtitle.clone()).font(t.typography.caption).color(c.text_muted).truncate());
            }
            if let Some(on_select) = &self.on_select {
                card = card.preserve_focus_on_press(true).focusable(true).press_on_return().a11y_selected(selected);
                let button = card;
                card = t.focus(button.chain_on_press(on_select(&node.id)));
            }
            if let Some(on_move) = &self.on_move {
                let factory = on_move.clone();
                let id = node.id.clone();
                let base_x = node.x;
                let base_y = node.y;
                let offset = rune::Live::<[f32; 2]>::new([0.0, 0.0]);
                let live = offset.clone();
                let drag = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| match d.phase {
                    Phase::Down => {
                        d.data_rect[0] = base_x;
                        d.data_rect[1] = base_y;
                    }
                    Phase::Move => {
                        if d.dx.abs() < 4.0 && d.dy.abs() < 4.0 {
                            return;
                        }
                        live.set([d.dx, d.dy]);
                        tx.live_only();
                    }
                    Phase::Up => {
                        live.snap([0.0, 0.0]);
                        if d.dx.abs() >= 4.0 || d.dy.abs() >= 4.0 {
                            let nx = (base_x + d.dx).max(0.0);
                            let ny = (base_y + d.dy).max(0.0);
                            factory(&id, nx.round(), ny.round()).call(state, tx);
                        } else {
                            tx.live_only();
                        }
                    }
                });
                card = card.live_offset(&offset).on_drag_handler(drag).touch_drags_at_once();
            }
            graph = graph.child(card);
        }
        let scroll_key = format!("{}-scroll", self.key);
        let viewport = col()
            .key(&scroll_key)
            .scroll_xy()
            .child(el().w(if self.width > 0.0 { self.width } else { 640.0 }).h(self.height).child(graph));
        with_scroll_bar(viewport, &scroll_key, ScrollAxis::Both, t)
            .key(self.key.clone())
            .w_full()
            .radius(t.radius.lg)
            .fill(c.canvas)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg)
    }
}

// ============================================================================================
// TimelineEditor
// ============================================================================================

/// A clip placed on a [`TimelineEditor`] track (`start` and `duration` in seconds).
#[derive(Clone, Debug)]
pub struct TimelineClip {
    id: String,
    track: usize,
    start: f32,
    duration: f32,
    label: String,
    tone: Tone,
}

impl TimelineClip {
    pub fn new(id: impl Into<String>, track: usize, start: f32, duration: f32, label: impl Into<String>) -> Self {
        Self { id: id.into(), track, start, duration: duration.max(0.1), label: label.into(), tone: Tone::Accent }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

type ClipFn = Rc<dyn Fn(&str) -> TxHandler>;

/// Video/audio timeline editor: time ruler, stacked tracks, clips and a playhead.
///
/// ```ignore
/// TimelineEditor::new("timeline", &s.clips, 60.0)
///     .tracks(["Video", "Audio"])
///     .playhead(s.playhead)
///     .on_seek(|s: &mut App, secs, _: &mut Tx| s.playhead = secs)
///     .on_clip(|s: &mut App, id, _: &mut Tx| s.select_clip(id))
///     .build(&theme)
/// ```
pub struct TimelineEditor<'a> {
    key: String,
    clips: &'a [TimelineClip],
    duration: f32,
    playhead: f32,
    tracks: Vec<String>,
    px_per_sec: f32,
    track_height: f32,
    on_seek: Option<Rc<dyn Fn(f32) -> TxHandler>>,
    on_clip: Option<ClipFn>,
}

impl<'a> TimelineEditor<'a> {
    pub fn new(key: impl Into<String>, clips: &'a [TimelineClip], duration: f32) -> Self {
        let track_count = clips.iter().map(|c| c.track + 1).max().unwrap_or(1).max(2);
        Self {
            key: key.into(),
            clips,
            duration: duration.max(1.0),
            playhead: 0.0,
            tracks: (0..track_count).map(|i| format!("Track {}", i + 1)).collect(),
            px_per_sec: 14.0,
            track_height: 40.0,
            on_seek: None,
            on_clip: None,
        }
    }

    pub fn tracks(mut self, tracks: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tracks = tracks.into_iter().map(Into::into).collect();
        self
    }

    /// Playhead position in seconds.
    pub fn playhead(mut self, playhead: f32) -> Self {
        self.playhead = playhead.clamp(0.0, self.duration);
        self
    }

    /// Horizontal zoom in points per second (default 14).
    pub fn zoom(mut self, px_per_sec: f32) -> Self {
        self.px_per_sec = px_per_sec.clamp(4.0, 80.0);
        self
    }

    /// Called with the clicked or dragged time in seconds on the ruler (click or drag to scrub).
    pub fn on_seek<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_seek = Some(Rc::new(move |secs: f32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, secs, tx))
        }));
        self
    }

    pub fn on_clip<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_clip = Some(Rc::new(move |id: &str| {
            let f = f.clone();
            let id = id.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let width = self.duration * self.px_per_sec;
        let label_w = 96.0;
        // Ruler.
        let mut ruler = row().key("ruler").w(width).h(24.0).items_center();
        let step = if self.px_per_sec >= 24.0 { 1.0 } else if self.px_per_sec >= 10.0 { 2.0 } else { 5.0 };
        let mut secs = 0.0f32;
        let mut ticks = row().gap(0.0);
        let mut count = 0usize;
        while secs <= self.duration {
            ticks = ticks.child(
                el()
                    .w(self.px_per_sec * step)
                    .h(24.0)
                    .items_center()
                    .pl(3.0)
                    .border_sides([0.0, 0.0, 0.0, 1.0], c.border_subtle)
                    .child(text(format!("{:.0}s", secs)).font(t.typography.caption).color(c.text_subtle)),
            );
            secs += step;
            count += 1;
            if count > 600 {
                break;
            }
        }
        ruler = ruler.child(ticks);
        if let Some(factory) = self.on_seek.clone() {
            let duration = self.duration;
            let px = self.px_per_sec;
            let handler = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| {
                let secs = (d.x.max(0.0) / px.max(0.01)).clamp(0.0, duration);
                factory(secs).call(state, tx);
            });
            ruler = ruler.child(
                el().key(format!("{}-seek", self.key))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .on_drag_handler(handler)
                    .claims_drag_axis(true)
                    .touch_drag_axis(true),
            );
        }
        let mut body = col().key("tracks").w(label_w + width).gap(0.0);
        for (index, track_name) in self.tracks.iter().enumerate() {
            let mut lane = row()
                .key(format!("lane-{index}"))
                .h(self.track_height)
                .items_center()
                .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
                .child(
                    el()
                        .w(label_w)
                        .h_full()
                        .px(8.0)
                        .items_center()
                        .fill(c.surface_sunken)
                        .border_sides([0.0, 1.0, 0.0, 0.0], c.border_subtle)
                        .child(text(track_name.clone()).font(t.typography.caption).color(c.text_muted).truncate()),
                );
            let mut strip = el()
                .key(format!("{}-strip-{index}", self.key))
                .w(width)
                .h_full()
                .fill(if index % 2 == 0 { c.surface } else { c.surface_sunken });
            for clip in self.clips.iter().filter(|clip| clip.track == index) {
                let color = tone_color(t, clip.tone);
                let mut chip = row()
                    .key(format!("{}-clip-{}", self.key, key_slug(&clip.id)))
                    .absolute(clip.start * self.px_per_sec + 2.0, 6.0)
                    .w((clip.duration * self.px_per_sec - 4.0).max(16.0))
                    .h(self.track_height - 12.0)
                    .px(6.0)
                    .items_center()
                    .radius(t.radius.sm)
                    .fill(color.mix(c.surface, if t.dark { 0.62 } else { 0.76 }))
                    .border(1.0, color.alpha(0.6))
                    .child(text(clip.label.clone()).font(t.typography.caption).color(color.mix(c.text, 0.3)).truncate());
                if let Some(on_clip) = &self.on_clip {
                    chip = chip.preserve_focus_on_press(true).focusable(true).press_on_return();
                    chip = t.focus(chip.chain_on_press(on_clip(&clip.id)));
                }
                strip = strip.child(chip);
            }
            // Playhead line inside each lane.
            strip = strip.child(el().absolute(self.playhead * self.px_per_sec, 0.0).w(2.0).h_full().fill(c.danger.solid).a11y_hidden());
            lane = lane.child(strip);
            body = body.child(lane);
        }
        let header_row = row().key("header").w(label_w + width).h(24.0).items_center().border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle).child(
            el()
                .w(label_w)
                .h_full()
                .px(8.0)
                .items_center()
                .fill(c.surface_sunken)
                .child(text("Tracks".to_owned()).font(t.typography.caption).color(c.text_subtle)),
        ).child(ruler).child(
            el().key(format!("{}-playhead-cap", self.key))
                .absolute(label_w + self.playhead * self.px_per_sec - 4.0, 0.0)
                .size(8.0, 8.0)
                .radius(Radius::FULL)
                .fill(c.danger.solid)
                .shadow(1.0, 2.0, Color::BLACK.alpha(0.3))
                .a11y_hidden(),
        );
        let content = col().key("content").w(label_w + width).gap(0.0).child(header_row).child(body);
        let scroll_key = format!("{}-scroll", self.key);
        let viewport = row().key(&scroll_key).scroll_x().child(content);
        with_scroll_bar(viewport, &scroll_key, ScrollAxis::Horizontal, t)
            .key(self.key.clone())
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg)
    }
}

// ============================================================================================
// MediaViewer
// ============================================================================================

type ZoomFn = Rc<dyn Fn(f32) -> TxHandler>;
type PanFn = Rc<dyn Fn(f32, f32) -> TxHandler>;
type ResetFn = Rc<dyn Fn() -> TxHandler>;

/// Zoomable, pannable media viewer: wraps content in a clipped viewport with zoom controls and
/// drag-to-pan.
///
/// ```ignore
/// MediaViewer::new("preview", image_el)
///     .zoom(s.zoom)
///     .pan(s.pan)
///     .height(360.0)
///     .on_zoom(|s: &mut App, zoom, _: &mut Tx| s.zoom = zoom)
///     .on_pan(|s: &mut App, x, y, _: &mut Tx| s.pan = [x, y])
///     .build(&theme)
/// ```
pub struct MediaViewer {
    key: String,
    content: Option<El>,
    zoom: f32,
    pan: [f32; 2],
    min_zoom: f32,
    max_zoom: f32,
    height: f32,
    controls: bool,
    on_zoom: Option<ZoomFn>,
    on_pan: Option<PanFn>,
    on_reset: Option<ResetFn>,
}

impl MediaViewer {
    pub fn new(key: impl Into<String>, content: El) -> Self {
        Self {
            key: key.into(),
            content: Some(content),
            zoom: 1.0,
            pan: [0.0, 0.0],
            min_zoom: 0.25,
            max_zoom: 4.0,
            height: 320.0,
            controls: true,
            on_zoom: None,
            on_pan: None,
            on_reset: None,
        }
    }

    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = if zoom.is_finite() { zoom.clamp(self.min_zoom, self.max_zoom) } else { 1.0 };
        self
    }

    pub fn pan(mut self, x: f32, y: f32) -> Self {
        self.pan = [x, y];
        self
    }

    pub fn zoom_range(mut self, min: f32, max: f32) -> Self {
        self.min_zoom = min.clamp(0.1, 1.0);
        self.max_zoom = max.max(self.min_zoom);
        self.zoom = self.zoom.clamp(self.min_zoom, self.max_zoom);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(120.0);
        self
    }

    pub fn controls(mut self, controls: bool) -> Self {
        self.controls = controls;
        self
    }

    pub fn on_zoom<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_zoom = Some(Rc::new(move |zoom: f32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, zoom, tx))
        }));
        self
    }

    pub fn on_pan<S: 'static>(mut self, f: impl Fn(&mut S, f32, f32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_pan = Some(Rc::new(move |x: f32, y: f32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, x, y, tx))
        }));
        self
    }

    /// Called when the reset button or a double-click on the stage asks to restore zoom and pan.
    /// Without it, the reset button restores zoom to 100%.
    pub fn on_reset<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_reset = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        // The zoomable stage: content is scaled and offset inside a clipped, pannable viewport.
        let mut stage = el()
            .key(format!("{}-stage", self.key))
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .center();
        if let Some(content) = self.content {
            stage = stage.child(content.scale(self.zoom).offset(self.pan[0], self.pan[1]).transition(Transition::opacity()));
        }
        let mut viewport = el()
            .key(format!("{}-viewport", self.key))
            .w_full()
            .h(self.height)
            .fill(c.surface_sunken)
            .radius(t.radius.lg)
            .clip_rounded(t.radius.lg)
            .child(stage);
        if let Some(on_pan) = self.on_pan.clone() {
            let start = self.pan;
            let drag = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| {
                if d.phase != Phase::Move || (d.dx == 0.0 && d.dy == 0.0) {
                    return;
                }
                let nx = start[0] + d.dx;
                let ny = start[1] + d.dy;
                on_pan(nx, ny).call(state, tx);
            });
            viewport = viewport.on_drag_handler(drag).touch_drags_at_once();
        }
        let reset: Option<TxHandler> = match (&self.on_reset, &self.on_zoom) {
            (Some(factory), _) => Some(factory()),
            (None, Some(on_zoom)) => Some(on_zoom(1.0)),
            _ => None,
        };
        if let Some(handler) = reset.clone() {
            viewport = viewport.on_double_press(handler);
        }
        let mut root = col().key(self.key.clone()).w_full().gap(8.0).child(viewport);
        if self.controls {
            let mut bar = row().key("controls").gap(6.0).items_center();
            let zoom_btn = |icon: &'static Icon, label: String, next: f32, enabled: bool| -> El {
                let enabled = enabled && self.on_zoom.is_some();
                let mut acts = Acts::new();
                if enabled {
                    if let Some(on_zoom) = &self.on_zoom {
                        let handler: TxHandler = on_zoom(next);
                        acts.press_handler(handler);
                    }
                }
                let button = row()
                    .role("button")
                    .label(label)
                    .size(28.0, 28.0)
                    .center()
                    .radius(t.radius.sm)
                    .fill(c.surface)
                    .border(1.0, c.border)
                    .hover_fill(c.surface_hover)
                    .child(glyph(icon, 13.0, if enabled { c.text } else { c.text_disabled }));
                acts.apply(button.focusable(enabled).press_on_return(), enabled)
            };
            let step = 0.25;
            bar = bar
                .child(zoom_btn(&rune_icons::ZOOM_OUT, t.labels.zoom_out.clone(), (self.zoom - step).max(self.min_zoom), self.zoom > self.min_zoom).key(format!("{}-zoom-out", self.key)))
                .child(
                    text(format!("{:.0}%", self.zoom * 100.0))
                        .key(format!("{}-zoom-value", self.key))
                        .font(t.typography.small_strong)
                        .color(c.text_muted)
                        .min_w(48.0)
                        .align(rune::Align::Center),
                )
                .child(zoom_btn(&rune_icons::ZOOM_IN, t.labels.zoom_in.clone(), (self.zoom + step).min(self.max_zoom), self.zoom < self.max_zoom).key(format!("{}-zoom-in", self.key)))
                .child({
                    let mut acts = Acts::new();
                    if let Some(handler) = &reset {
                        acts.press_handler(handler.clone());
                    }
                    let button = row()
                        .role("button")
                        .label("Reset view")
                        .size(28.0, 28.0)
                        .center()
                        .radius(t.radius.sm)
                        .fill(c.surface)
                        .border(1.0, c.border)
                        .hover_fill(c.surface_hover)
                        .child(glyph(&rune_icons::REFRESH, 13.0, if reset.is_some() { c.text } else { c.text_disabled }));
                    acts.apply(button.focusable(reset.is_some()).press_on_return(), reset.is_some()).key(format!("{}-zoom-reset", self.key))
                });
            root = root.child(bar);
        }
        root
    }
}


#[cfg(test)]
mod editor_tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime};

    struct EditorState {
        code: TextEdit,
    }

    fn editor_view(s: &EditorState, _: &mut Cx<EditorState>) -> El {
        let t = Theme::dark();
        col().key("root").size(600.0, 300.0).child(
            CodeEditor::new("code", &s.code, "rust")
                .height(240.0)
                .on_edit(|s: &mut EditorState| &mut s.code)
                .build(&t),
        )
    }

    fn press(rt: &mut Runtime<EditorState>, t: &mut f64, key: Key, mods: Mods) {
        rt.key(KeyEvent { key, mods });
        for _ in 0..2 {
            *t += 1.0 / 60.0;
            rt.frame(*t);
        }
    }

    fn type_text(rt: &mut Runtime<EditorState>, t: &mut f64, text: &str) {
        for ch in text.chars() {
            press(rt, t, Key::Text(ch.to_string()), Mods::NONE);
        }
    }

    #[test]
    fn code_editor_auto_indents_expands_braces_and_pairs_brackets() {
        let mut rt = Runtime::new(EditorState { code: TextEdit::new("fn main() {}") }, editor_view, (600.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let input_path = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("input")).expect("code input").path;
        rt.click(&input_path);
        rt.frame(0.02);
        rt.update(|s, _| s.code.set_caret(11));
        rt.frame(0.03);
        let mut t = 0.03;
        press(&mut rt, &mut t, Key::Enter, Mods::NONE);
        assert_eq!(rt.state.code.text, "fn main() {\n    \n}", "Enter expands a brace pair into an indented block");
        assert_eq!(rt.state.code.range(), (16, 16), "the caret lands on the indented middle line");

        type_text(&mut rt, &mut t, "let v = (");
        assert_eq!(rt.state.code.text, "fn main() {\n    let v = ()\n}", "an opening bracket closes itself");
        type_text(&mut rt, &mut t, "1");
        type_text(&mut rt, &mut t, ");");
        assert_eq!(rt.state.code.text, "fn main() {\n    let v = (1);\n}", "typing the closer steps over the auto-paired one");

        press(&mut rt, &mut t, Key::Enter, Mods::NONE);
        assert_eq!(rt.state.code.text, "fn main() {\n    let v = (1);\n    \n}", "Enter keeps the line's indentation");
    }

    #[test]
    fn code_key_indents_and_outdents_selected_lines() {
        let mut edit = TextEdit::new("a\nb\nc");
        edit.set_selection(0, 3);
        assert!(code_key(&mut edit, &KeyEvent { key: Key::Tab, mods: Mods::NONE }, 2));
        assert_eq!(edit.text, "  a\n  b\nc");
        assert_eq!(edit.range(), (0, 7), "the selection still covers the indented lines");
        assert!(code_key(&mut edit, &KeyEvent { key: Key::Tab, mods: Mods::SHIFT }, 2));
        assert_eq!(edit.text, "a\nb\nc");

        let mut edit = TextEdit::new("    x");
        edit.set_caret(5);
        assert!(code_key(&mut edit, &KeyEvent { key: Key::Tab, mods: Mods::SHIFT }, 4));
        assert_eq!(edit.text, "x");
        assert_eq!(edit.range(), (1, 1), "the caret follows the removed indent");

        let mut edit = TextEdit::new("x");
        edit.set_caret(0);
        assert!(code_key(&mut edit, &KeyEvent { key: Key::Tab, mods: Mods::NONE }, 4));
        assert_eq!(edit.text, "    x");
        assert!(!code_key(&mut edit, &KeyEvent { key: Key::Tab, mods: Mods::CTRL }, 4), "command chords stay with the app");
    }
}

#[cfg(test)]
mod rich_text_tests {
    use super::*;

    #[test]
    fn rich_text_toolbar_toggles_marks_and_blocks_without_markup() {
        let mut edit = TextEdit::new("hello world").rich();
        edit.set_selection(0, 5);
        RichTextAction::Bold.apply(&mut edit);
        assert!(edit.has_mark(&Mark::Bold));
        assert!(RichTextAction::Bold.is_active(&edit));
        RichTextAction::Underline.apply(&mut edit);
        assert!(edit.has_mark(&Mark::Underline));
        RichTextAction::Bold.apply(&mut edit);
        assert!(!edit.has_mark(&Mark::Bold), "toggling again removes the mark");

        edit.set_caret(8);
        RichTextAction::Heading.apply(&mut edit);
        assert!(matches!(edit.current_block(), Block::Heading(_)));
        assert!(RichTextAction::Heading.is_active(&edit));
        RichTextAction::Quote.apply(&mut edit);
        assert_eq!(edit.current_block(), Block::Quote);
        assert!(RichTextAction::Quote.is_active(&edit));
        assert!(!RichTextAction::Heading.is_active(&edit));
        RichTextAction::BulletList.apply(&mut edit);
        assert!(RichTextAction::BulletList.is_active(&edit));
        RichTextAction::BulletList.apply(&mut edit);
        assert_eq!(edit.current_block(), Block::Paragraph, "toggling a block again returns to a paragraph");
        assert_eq!(edit.text, "hello world", "formatting never inserts markup into the text");
    }

    #[test]
    fn rich_text_loaded_from_html_exports_back() {
        let edit = TextEdit::from_html("<h2>Title</h2><p><b>Bold</b> and <i>italic</i> with <a href=\"https://example.com\">link</a></p><ul><li>item</li></ul>");
        assert!(edit.is_rich());
        assert_eq!(edit.text, "Title\nBold and italic with link\nitem");
        let html = edit.to_html();
        assert!(html.contains("<strong>Bold</strong>"), "bold mark survives the round trip: {html}");
        assert!(html.contains("<em>italic</em>"), "italic mark survives: {html}");
        assert!(html.contains("<a href=\"https://example.com\">link</a>"), "link survives: {html}");
    }
}

#[cfg(test)]
mod polish_tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    struct Cut {
        playhead: f32,
    }

    fn timeline_view(s: &Cut, _: &mut Cx<Cut>) -> El {
        let t = Theme::dark();
        let clips = [TimelineClip::new("a", 0, 0.0, 3.0, "Intro"), TimelineClip::new("b", 0, 4.0, 2.0, "Outro")];
        col().key("root").size(520.0, 240.0).padding(16.0).child(
            TimelineEditor::new("tl", &clips, 10.0)
                .tracks(["Video"])
                .playhead(s.playhead)
                .zoom(20.0)
                .on_seek(|s: &mut Cut, secs, _| s.playhead = secs)
                .build(&t),
        )
    }

    #[test]
    fn timeline_ruler_click_and_drag_seeks() {
        let mut rt = Runtime::new(Cut { playhead: 0.0 }, timeline_view, (520.0, 240.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let seek = rt.presented("tl-seek").expect("ruler seek strip").0;
        let cy = seek[1] + seek[3] * 0.5;
        let two_secs = seek[0] + 40.0;
        rt.pointer_move(two_secs, cy);
        rt.pointer_down(two_secs, cy);
        rt.pointer_up(two_secs, cy);
        rt.frame(2.0 / 60.0);
        rt.frame(3.0 / 60.0);
        assert!((rt.state.playhead - 2.0).abs() < 0.3, "clicking the ruler seeks: {}", rt.state.playhead);

        rt.pointer_move(two_secs, cy);
        rt.pointer_down(two_secs, cy);
        rt.pointer_move(seek[0] + 120.0, cy);
        rt.frame(4.0 / 60.0);
        rt.pointer_up(seek[0] + 120.0, cy);
        rt.frame(5.0 / 60.0);
        rt.frame(6.0 / 60.0);
        assert!((rt.state.playhead - 6.0).abs() < 0.3, "dragging the ruler scrubs: {}", rt.state.playhead);
        let cap = rt.presented("tl-playhead-cap").expect("playhead cap").0;
        assert!(
            (cap[0] + cap[2] * 0.5 - (seek[0] + 120.0)).abs() < 2.0,
            "the playhead cap follows the seek: cap {cap:?}, seek {seek:?}"
        );
    }

    struct View {
        zoom: f32,
        pan: [f32; 2],
    }

    fn media_view(s: &View, _: &mut Cx<View>) -> El {
        let t = Theme::dark();
        col().key("root").size(460.0, 280.0).padding(16.0).child(
            MediaViewer::new("mv", el().size(160.0, 100.0).fill(t.colors.accent_soft))
                .height(160.0)
                .zoom(s.zoom)
                .pan(s.pan[0], s.pan[1])
                .on_zoom(|s: &mut View, zoom, _| s.zoom = zoom)
                .on_pan(|s: &mut View, x, y, _| s.pan = [x, y])
                .on_reset(|s: &mut View, _| {
                    s.zoom = 1.0;
                    s.pan = [0.0, 0.0];
                })
                .build(&t),
        )
    }

    #[test]
    fn media_viewer_reset_restores_zoom_and_pan() {
        let mut rt = Runtime::new(View { zoom: 2.0, pan: [24.0, -12.0] }, media_view, (460.0, 280.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.click("mv-zoom-reset");
        rt.frame(0.05);
        assert_eq!((rt.state.zoom, rt.state.pan), (1.0, [0.0, 0.0]), "the reset button restores zoom and pan");

        rt.update(|s, _| {
            s.zoom = 1.5;
            s.pan = [10.0, 6.0];
        });
        rt.frame(0.1);
        let vp = rt.presented("mv-viewport").expect("viewport").0;
        let (x, y) = (vp[0] + vp[2] * 0.5, vp[1] + vp[3] * 0.5);
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.13);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.16);
        assert_eq!((rt.state.zoom, rt.state.pan), (1.0, [0.0, 0.0]), "double-clicking the stage resets zoom and pan");
    }
}
