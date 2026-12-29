
use super::*;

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
    pub(super) source: String,
    pub(super) options: MarkdownOptions,
    pub(super) key: Option<String>,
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
            if self.options.headings
                && let Some((level, content)) = parse_heading(trimmed) {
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

pub(super) fn parse_heading(line: &str) -> Option<(usize, &str)> {
    let hashes = line.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
        Some((hashes, line[hashes..].trim()))
    } else {
        None
    }
}

pub(super) fn list_marker(line: &str) -> Option<(bool, &str)> {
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

pub(super) fn is_table_separator(line: &str) -> bool {
    line.starts_with('|') && line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

pub(super) fn split_table_row(line: &str) -> Vec<String> {
    line.trim().trim_matches('|').split('|').map(|cell| cell.trim().to_owned()).collect()
}

pub(super) fn render_table(t: &Theme, key: &str, header: &[String], rows: &[Vec<String>]) -> El {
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
pub(super) fn parse_inline(source: &str, t: &Theme) -> (String, usize, Vec<Span>) {
    let c = &t.colors;
    let mut plain = String::new();
    let mut spans: Vec<Span> = Vec::new();
    let bytes = source.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let rest = &source[i..];
        if let Some(after) = rest.strip_prefix('`')
            && let Some(end) = after.find('`') {
                let start = plain.len();
                plain.push_str(&after[..end]);
                spans.push(Span::new(start, plain.len()).mono().color(c.accent));
                i += end + 2;
                continue;
            }
        if let Some(after) = rest.strip_prefix("**")
            && let Some(end) = after.find("**") {
                let start = plain.len();
                plain.push_str(&after[..end]);
                spans.push(Span::new(start, plain.len()).weight(700.0));
                i += end + 4;
                continue;
            }
        if rest.starts_with('[')
            && let Some(close) = rest.find("](")
                && let Some(end) = rest[close + 2..].find(')') {
                    let start = plain.len();
                    plain.push_str(&rest[1..close]);
                    spans.push(Span::new(start, plain.len()).color(c.text_accent).underline(c.text_accent));
                    i += close + 2 + end + 1;
                    continue;
                }
        if rest.starts_with('*') && !rest.starts_with("**")
            && let Some(end) = rest[1..].find('*') {
                let start = plain.len();
                plain.push_str(&rest[1..1 + end]);
                spans.push(Span::new(start, plain.len()).italic());
                i += end + 2;
                continue;
            }
        let ch = rest.chars().next().unwrap_or(' ');
        plain.push(ch);
        i += ch.len_utf8();
    }
    (plain, 0, spans)
}

/// Builds a `text` element with spans for inline `code`, **bold**, *italic* and [links](url).
pub(super) fn inline_text(source: &str, style: TextStyle, t: &Theme) -> El {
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
