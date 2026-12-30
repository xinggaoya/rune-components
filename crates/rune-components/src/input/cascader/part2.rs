
use super::*;

/// One suggestion of a [`Mentions`] list.
#[derive(Clone, Debug)]
pub struct MentionItem {
    pub(super) id: String,
    pub(super) label: String,
    pub(super) description: Option<String>,
}

impl MentionItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), description: None }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Extracts the active `@mention` query from `text`: `Some("ma")` for `"Hello @ma"`, `None`
/// when there is no unfinished mention token at the end of the text.
pub fn mention_query(text: &str) -> Option<&str> {
    let at = text.rfind('@')?;
    let before_ok = at == 0 || text[..at].chars().next_back().is_some_and(|ch| ch.is_whitespace() || ch == '(');
    if !before_ok {
        return None;
    }
    let query = &text[at + 1..];
    if query.chars().any(|ch| ch.is_whitespace()) {
        return None;
    }
    Some(query)
}

pub(super) type MentionPick = Rc<dyn Fn(usize) -> TxHandler>;
pub(super) type MentionActive = Rc<dyn Fn(Option<usize>) -> TxHandler>;
pub(super) type CloseFactory2 = Rc<dyn Fn() -> TxHandler>;

/// Multi-line text field with an anchored suggestion list for `@` mentions.
///
/// ```ignore
/// Mentions::new("comment", &s.comment, &s.people)
///     .open(s.mention_open)
///     .active(s.mention_active)
///     .on_edit(|s: &mut App| &mut s.comment)
///     .on_active(|s: &mut App, index, _: &mut Tx| s.mention_active = index)
///     .on_select(|s: &mut App, index, _: &mut Tx| s.insert_mention(index))
///     .on_close(|s: &mut App| s.mention_open = false)
///     .build(&theme, &mut layer);
/// ```
pub struct Mentions<'a> {
    pub(super) key: String,
    pub(super) edit: &'a TextEdit,
    pub(super) items: &'a [MentionItem],
    pub(super) open: bool,
    pub(super) active: Option<usize>,
    pub(super) label: Option<String>,
    pub(super) placeholder: Option<String>,
    pub(super) rows: usize,
    pub(super) edits: EditActs,
    pub(super) on_select: Option<MentionPick>,
    pub(super) on_active: Option<MentionActive>,
    pub(super) on_close: Option<CloseFactory2>,
}

impl<'a> Mentions<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, items: &'a [MentionItem]) -> Self {
        Self {
            key: key.into(),
            edit,
            items,
            open: false,
            active: None,
            label: None,
            placeholder: None,
            rows: 3,
            edits: EditActs::new(),
            on_select: None,
            on_active: None,
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Index of the highlighted suggestion.
    pub fn active(mut self, active: Option<usize>) -> Self {
        self.active = active;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Visible line count (default 3).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.edits.edit(f);
        self
    }

    /// Called after every edit (use it to update `open` from [`mention_query`]).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    pub fn on_active<S: 'static>(mut self, f: impl Fn(&mut S, Option<usize>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_active = Some(Rc::new(move |index: Option<usize>| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, index, tx))
        }));
        self
    }

    /// Called with the chosen suggestion index when a row is pressed or Enter confirms.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |index: usize| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, index, tx))
        }));
        self
    }

    /// Called on Escape or an outside press.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let style: TextStyle = t.typography.body;
        let line_h = style.line_px();
        let placeholder = self.placeholder.clone().unwrap_or_default();
        let raw = text_input(self.edit, style)
            .key("input")
            .w_full()
            .min_h(self.rows as f32 * line_h)
            .color(c.text)
            .placeholder(placeholder.clone(), c.text_subtle)
            .caret(c.text, c.selection)
            .wrap();
        let field = TextField::wrap(raw)
            .multiline(true)
            .return_inserts_newline(true)
            .label_opt(self.label.clone())
            .placeholder_text(placeholder)
            .with_edits(self.edits)
            .build();
        let mut area = col()
            .key(format!("{}-field", self.key))
            .w_full()
            .px(12.0)
            .py(8.0)
            .min_h(self.rows as f32 * line_h + 16.0)
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border)
            .focus_within_ring(1.0, -1.0, c.border_focus)
            .hover_border(c.border_strong)
            .child(field)
            .role("combobox")
            .has_popup(HasPopup::Listbox)
            .expanded(self.open)
            .label(self.label.clone().unwrap_or_else(|| t.labels.mentions.clone()));

        let close = self.on_close.as_ref().map(|f| f());
        let count = self.items.len();
        if self.open && count > 0 {
            let current = self.active.filter(|i| *i < count);
            let on_active = self.on_active.clone();
            let on_select = self.on_select.clone();
            let close_key = self.on_close.clone();
            let key_handler = KeyHandler::from_erased(move |mut state: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| match &ev.key {
                Key::Down => {
                    let next = current.map_or(0, |i| (i + 1).min(count - 1));
                    if current != Some(next)
                        && let Some(factory) = &on_active {
                            factory(Some(next)).call(state, tx);
                        }
                    true
                }
                Key::Up => {
                    let next = current.map_or(count - 1, |i| i.saturating_sub(1));
                    if current != Some(next)
                        && let Some(factory) = &on_active {
                            factory(Some(next)).call(state, tx);
                        }
                    true
                }
                Key::Enter => {
                    let Some(index) = current else { return false };
                    if let Some(select) = &on_select {
                        select(index).call(state.reborrow(), tx);
                    }
                    if let Some(close) = &close_key {
                        close().call(state, tx);
                    }
                    true
                }
                Key::Escape => {
                    if let Some(close) = &close_key {
                        close().call(state, tx);
                        return true;
                    }
                    false
                }
                _ => false,
            });
            area = area.on_key_preview_handler(key_handler);
        }
        let trigger = area.key(format!("{}-trigger", self.key));
        let mut pop = HeadlessPopover::new(format!("{}-mentions", self.key))
            .role("listbox")
            .open(self.open && count > 0)
            .placement(Placement::BottomStart)
            .gap(4.0)
            .wrap_trigger(false)
            .label(t.labels.mentions.clone())
            .trigger(trigger);
        if self.open && count > 0 {
            let mut list = col().key("options").w_full().gap(2.0).padding(6.0).min_w(220.0);
            for (index, item) in self.items.iter().enumerate() {
                let selected = self.active == Some(index);
                let mut visual = row()
                    .key(format!("option-{}", key_slug(&item.id)))
                    .w_full()
                    .min_h(32.0)
                    .px(8.0)
                    .gap(8.0)
                    .items_center()
                    .radius(t.radius.sm)
                    .fill(if selected { c.accent_soft } else { rune::Color::TRANSPARENT });
                if !selected {
                    visual = visual.hover_fill(c.surface_hover);
                }
                visual = visual.child(
                    text(format!("@{}", item.label))
                        .font(t.typography.ui)
                        .color(if selected { c.text_accent } else { c.text }),
                );
                if let Some(description) = &item.description {
                    visual = visual.child(text(description.clone()).font(t.typography.caption).color(c.text_muted).truncate());
                }
                let mut button = HeadlessButton::new(visual).label(item.label.clone()).build().role("option").a11y_selected(selected);
                if let Some(select) = &self.on_select {
                    button = button.chain_on_press(select(index));
                }
                if let Some(close) = &close {
                    button = button.chain_on_press(close.clone());
                }
                list = list.child(t.focus(button));
            }
            let panel = col().key("panel").fill(c.overlay).border(1.0, c.border).radius(t.radius.lg);
            let panel = t.elevate(panel, ElevationLevel::Floating).child(
                ScrollArea::vertical().key(format!("{}-mention-list", self.key)).child(list).build(t).w_full().max_h(220.0),
            );
            pop = pop.content(panel);
        }
        if let Some(close) = close {
            pop = pop.on_close_handler(close);
        }
        pop.transition(rune::Transition::scale(0.97)).build(layer)
    }
}

#[allow(dead_code)]
pub(super) fn _unused(_: &TreeState) {}
