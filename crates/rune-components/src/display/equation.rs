//! Native lightweight math renderer for common TeX-style expressions.
//!
//! Supports variables (italic), numbers/operators (upright), `^` / `_` scripts, `\frac{a}{b}`,
//! `\sqrt{x}`, `\text{…}` / `\mathrm{…}`, `\left` / `\right` delimiters, spacing commands
//! (`\,`, `\;`, `\quad`) and common Greek letters, operators and function names. It is a
//! practical subset of TeX, not a full LaTeX engine.

use rune::{Color, El, TextStyle, col, el, row, text};
use rune_tokens::{Theme, Tone};

/// Inline or display math built from a TeX-like expression.
///
/// ```ignore
/// Equation::new(r"E = mc^2").build(&theme)
/// Equation::new(r"\frac{-b \pm \sqrt{b^2 - 4ac}}{2a}").display(true).build(&theme)
/// ```
pub struct Equation {
    tex: String,
    display: bool,
    font: Option<TextStyle>,
    tone: Option<Tone>,
    key: Option<String>,
}

impl Equation {
    pub fn new(tex: impl Into<String>) -> Self {
        Self { tex: tex.into(), display: false, font: None, tone: None, key: None }
    }

    /// Display mode: larger type, centered in the available width (default inline).
    pub fn display(mut self, display: bool) -> Self {
        self.display = display;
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

    pub fn build(self, t: &Theme) -> El {
        let base = self.font.unwrap_or(if self.display { t.typography.title } else { t.typography.body });
        let ink = match self.tone {
            None | Some(Tone::Neutral) => t.colors.text,
            Some(tone) => t.tone(tone).fg,
        };
        let ctx = RenderCtx { font: base, size: base.size, color: ink };
        let nodes = Parser::new(&self.tex).parse_all();
        let math = render_nodes(&nodes, &ctx);
        let mut root = if self.display {
            row().w_full().justify_center().items_center()
        } else {
            row().items_center()
        };
        root = root
            .role("math")
            .label(self.tex.clone())
            .key(self.key.unwrap_or_else(|| "equation".to_owned()))
            .child(math);
        root
    }
}

#[derive(Clone)]
struct RenderCtx {
    font: TextStyle,
    size: f32,
    color: Color,
}

impl RenderCtx {
    fn scaled(&self, factor: f32) -> RenderCtx {
        RenderCtx { font: self.font, size: (self.size * factor).max(7.0), color: self.color }
    }

    fn font_at(&self, size: f32) -> TextStyle {
        TextStyle { size, ..self.font }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Node {
    Text(String, bool),
    Space(f32),
    Row(Vec<Node>),
    Fraction(Box<Node>, Box<Node>),
    Sqrt(Box<Node>),
    Script { base: Box<Node>, sup: Option<Box<Node>>, sub: Option<Box<Node>> },
}

fn render_nodes(nodes: &[Node], ctx: &RenderCtx) -> El {
    let mut row = row().items_center().gap(0.0);
    for node in nodes {
        row = row.child(render_node(node, ctx));
    }
    row
}

fn render_node(node: &Node, ctx: &RenderCtx) -> El {
    match node {
        Node::Text(content, italic) => {
            let font = ctx.font_at(ctx.size);
            let font = if *italic { font.italic() } else { font };
            text(content.clone()).font(font).color(ctx.color)
        }
        Node::Space(factor) => el().w((ctx.size * factor).max(0.0)),
        Node::Row(nodes) => render_nodes(nodes, ctx),
        Node::Fraction(num, den) => {
            let inner = ctx.scaled(0.92);
            col()
                .gap(2.0)
                .children([
                    row().justify_center().child(render_node(num, &inner)),
                    el().h(1.2).fill(ctx.color),
                    row().justify_center().child(render_node(den, &inner)),
                ])
                .px(3.0)
        }
        Node::Sqrt(inner) => row()
            .items_end()
            .gap(0.5)
            .child(text("√").font(ctx.font_at(ctx.size * 1.15)).color(ctx.color))
            .child(
                row()
                    .border_sides([1.2, 0.0, 0.0, 0.0], ctx.color)
                    .pt(3.0)
                    .px(3.0)
                    .child(render_node(inner, ctx)),
            ),
        Node::Script { base, sup, sub } => {
            let small = ctx.scaled(0.68);
            let mut scripts = col().gap(0.0).items_start();
            if let Some(sup) = sup {
                scripts = scripts.child(render_node(sup, &small).mt(-ctx.size * 0.42));
            }
            if let Some(sub) = sub {
                let offset = if scripts_has_sup(node) { 0.0 } else { ctx.size * 0.34 };
                scripts = scripts.child(render_node(sub, &small).mt(offset));
            }
            row().items_start().gap(0.5).child(render_node(base, ctx)).child(scripts)
        }
    }
}

fn scripts_has_sup(node: &Node) -> bool {
    matches!(node, Node::Script { sup: Some(_), .. })
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(source: &str) -> Self {
        Self { chars: source.chars().collect(), pos: 0 }
    }

    fn parse_all(&mut self) -> Vec<Node> {
        self.parse_sequence(None)
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        Some(ch)
    }

    fn skip_spaces(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
            self.pos += 1;
        }
    }

    fn parse_sequence(&mut self, stop: Option<char>) -> Vec<Node> {
        let mut nodes: Vec<Node> = Vec::new();
        while let Some(ch) = self.peek() {
            if Some(ch) == stop {
                self.pos += 1;
                break;
            }
            match ch {
                '}' => {
                    self.pos += 1;
                    break;
                }
                '^' | '_' => {
                    self.pos += 1;
                    let sup = ch == '^';
                    let script = self.parse_argument();
                    let base = nodes.pop().unwrap_or(Node::Row(Vec::new()));
                    let merged = match base {
                        Node::Script { base, sup: s, sub: b } => {
                            let new_sup = if sup { Some(Box::new(script.clone())) } else { s };
                            let new_sub = if sup { b } else { Some(Box::new(script.clone())) };
                            Node::Script { base, sup: new_sup, sub: new_sub }
                        }
                        other => {
                            if sup {
                                Node::Script { base: Box::new(other), sup: Some(Box::new(script)), sub: None }
                            } else {
                                Node::Script { base: Box::new(other), sup: None, sub: Some(Box::new(script)) }
                            }
                        }
                    };
                    nodes.push(merged);
                }
                '{' => {
                    self.pos += 1;
                    let group = self.parse_sequence(Some('}'));
                    nodes.push(Node::Row(group));
                }
                '\\' => {
                    self.pos += 1;
                    self.parse_command(&mut nodes);
                }
                _ => {
                    self.pos += 1;
                    self.push_char(ch, &mut nodes);
                }
            }
        }
        nodes
    }

    fn parse_argument(&mut self) -> Node {
        self.skip_spaces();
        match self.peek() {
            Some('{') => {
                self.pos += 1;
                Node::Row(self.parse_sequence(Some('}')))
            }
            Some('\\') => {
                self.pos += 1;
                let mut nodes = Vec::new();
                self.parse_command(&mut nodes);
                if nodes.len() == 1 {
                    nodes.pop().unwrap_or(Node::Row(Vec::new()))
                } else {
                    Node::Row(nodes)
                }
            }
            Some(ch) => {
                self.pos += 1;
                literal_node(ch)
            }
            None => Node::Row(Vec::new()),
        }
    }

    fn parse_command(&mut self, nodes: &mut Vec<Node>) {
        let mut name = String::new();
        if matches!(self.peek(), Some(c) if c.is_ascii_alphabetic()) {
            while matches!(self.peek(), Some(c) if c.is_ascii_alphabetic()) {
                name.push(self.next().unwrap_or_default());
            }
        } else if let Some(ch) = self.next() {
            name.push(ch);
        }
        let name_lower = name.to_lowercase();
        match name_lower.as_str() {
            "frac" | "dfrac" | "tfrac" => {
                let num = self.parse_argument();
                let den = self.parse_argument();
                nodes.push(Node::Fraction(Box::new(num), Box::new(den)));
            }
            "sqrt" => {
                nodes.push(Node::Sqrt(Box::new(self.parse_argument())));
            }
            "text" | "mathrm" | "operatorname" | "mathbf" | "textbf" => {
                let raw = self.read_raw_group();
                nodes.push(Node::Text(raw, false));
            }
            "left" | "right" => {
                self.skip_spaces();
                let delim = self.parse_delimiter();
                if let Some(delim) = delim {
                    nodes.push(Node::Text(delim, false));
                }
            }
            "," => nodes.push(Node::Space(0.14)),
            ";" | ":" => nodes.push(Node::Space(0.22)),
            "!" => {}
            "quad" => nodes.push(Node::Space(0.9)),
            "qquad" => nodes.push(Node::Space(1.5)),
            " " => nodes.push(Node::Space(0.3)),
            "\\" => nodes.push(Node::Space(0.0)),
            _ => {
                if let Some(sym) = symbol(&name).or_else(|| symbol(&name_lower)) {
                    if is_relation(sym) {
                        self.push_operator(sym, nodes);
                    } else {
                        nodes.push(Node::Text(sym.to_owned(), false));
                    }
                } else if let Some(sym) = greek(&name) {
                    nodes.push(Node::Text(sym.to_owned(), true));
                } else if is_function(&name_lower) {
                    nodes.push(Node::Text(name_lower, false));
                    nodes.push(Node::Space(0.18));
                } else if !name.is_empty() {
                    nodes.push(Node::Text(name, false));
                }
            }
        }
    }

    fn read_raw_group(&mut self) -> String {
        self.skip_spaces();
        if self.peek() != Some('{') {
            return self.next().map(String::from).unwrap_or_default();
        }
        self.pos += 1;
        let mut depth = 1usize;
        let mut out = String::new();
        while let Some(ch) = self.next() {
            match ch {
                '{' => {
                    depth += 1;
                    out.push(ch);
                }
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                    out.push(ch);
                }
                _ => out.push(ch),
            }
        }
        out
    }

    fn parse_delimiter(&mut self) -> Option<String> {
        match self.peek() {
            Some('\\') => {
                self.pos += 1;
                let ch = self.next()?;
                Some(ch.to_string())
            }
            Some('.') => {
                self.pos += 1;
                None
            }
            Some(ch @ ('(' | ')' | '[' | ']' | '|' | '/')) => {
                self.pos += 1;
                Some(ch.to_string())
            }
            _ => None,
        }
    }

    fn push_operator(&self, symbol: &str, nodes: &mut Vec<Node>) {
        let unary = matches!(symbol, "+" | "-" | "±" | "∓")
            && (nodes.is_empty()
                || matches!(nodes.last(), Some(Node::Text(prev, _)) if is_operator(prev.chars().next().unwrap_or_default()) || matches!(prev.as_str(), "(" | "[" | "{" | "|")));
        if !unary && !matches!(nodes.last(), Some(Node::Space(_))) {
            nodes.push(Node::Space(0.22));
        }
        nodes.push(Node::Text(symbol.to_owned(), false));
        nodes.push(Node::Space(0.22));
    }

    fn push_char(&mut self, ch: char, nodes: &mut Vec<Node>) {
        if ch.is_whitespace() || ch == '&' {
            return;
        }
        if is_operator(ch) {
            self.push_operator(&ch.to_string(), nodes);
            return;
        }
        if ch.is_ascii_digit() || matches!(ch, '.' | ',') {
            if let Some(Node::Text(prev, false)) = nodes.last_mut()
                && prev.chars().last().is_some_and(|c| c.is_ascii_digit() || c == '.' || c == ',')
            {
                prev.push(ch);
                return;
            }
            nodes.push(Node::Text(ch.to_string(), false));
            return;
        }
        if ch.is_ascii_alphabetic() {
            if let Some(Node::Text(prev, true)) = nodes.last_mut() {
                prev.push(ch);
                return;
            }
            nodes.push(Node::Text(ch.to_string(), true));
            return;
        }
        nodes.push(literal_node(ch));
    }
}

fn literal_node(ch: char) -> Node {
    let italic = ch.is_ascii_alphabetic();
    Node::Text(ch.to_string(), italic)
}

fn is_operator(ch: char) -> bool {
    matches!(ch, '+' | '-' | '=' | '<' | '>' | '±' | '×' | '÷' | '≤' | '≥' | '≠' | '≈' | '→')
}

fn is_relation(sym: &str) -> bool {
    matches!(
        sym,
        "×" | "·" | "÷" | "±" | "∓" | "≤" | "≥" | "≠" | "≈" | "≡" | "∼" | "∝" | "→" | "←" | "↔" | "⇒" | "⇐"
            | "⇔" | "∈" | "∉" | "⊂" | "⊆" | "⊃" | "∪" | "∩"
    )
}

fn is_function(name: &str) -> bool {
    matches!(
        name,
        "sin" | "cos" | "tan" | "cot" | "sec" | "csc" | "arcsin" | "arccos" | "arctan" | "sinh" | "cosh" | "tanh"
            | "log" | "ln" | "exp" | "lim" | "max" | "min" | "sup" | "inf" | "det" | "gcd" | "mod" | "deg"
    )
}

fn greek(name: &str) -> Option<&'static str> {
    Some(match name {
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "epsilon" => "ε",
        "zeta" => "ζ",
        "eta" => "η",
        "theta" => "θ",
        "iota" => "ι",
        "kappa" => "κ",
        "lambda" => "λ",
        "mu" => "μ",
        "nu" => "ν",
        "xi" => "ξ",
        "pi" => "π",
        "rho" => "ρ",
        "sigma" => "σ",
        "tau" => "τ",
        "upsilon" => "υ",
        "phi" => "φ",
        "chi" => "χ",
        "psi" => "ψ",
        "omega" => "ω",
        "Gamma" => "Γ",
        "Delta" => "Δ",
        "Theta" => "Θ",
        "Lambda" => "Λ",
        "Xi" => "Ξ",
        "Pi" => "Π",
        "Sigma" => "Σ",
        "Phi" => "Φ",
        "Psi" => "Ψ",
        "Omega" => "Ω",
        _ => return None,
    })
}

fn symbol(name: &str) -> Option<&'static str> {
    Some(match name {
        "times" => "×",
        "cdot" => "·",
        "div" => "÷",
        "pm" => "±",
        "mp" => "∓",
        "le" | "leq" => "≤",
        "ge" | "geq" => "≥",
        "ne" | "neq" => "≠",
        "approx" => "≈",
        "equiv" => "≡",
        "sim" => "∼",
        "propto" => "∝",
        "to" | "rightarrow" => "→",
        "leftarrow" => "←",
        "leftrightarrow" => "↔",
        "Rightarrow" => "⇒",
        "Leftarrow" => "⇐",
        "Leftrightarrow" => "⇔",
        "infty" => "∞",
        "sum" => "∑",
        "prod" => "∏",
        "int" => "∫",
        "oint" => "∮",
        "partial" => "∂",
        "nabla" => "∇",
        "in" => "∈",
        "notin" => "∉",
        "subset" => "⊂",
        "subseteq" => "⊆",
        "supset" => "⊃",
        "cup" => "∪",
        "cap" => "∩",
        "forall" => "∀",
        "exists" => "∃",
        "emptyset" => "∅",
        "ldots" | "dots" => "…",
        "cdots" => "⋯",
        "angle" => "∠",
        "perp" => "⊥",
        "parallel" => "∥",
        "degree" => "°",
        "prime" => "′",
        "star" => "⋆",
        "ast" => "∗",
        "lvert" | "rvert" | "|" => "|",
        "lbrace" => "{",
        "rbrace" => "}",
        "langle" => "⟨",
        "rangle" => "⟩",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    fn view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::light();
        row().child(
            Equation::new(r"\frac{-b \pm \sqrt{b^2 - 4ac}}{2a} + \sum_{i=1}^{n} \alpha_i")
                .display(true)
                .build(&t)
                .key("quadratic"),
        )
    }

    #[test]
    fn parses_structures_and_renders() {
        let nodes = Parser::new(r"x^2 + \frac{a}{b} = \sqrt{c}").parse_all();
        assert!(nodes.iter().any(|n| matches!(n, Node::Script { .. })));
        assert!(nodes.iter().any(|n| matches!(n, Node::Fraction(_, _))));
        assert!(nodes.iter().any(|n| matches!(n, Node::Sqrt(_))));
        let mut rt = Runtime::new((), view, (480.0, 160.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.elements().into_iter().any(|e| e.key.as_deref() == Some("quadratic")));
    }
}
