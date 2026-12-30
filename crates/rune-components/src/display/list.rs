//! Selectable list rows and a keyed list container.

use std::rc::Rc;

use rune::{Color, El, Key, Tx, TxHandler, col, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton};
use rune_tokens::Theme;

use crate::style::{hairline, hover_motion};

/// A single interactive list row: optional leading element, title, description and trailing
/// element.
pub struct ListRow {
    title: String,
    description: Option<String>,
    leading: Option<El>,
    trailing: Option<El>,
    selected: bool,
    disabled: bool,
    interactive: bool,
    key: Option<String>,
    acts: Acts,
}

impl ListRow {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            leading: None,
            trailing: None,
            selected: false,
            disabled: false,
            interactive: true,
            key: None,
            acts: Acts::new(),
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Leading element (icon tile, avatar, checkbox…).
    pub fn leading(mut self, leading: El) -> Self {
        self.leading = Some(leading);
        self
    }

    /// Trailing element (badge, meta text, icon button…).
    pub fn trailing(mut self, trailing: El) -> Self {
        self.trailing = Some(trailing);
        self
    }

    /// Selected highlight (`aria-selected`).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the row is focusable and pressable (default `true`). Set `false` for static
    /// display rows.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    pub(crate) fn push_handler(&mut self, handler: TxHandler) {
        self.acts.press_handler(handler);
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let interactive = self.interactive && !self.disabled;
        let mut visual = row()
            .key("row")
            .w_full()
            .px(12.0)
            .py(9.0)
            .gap(10.0)
            .items_center()
            .radius(t.radius.md)
            .fill(if self.selected && interactive { c.accent_soft } else { Color::TRANSPARENT });
        if interactive {
            visual = visual
                .hover_fill(if self.selected { c.accent_soft_hover } else { c.surface_hover })
                .press_fill(if self.selected { c.accent_soft } else { c.surface_active });
        }
        if let Some(leading) = self.leading {
            visual = visual.child(el().a11y_hidden().child(leading));
        }
        let mut copy = col().grow(1.0).min_w(0.0).gap(1.0);
        let title_color = if self.disabled {
            c.text_disabled
        } else if self.selected && interactive {
            c.text_accent
        } else {
            c.text
        };
        copy = copy.child(text(self.title.clone()).font(t.typography.ui_strong).color(title_color).truncate());
        if let Some(description) = self.description {
            copy = copy.child(
                text(description)
                    .font(t.typography.small)
                    .color(if self.disabled { c.text_disabled } else { c.text_muted })
                    .truncate(),
            );
        }
        visual = visual.child(copy);
        if let Some(trailing) = self.trailing {
            visual = visual.child(trailing);
        }
        let visual = hover_motion(visual);

        let mut el = if self.interactive {
            HeadlessButton::new(visual)
                .label(self.title.clone())
                .disabled(self.disabled)
                .with_acts(self.acts)
                .build()
        } else {
            visual
        };
        if self.interactive {
            el = el.role("option").a11y_selected(self.selected).focus_selected(self.selected).checked(self.selected);
            el = t.focus(el);
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

/// One entry in a [`List`].
pub struct ListItem {
    key: String,
    row: ListRow,
}

impl ListItem {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        let key = key.into();
        let row = ListRow::new(title).key(key.clone());
        Self { key, row }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.row = self.row.description(description);
        self
    }

    pub fn leading(mut self, leading: El) -> Self {
        self.row = self.row.leading(leading);
        self
    }

    pub fn trailing(mut self, trailing: El) -> Self {
        self.row = self.row.trailing(trailing);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.row = self.row.disabled(disabled);
        self
    }

    /// Makes the row pressable (same as [`ListRow::on_press`]).
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.row = self.row.on_press(f);
        self
    }

    /// Press handler that also receives [`Tx`] (same as [`ListRow::on_press_tx`]).
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.row = self.row.on_press_tx(f);
        self
    }

    /// Static display row that is not focusable or pressable.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.row = self.row.interactive(interactive);
        self
    }
}

/// Keyed selectable list with an empty state.
///
/// ```ignore
/// List::new([
///     ListItem::new("design", "Design").description("8 files"),
///     ListItem::new("eng", "Engineering").description("14 files"),
/// ])
/// .selected(s.selected.as_deref())
/// .on_select(|s: &mut App, key, _: &mut Tx| s.selected = Some(key.to_owned()))
/// .empty(Empty::new().title("No spaces").build(&theme))
/// .build(&theme)
/// ```
pub struct List {
    items: Vec<ListItem>,
    selected: Option<String>,
    dividers: bool,
    empty: Option<El>,
    select: Option<Rc<dyn Fn(&str) -> TxHandler>>,
    key: Option<String>,
}

impl List {
    pub fn new(items: impl IntoIterator<Item = ListItem>) -> Self {
        Self { items: items.into_iter().collect(), selected: None, dividers: false, empty: None, select: None, key: None }
    }

    /// Key of the selected row; highlights it and reports it to assistive technology.
    pub fn selected(mut self, key: Option<impl Into<String>>) -> Self {
        self.selected = key.map(Into::into);
        self
    }

    /// Draws hairline separators between rows.
    pub fn dividers(mut self, dividers: bool) -> Self {
        self.dividers = dividers;
        self
    }

    /// Element shown instead of the list when there are no items.
    pub fn empty(mut self, empty: El) -> Self {
        self.empty = Some(empty);
        self
    }

    /// Called with the row key when a row is activated.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.select = Some(Rc::new(move |key: &str| {
            let f = f.clone();
            let key = key.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &key, tx))
        }));
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let mut list = col().key("list").role("listbox").w_full();
        if self.items.is_empty() {
            if let Some(empty) = self.empty {
                list = list.child(empty);
            }
            if let Some(key) = self.key {
                list = list.key(key);
            }
            return list;
        }
        let last = self.items.len().saturating_sub(1);
        let focus_order: Vec<String> = self
            .items
            .iter()
            .filter(|item| item.row.interactive && !item.row.disabled)
            .map(|item| item.key.clone())
            .collect();
        for (i, item) in self.items.into_iter().enumerate() {
            let selected = self.selected.as_deref() == Some(item.key.as_str());
            let item_key = item.key.clone();
            let mut row = item.row.selected(selected);
            if let Some(select) = &self.select {
                row.push_handler(select(&item.key));
            }
            let mut row_el = row.build(t).key(item.key);
            if let Some(pos) = focus_order.iter().position(|key| key == &item_key) {
                let order = focus_order.clone();
                let count = order.len();
                row_el = row_el.on_key_any(move |ev: &rune::KeyEvent, tx: &mut Tx| {
                    let target = match ev.key {
                        Key::Down => order.get((pos + 1) % count),
                        Key::Up => order.get((pos + count - 1) % count),
                        Key::Home => order.first(),
                        Key::End => order.last(),
                        _ => return false,
                    };
                    if let Some(key) = target {
                        tx.focus(key.clone(), tx.by_keys());
                        true
                    } else {
                        false
                    }
                });
            }
            list = list.child(row_el);
            if self.dividers && i < last {
                list = list.child(col().key(format!("divider-{i}")).w_full().px(12.0).child(hairline(t)));
            }
        }
        if let Some(key) = self.key {
            list = list.key(key);
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    struct ListState {
        picked: Option<String>,
    }

    fn list_view(_s: &ListState, _: &mut Cx<ListState>) -> El {
        let t = Theme::dark();
        List::new([
            ListItem::new("design", "Design")
                .description("8 files")
                .on_press(|s: &mut ListState| s.picked = Some("design".to_owned())),
            ListItem::new("eng", "Engineering").on_press(|s: &mut ListState| s.picked = Some("eng".to_owned())),
        ])
        .build(&t)
    }

    #[test]
    fn list_item_on_press_fires_without_list_on_select() {
        let mut rt = Runtime::new(ListState { picked: None }, list_view, (320.0, 160.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.click("eng");
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.picked.as_deref(), Some("eng"));
    }
}
