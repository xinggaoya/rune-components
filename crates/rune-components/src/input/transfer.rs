//! Transfer (shuttle): two side-by-side lists with search, check-all and batch moves.

use std::collections::HashSet;
use std::rc::Rc;

use rune::{El, Icon, TextEdit, Tx, col, row, text, text_input};
use rune_headless::{Acts, EditActs, TextField};
use rune_tokens::{ControlSize, Theme};

use crate::button::IconButton;
use crate::button::IconButtonVariant;
use crate::choice::Checkbox;
use crate::primitives::ScrollArea;
use crate::style::{fill_template, glyph, key_slug};

/// Which pane of a [`Transfer`] an item or selection belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransferSide {
    /// Items not yet moved (left pane).
    Left,
    /// Items already moved (right pane).
    Right,
}

/// One entry of a [`Transfer`].
#[derive(Clone, Debug)]
pub struct TransferItem {
    id: String,
    title: String,
    description: Option<String>,
    disabled: bool,
}

impl TransferItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), description: None, disabled: false }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Disabled items stay in the left pane and cannot be checked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    fn matches(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        self.title.to_lowercase().contains(&q)
            || self.description.as_deref().is_some_and(|d| d.to_lowercase().contains(&q))
            || self.id.to_lowercase().contains(&q)
    }
}

/// Application-owned state of a [`Transfer`]: assignment, per-pane checks and search drafts.
pub struct TransferState {
    initial: HashSet<String>,
    assigned: HashSet<String>,
    checked_left: HashSet<String>,
    checked_right: HashSet<String>,
    pub query_left: TextEdit,
    pub query_right: TextEdit,
}

impl TransferState {
    /// `assigned` lists the ids initially placed in the right pane.
    pub fn new(assigned: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let assigned: HashSet<String> = assigned.into_iter().map(Into::into).collect();
        Self {
            initial: assigned.clone(),
            assigned,
            checked_left: HashSet::new(),
            checked_right: HashSet::new(),
            query_left: TextEdit::new(""),
            query_right: TextEdit::new(""),
        }
    }

    pub fn is_assigned(&self, id: &str) -> bool {
        self.assigned.contains(id)
    }

    /// Number of items currently on the right pane.
    pub fn assigned_count(&self, items: &[TransferItem]) -> usize {
        items.iter().filter(|i| self.assigned.contains(&i.id)).count()
    }

    /// Whether the assignment differs from the initial one.
    pub fn is_dirty(&self, items: &[TransferItem]) -> bool {
        let count_init = items.iter().filter(|i| self.initial.contains(&i.id) && !self.assigned.contains(&i.id)).count();
        let count_now = items.iter().filter(|i| !self.initial.contains(&i.id) && self.assigned.contains(&i.id)).count();
        count_init + count_now > 0
    }

    /// Restores the initial assignment and clears checks and search drafts.
    pub fn reset(&mut self) {
        self.assigned = self.initial.clone();
        self.checked_left.clear();
        self.checked_right.clear();
        self.query_left = TextEdit::new("");
        self.query_right = TextEdit::new("");
    }

    pub fn is_checked(&self, side: TransferSide, id: &str) -> bool {
        match side {
            TransferSide::Left => self.checked_left.contains(id),
            TransferSide::Right => self.checked_right.contains(id),
        }
    }

    pub fn checked_ids(&self, side: TransferSide) -> Vec<String> {
        let set = match side {
            TransferSide::Left => &self.checked_left,
            TransferSide::Right => &self.checked_right,
        };
        let mut ids: Vec<String> = set.iter().cloned().collect();
        ids.sort();
        ids
    }

    fn set_mut(&mut self, side: TransferSide) -> &mut HashSet<String> {
        match side {
            TransferSide::Left => &mut self.checked_left,
            TransferSide::Right => &mut self.checked_right,
        }
    }

    pub fn toggle(&mut self, side: TransferSide, id: &str) {
        let set = self.set_mut(side);
        if !set.remove(id) {
            set.insert(id.to_owned());
        }
    }

    pub fn set_checked(&mut self, side: TransferSide, ids: &[String], checked: bool) {
        let set = self.set_mut(side);
        for id in ids {
            if checked {
                set.insert(id.clone());
            } else {
                set.remove(id);
            }
        }
    }

    /// Moves every checked left item to the right pane.
    pub fn move_right(&mut self) {
        for id in self.checked_left.drain() {
            self.assigned.insert(id);
        }
    }

    /// Moves every checked right item back to the left pane.
    pub fn move_left(&mut self) {
        for id in self.checked_right.drain() {
            self.assigned.remove(&id);
        }
    }
}

struct Actions {
    toggle: Rc<dyn Fn(TransferSide, String, &mut Acts)>,
    check_all: Rc<dyn Fn(TransferSide, Vec<String>, bool, &mut Acts)>,
    move_right: Rc<dyn Fn(&mut Acts)>,
    move_left: Rc<dyn Fn(&mut Acts)>,
    edit: Rc<dyn Fn(TransferSide) -> EditActs>,
}

/// Two-pane transfer list with search, check-all, batch moves and disabled items.
///
/// ```ignore
/// Transfer::new("reviewers", &s.members, &s.reviewers)
///     .titles("Available", "Assigned")
///     .on_state(|s: &mut App| &mut s.reviewers)
///     .on_change(|s: &mut App, _, _: &mut Tx| s.refresh())
///     .build(&theme)
/// ```
pub struct Transfer<'a> {
    key: String,
    items: &'a [TransferItem],
    state: &'a TransferState,
    titles: Option<(String, String)>,
    height: f32,
    searchable: bool,
    disabled: bool,
    actions: Option<Actions>,
    on_change: Option<Rc<dyn Fn() -> rune::TxHandler>>,
}

impl<'a> Transfer<'a> {
    pub fn new(key: impl Into<String>, items: &'a [TransferItem], state: &'a TransferState) -> Self {
        Self {
            key: key.into(),
            items,
            state,
            titles: None,
            height: 260.0,
            searchable: true,
            disabled: false,
            actions: None,
            on_change: None,
        }
    }

    pub fn titles(mut self, left: impl Into<String>, right: impl Into<String>) -> Self {
        self.titles = Some((left.into(), right.into()));
        self
    }

    /// List viewport height in points (default 260).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(120.0);
        self
    }

    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Binds the [`TransferState`] in application state; checks, moves and search edits mutate it
    /// directly.
    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TransferState + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TransferState> = Rc::new(f);
        let a = f.clone();
        let toggle = Rc::new(move |side: TransferSide, id: String, acts: &mut Acts| {
            let a = a.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                a(s).toggle(side, &id);
                tx.instant();
            });
        });
        let b = f.clone();
        let check_all = Rc::new(move |side: TransferSide, ids: Vec<String>, checked: bool, acts: &mut Acts| {
            let b = b.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                b(s).set_checked(side, &ids, checked);
                tx.instant();
            });
        });
        let c = f.clone();
        let move_right = Rc::new(move |acts: &mut Acts| {
            let c = c.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                c(s).move_right();
                tx.instant();
            });
        });
        let d = f.clone();
        let move_left = Rc::new(move |acts: &mut Acts| {
            let d = d.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                d(s).move_left();
                tx.instant();
            });
        });
        let e = f.clone();
        let edit = Rc::new(move |side: TransferSide| {
            let mut edits = EditActs::new();
            let e = e.clone();
            edits.edit(move |s: &mut S| match side {
                TransferSide::Left => &mut e(s).query_left,
                TransferSide::Right => &mut e(s).query_right,
            });
            edits
        });
        self.actions = Some(Actions { toggle, check_all, move_right, move_left, edit });
        self
    }

    /// Called after the component mutated [`TransferState`] (check, check-all, move).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_change = Some(Rc::new(move || {
            let f = f.clone();
            rune::TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let disabled = self.disabled;
        let actions = self.actions.as_ref();

        let left_items: Vec<&TransferItem> = self
            .items
            .iter()
            .filter(|i| (!self.state.is_assigned(&i.id) || i.disabled) && i.matches(&self.state.query_left.text))
            .collect();
        let right_items: Vec<&TransferItem> = self
            .items
            .iter()
            .filter(|i| !i.disabled && self.state.is_assigned(&i.id) && i.matches(&self.state.query_right.text))
            .collect();
        let left_checked = self.state.checked_ids(TransferSide::Left);
        let right_checked = self.state.checked_ids(TransferSide::Right);
        let can_right = !left_checked.is_empty();
        let can_left = !right_checked.is_empty();

        let pane = |side: TransferSide, title: &str, items: &[&TransferItem], state: &TransferState| -> El {
            let mut panel = col()
                .key(format!("{}-{}-pane", self.key, side_name(side)))
                .grow(1.0)
                .min_w(0.0)
                .radius(t.radius.lg)
                .fill(c.surface)
                .border(1.0, c.border_subtle)
                .clip_rounded(t.radius.lg);
            let enabled_ids: Vec<String> = items.iter().filter(|i| !i.disabled).map(|i| i.id.clone()).collect();
            let checked_count = enabled_ids.iter().filter(|id| state.is_checked(side, id)).count();
            let all_checked = !enabled_ids.is_empty() && checked_count == enabled_ids.len();
            let partial = checked_count > 0 && checked_count < enabled_ids.len();
            let mut head = row()
                .key("head")
                .w_full()
                .h(40.0)
                .px(10.0)
                .gap(8.0)
                .items_center()
                .fill(c.surface_sunken)
                .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
                .child(
                    text(title.to_owned())
                        .font(t.typography.small_strong)
                        .color(c.text)
                        .grow(1.0),
                )
                .child(
                    text(format!("{checked_count}/{}", enabled_ids.len()))
                        .key(format!("{}-{}-count", self.key, side_name(side)))
                        .font(t.typography.caption)
                        .color(if checked_count > 0 { c.text_accent } else { c.text_subtle }),
                );
            if let Some(actions) = actions {
                let mut acts = Acts::new();
                if !disabled && !enabled_ids.is_empty() {
                    (actions.check_all)(side, enabled_ids.clone(), !all_checked, &mut acts);
                }
                let mut toggle_all = Checkbox::new(all_checked)
                    .indeterminate(partial)
                    .label(format!("{} {}", t.labels.select_all, title))
                    .hide_label()
                    .disabled(disabled || enabled_ids.is_empty());
                toggle_all = toggle_all.with_acts(acts);
                let mut toggle_all = toggle_all.build(t).key(format!("{}-{}-all", self.key, side_name(side)));
                if let Some(change) = &self.on_change
                    && !disabled && !enabled_ids.is_empty() {
                        toggle_all = toggle_all.chain_on_press(change());
                    }
                head = head.child(toggle_all);
            }
            panel = panel.child(head);

            if self.searchable {
                let edit = match side {
                    TransferSide::Left => &state.query_left,
                    TransferSide::Right => &state.query_right,
                };
                let placeholder = t.labels.search_placeholder.clone();
                let raw = text_input(edit, t.typography.small)
                    .key("input")
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .color(c.text)
                    .placeholder(placeholder.clone(), c.text_subtle)
                    .caret(c.text, c.selection);
                let mut tf = TextField::wrap(raw)
                    .single_line()
                    .label_opt(Some(format!("{} {title}", t.labels.search)))
                    .placeholder_text(placeholder)
                    .disabled(disabled);
                if let Some(actions) = actions {
                    tf = tf.with_edits((actions.edit)(side));
                }
                panel = panel.child(
                    row()
                        .key("search")
                        .w_full()
                        .px(8.0)
                        .py(6.0)
                        .gap(6.0)
                        .items_center()
                        .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
                        .child(glyph(&rune_icons::SEARCH, 12.0, c.text_subtle))
                        .child(tf.build()),
                );
            }

            let mut list = col().key("list").w_full().gap(1.0).padding(4.0);
            if items.is_empty() {
                list = list.child(
                    text(t.labels.no_matches.clone())
                        .key("empty")
                        .font(t.typography.small)
                        .color(c.text_subtle)
                        .padding(10.0),
                );
            }
            for item in items {
                let checked = state.is_checked(side, &item.id);
                let item_disabled = item.disabled || disabled;
                let mut row_el = row()
                    .key(format!("{}-{}-item-{}", self.key, side_name(side), key_slug(&item.id)))
                    .w_full()
                    .min_h(36.0)
                    .px(8.0)
                    .py(4.0)
                    .gap(8.0)
                    .items_center()
                    .radius(t.radius.sm);
                if !item_disabled {
                    row_el = row_el.hover_fill(c.surface_hover).press_fill(c.surface_active);
                }
                let mut acts = Acts::new();
                if let Some(actions) = actions
                    && !item_disabled {
                        (actions.toggle)(side, item.id.clone(), &mut acts);
                    }
                let mut checkbox = Checkbox::new(checked)
                    .label(item.title.clone())
                    .hide_label()
                    .disabled(item_disabled);
                checkbox = checkbox.with_acts(acts);
                let mut checkbox = checkbox
                    .build(t)
                    .key(format!("{}-{}-check-{}", self.key, side_name(side), key_slug(&item.id)));
                if let Some(change) = &self.on_change
                    && !item_disabled {
                        checkbox = checkbox.chain_on_press(change());
                    }
                row_el = row_el.child(checkbox);
                let mut copy = col().key("copy").grow(1.0).min_w(0.0).gap(0.0);
                copy = copy.child(
                    text(item.title.clone())
                        .font(t.typography.ui)
                        .color(if item_disabled { c.text_disabled } else { c.text })
                        .truncate(),
                );
                if let Some(description) = &item.description {
                    copy = copy.child(
                        text(description.clone())
                            .font(t.typography.caption)
                            .color(if item_disabled { c.text_disabled } else { c.text_muted })
                            .truncate(),
                    );
                }
                row_el = row_el.child(copy);
                list = list.child(row_el);
            }
            panel.child(
                ScrollArea::vertical()
                    .key(format!("{}-{}-list", self.key, side_name(side)))
                    .child(list)
                    .build(t)
                    .w_full()
                    .h(self.height),
            )
        };

        let titles = self.titles.clone().unwrap_or_else(|| (t.labels.available.clone(), t.labels.assigned.clone()));
        let left = pane(TransferSide::Left, &titles.0.clone(), &left_items, self.state);
        let right = pane(TransferSide::Right, &titles.1.clone(), &right_items, self.state);

        let move_btn = |icon: &'static Icon, label: String, enabled: bool, rightward: bool| -> El {
            let mut acts = Acts::new();
            if let Some(actions) = actions
                && enabled && !disabled {
                    if rightward {
                        (actions.move_right)(&mut acts);
                    } else {
                        (actions.move_left)(&mut acts);
                    }
                }
            let key = if rightward { format!("{}-move-right", self.key) } else { format!("{}-move-left", self.key) };
            let mut button = IconButton::new(icon)
                .label(label)
                .variant(IconButtonVariant::Secondary)
                .size(ControlSize::Regular)
                .disabled(!enabled || disabled)
                .with_acts(acts)
                .build(t)
                .key(key);
            if let Some(change) = &self.on_change
                && enabled && !disabled {
                    button = button.chain_on_press(change());
                }
            button
        };
        let middle = col()
            .key(format!("{}-controls", self.key))
            .gap(8.0)
            .items_center()
            .justify_center()
            .child(move_btn(&rune_icons::ARROW_RIGHT, fill_template(&t.labels.move_selected_to, &[("{title}", &titles.1)]), can_right, true))
            .child(move_btn(&rune_icons::ARROW_LEFT, fill_template(&t.labels.move_selected_to, &[("{title}", &titles.0)]), can_left, false));

        row()
            .key(format!("{}-transfer", self.key))
            .w_full()
            .gap(12.0)
            .items_center()
            .child(left)
            .child(middle)
            .child(right)
    }
}

fn side_name(side: TransferSide) -> &'static str {
    match side {
        TransferSide::Left => "left",
        TransferSide::Right => "right",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<TransferItem> {
        vec![
            TransferItem::new("a", "Alpha"),
            TransferItem::new("b", "Beta"),
            TransferItem::new("c", "Gamma"),
            TransferItem::new("d", "Delta").disabled(true),
        ]
    }

    #[test]
    fn move_and_dirty_tracking() {
        let items = items();
        let mut state = TransferState::new(["b"]);
        assert_eq!(state.assigned_count(&items), 1);
        assert!(!state.is_dirty(&items));
        state.toggle(TransferSide::Left, "a");
        state.toggle(TransferSide::Left, "c");
        state.toggle(TransferSide::Left, "c");
        assert_eq!(state.checked_ids(TransferSide::Left), vec!["a".to_owned()]);
        state.move_right();
        assert!(state.is_assigned("a"));
        assert_eq!(state.assigned_count(&items), 2);
        assert!(state.is_dirty(&items));
        state.set_checked(TransferSide::Right, &["a".to_owned(), "b".to_owned()], true);
        state.move_left();
        assert_eq!(state.assigned_count(&items), 0);
        state.reset();
        assert!(!state.is_dirty(&items));
        assert_eq!(state.assigned_count(&items), 1);
    }
}
