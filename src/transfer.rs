//! 自定义 Transfer（穿梭框）组件：完全用 rune-kit 现有原语（Checkbox / Button / TextInput /
//! Badge / ScrollBar / Card 风格面板）拼装，状态由应用通过 [`TransferState`] 持有。
//!
//! ```ignore
//! Transfer::new("reviewers", &s.member_items, &s.members, |s: &mut State| &mut s.members)
//!     .titles("Available", "Assigned")
//!     .build(k)
//! ```

use std::collections::HashSet;

use rune::{El, Icon, ScrollSpec, TextEdit, col, edit_access, el, icon, row, text};
use rune_kit::{
    Badge, BadgeVariant, Button, ButtonVariant, Checkbox, Kit, ScrollBar, ScrollBarStyle, TextInput,
};
use rune_theme_opencode::icons as ic;

/// 穿梭框里的一个条目。
#[derive(Clone, Debug)]
pub struct TransferItem {
    pub id: String,
    pub title: String,
    pub description: String,
    /// 禁用条目留在左侧，不可勾选、不可移动。
    pub disabled: bool,
}

impl TransferItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>, description: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), description: description.into(), disabled: false }
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

/// 穿梭框状态：右侧已指派集合、两侧勾选集合、两侧搜索词，以及初始指派（供重置与脏检查）。
pub struct TransferState {
    initial: HashSet<String>,
    assigned: HashSet<String>,
    checked_left: HashSet<String>,
    checked_right: HashSet<String>,
    pub query_left: TextEdit,
    pub query_right: TextEdit,
}

impl TransferState {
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

    /// 右侧实际拥有的条目数（只计 `items` 里存在的 id）。
    pub fn assigned_count(&self, items: &[TransferItem]) -> usize {
        items.iter().filter(|i| self.assigned.contains(&i.id)).count()
    }

    /// 与初始指派相比是否有变化。
    pub fn is_dirty(&self, items: &[TransferItem]) -> bool {
        let mut now: Vec<&str> = items.iter().filter(|i| self.assigned.contains(&i.id)).map(|i| i.id.as_str()).collect();
        let mut was: Vec<&str> = items.iter().filter(|i| self.initial.contains(&i.id)).map(|i| i.id.as_str()).collect();
        now.sort_unstable();
        was.sort_unstable();
        now != was
    }

    /// 恢复初始指派，清空勾选与搜索词。
    pub fn reset(&mut self) {
        self.assigned = self.initial.clone();
        self.checked_left.clear();
        self.checked_right.clear();
        self.query_left = TextEdit::new("");
        self.query_right = TextEdit::new("");
    }

    fn is_checked(&self, side: Side, id: &str) -> bool {
        match side {
            Side::Left => self.checked_left.contains(id),
            Side::Right => self.checked_right.contains(id),
        }
    }

    fn toggle(&mut self, side: Side, id: &str) {
        let set = match side {
            Side::Left => &mut self.checked_left,
            Side::Right => &mut self.checked_right,
        };
        if !set.remove(id) {
            set.insert(id.to_owned());
        }
    }

    fn set_checked(&mut self, side: Side, ids: &[String], checked: bool) {
        let set = match side {
            Side::Left => &mut self.checked_left,
            Side::Right => &mut self.checked_right,
        };
        for id in ids {
            if checked {
                set.insert(id.clone());
            } else {
                set.remove(id);
            }
        }
    }

    fn move_right(&mut self) {
        for id in self.checked_left.drain() {
            self.assigned.insert(id);
        }
    }

    fn move_left(&mut self) {
        for id in self.checked_right.drain() {
            self.assigned.remove(&id);
        }
    }

    fn assign_all(&mut self, ids: &[String]) {
        for id in ids {
            self.assigned.insert(id.clone());
        }
        self.checked_left.clear();
    }

    fn clear_assigned(&mut self) {
        self.assigned.clear();
        self.checked_right.clear();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

impl Side {
    fn prefix(self) -> &'static str {
        match self {
            Side::Left => "left",
            Side::Right => "right",
        }
    }
}

/// 穿梭框构建器。`access` 告诉组件如何从应用状态里拿到 [`TransferState`]。
pub struct Transfer<'a, S: 'static> {
    key: &'a str,
    items: &'a [TransferItem],
    state: &'a TransferState,
    access: fn(&mut S) -> &mut TransferState,
    left_title: &'a str,
    right_title: &'a str,
}

impl<'a, S: 'static> Transfer<'a, S> {
    pub fn new(
        key: &'a str,
        items: &'a [TransferItem],
        state: &'a TransferState,
        access: fn(&mut S) -> &mut TransferState,
    ) -> Self {
        Self { key, items, state, access, left_title: "Available", right_title: "Assigned" }
    }

    pub fn titles(mut self, left: &'a str, right: &'a str) -> Self {
        self.left_title = left;
        self.right_title = right;
        self
    }

    /// 根节点是 `grow(1.0)` 的两栏布局，放进有确定高度的列里会撑满剩余空间。
    pub fn build(self, k: &Kit) -> El {
        let matches = |item: &TransferItem, query: &str| {
            let q = query.trim().to_lowercase();
            q.is_empty()
                || item.title.to_lowercase().contains(&q)
                || item.description.to_lowercase().contains(&q)
        };
        let left: Vec<&TransferItem> = self
            .items
            .iter()
            .filter(|i| !self.state.is_assigned(&i.id) && matches(i, &self.state.query_left.text))
            .collect();
        let right: Vec<&TransferItem> = self
            .items
            .iter()
            .filter(|i| self.state.is_assigned(&i.id) && matches(i, &self.state.query_right.text))
            .collect();
        let left_total = self.items.iter().filter(|i| !self.state.is_assigned(&i.id)).count();
        let right_total = self.items.iter().filter(|i| self.state.is_assigned(&i.id)).count();

        let access = self.access;
        let key = self.key;
        let can_add = !self.state.checked_left.is_empty();
        let can_remove = !self.state.checked_right.is_empty();
        let movable: Vec<String> = self.items.iter().filter(|i| !i.disabled).map(|i| i.id.clone()).collect();
        let can_add_all = self.items.iter().any(|i| !i.disabled && !self.state.is_assigned(&i.id));
        let can_remove_all = right_total > 0;

        let add = Button::new("Add")
            .variant(ButtonVariant::Contrast)
            .trailing_with(|color| icon(&ic::ARROW_RIGHT, 14.0).color(color))
            .disabled(!can_add)
            .on_press(move |s: &mut S| access(s).move_right())
            .build(k)
            .key(format!("{key}-add"));
        let add_all = Button::new("Add all")
            .variant(ButtonVariant::Neutral)
            .disabled(!can_add_all)
            .on_press(move |s: &mut S| access(s).assign_all(&movable))
            .build(k)
            .key(format!("{key}-add-all"));
        let remove = Button::new("Remove")
            .variant(ButtonVariant::Neutral)
            .icon(&ic::ARROW_LEFT)
            .disabled(!can_remove)
            .on_press(move |s: &mut S| access(s).move_left())
            .build(k)
            .key(format!("{key}-remove"));
        let remove_all = Button::new("Remove all")
            .variant(ButtonVariant::Neutral)
            .disabled(!can_remove_all)
            .on_press(move |s: &mut S| access(s).clear_assigned())
            .build(k)
            .key(format!("{key}-remove-all"));

        let controls = col()
            .key(format!("{key}-controls"))
            .w(108.0)
            .justify_center()
            .gap(8.0)
            .child(add)
            .child(add_all)
            .child(el().h(8.0))
            .child(remove)
            .child(remove_all);

        row()
            .key(format!("{key}-root"))
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .gap(16.0)
            .child(self.panel(k, Side::Left, self.left_title, &left, left_total))
            .child(controls)
            .child(self.panel(k, Side::Right, self.right_title, &right, right_total))
    }

    fn panel(&self, k: &Kit, side: Side, title: &str, visible: &[&TransferItem], total: usize) -> El {
        let access = self.access;
        let key = self.key;
        let prefix = side.prefix();

        // 搜索框：文本通过绑定到 `TransferState` 里的对应 TextEdit。
        let query = match side {
            Side::Left => &self.state.query_left,
            Side::Right => &self.state.query_right,
        };
        let search = TextInput::new(query)
            .placeholder("Search…")
            .label(format!("Search {title}"))
            .width(None)
            .on_edit(edit_access(move |s: &mut S| {
                let ts = access(s);
                match side {
                    Side::Left => &mut ts.query_left,
                    Side::Right => &mut ts.query_right,
                }
            }))
            .build(k)
            .key(format!("{key}-{prefix}-query"));

        // 全选（仅作用于当前可见且未禁用的条目），部分勾选时显示 indeterminate。
        let selectable: Vec<String> =
            visible.iter().filter(|i| !i.disabled).map(|i| i.id.clone()).collect();
        let checked_count = selectable.iter().filter(|id| self.state.is_checked(side, id)).count();
        let all_checked = !selectable.is_empty() && checked_count == selectable.len();
        let partial = checked_count > 0 && checked_count < selectable.len();
        let select_all = Checkbox::new(all_checked)
            .indeterminate(partial)
            .label("Select all")
            .disabled(selectable.is_empty())
            .on_toggle(move |s: &mut S| access(s).set_checked(side, &selectable, !all_checked))
            .build(k)
            .key(format!("{key}-{prefix}-all"));

        let body = if visible.is_empty() {
            let filtered = !query.text.trim().is_empty();
            let (glyph, heading, hint): (&'static Icon, &'static str, &'static str) = if filtered {
                (&ic::MAGNIFYING_GLASS, "No matches", "Try a different search.")
            } else if side == Side::Left {
                (&ic::CHECKLIST, "Everyone is assigned", "Use Remove to send someone back.")
            } else {
                (&ic::TASK, "Nobody assigned yet", "Pick people from the list on the left.")
            };
            col()
                .key(format!("{key}-{prefix}-empty"))
                .w_full()
                .grow(1.0)
                .center()
                .gap(4.0)
                .py(28.0)
                .child(icon(glyph, 20.0).color(k.c.icon_faint))
                .child(text(heading).font(k.ty.text_small_medium).color(k.c.text_base))
                .child(text(hint).font(k.ty.text_xsmall).color(k.c.text_muted))
        } else {
            let rows: Vec<El> = visible.iter().map(|item| self.item_row(k, side, item)).collect();
            // 注意：`scroll_bar_styled` 会包一层容器，必须放在 `.child(...)` 之后。
            col()
                .key(format!("{key}-{prefix}-scroll"))
                .grow(1.0)
                .min_h(0.0)
                .w_full()
                .scroll(ScrollSpec { stick_bottom: false })
                .child(col().key(format!("{key}-{prefix}-rows")).w_full().px(6.0).pb(6.0).children(rows))
                .scroll_bar_styled(ScrollBarStyle::scroll_view(k))
        };

        col()
            .key(format!("{key}-{prefix}"))
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .radius(k.radius.xl)
            .fill(k.c.bg_base)
            .border(1.0, k.c.border_weak)
            .clip_rounded(k.radius.xl)
            .child(
                row()
                    .w_full()
                    .px(14.0)
                    .py(11.0)
                    .gap(8.0)
                    .items_center()
                    .child(text(title.to_owned()).font(k.ty.body_medium).color(k.c.text_base))
                    .child(Badge::new(total.to_string()).variant(BadgeVariant::Subtle).build(k)),
            )
            .child(el().w_full().h(1.0).fill(k.c.border_weak))
            .child(
                col()
                    .w_full()
                    .px(12.0)
                    .pt(10.0)
                    .pb(6.0)
                    .gap(8.0)
                    .child(search)
                    .child(select_all),
            )
            .child(body)
    }

    fn item_row(&self, k: &Kit, side: Side, item: &TransferItem) -> El {
        let access = self.access;
        let key = self.key;
        let prefix = side.prefix();
        let id = item.id.as_str();
        // 禁用条目只在左侧锁定；右侧的条目始终可勾选、可移回。
        let locked = side == Side::Left && item.disabled;
        let (title_color, desc_color) = if locked {
            (k.c.text_muted, k.c.text_faint)
        } else {
            (k.c.text_base, k.c.text_muted)
        };
        let info = col()
            .gap(1.0)
            .min_w(0.0)
            .child(text(item.title.clone()).font(k.ty.ui_medium).color(title_color).truncate())
            .child(text(item.description.clone()).font(k.ty.text_xsmall).color(desc_color).truncate());
        let toggle_id = item.id.clone();
        let checkbox = Checkbox::new(self.state.is_checked(side, id))
            .label(item.title.clone())
            .description(item.description.clone())
            .hide_label()
            .hide_description()
            .content(info)
            .disabled(locked)
            .on_toggle(move |s: &mut S| access(s).toggle(side, &toggle_id))
            .build(k)
            .key(format!("{key}-{prefix}-check-{id}"));

        let mut line = row()
            .key(format!("{key}-{prefix}-row-{id}"))
            .w_full()
            .px(8.0)
            .py(8.0)
            .gap(10.0)
            .items_center()
            .radius(k.radius.md);
        if !locked {
            line = line.hover_fill(k.c.hover);
        }
        line = line.child(checkbox).child(el().grow(1.0));
        if locked {
            line = line.child(Badge::new("On leave").variant(BadgeVariant::Subtle).build(k));
        }
        line
    }
}
