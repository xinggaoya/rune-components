//! Button groups and split buttons.

use std::rc::Rc;

use rune::{El, Icon, Tx, TxHandler, col, row};
use rune_headless::{Acts, Placement};
use rune_tokens::{ControlSize, Theme};

use crate::button::{Button, ButtonVariant, IconButton, IconButtonVariant};
use crate::overlay::{Dropdown, MenuEntry};

/// Joins related buttons into one toolbar group.
///
/// ```ignore
/// ButtonGroup::new()
///     .child(Button::new("Bold").variant(ButtonVariant::Soft).build(&theme))
///     .child(Button::new("Italic").variant(ButtonVariant::Ghost).build(&theme))
///     .attached()
///     .build(&theme)
/// ```
pub struct ButtonGroup {
    key: Option<String>,
    children: Vec<El>,
    vertical: bool,
    attached: bool,
    gap: f32,
    label: Option<String>,
}

impl ButtonGroup {
    pub fn new() -> Self {
        Self { key: None, children: Vec::new(), vertical: false, attached: false, gap: 8.0, label: None }
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Stacks the buttons vertically.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Removes the gap so the buttons read as one connected control.
    pub fn attached(mut self) -> Self {
        self.attached = true;
        self
    }

    /// Gap between buttons when not [`ButtonGroup::attached`] (default 8).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Accessible name of the group (`role="group"`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, _t: &Theme) -> El {
        let mut group = if self.vertical { col() } else { row() };
        group = group
            .key(self.key.unwrap_or_else(|| "button-group".to_owned()))
            .role("group")
            .gap(if self.attached { 0.0 } else { self.gap })
            .items_center();
        if self.vertical {
            group = group.items_start();
        }
        if let Some(label) = self.label {
            group = group.label(label);
        }
        group.children(self.children)
    }
}

impl Default for ButtonGroup {
    fn default() -> Self {
        Self::new()
    }
}

type PressFn = Rc<dyn Fn(&mut Acts)>;
type SelectFn = Rc<dyn Fn(&str, &mut Acts)>;

/// Primary button paired with a menu of related actions.
///
/// ```ignore
/// SplitButton::new("save", "Save")
///     .on_press(|s: &mut App, _: &mut Tx| s.save())
///     .item(MenuItem::new("save-as", "Save as…"))
///     .item(MenuItem::new("export", "Export as PDF"))
///     .open(s.save_menu_open)
///     .on_toggle(|s: &mut App| s.save_menu_open = !s.save_menu_open)
///     .on_close(|s: &mut App| s.save_menu_open = false)
///     .on_select(|s: &mut App, id, _: &mut Tx| s.run(id))
///     .build(&theme, &mut layer);
/// ```
pub struct SplitButton {
    key: String,
    label: String,
    icon: Option<&'static Icon>,
    variant: ButtonVariant,
    size: ControlSize,
    disabled: bool,
    open: bool,
    placement: Placement,
    entries: Vec<MenuEntry>,
    menu_label: Option<String>,
    on_press: Option<PressFn>,
    on_toggle: Option<PressFn>,
    on_close: Option<Rc<dyn Fn() -> TxHandler>>,
    on_select: Option<SelectFn>,
}

impl SplitButton {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            variant: ButtonVariant::Primary,
            size: ControlSize::Regular,
            disabled: false,
            open: false,
            placement: Placement::BottomEnd,
            entries: Vec::new(),
            menu_label: None,
            on_press: None,
            on_toggle: None,
            on_close: None,
            on_select: None,
        }
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    /// Accessible name of the menu button (defaults to the label).
    pub fn menu_label(mut self, label: impl Into<String>) -> Self {
        self.menu_label = Some(label.into());
        self
    }

    /// Action of the main button.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_press = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, tx));
        }));
        self
    }

    /// Called when the chevron button is pressed (toggle `open`).
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_toggle = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    /// Called on Escape, an outside press, or after choosing a menu item.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    /// Called with the chosen menu item id (the menu's close handler runs afterwards).
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let mut primary = Button::new(self.label.clone()).variant(self.variant).size(self.size).disabled(self.disabled);
        if let Some(icon) = self.icon {
            primary = primary.icon(icon);
        }
        if let Some(press) = &self.on_press {
            let mut acts = Acts::new();
            press(&mut acts);
            primary = primary.with_acts(acts);
        }
        let primary = primary.build(t).key(format!("{}-action", self.key));

        let chevron_variant = match self.variant {
            ButtonVariant::Primary => IconButtonVariant::Solid,
            ButtonVariant::Danger => IconButtonVariant::Danger,
            ButtonVariant::Secondary | ButtonVariant::Outline => IconButtonVariant::Secondary,
            _ => IconButtonVariant::Ghost,
        };
        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let menu_name = self.menu_label.clone().unwrap_or_else(|| format!("{} options", self.label));
        let toggle = IconButton::new(&rune_icons::CHEVRON_DOWN)
            .label(menu_name)
            .variant(chevron_variant)
            .size(self.size)
            .disabled(self.disabled)
            .with_acts(toggle_acts)
            .build(t)
            .key(format!("{}-toggle", self.key));

        let trigger = row()
            .key(format!("{}-trigger", self.key))
            .items_center()
            .gap(1.0)
            .child(primary)
            .child(toggle);

        let mut dropdown = Dropdown::new(&self.key)
            .trigger(trigger)
            .open(self.open)
            .placement(self.placement)
            .label(self.menu_label.clone().unwrap_or_else(|| self.label.clone()))
            .items(self.entries);
        if let Some(close) = self.on_close {
            dropdown = dropdown.on_close_erased(close);
        }
        if let Some(select) = self.on_select {
            dropdown = dropdown.on_select_erased(select);
        }
        dropdown.build(t, layer)
    }
}
