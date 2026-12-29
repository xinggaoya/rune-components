//! Application layout: sticky headers, back-to-top, app shell (page / toolbar / titlebar),
//! resizable split views, menubars and anchors.

use std::rc::Rc;

use rune::{Align, DragHandler, El, HasPopup, Key, KeyHandler, Phase, Side, StateAccess, Transition, Tx, TxHandler, col, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton, Dismiss};
use rune_tokens::{ElevationLevel, Theme};

use crate::overlay::{MenuEntry, MenuItem};
use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::{glyph, key_slug};

// ============================================================================================
// Sticky
// ============================================================================================

/// Pins its child to the top (or bottom) of the nearest scroll viewport once it would scroll past.
///
/// ```ignore
/// Sticky::new(0.0).child(header_row).build(&theme)
/// ```
pub struct Sticky {
    top: f32,
    bottom: Option<f32>,
    shadow: Option<rune::Shadow>,
    child: Option<El>,
}

impl Sticky {
    /// Sticks `inset` points below the viewport's top edge.
    pub fn new(top: f32) -> Self {
        Self { top, bottom: None, shadow: None, child: None }
    }

    /// Sticks to the bottom edge instead, `inset` points above it.
    pub fn bottom(mut self, inset: f32) -> Self {
        self.bottom = Some(inset);
        self
    }

    /// Shadow drawn while the element is stuck.
    pub fn shadow(mut self, shadow: rune::Shadow) -> Self {
        self.shadow = Some(shadow);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    pub fn build(self, _t: &Theme) -> El {
        let inner = self.child.unwrap_or_else(el);
        let mut sticky = match self.bottom {
            Some(inset) => el().sticky_bottom(inset),
            None => el().sticky_top(self.top),
        };
        if let Some(shadow) = self.shadow {
            sticky = sticky.stuck_shadow(shadow);
        }
        sticky.child(inner)
    }
}

// ============================================================================================
// BackTop
// ============================================================================================

/// Floating "back to top" button, shown while the page is scrolled past a threshold.
///
/// Watch a [`ScrollArea`](crate::ScrollArea) with `ScrollArea::on_scroll` to flip `visible` when
/// the offset crosses a threshold, and wire [`BackTop::scroll_to`] so pressing the button glides
/// that viewport back to the top:
///
/// ```ignore
/// // in the view
/// ScrollArea::vertical()
///     .key("page-scroll")
///     .on_scroll(|s: &mut App, pos, tx| {
///         let show = pos.offset[1] > 280.0;
///         if s.show_back_top != show { s.show_back_top = show; } else { tx.live_only(); }
///     })
///     .child(content)
///     .build(&theme)
/// // in the overlay layer
/// BackTop::new("to-top").visible(s.show_back_top).scroll_to("page-scroll").build(&theme, &mut layer);
/// ```
pub struct BackTop {
    key: String,
    visible: bool,
    label: Option<String>,
    bottom: f32,
    right: f32,
    on_press: Option<Rc<dyn Fn(&mut Acts)>>,
    scroll_to: Option<String>,
}

impl BackTop {
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into(), visible: false, label: None, bottom: 24.0, right: 24.0, on_press: None, scroll_to: None }
    }

    /// Shows the button (flip it from a `ScrollArea::on_scroll` observer or app state).
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Pressing the button glides the scroll viewport keyed `key` back to the top
    /// (`Tx::scroll_to`). Ignored when [`BackTop::on_press`] is also set.
    pub fn scroll_to(mut self, key: impl Into<String>) -> Self {
        self.scroll_to = Some(key.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Distance from the window's bottom and right edges (default 24).
    pub fn inset(mut self, bottom: f32, right: f32) -> Self {
        self.bottom = bottom;
        self.right = right;
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_press = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, tx));
        }));
        self
    }

    /// Pushes nothing and returns a hidden placeholder when not visible; otherwise the overlay button.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        if !self.visible {
            return el().key(format!("{}-slot", self.key)).hidden(true);
        }
        let c = &t.colors;
        let label = self.label.unwrap_or_else(|| t.labels.back_to_top.clone());
        let mut acts = Acts::new();
        if let Some(press) = &self.on_press {
            press(&mut acts);
        } else if let Some(key) = self.scroll_to.clone() {
            acts.press_tx_any(move |tx: &mut Tx| tx.scroll_to(key.clone(), 0.0, 0.0));
        }
        let button = row()
            .key(self.key.clone())
            .role("button")
            .label(label.clone())
            .size(40.0, 40.0)
            .center()
            .radius(rune_tokens::Radius::FULL)
            .fill(c.overlay)
            .border(1.0, c.border)
            .hover_fill(c.surface_hover)
            .press_fill(c.surface_active)
            .press_scale(0.94)
            .child(glyph(&rune_icons::ARROW_UP, 16.0, c.text))
            .help(label);
        let button = t.focus(acts.apply(button, true));
        let elevated = t.elevate(button, ElevationLevel::Floating).transition(Transition::scale(0.9));
        layer.push(el().pin(None, None, Some(self.right), Some(self.bottom)).child(elevated));
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}

// ============================================================================================
// AppShell / Page / Toolbar / Titlebar
// ============================================================================================

/// Window skeleton: optional titlebar, sidebar, toolbar, scrollable content and footer.
///
/// ```ignore
/// AppShell::new("app")
///     .titlebar(titlebar)
///     .sidebar(sidebar)
///     .toolbar(toolbar)
///     .content(page)
///     .build(&theme)
/// ```
pub struct AppShell {
    key: String,
    titlebar: Option<El>,
    sidebar: Option<El>,
    toolbar: Option<El>,
    content: Option<El>,
    footer: Option<El>,
    background: bool,
}

impl AppShell {
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into(), titlebar: None, sidebar: None, toolbar: None, content: None, footer: None, background: true }
    }

    pub fn titlebar(mut self, titlebar: El) -> Self {
        self.titlebar = Some(titlebar);
        self
    }

    pub fn sidebar(mut self, sidebar: El) -> Self {
        self.sidebar = Some(sidebar);
        self
    }

    pub fn toolbar(mut self, toolbar: El) -> Self {
        self.toolbar = Some(toolbar);
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Paints the theme canvas behind everything (default `true`).
    pub fn background(mut self, background: bool) -> Self {
        self.background = background;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let mut shell = col().key(self.key).w_full().h_full();
        if self.background {
            shell = shell.fill(t.colors.canvas);
        }
        if let Some(titlebar) = self.titlebar {
            shell = shell.child(titlebar);
        }
        let mut middle = row().key("middle").w_full().grow(1.0).min_h(0.0);
        if let Some(sidebar) = self.sidebar {
            middle = middle.child(sidebar);
        }
        let mut main = col().key("main").grow(1.0).min_w(0.0).min_h(0.0);
        if let Some(toolbar) = self.toolbar {
            main = main.child(toolbar);
        }
        let viewport = col()
            .key("content-scroll")
            .scroll(rune::ScrollSpec { stick_bottom: false })
            .scroll_edge_fade(16.0)
            .child(el().w_full().padding(24.0).child(self.content.unwrap_or_else(el)));
        let scroll = with_scroll_bar(viewport, "content-scroll", ScrollAxis::Vertical, t)
            .w_full()
            .grow(1.0)
            .min_h(0.0);
        main = main.child(scroll);
        if let Some(footer) = self.footer {
            main = main.child(footer);
        }
        middle = middle.child(main);
        shell.child(middle)
    }
}

/// Top application title bar with left/centre/right slots.
pub struct Titlebar {
    title: String,
    left: Option<El>,
    center: Option<El>,
    right: Option<El>,
    height: f32,
}

impl Titlebar {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), left: None, center: None, right: None, height: 44.0 }
    }

    pub fn left(mut self, left: El) -> Self {
        self.left = Some(left);
        self
    }

    pub fn center(mut self, center: El) -> Self {
        self.center = Some(center);
        self
    }

    pub fn right(mut self, right: El) -> Self {
        self.right = Some(right);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(28.0);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut bar = row()
            .key("titlebar")
            .w_full()
            .h(self.height)
            .px(14.0)
            .gap(10.0)
            .items_center()
            .fill(c.canvas)
            .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
        if let Some(left) = self.left {
            bar = bar.child(left);
        }
        if let Some(center) = self.center {
            bar = bar.child(el().grow(1.0).justify_center().child(center));
        } else {
            bar = bar.child(
                text(self.title.clone())
                    .font(t.typography.subheading)
                    .color(c.text)
                    .grow(1.0)
                    .truncate(),
            );
        }
        if let Some(right) = self.right {
            bar = bar.child(right);
        }
        bar
    }
}

/// Horizontal toolbar strip above page content.
pub struct Toolbar {
    key: Option<String>,
    children: Vec<El>,
    label: Option<String>,
}

impl Toolbar {
    pub fn new() -> Self {
        Self { key: None, children: Vec::new(), label: None }
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Accessible name of the toolbar.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut bar = row()
            .key(self.key.unwrap_or_else(|| "toolbar".to_owned()))
            .role("toolbar")
            .w_full()
            .h(48.0)
            .px(16.0)
            .gap(8.0)
            .items_center()
            .fill(c.canvas)
            .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
        if let Some(label) = self.label {
            bar = bar.label(label);
        }
        bar.children(self.children)
    }
}

impl Default for Toolbar {
    fn default() -> Self {
        Self::new()
    }
}

/// Page header: title, description and trailing actions, followed by the page body.
pub struct Page {
    title: String,
    description: Option<String>,
    actions: Option<El>,
    children: Vec<El>,
    max_width: Option<f32>,
}

impl Page {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), description: None, actions: None, children: Vec::new(), max_width: Some(1080.0) }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn actions(mut self, actions: El) -> Self {
        self.actions = Some(actions);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Content max width in points (`None` fills the width; default 1080).
    pub fn max_width(mut self, max_width: Option<f32>) -> Self {
        self.max_width = max_width;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut header = row().key("page-header").w_full().gap(12.0).items_start();
        let mut titles = col().gap(4.0).grow(1.0).min_w(0.0);
        titles = titles.child(text(self.title.clone()).font(t.typography.display).color(c.text));
        if let Some(description) = &self.description {
            titles = titles.child(text(description.clone()).font(t.typography.body).color(c.text_muted).wrap());
        }
        header = header.child(titles);
        if let Some(actions) = self.actions {
            header = header.child(row().key("page-actions").gap(8.0).items_center().child(actions));
        }
        let mut body = col().key("page").w_full().gap(20.0).child(header).children(self.children);
        if let Some(max_width) = self.max_width {
            body = body.max_w(max_width);
        }
        body
    }
}

// ============================================================================================
// SplitView
// ============================================================================================

/// Orientation of a [`SplitView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SplitOrientation {
    /// Panes side by side, divider draggable horizontally.
    #[default]
    Horizontal,
    /// Panes stacked, divider draggable vertically.
    Vertical,
}

type RatioFn = Rc<dyn Fn(f32) -> TxHandler>;

/// Two-pane resizable split layout with a draggable divider.
///
/// ```ignore
/// SplitView::new("editor", s.split_ratio)
///     .min_ratio(0.2)
///     .max_ratio(0.8)
///     .first(sidebar_el)
///     .second(editor_el)
///     .on_ratio(|s: &mut App, ratio, _: &mut Tx| s.split_ratio = ratio)
///     .build(&theme)
/// ```
pub struct SplitView {
    key: String,
    ratio: f32,
    min_ratio: f32,
    max_ratio: f32,
    orientation: SplitOrientation,
    first: Option<El>,
    second: Option<El>,
    resizable: bool,
    handle_size: f32,
    on_ratio: Option<RatioFn>,
}

impl SplitView {
    /// `ratio` (0..=1) is the share given to the first pane.
    pub fn new(key: impl Into<String>, ratio: f32) -> Self {
        Self {
            key: key.into(),
            ratio: if ratio.is_finite() { ratio.clamp(0.05, 0.95) } else { 0.5 },
            min_ratio: 0.12,
            max_ratio: 0.88,
            orientation: SplitOrientation::Horizontal,
            first: None,
            second: None,
            resizable: true,
            handle_size: 10.0,
            on_ratio: None,
        }
    }

    pub fn orientation(mut self, orientation: SplitOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn first(mut self, first: El) -> Self {
        self.first = Some(first);
        self
    }

    pub fn second(mut self, second: El) -> Self {
        self.second = Some(second);
        self
    }

    pub fn min_ratio(mut self, min_ratio: f32) -> Self {
        self.min_ratio = min_ratio.clamp(0.0, 1.0);
        self
    }

    pub fn max_ratio(mut self, max_ratio: f32) -> Self {
        self.max_ratio = max_ratio.clamp(0.0, 1.0);
        self
    }

    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Called continuously while the divider is dragged, with the clamped new ratio.
    pub fn on_ratio<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_ratio = Some(Rc::new(move |ratio: f32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, ratio, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let horizontal = self.orientation == SplitOrientation::Horizontal;
        let (min_ratio, max_ratio) = if self.min_ratio <= self.max_ratio {
            (self.min_ratio, self.max_ratio)
        } else {
            (self.max_ratio, self.min_ratio)
        };
        let ratio = self.ratio.clamp(min_ratio, max_ratio);
        let handle = self.handle_size.max(6.0);
        let first_share = ratio * 2.0;
        let second_share = (1.0 - ratio) * 2.0;

        let mut root = if horizontal {
            el().grid_columns(&[rune::GridTrack::new(0.0, first_share), rune::GridTrack::fixed(handle), rune::GridTrack::new(0.0, second_share)])
        } else {
            el().grid_columns(&[rune::GridTrack::new(1.0, 1.0)])
        };
        root = root.w_full().grow(1.0).min_h(0.0);
        if !horizontal {
            root = root.grid_rows(&[
                rune::GridTrack::new(0.0, first_share),
                rune::GridTrack::fixed(handle),
                rune::GridTrack::new(0.0, second_share),
            ]);
        }
        let first = self.first.unwrap_or_else(el);
        let second = self.second.unwrap_or_else(el);
        let (first_el, divider_el, second_el) = if horizontal {
            (first.grid_place(0, 1, 0, 1), el().grid_place(1, 1, 0, 1), second.grid_place(2, 1, 0, 1))
        } else {
            (first.grid_place(0, 1, 0, 1), el().grid_place(0, 1, 1, 1), second.grid_place(0, 1, 2, 1))
        };
        let mut divider = divider_el
            .key(format!("{}-divider", self.key))
            .role("separator")
            .label(t.labels.resize_panes.clone())
            .w_full()
            .h_full()
            .center();
        divider = divider.child(
            el()
                .size(if horizontal { 3.0 } else { 36.0 }, if horizontal { 36.0 } else { 3.0 })
                .radius(rune_tokens::Radius::FULL)
                .fill(c.border_strong)
                .transition(Transition::opacity()),
        );
        if self.resizable && self.on_ratio.is_some() {
            let factory = self.on_ratio.clone();
            let handler = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| {
                if d.phase == Phase::Up {
                    return;
                }
                let span = if horizontal { d.w } else { d.h };
                let travel = if horizontal { d.dx } else { d.dy };
                if span <= 1.0 {
                    return;
                }
                if d.phase == Phase::Down {
                    d.data_rect[0] = ratio;
                }
                let next = (d.data_rect[0] + travel / span).clamp(min_ratio, max_ratio);
                if let Some(factory) = &factory {
                    factory(next).call(state, tx);
                }
            });
            let key_factory = self.on_ratio.clone();
            let key_handler = KeyHandler::from_erased(move |state: StateAccess<'_>, ev: &rune::KeyEvent, tx: &mut Tx| -> bool {
                let step = 0.02;
                let next = match ev.key {
                    Key::Left if horizontal => (ratio - step).clamp(min_ratio, max_ratio),
                    Key::Right if horizontal => (ratio + step).clamp(min_ratio, max_ratio),
                    Key::Up if !horizontal => (ratio - step).clamp(min_ratio, max_ratio),
                    Key::Down if !horizontal => (ratio + step).clamp(min_ratio, max_ratio),
                    Key::Home => min_ratio,
                    Key::End => max_ratio,
                    _ => return false,
                };
                if let Some(factory) = &key_factory {
                    factory(next).call(state, tx);
                }
                true
            });
            divider = divider
                .focusable(true)
                .on_key_handler(key_handler)
                .on_drag_handler(handler)
                .claims_drag_axis(horizontal)
                .touch_drag_axis(horizontal)
                .hover_fill(c.surface_hover);
            divider = t.focus(divider);
        }
        root.child(first_el).child(divider).child(second_el)
    }
}

// ============================================================================================
// Menubar
// ============================================================================================

/// One top-level menu of a [`Menubar`].
#[derive(Clone)]
pub struct MenubarMenu {
    id: String,
    label: String,
    entries: Vec<MenuEntry>,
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

type OpenFn = Rc<dyn Fn(Option<String>) -> TxHandler>;
type SelectIdFn = Rc<dyn Fn(&str) -> TxHandler>;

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
    key: String,
    menus: Vec<MenubarMenu>,
    open: Option<String>,
    on_open: Option<OpenFn>,
    on_select: Option<SelectIdFn>,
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
        if let Some(open_id) = open_id {
            if let Some(menu) = self.menus.iter().find(|m| m.id == open_id) {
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
        }
        bar
    }
}

fn menubar_item(t: &Theme, item: &MenuItem, select: Option<&SelectIdFn>, on_open: Option<&OpenFn>) -> El {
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
    if !item.is_disabled() {
        if let Some(select) = select {
            button = button.chain_on_press(select(&id));
        }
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
    id: String,
    label: String,
    level: u8,
}

impl AnchorItem {
    /// `id` is the key of the target element to scroll to.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), level: 1 }
    }

    /// Nesting depth (1 = top level); deeper levels are indented.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 4);
        self
    }
}

type AnchorFn = Rc<dyn Fn(&str, &mut Acts)>;

/// Scroll-spy table of contents: a vertical anchor list with the active section highlighted.
///
/// ```ignore
/// Anchor::new("toc", &TOC)
///     .active(s.active_section.as_deref())
///     .on_select(|s: &mut App, id, tx: &mut Tx| { s.active_section = Some(id.to_owned()); tx.scroll_into_view(id); })
///     .build(&theme)
/// ```
pub struct Anchor {
    key: String,
    items: Vec<AnchorItem>,
    active: Option<String>,
    on_select: Option<AnchorFn>,
    sticky: Option<f32>,
}

impl Anchor {
    pub fn new(key: impl Into<String>, items: impl IntoIterator<Item = AnchorItem>) -> Self {
        Self { key: key.into(), items: items.into_iter().collect(), active: None, on_select: None, sticky: None }
    }

    /// Id of the section currently in view (controlled by scroll observation in the app).
    pub fn active(mut self, active: Option<&str>) -> Self {
        self.active = active.map(str::to_owned);
        self
    }

    /// Sticks the list `top` points below the scroll viewport's top edge.
    pub fn sticky(mut self, top: f32) -> Self {
        self.sticky = Some(top);
        self
    }

    /// Called with the item id when an entry is pressed (scroll to it with `tx.scroll_into_view`).
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut list = col().key(self.key).w_full().gap(1.0).role("navigation").label("Table of contents");
        for item in self.items {
            let active = self.active.as_deref() == Some(item.id.as_str());
            let mut visual = row()
                .key(format!("anchor-{}", key_slug(&item.id)))
                .w_full()
                .h(28.0)
                .pl(10.0 + (item.level.saturating_sub(1)) as f32 * 12.0)
                .pr(8.0)
                .items_center()
                .radius(t.radius.sm)
                .border_sides([0.0, 0.0, 0.0, 2.0], if active { c.accent } else { rune::Color::TRANSPARENT })
                .fill(if active { c.accent_soft } else { rune::Color::TRANSPARENT })
                .child(
                    text(item.label.clone())
                        .font(if active { t.typography.small_strong } else { t.typography.small })
                        .color(if active { c.text_accent } else { c.text_muted })
                        .truncate(),
                );
            if !active {
                visual = visual.hover_fill(c.surface_hover);
            }
            let mut acts = Acts::new();
            if let Some(select) = &self.on_select {
                select(&item.id, &mut acts);
            }
            let button = HeadlessButton::new(visual)
                .label(item.label.clone())
                .with_acts(acts)
                .build()
                .a11y_current_opt(active);
            list = list.child(t.focus(button));
        }
        match self.sticky {
            Some(top) => el().sticky_top(top).child(list),
            None => list,
        }
    }
}

trait CurrentOpt {
    fn a11y_current_opt(self, active: bool) -> Self;
}

impl CurrentOpt for El {
    fn a11y_current_opt(self, active: bool) -> Self {
        if active {
            self.current(rune::Current::Location)
        } else {
            self
        }
    }
}

// ============================================================================================
// NavigationStack / MasterDetail
// ============================================================================================

/// Stack-based navigation: renders the top page of a stack with an optional back header.
///
/// ```ignore
/// NavigationStack::new("settings-stack", s.stack_pages())
///     .show_header(true)
///     .on_back(|s: &mut App| { s.stack.pop(); })
///     .build(&theme)
/// ```
pub struct NavigationStack {
    key: String,
    pages: Vec<(String, El)>,
    show_header: bool,
    back_label: Option<String>,
    on_back: Option<Rc<dyn Fn(&mut Acts)>>,
}

impl NavigationStack {
    /// `pages` is ordered from the root (first) to the current page (last).
    pub fn new(key: impl Into<String>, pages: impl IntoIterator<Item = (impl Into<String>, El)>) -> Self {
        Self {
            key: key.into(),
            pages: pages.into_iter().map(|(title, content)| (title.into(), content)).collect(),
            show_header: true,
            back_label: None,
            on_back: None,
        }
    }

    pub fn show_header(mut self, show_header: bool) -> Self {
        self.show_header = show_header;
        self
    }

    /// Accessible name of the back button (defaults to `theme.labels.previous`).
    pub fn back_label(mut self, label: impl Into<String>) -> Self {
        self.back_label = Some(label.into());
        self
    }

    /// Called when the back button is pressed.
    pub fn on_back<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_back = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let depth = self.pages.len();
        let mut root = col().key(self.key.clone()).w_full().gap(10.0).role("region").label("Navigation stack");
        if self.show_header {
            if let Some((title, _)) = self.pages.last() {
                let mut header = row().key("header").w_full().items_center().gap(8.0);
                if depth > 1 && self.on_back.is_some() {
                    let mut acts = Acts::new();
                    if let Some(back) = &self.on_back {
                        back(&mut acts);
                    }
                    let label = self.back_label.clone().unwrap_or_else(|| t.labels.previous.clone());
                    let button = row()
                        .key(format!("{}-back", self.key))
                        .role("button")
                        .label(label.clone())
                        .h(28.0)
                        .px(8.0)
                        .gap(4.0)
                        .items_center()
                        .radius(t.radius.sm)
                        .hover_fill(c.surface_hover)
                        .press_fill(c.surface_active)
                        .child(glyph(&rune_icons::CHEVRON_LEFT, 13.0, c.text_muted))
                        .child(text(label).font(t.typography.small_strong).color(c.text_muted));
                    header = header.child(t.focus(acts.apply(button.focusable(true).press_on_return(), true)));
                }
                header = header.child(
                    text(title.clone())
                        .key(format!("{}-title", self.key))
                        .font(t.typography.heading)
                        .color(c.text)
                        .grow(1.0)
                        .truncate(),
                );
                root = root.child(header);
            }
        }
        match self.pages.into_iter().enumerate().last() {
            Some((index, (_, content))) => {
                root = root.child(content.key(format!("{}-page-{index}", self.key)).w_full().transition(Transition::offset(12.0, 0.0)));
            }
            None => {
                root = root.child(
                    col()
                        .key(format!("{}-empty", self.key))
                        .w_full()
                        .py(24.0)
                        .center()
                        .child(text(t.labels.empty_title.clone()).font(t.typography.small).color(c.text_muted)),
                );
            }
        }
        root
    }
}

/// Master-detail layout: a fixed-width master pane beside a detail pane; collapses to the master
/// pane when no detail is open.
///
/// ```ignore
/// MasterDetail::new("inbox", list_el)
///     .detail(s.mail_detail_open.then(|| mail_el))
///     .master_width(280.0)
///     .on_close_detail(|s: &mut App| s.mail_detail_open = false)
///     .build(&theme)
/// ```
pub struct MasterDetail {
    key: String,
    master: Option<El>,
    detail: Option<El>,
    master_width: f32,
    on_close_detail: Option<Rc<dyn Fn(&mut Acts)>>,
}

impl MasterDetail {
    pub fn new(key: impl Into<String>, master: El) -> Self {
        Self { key: key.into(), master: Some(master), detail: None, master_width: 300.0, on_close_detail: None }
    }

    /// The open detail pane; `None` shows only the master pane.
    pub fn detail(mut self, detail: Option<El>) -> Self {
        self.detail = detail;
        self
    }

    /// Master pane width in points (default 300).
    pub fn master_width(mut self, width: f32) -> Self {
        self.master_width = width.clamp(160.0, 560.0);
        self
    }

    /// Shows a close button in the detail header and runs `f` on press.
    pub fn on_close_detail<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close_detail = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let master = self.master.unwrap_or_else(el);
        let mut root = row().key(self.key.clone()).w_full().gap(0.0).items_start();
        match self.detail {
            None => {
                root = root.child(master.w_full());
            }
            Some(detail) => {
                let mut detail_col = col().key("detail").grow(1.0).min_w(0.0).gap(0.0);
                if self.on_close_detail.is_some() {
                    let mut acts = Acts::new();
                    if let Some(close) = &self.on_close_detail {
                        close(&mut acts);
                    }
                    let button = row()
                        .key(format!("{}-close-detail", self.key))
                        .role("button")
                        .label(t.labels.close.clone())
                        .h(28.0)
                        .px(8.0)
                        .gap(4.0)
                        .items_center()
                        .radius(t.radius.sm)
                        .hover_fill(c.surface_hover)
                        .child(glyph(&rune_icons::X, 12.0, c.text_muted))
                        .child(text(t.labels.close.clone()).font(t.typography.small).color(c.text_muted));
                    detail_col = detail_col.child(
                        row()
                            .key("detail-toolbar")
                            .w_full()
                            .px(12.0)
                            .py(6.0)
                            .justify_end()
                            .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
                            .child(t.focus(acts.apply(button.focusable(true).press_on_return(), true))),
                    );
                }
                detail_col = detail_col.child(detail.w_full());
                root = root
                    .child(el().key("master").w(self.master_width).shrink().child(master))
                    .child(el().key("divider").w(1.0).h_full().fill(c.border_subtle).a11y_hidden())
                    .child(detail_col);
            }
        }
        root
    }
}
