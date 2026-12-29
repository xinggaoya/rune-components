
use super::*;

/// One top-level menu of a [`Menubar`].
#[derive(Clone)]
pub struct MenubarMenu {
    pub(super) id: String,
    pub(super) label: String,
    pub(super) entries: Vec<MenuEntry>,
}

impl MenubarMenu {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), entries: Vec::new() }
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
}

pub(super) type OpenFn = Rc<dyn Fn(Option<String>) -> TxHandler>;
pub(super) type SelectIdFn = Rc<dyn Fn(&str) -> TxHandler>;

/// Desktop-style menu bar: top-level triggers with dropdown panels.
///
/// ```ignore
/// Menubar::new("app-menu", [
///         MenubarMenu::new("file", "File").item(MenuItem::new("new", "New")).item(MenuItem::new("open", "Open")),
///         MenubarMenu::new("edit", "Edit").item(MenuItem::new("copy", "Copy").shortcut("cmd+c")),
///     ])
///     .open(s.menubar_open.as_deref())
///     .on_open(|s: &mut App, id, _: &mut Tx| s.menubar_open = id.map(str::to_owned))
///     .on_select(|s: &mut App, id, _: &mut Tx| s.run(id))
///     .build(&theme, &mut layer);
/// ```
pub struct Menubar {
    pub(super) key: String,
    pub(super) menus: Vec<MenubarMenu>,
    pub(super) open: Option<String>,
    pub(super) on_open: Option<OpenFn>,
    pub(super) on_select: Option<SelectIdFn>,
}

impl Menubar {
    pub fn new(key: impl Into<String>, menus: impl IntoIterator<Item = MenubarMenu>) -> Self {
        Self { key: key.into(), menus: menus.into_iter().collect(), open: None, on_open: None, on_select: None }
    }

    /// Id of the open menu (controlled).
    pub fn open(mut self, open: Option<&str>) -> Self {
        self.open = open.map(str::to_owned);
        self
    }

    /// Called with the menu id to open, or `None` to close (on trigger press, choosing an item, Escape or an outside press).
    pub fn on_open<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_open = Some(Rc::new(move |id: Option<String>| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, id.as_deref(), tx))
        }));
        self
    }

    /// Called with the chosen item id.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |id: &str| {
            let f = f.clone();
            let id = id.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let open_id = self.open.clone();
        let bar = row().key(self.key.clone()).role("menubar").h(34.0).gap(2.0).items_center().padding(4.0).child(
            el().key("bar").h_full().gap(2.0).items_center().children(self.menus.iter().map(|menu| {
                let open = open_id.as_deref() == Some(menu.id.as_str());
                let mut acts = Acts::new();
                if let Some(on_open) = &self.on_open {
                    let next = if open { None } else { Some(menu.id.clone()) };
                    acts.press_handler(on_open(next));
                }
                let visual = row()
                    .key(format!("{}-trigger-{}", self.key, key_slug(&menu.id)))
                    .h(26.0)
                    .px(10.0)
                    .center()
                    .radius(t.radius.sm)
                    .fill(if open { c.surface_hover } else { rune::Color::TRANSPARENT })
                    .child(text(menu.label.clone()).font(t.typography.ui).color(c.text));
                let button = HeadlessButton::new(visual)
                    .label(menu.label.clone())
                    .with_acts(acts)
                    .build()
                    .expanded(open)
                    .has_popup(HasPopup::Menu);
                t.focus(button)
            })),
        );

        // Open menu panel: anchored to its trigger, with a non-modal dismiss layer.
        if let Some(open_id) = open_id
            && let Some(menu) = self.menus.iter().find(|m| m.id == open_id) {
                let panel_key = format!("{}-panel-{}", self.key, key_slug(&menu.id));
                let mut panel = col()
                    .key(&panel_key)
                    .role("menu")
                    .gap(2.0)
                    .padding(5.0)
                    .min_w(200.0)
                    .fill(c.overlay)
                    .border(1.0, c.border)
                    .radius(t.radius.lg);
                panel = t.elevate(panel, ElevationLevel::Floating);
                let mut entries = Vec::new();
                for (index, entry) in menu.entries.iter().enumerate() {
                    match entry {
                        MenuEntry::Separator => entries.push(el().key(format!("sep-{index}")).w_full().my(4.0).h(1.0).fill(c.border_subtle).a11y_hidden()),
                        MenuEntry::Group(title) => entries.push(
                            text(title.clone())
                                .key(format!("group-{index}"))
                                .font(t.typography.caption)
                                .color(c.text_subtle)
                                .px(10.0)
                                .pt(8.0)
                                .pb(4.0),
                        ),
                        MenuEntry::Item(item) => entries.push(menubar_item(t, item, self.on_select.as_ref(), self.on_open.as_ref())),
                    }
                }
                panel = panel.children(entries);
                let trigger_key = format!("{}-trigger-{}", self.key, key_slug(&menu.id));
                let mut surface = panel
                    .anchored(trigger_key, Side::Bottom, Align::Start, 4.0)
                    .transition(Transition::scale(0.97));
                if let Some(on_open) = &self.on_open {
                    let dismiss = Dismiss::non_modal_handler(format!("{}-scrim", self.key), on_open(None));
                    surface = dismiss.mount(surface, layer);
                }
                layer.push(surface);
            }
        bar
    }
}

pub(super) fn menubar_item(t: &Theme, item: &MenuItem, select: Option<&SelectIdFn>, on_open: Option<&OpenFn>) -> El {
    let c = &t.colors;
    let id = item.id().to_owned();
    let label = item.label().to_owned();
    let mut visual = row()
        .key(format!("item-{}", key_slug(&id)))
        .w_full()
        .h(30.0)
        .px(10.0)
        .gap(8.0)
        .items_center()
        .radius(t.radius.sm)
        .hover_fill(c.surface_hover)
        .press_fill(c.surface_active);
    if let Some(shortcut) = item.shortcut_hint() {
        visual = visual
            .child(text(label.clone()).font(t.typography.ui).color(c.text).grow(1.0).truncate())
            .child(text(rune_headless::format_shortcut(shortcut)).font(t.typography.caption).color(c.text_subtle));
    } else {
        visual = visual.child(text(label.clone()).font(t.typography.ui).color(c.text).grow(1.0).truncate());
    }
    let mut button = HeadlessButton::new(visual).label(label).disabled(item.is_disabled()).build().role("menuitem");
    if !item.is_disabled()
        && let Some(select) = select {
            button = button.chain_on_press(select(&id));
        }
    if let Some(on_open) = on_open {
        button = button.chain_on_press(on_open(None));
    }
    t.focus(button)
}

// ============================================================================================
// Anchor (table of contents)
// ============================================================================================

/// One entry of an [`Anchor`] table of contents.
#[derive(Clone, Debug)]
pub struct AnchorItem {
    pub(super) id: String,
    pub(super) label: String,
    pub(super) level: u8,
}
