//! Searchable Cascader controls: popup search field and flat leaf-path results.

use super::*;

/// Popup search box; `Enter` chooses the first matching leaf and `ArrowDown` moves focus into the
/// result list (where the listbox roving focus continues with arrows / Home / End).
#[allow(clippy::too_many_arguments)]
pub(super) fn search_box(
    t: &Theme,
    key: &str,
    edit: &TextEdit,
    edits: EditActs,
    actions: Option<&CascaderActions>,
    on_change: Option<&Rc<dyn Fn(Vec<String>) -> TxHandler>>,
    close: Option<&TxHandler>,
    first_path: Option<Vec<String>>,
) -> El {
    let raw = text_input(edit, t.typography.ui)
        .key("input")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .color(t.colors.text)
        .placeholder(t.labels.search_placeholder.clone(), t.colors.text_subtle)
        .caret(t.colors.text, t.colors.selection);
    let field = TextField::wrap(raw)
        .single_line()
        .label(t.labels.search.clone())
        .placeholder_text(t.labels.search_placeholder.clone())
        .with_edits(edits)
        .build();
    let box_key = format!("{key}-search");
    let list_first_key = format!("{key}-search-0");
    let pick_handler = actions.map(|a| a.pick_handler.clone());
    let change = on_change.cloned();
    let close = close.cloned();
    let handler = KeyHandler::from_erased(move |mut state: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| match ev.key {
        Key::Down => {
            if first_path.is_none() {
                return false;
            }
            tx.focus(list_first_key.clone(), tx.by_keys());
            true
        }
        Key::Enter => {
            let Some(path) = first_path.clone() else {
                return false;
            };
            if let Some(pick) = &pick_handler {
                pick(path.clone()).call(state.reborrow(), tx);
            }
            if let Some(change) = &change {
                change(path).call(state.reborrow(), tx);
            }
            if let Some(close) = &close {
                close.clone().call(state, tx);
            }
            true
        }
        _ => false,
    });
    let mut box_el = hover_motion(
        row()
            .key(box_key)
            .w_full()
            .h(t.field_height(ControlSize::Small))
            .px(8.0)
            .gap(6.0)
            .items_center()
            .radius(t.radius.sm)
            .fill(t.colors.surface)
            .border(1.0, t.colors.border)
            .focus_within_ring(1.0, -1.0, t.colors.border_focus),
    );
    box_el = box_el
        .child(glyph(&rune_icons::SEARCH, 13.0, t.colors.text_subtle))
        .child(field)
        .on_key_preview_handler(handler);
    box_el
}

/// Flat list of matching leaf paths; pressing one selects the path, runs `on_change` and closes.
pub(super) fn search_results(
    t: &Theme,
    key: &str,
    state: &CascaderState,
    matches: &[(Vec<String>, String)],
    actions: Option<&CascaderActions>,
    on_change: Option<&Rc<dyn Fn(Vec<String>) -> TxHandler>>,
    close: Option<&TxHandler>,
) -> El {
    let c = &t.colors;
    if matches.is_empty() {
        return row()
            .key(format!("{key}-search-empty"))
            .w_full()
            .padding(12.0)
            .center()
            .child(text(t.labels.no_results.clone()).font(t.typography.small).color(c.text_subtle));
    }
    let mut list = col()
        .key(format!("{key}-search-list"))
        .role("listbox")
        .focus_group()
        .focus_group_wrap(true)
        .w_full()
        .gap(2.0)
        .padding(2.0);
    for (i, (path, label)) in matches.iter().enumerate() {
        let selected = state.path == *path;
        let mut visual = row()
            .w_full()
            .min_h(32.0)
            .px(8.0)
            .py(5.0)
            .gap(8.0)
            .items_center()
            .radius(t.radius.sm)
            .fill(if selected { c.accent_soft } else { rune::Color::TRANSPARENT })
            .hover_fill(if selected { c.accent_soft_hover } else { c.surface_hover })
            .press_fill(c.surface_active)
            .child(
                text(label.clone())
                    .font(t.typography.ui)
                    .color(if selected { c.text_accent } else { c.text })
                    .grow(1.0)
                    .truncate(),
            );
        if selected {
            visual = visual.child(glyph(&rune_icons::CHECK, 13.0, c.text_accent));
        }
        let visual = hover_motion(visual);
        let mut acts = Acts::new();
        if let Some(actions) = actions {
            (actions.pick)(path.clone(), &mut acts);
        }
        let mut button = HeadlessButton::new(visual)
            .label(label.clone())
            .with_acts(acts)
            .build()
            .role("option")
            .a11y_selected(selected)
            .focus_selected(selected);
        if let Some(change) = on_change {
            button = button.chain_on_press(change(path.clone()));
        }
        if let Some(close) = close {
            button = button.chain_on_press(close.clone());
        }
        let button = t.focus(button).key(format!("{key}-search-{i}"));
        list = list.child(button);
    }
    ScrollArea::vertical()
        .key(format!("{key}-search-scroll"))
        .child(list)
        .build(t)
        .w_full()
        .max_h(260.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::core::search_cascader_paths;

    fn options() -> Vec<CascaderOption> {
        vec![
            CascaderOption::new("asia", "Asia")
                .child(CascaderOption::new("cn", "China").child(CascaderOption::new("bj", "Beijing")))
                .child(CascaderOption::new("jp", "Japan").child(CascaderOption::new("tk", "Tokyo"))),
            CascaderOption::new("eu", "Europe")
                .child(CascaderOption::new("de", "Germany").child(CascaderOption::new("be", "Berlin")).child(CascaderOption::new("mu", "Munich")))
                .child(CascaderOption::new("fr", "France").disabled(true).child(CascaderOption::new("pa", "Paris"))),
        ]
    }

    #[test]
    fn search_matches_leaf_labels_and_values_case_insensitively() {
        let opts = options();
        let ber = search_cascader_paths(&opts, "BER");
        assert_eq!(ber.len(), 1);
        assert_eq!(ber[0].0, vec!["eu".to_owned(), "de".to_owned(), "be".to_owned()]);
        assert_eq!(ber[0].1, "Europe / Germany / Berlin");
        let values = search_cascader_paths(&opts, "tk");
        assert_eq!(values[0].0, vec!["asia".to_owned(), "jp".to_owned(), "tk".to_owned()]);
        let parent_label = search_cascader_paths(&opts, "asia");
        assert_eq!(parent_label.len(), 2, "matches either leaf under a parent label");
        assert!(search_cascader_paths(&opts, "paris").is_empty(), "disabled branches stay unreachable");
        assert!(search_cascader_paths(&opts, "  ").is_empty());
    }
}

