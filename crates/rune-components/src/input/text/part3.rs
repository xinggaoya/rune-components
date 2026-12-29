
use super::*;

/// Scores a password 0..=4 with a label and tone colour.
pub(super) fn password_strength(text: &str, t: &Theme) -> (u8, String, rune::Color) {
    let c = &t.colors;
    if text.is_empty() {
        return (0, String::new(), c.text_subtle);
    }
    let mut score = 0u8;
    if text.chars().count() >= 8 {
        score += 1;
    }
    let has_lower = text.chars().any(|ch| ch.is_lowercase());
    let has_upper = text.chars().any(|ch| ch.is_uppercase());
    let has_digit = text.chars().any(|ch| ch.is_ascii_digit());
    let has_symbol = text.chars().any(|ch| !ch.is_alphanumeric() && !ch.is_whitespace());
    if has_lower && has_upper {
        score += 1;
    }
    if has_digit {
        score += 1;
    }
    if has_symbol || text.chars().count() >= 14 {
        score += 1;
    }
    let score = score.clamp(1, 4);
    match score {
        1 => (1, t.labels.strength_weak.clone(), c.danger.solid),
        2 => (2, t.labels.strength_fair.clone(), c.warning.solid),
        3 => (3, t.labels.strength_good.clone(), c.info.solid),
        _ => (4, t.labels.strength_strong.clone(), c.success.solid),
    }
}

/// Search field: a [`TextInput`] with a leading search glyph, a clear button and an optional
/// shortcut hint.
///
/// ```ignore
/// SearchInput::new(&s.query)
///     .placeholder("Search members…")
///     .shortcut("cmd+k")
///     .on_edit(|s: &mut App| &mut s.query)
///     .on_submit(|s: &mut App, _: &mut Tx| s.search())
///     .build(&theme)
/// ```
pub struct SearchInput<'a> {
    pub(super) edit: &'a TextEdit,
    pub(super) label: Option<String>,
    pub(super) description: Option<String>,
    pub(super) placeholder: Option<String>,
    pub(super) size: ControlSize,
    pub(super) width: Option<f32>,
    pub(super) shortcut: Option<String>,
    pub(super) disabled: bool,
    pub(super) read_only: bool,
    pub(super) key: Option<String>,
    pub(super) root_key: Rc<RefCell<String>>,
    pub(super) edits: EditActs,
    pub(super) clear_act: Option<TxHandler>,
    pub(super) change_list: Option<Rc<dyn Any>>,
}
