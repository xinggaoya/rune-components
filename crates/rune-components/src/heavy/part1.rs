
use super::*;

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
    pub(super) key: String,
    pub(super) edit: &'a TextEdit,
    pub(super) language: Option<String>,
    pub(super) height: f32,
    pub(super) line_numbers: bool,
    pub(super) read_only: bool,
    pub(super) label: Option<String>,
    pub(super) indent: Rc<Cell<usize>>,
    pub(super) folding: bool,
    pub(super) fold_toggle: Option<Rc<dyn Fn(usize, usize) -> TxHandler>>,
    pub(super) edits: EditActs,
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
            folding: true,
            fold_toggle: None,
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

    /// Shows fold markers on brace blocks and hides collapsed bodies (default `true`).
    pub fn folding(mut self, folding: bool) -> Self {
        self.folding = folding;
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens_edit = lens.clone();
        self.edits.edit(move |s: &mut S| lens_edit(s));
        let indent = self.indent.clone();
        let lens_key = lens.clone();
        self.edits.key(move |s: &mut S, key: &KeyEvent, _tx: &mut Tx| code_key(lens_key(s), key, indent.get()));
        let lens_fold = lens.clone();
        self.fold_toggle = Some(Rc::new(move |start: usize, end: usize| {
            let lens = lens_fold.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                let edit = lens(s);
                let mut ranges = edit.concealed().to_vec();
                if let Some(pos) = ranges.iter().position(|r| r.start == start && r.end == end) {
                    ranges.remove(pos);
                } else {
                    ranges.push(start..end);
                }
                edit.set_concealed(ranges);
                tx.instant();
            })
        }));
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
        let style = t.typography.mono;
        let line_h = style.line_px();
        let folds = if self.folding { detect_code_folds(&code) } else { Vec::new() };
        let concealed = self.edit.concealed().to_vec();
        let line_offsets = code_line_offsets(&code);
        let mut gutter = col().key("gutter").w(52.0).py(12.0).pl(4.0).pr(8.0).items_end().gap(0.0).fill(c.surface_sunken).a11y_hidden();
        for (line_idx, line_start) in line_offsets.iter().enumerate() {
            let line_end = line_offsets.get(line_idx + 1).copied().unwrap_or(code.len() + 1);
            let hidden = concealed.iter().any(|r| r.start <= *line_start && *line_start < r.end && r.end >= line_end);
            if hidden {
                continue;
            }
            let mut row_el = row().key(format!("gutter-row-{line_idx}")).h(line_h).items_center().gap(3.0);
            let fold = folds.iter().find(|(open_line, _, _)| *open_line == line_idx).copied();
            if let Some((_, start, end)) = fold {
                let folded = concealed.iter().any(|r| r.start == start && r.end == end);
                let chevron = if folded { &rune_icons::CHEVRON_RIGHT } else { &rune_icons::CHEVRON_DOWN };
                let mut button = row()
                    .key(format!("fold-{line_idx}"))
                    .role("button")
                    .label(if folded { t.labels.expand.clone() } else { t.labels.collapse.clone() })
                    .expanded(!folded)
                    .size(14.0, 14.0)
                    .center()
                    .radius(t.radius.xs)
                    .child(glyph(chevron, 10.0, c.text_subtle));
                if let Some(factory) = &self.fold_toggle {
                    button = button.focusable(true).press_on_return().chain_on_press(factory(start, end));
                    button = t.focus(button);
                } else {
                    button = button.disabled(true);
                }
                row_el = row_el.child(button);
            } else {
                row_el = row_el.child(el().size(14.0, 14.0));
            }
            row_el = row_el.child(text((line_idx + 1).to_string()).font(style).color(c.text_subtle));
            gutter = gutter.child(row_el);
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
            .label_opt(self.label.clone().or_else(|| Some(t.labels.code_editor.clone())))
            .read_only(self.read_only)
            .with_edits(self.edits)
            .build();
        let mut content = row().key("body").w_full().items_start().gap(0.0);
        if self.line_numbers {
            content = content.child(gutter);
        }
        content = content.child(field.grow(1.0).min_w(0.0));
        let scroll_key = format!("{}-code-scroll", self.key);
        let viewport = col().key(&scroll_key).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_x().child(content);
        col()
            .key(self.key.clone())
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border)
            .clip_rounded(t.radius.lg)
            .focus_within_ring(1.0, -1.0, c.border_focus)
            .child(with_scroll_bar(viewport, &scroll_key, ScrollAxis::Both, t).w_full().h_full())
            .h(self.height)
            .overflow_hidden_or_clip()
    }
}

fn code_line_offsets(code: &str) -> Vec<usize> {
    let mut offsets = vec![0];
    for (idx, byte) in code.bytes().enumerate() {
        if byte == b'\n' && idx + 1 < code.len() {
            offsets.push(idx + 1);
        }
    }
    offsets
}

fn detect_code_folds(code: &str) -> Vec<(usize, usize, usize)> {
    let offsets = code_line_offsets(code);
    let lines: Vec<&str> = code.split('\n').collect();
    let mut folds = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for (line_idx, line) in lines.iter().enumerate() {
        let mut in_string: Option<char> = None;
        let mut escaped = false;
        let mut chars = line.chars().peekable();
        while let Some(ch) = chars.next() {
            if let Some(quote) = in_string {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == quote {
                    in_string = None;
                }
                continue;
            }
            if ch == '/' && chars.peek() == Some(&'/') {
                break;
            }
            match ch {
                '"' | '\'' | '\x60' => in_string = Some(ch),
                '{' => stack.push(line_idx),
                '}' => {
                    if let Some(open) = stack.pop()
                        && line_idx > open + 1 {
                            let start = offsets.get(open + 1).copied().unwrap_or(code.len());
                            let end = offsets.get(line_idx).copied().unwrap_or(code.len());
                            if end > start {
                                folds.push((open, start, end));
                            }
                        }
                }
                _ => {}
            }
        }
    }
    folds
}
pub(super) fn code_line_start(text: &str, pos: usize) -> usize {
    text[..pos].rfind('\n').map_or(0, |i| i + 1)
}

pub(super) fn code_leading_ws(line: &str) -> &str {
    let n = line.len() - line.trim_start_matches([' ', '\t']).len();
    &line[..n]
}

pub(super) fn code_outdent_line(edit: &mut TextEdit, unit_len: usize) {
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

pub(super) fn code_indent_lines(edit: &mut TextEdit, unit: &str, outdent: bool) -> bool {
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

pub(super) fn code_newline(edit: &mut TextEdit, unit: &str) {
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

pub(super) fn code_text(edit: &mut TextEdit, typed: &str) -> bool {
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

pub(super) fn code_key(edit: &mut TextEdit, key: &KeyEvent, indent: usize) -> bool {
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

pub(super) trait ClipHelper {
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

#[cfg(test)]
mod fold_tests {
    use super::*;

    #[test]
    fn detects_multiline_brace_folds_and_skips_single_line_blocks() {
        let code = "fn main() {\n    if true { work(); }\n    run();\n}\n";
        let folds = detect_code_folds(code);
        assert_eq!(folds.len(), 1);
        assert_eq!(folds[0].0, 0);
        let concealed = &code[folds[0].1..folds[0].2];
        assert!(concealed.contains("if true"));
        assert!(concealed.contains("run()"));
        assert!(!concealed.contains("fn main"));
    }
}
