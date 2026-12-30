//! Menus: inline menu panels, dropdown menus and context menus.

use std::rc::Rc;

use rune::{Align, El, HasPopup, Icon, Key, KeyEvent, KeyHandler, Side, StateAccess, Transition, Tx, TxHandler, col, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton, Dismiss, Placement, Popover as HeadlessPopover, format_shortcut};
use rune_tokens::{ElevationLevel, Theme};

use crate::style::{glyph, hover_motion, key_slug};

/// One actionable row in a menu.
#[derive(Clone)]
pub struct MenuItem {
    id: String,
    label: String,
    icon: Option<&'static Icon>,
    shortcut: Option<String>,
    disabled: bool,
    danger: bool,
    checked: Option<bool>,
    submenu: Option<Vec<MenuEntry>>,
}

impl MenuItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            disabled: false,
            danger: false,
            checked: None,
            submenu: None,
        }
    }

    /// Leading icon (ignored for checkable items, which reserve the leading slot for the check).
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Accelerator hint shown at the trailing edge, e.g. `"cmd+c"`.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Destructive action styled in the danger colour.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// Makes this a checkable item (`menuitemcheckbox`) with the given state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Nests a submenu opened by hovering or activating this item.
    pub fn submenu(mut self, entries: impl IntoIterator<Item = impl Into<MenuEntry>>) -> Self {
        self.submenu = Some(entries.into_iter().map(Into::into).collect());
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// Visible label of the item.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Accelerator hint, if any.
    pub fn shortcut_hint(&self) -> Option<&str> {
        self.shortcut.as_deref()
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }
}

/// An entry in a menu: an item, a separator or a section heading.
#[derive(Clone)]
pub enum MenuEntry {
    Item(MenuItem),
    Separator,
    Group(String),
}

impl From<MenuItem> for MenuEntry {
    fn from(item: MenuItem) -> Self {
        MenuEntry::Item(item)
    }
}

type SelectFn = Rc<dyn Fn(&str, &mut Acts)>;
type SubmenuFactory = Rc<dyn Fn(Option<String>) -> TxHandler>;

fn first_enabled_item_key(entries: &[MenuEntry]) -> Option<String> {
    entries.iter().find_map(|entry| match entry {
        MenuEntry::Item(item) if !item.disabled => Some(format!("item-{}", key_slug(&item.id))),
        _ => None,
    })
}

fn submenu_handler<S: 'static>(f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static) -> SubmenuFactory {
    let f = Rc::new(f);
    Rc::new(move |value: Option<String>| {
        let f = f.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, value.as_deref(), tx))
    })
}

/// Hover listener: entering a submenu parent opens its submenu, entering any other item closes it.
fn hover_submenu(id: Option<String>, factory: &SubmenuFactory) -> rune::BoolHandler {
    let factory = factory.clone();
    rune::BoolHandler::from_erased(move |state: rune::StateAccess<'_>, hovered: bool, tx: &mut Tx| {
        if hovered {
            factory(id.clone()).call(state, tx);
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn push_item(
    t: &Theme,
    key: &str,
    index: usize,
    item: MenuItem,
    select: Option<&SelectFn>,
    after: Option<&TxHandler>,
    sub_open: Option<&str>,
    on_submenu: Option<&SubmenuFactory>,
    parent: Option<(String, String)>,
) -> El {
    let c = &t.colors;
    let panel_key = format!("{key}-menu");
    let row_key = format!("item-{}", key_slug(&item.id));
    let is_submenu = item.submenu.is_some();
    let submenu_open = is_submenu && sub_open == Some(item.id.as_str());
    let mut visual = row()
        .key(row_key.clone())
        .w_full()
        .h(32.0)
        .px(10.0)
        .gap(8.0)
        .items_center()
        .radius(t.radius.sm);
    if !item.disabled {
        visual = visual.hover_fill(c.surface_hover).press_fill(c.surface_active);
    }
    if submenu_open {
        visual = visual.fill(c.surface_hover);
    }
    if let Some(on) = item.checked {
        let mark = if on { glyph(&rune_icons::CHECK, 13.0, c.text_accent) } else { el() };
        visual = visual.child(el().size(14.0, 14.0).center().a11y_hidden().child(mark));
    } else if let Some(icon) = item.icon {
        let tint = if item.disabled {
            c.text_disabled
        } else if item.danger {
            c.danger.fg
        } else {
            c.text_muted
        };
        visual = visual.child(glyph(icon, 14.0, tint));
    }
    let ink = if item.disabled {
        c.text_disabled
    } else if item.danger {
        c.danger.fg
    } else {
        c.text
    };
    visual = visual
        .child(text(item.label.clone()).font(t.typography.ui).color(ink).grow(1.0).truncate());
    if let Some(shortcut) = &item.shortcut {
        visual = visual.child(text(format_shortcut(shortcut)).font(t.typography.caption).color(c.text_subtle));
    }
    if is_submenu {
        visual = visual.child(glyph(
            &rune_icons::CHEVRON_RIGHT,
            13.0,
            if item.disabled { c.text_disabled } else { c.text_subtle },
        ));
    }
    let visual = hover_motion(visual);
    let mut acts = Acts::new();
    if is_submenu {
        if let Some(factory) = on_submenu.filter(|_| !item.disabled) {
            let next = if submenu_open { None } else { Some(item.id.clone()) };
            acts.press_handler(factory(next));
        }
    } else if let Some(select) = select {
        select(&item.id, &mut acts);
    }
    let mut row_el = HeadlessButton::new(visual)
        .label(item.label.clone())
        .disabled(item.disabled)
        .with_acts(acts)
        .build();
    if let Some(after) = after {
        // `El::on_press` replaces, so run the menu's own handler first and chain the follow-up
        // (the menu's close callback) after it. Submenu parents stay open until an entry is chosen.
        if !is_submenu {
            row_el = row_el.chain_on_press(after.clone());
        }
    }
    let role = if item.checked.is_some() { "menuitemcheckbox" } else { "menuitem" };
    row_el = row_el.role(role);
    if let Some(on) = item.checked {
        row_el = row_el.checked(on);
    }
    if is_submenu {
        row_el = row_el.has_popup(HasPopup::Menu).expanded(submenu_open);
    }
    if let Some(factory) = on_submenu.filter(|_| !item.disabled) {
        let id = if is_submenu { Some(item.id.clone()) } else { None };
        row_el = row_el.on_hover_change_handler(hover_submenu(id, factory));
    }
    if !item.disabled && (is_submenu || parent.is_some()) {
        let first_child = item.submenu.as_deref().and_then(first_enabled_item_key);
        let child_panel_key = format!("{key}-sub-{}-menu", key_slug(&item.id));
        let factory = on_submenu.cloned();
        let item_id = item.id.clone();
        let handler = KeyHandler::from_erased(move |state: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| match ev.key {
            Key::Right if is_submenu => {
                let Some(first) = first_child.clone() else { return false };
                if submenu_open {
                    tx.focus_in(child_panel_key.clone(), first, tx.by_keys());
                    true
                } else if let Some(factory) = &factory {
                    factory(Some(item_id.clone())).call(state, tx);
                    tx.focus_in(child_panel_key.clone(), first, tx.by_keys());
                    true
                } else {
                    false
                }
            }
            Key::Left => {
                let Some((parent_panel, parent_item)) = parent.clone() else { return false };
                if let Some(factory) = &factory {
                    factory(None).call(state, tx);
                }
                tx.focus_in(parent_panel, parent_item, tx.by_keys());
                true
            }
            _ => false,
        });
        row_el = row_el.on_key_handler(handler);
    }
    row_el = t.focus(row_el);
    let _ = index;
    match (&item.submenu, submenu_open) {
        (Some(entries), true) => {
            let sub_key = format!("{key}-sub-{}", key_slug(&item.id));
            let child_parent = Some((panel_key, row_key.clone()));
            let sub_panel = render_menu_panel(
                t,
                &sub_key,
                entries.clone(),
                select,
                after,
                None,
                None,
                sub_open,
                on_submenu,
                child_parent,
            );
            let anchored = sub_panel.anchored(row_key, Side::Right, Align::Start, 4.0);
            el().key(format!("{key}-subwrap-{}", key_slug(&item.id))).child(row_el).child(anchored)
        }
        _ => row_el,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_menu_panel(
    t: &Theme,
    key: &str,
    entries: Vec<MenuEntry>,
    select: Option<&SelectFn>,
    after: Option<&TxHandler>,
    width: Option<f32>,
    label: Option<&str>,
    sub_open: Option<&str>,
    on_submenu: Option<&SubmenuFactory>,
    parent: Option<(String, String)>,
) -> El {
    let c = &t.colors;
    let mut panel = col()
        .key(format!("{key}-menu"))
        .role("menu")
        .focus_group()
        .focus_group_wrap(true)
        .gap(2.0)
        .padding(5.0)
        .min_w(200.0);
    if let Some(w) = width {
        panel = panel.w(w);
    }
    if let Some(label) = label {
        panel = panel.label(label.to_owned());
    }
    for (i, entry) in entries.into_iter().enumerate() {
        match entry {
            MenuEntry::Separator => {
                panel = panel.child(
                    el().key(format!("sep-{i}")).w_full().my(4.0).h(1.0).fill(c.border_subtle).a11y_hidden(),
                );
            }
            MenuEntry::Group(title) => {
                panel = panel.child(
                    text(title)
                        .key(format!("group-{i}"))
                        .font(t.typography.caption)
                        .color(c.text_subtle)
                        .px(10.0)
                        .pt(8.0)
                        .pb(4.0),
                );
            }
            MenuEntry::Item(item) => {
                panel = panel.child(push_item(t, key, i, item, select, after, sub_open, on_submenu, parent.clone()));
            }
        }
    }
    // No rounded clip so a submenu anchored to an item can overflow the panel.
    t.elevate(
        panel.fill(c.overlay).border(1.0, c.border).radius(t.radius.lg),
        ElevationLevel::Floating,
    )
}

fn select_handler<S: 'static>(f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> SelectFn {
    let f = Rc::new(f);
    Rc::new(move |id: &str, acts: &mut Acts| {
        let f = f.clone();
        let id = id.to_owned();
        acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
    })
}

fn close_handler<S: 'static>(f: impl Fn(&mut S) + 'static) -> Rc<dyn Fn() -> TxHandler> {
    let f = Rc::new(f);
    Rc::new(move || {
        let f = f.clone();
        TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
    })
}

fn close_tx_handler<S: 'static>(f: impl Fn(&mut S, &mut Tx) + 'static) -> Rc<dyn Fn() -> TxHandler> {
    let f = Rc::new(f);
    Rc::new(move || {
        let f = f.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, tx))
    })
}

/// Vertical menu panel: items, separators, section headings and checkable items.
///
/// ```ignore
/// Menu::new()
///     .group("Edit")
///     .item(MenuItem::new("copy", "Copy").icon(&icons::COPY).shortcut("cmd+c"))
///     .item(MenuItem::new("rename", "Rename").icon(&icons::PENCIL))
///     .separator()
///     .item(MenuItem::new("delete", "Delete").icon(&icons::TRASH).danger(true))
///     .on_select(|s: &mut App, id, _: &mut Tx| s.run(id))
///     .build(&theme)
/// ```
pub struct Menu {
    key: Option<String>,
    entries: Vec<MenuEntry>,
    select: Option<SelectFn>,
    width: Option<f32>,
    label: Option<String>,
    submenu_open: Option<String>,
    on_submenu: Option<SubmenuFactory>,
}

impl Menu {
    pub fn new() -> Self {
        Self { key: None, entries: Vec::new(), select: None, width: None, label: None, submenu_open: None, on_submenu: None }
    }

    pub fn item(mut self, item: impl Into<MenuEntry>) -> Self {
        self.entries.push(item.into());
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<MenuEntry>>) -> Self {
        self.entries.extend(items.into_iter().map(Into::into));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(MenuEntry::Separator);
        self
    }

    pub fn group(mut self, title: impl Into<String>) -> Self {
        self.entries.push(MenuEntry::Group(title.into()));
        self
    }

    /// Called with the item id when an enabled item is activated.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.select = Some(select_handler(f));
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Accessible name of the menu.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Id of the submenu item whose submenu is open (controlled by the application).
    pub fn submenu_open(mut self, id: Option<impl Into<String>>) -> Self {
        self.submenu_open = id.map(Into::into);
        self
    }

    /// Called with the item id when the pointer enters a submenu parent (or another item, closing it).
    pub fn on_submenu<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static) -> Self {
        self.on_submenu = Some(submenu_handler(f));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let key = self.key.unwrap_or_else(|| "menu-panel".to_owned());
        render_menu_panel(
            t,
            &key,
            self.entries,
            self.select.as_ref(),
            None,
            self.width,
            self.label.as_deref(),
            self.submenu_open.as_deref(),
            self.on_submenu.as_ref(),
            None,
        )
    }
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

/// Trigger + dropdown menu mounted into the overlay layer.
///
/// ```ignore
/// let trigger = IconButton::new(&icons::MORE_HORIZONTAL).label("More").build(&theme).key("more");
/// Dropdown::new("more-menu")
///     .trigger(trigger)
///     .open(s.menu_open)
///     .on_close(|s: &mut App| s.menu_open = false)
///     .item(MenuItem::new("rename", "Rename").icon(&icons::PENCIL))
///     .item(MenuItem::new("delete", "Delete").danger(true))
///     .on_select(|s: &mut App, id, _: &mut Tx| s.handle(id))
///     .build(&theme, &mut layer);
/// ```
pub struct Dropdown {
    key: String,
    trigger: Option<El>,
    entries: Vec<MenuEntry>,
    open: bool,
    placement: Placement,
    width: Option<f32>,
    label: Option<String>,
    on_close: Option<Rc<dyn Fn() -> TxHandler>>,
    on_select: Option<SelectFn>,
    submenu_open: Option<String>,
    on_submenu: Option<SubmenuFactory>,
}

impl Dropdown {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            trigger: None,
            entries: Vec::new(),
            open: false,
            placement: Placement::BottomEnd,
            width: None,
            label: None,
            on_close: None,
            on_select: None,
            submenu_open: None,
            on_submenu: None,
        }
    }

    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn item(mut self, item: impl Into<MenuEntry>) -> Self {
        self.entries.push(item.into());
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<MenuEntry>>) -> Self {
        self.entries.extend(items.into_iter().map(Into::into));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(MenuEntry::Separator);
        self
    }

    pub fn group(mut self, title: impl Into<String>) -> Self {
        self.entries.push(MenuEntry::Group(title.into()));
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Accessible name of the menu.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Called on Escape, outside press, or after choosing an item.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_handler(f));
        self
    }

    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(close_tx_handler(f));
        self
    }

    /// Called with the chosen item id (after which the menu's close handler runs).
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(select_handler(f));
        self
    }

    pub(crate) fn on_close_erased(mut self, f: Rc<dyn Fn() -> TxHandler>) -> Self {
        self.on_close = Some(f);
        self
    }

    pub(crate) fn on_select_erased(mut self, f: SelectFn) -> Self {
        self.on_select = Some(f);
        self
    }

    /// Id of the submenu item whose submenu is open (controlled by the application).
    pub fn submenu_open(mut self, id: Option<impl Into<String>>) -> Self {
        self.submenu_open = id.map(Into::into);
        self
    }

    /// Called with the item id when the pointer enters a submenu parent (or another item, closing it).
    pub fn on_submenu<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static) -> Self {
        self.on_submenu = Some(submenu_handler(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let close = self.on_close.as_ref().map(|f| f());
        let panel = render_menu_panel(
            t,
            &self.key,
            self.entries,
            self.on_select.as_ref(),
            close.as_ref(),
            self.width,
            self.label.as_deref(),
            self.submenu_open.as_deref(),
            self.on_submenu.as_ref(),
            None,
        );
        let mut pop = HeadlessPopover::new(&self.key)
            .role("menu")
            .has_popup(Some(HasPopup::Menu))
            .open(self.open)
            .placement(self.placement)
            .gap(6.0)
            .wrap_trigger(false)
            .label(self.label.clone().unwrap_or_else(|| t.labels.menu.clone()))
            .transition(Transition::scale(0.97))
            .content(panel);
        if let Some(trigger) = self.trigger {
            pop = pop.trigger(trigger);
        }
        if let Some(close) = close {
            pop = pop.on_close_handler(close);
        }
        pop.build(layer)
    }
}

mod context;
pub use context::{ContextMenu, context_menu_target};
#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime};

    struct MenuState {
        submenu: Option<String>,
        picked: Option<String>,
    }

    fn menu_view(s: &MenuState, _: &mut Cx<MenuState>) -> El {
        let t = Theme::dark();
        let menu = Menu::new()
            .item(MenuItem::new("share", "Share").submenu([
                MenuItem::new("link", "Copy link"),
                MenuItem::new("email", "Email"),
            ]))
            .item(MenuItem::new("more", "More"))
            .on_select(|s: &mut MenuState, id, _| s.picked = Some(id.to_owned()))
            .submenu_open(s.submenu.clone())
            .on_submenu(|s: &mut MenuState, id, _| s.submenu = id.map(str::to_owned))
            .build(&t);
        col().key("root").size(360.0, 240.0).padding(12.0).child(menu)
    }

    fn press(rt: &mut Runtime<MenuState>, time: &mut f64, key: Key) {
        rt.key(KeyEvent { key, mods: Mods::NONE });
        for _ in 0..2 {
            *time += 1.0 / 60.0;
            rt.frame(*time);
        }
    }

    #[test]
    fn submenu_keyboard_right_enters_and_left_returns() {
        let mut rt = Runtime::new(MenuState { submenu: None, picked: None }, menu_view, (380.0, 260.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let mut time = 2.0 / 60.0;
        press(&mut rt, &mut time, Key::Tab);
        press(&mut rt, &mut time, Key::Right);
        assert_eq!(rt.state.submenu.as_deref(), Some("share"), "Right opens the submenu");
        assert_eq!(rt.presented_focus_key(), Some("item-link"), "focus moves into the first submenu item");
        press(&mut rt, &mut time, Key::Enter);
        assert_eq!(rt.state.picked.as_deref(), Some("link"));
        press(&mut rt, &mut time, Key::Left);
        assert_eq!(rt.state.submenu, None, "Left closes the submenu");
        assert_eq!(rt.presented_focus_key(), Some("item-share"), "Left returns focus to the parent item");
        press(&mut rt, &mut time, Key::Right);
        assert_eq!(rt.state.submenu.as_deref(), Some("share"), "the parent can reopen its submenu");
    }
}
