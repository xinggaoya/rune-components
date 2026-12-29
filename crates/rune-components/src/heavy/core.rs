
use super::*;

pub(super) fn tone_color(t: &Theme, tone: Tone) -> Color {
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
    pub(super) diff: String,
    pub(super) line_numbers: bool,
    pub(super) wrap: bool,
    pub(super) split: bool,
    pub(super) max_height: Option<f32>,
    pub(super) key: Option<String>,
}

impl DiffView {
    pub fn new(diff: impl Into<String>) -> Self {
        Self { diff: diff.into(), line_numbers: true, wrap: false, split: false, max_height: None, key: None }
    }

    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Shows removed and added lines side by side (default false: unified).
    pub fn split(mut self, split: bool) -> Self {
        self.split = split;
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
            } else if line.strip_prefix('-').is_some() {
                old_no += 1;
                ('-', old_no.to_string(), String::new())
            } else if line.starts_with(' ') || line.is_empty() {
                old_no += 1;
                new_no += 1;
                (' ', old_no.to_string(), new_no.to_string())
            } else {
                ('m', String::new(), String::new())
            };
            if self.split && matches!(kind, '+' | '-' | ' ') {
                let content = match kind {
                    '+' => line.strip_prefix('+').unwrap_or(line),
                    '-' => line.strip_prefix('-').unwrap_or(line),
                    _ => line.strip_prefix(' ').unwrap_or(line),
                };
                let left_fill = if kind == '-' { c.danger.bg } else { Color::TRANSPARENT };
                let right_fill = if kind == '+' { c.success.bg } else { Color::TRANSPARENT };
                let left_ink = if kind == '-' { c.danger.fg } else { c.text };
                let right_ink = if kind == '+' { c.success.fg } else { c.text };
                let num_style = t.typography.caption;
                let mut left = row().key(format!("split-left-{index}")).w_frac(0.5).min_w(0.0).min_h(22.0).items_start().fill(left_fill);
                let mut right = row().key(format!("split-right-{index}")).w_frac(0.5).min_w(0.0).min_h(22.0).items_start().fill(right_fill);
                if self.line_numbers {
                    if kind != '+' {
                        left = left.child(text(old_label.clone()).font(num_style).color(c.text_subtle).w(38.0).pr(6.0).align(rune::Align::End));
                    } else {
                        left = left.child(el().w(38.0));
                    }
                    if kind != '-' {
                        right = right.child(text(new_label.clone()).font(num_style).color(c.text_subtle).w(38.0).pr(6.0).align(rune::Align::End));
                    } else {
                        right = right.child(el().w(38.0));
                    }
                }
                if kind != '+' {
                    let mut text_el = text(content.to_owned()).font(t.typography.mono).color(left_ink).padding(0.0).pl(6.0).pr(8.0).grow(1.0).min_w(0.0);
                    if self.wrap {
                        text_el = text_el.wrap();
                    }
                    left = left.child(text_el);
                }
                if kind != '-' {
                    let mut text_el = text(content.to_owned()).font(t.typography.mono).color(right_ink).padding(0.0).pl(6.0).pr(8.0).grow(1.0).min_w(0.0);
                    if self.wrap {
                        text_el = text_el.wrap();
                    }
                    right = right.child(text_el);
                }
                body = body.child(
                    row()
                        .key(format!("line-{index}"))
                        .w_full()
                        .min_h(22.0)
                        .items_start()
                        .child(left)
                        .child(el().w(1.0).h_full().fill(c.border_subtle).a11y_hidden())
                        .child(right),
                );
                continue;
            }
            let (fill, ink, marker, content) = match kind {
                '+' => (c.success.bg, c.success.fg, "+", line.strip_prefix('+').unwrap_or(line)),
                '-' => (c.danger.bg, c.danger.fg, "-", line.strip_prefix('-').unwrap_or(line)),
                'h' => (c.accent_soft, c.text_accent, "@", line),
                'm' => (c.surface_sunken, c.text_muted, " ", line),
                _ => (Color::TRANSPARENT, c.text, " ", line.strip_prefix(' ').unwrap_or(line)),
            };
            let mut line_el = row().key(format!("line-{index}")).w_full().min_h(22.0).items_start().fill(fill);
            if self.line_numbers {
                let num_style = t.typography.caption;
                line_el = line_el
                    .child(text(old_label).font(num_style).color(c.text_subtle).w(38.0).pr(6.0).align(rune::Align::End))
                    .child(text(new_label).font(num_style).color(c.text_subtle).w(38.0).pr(6.0).align(rune::Align::End));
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
        if let Some((start, style)) = open.take()
            && end > start {
                let mut span = Span::new(start, end);
                if style.bold {
                    span = span.bold();
                }
                if let Some(color) = style.color {
                    span = span.color(color);
                }
                spans.push(span);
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
    pub(super) text: String,
    pub(super) line_numbers: bool,
    pub(super) wrap: bool,
    pub(super) filter: Option<String>,
    pub(super) search: Option<String>,
    pub(super) max_height: Option<f32>,
    pub(super) key: Option<String>,
}

impl AnsiLog {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), line_numbers: true, wrap: true, filter: None, search: None, max_height: None, key: None }
    }

    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Keeps only lines containing `query` (case-insensitive).
    pub fn filter(mut self, query: impl Into<String>) -> Self {
        self.filter = Some(query.into());
        self
    }

    /// Keeps only matching lines for a search query (case-insensitive).
    pub fn search(mut self, query: impl Into<String>) -> Self {
        self.search = Some(query.into());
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
        let filter = self.filter.as_deref().map(str::to_lowercase);
        let search = self.search.as_deref().map(str::to_lowercase);
        let mut shown = 0usize;
        for (index, line) in self.text.lines().enumerate() {
            let lower = line.to_lowercase();
            if filter.as_deref().is_some_and(|q| !lower.contains(q)) || search.as_deref().is_some_and(|q| !lower.contains(q)) {
                continue;
            }
            let (plain, spans) = ansi_spans(line, t);
            let mut line_el = row().key(format!("log-line-{index}")).w_full().gap(8.0).items_start();
            if self.line_numbers {
                line_el = line_el.child(
                    text((index + 1).to_string())
                        .font(t.typography.caption)
                        .color(c.text_subtle)
                        .w(28.0)
                        .align(rune::Align::End),
                );
            }
            let mut content = text(plain).font(t.typography.mono).color(c.text).spans(spans).grow(1.0).min_w(0.0);
            if self.wrap {
                content = content.wrap();
            }
            body = body.child(line_el.child(content));
            shown += 1;
        }
        if shown == 0 && (filter.is_some() || search.is_some()) {
            body = body.child(text(t.labels.no_matches.clone()).font(t.typography.small).color(c.text_subtle).padding(4.0));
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
