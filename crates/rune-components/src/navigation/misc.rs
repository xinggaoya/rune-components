//! Navigation helpers: breadcrumbs, pagination, steps and sidebars.

use std::rc::Rc;

use rune::{Color, El, Icon, Tx, col, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton};
use rune_tokens::{ControlSize, Radius, Theme};

use crate::button::{IconButton, IconButtonVariant};
use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::{glyph, key_slug};

fn press_action<S: 'static>(f: impl Fn(&mut S) + 'static) -> Rc<dyn Fn(&mut Acts)> {
    let f = Rc::new(f);
    Rc::new(move |acts: &mut Acts| {
        let f = f.clone();
        acts.press(move |s: &mut S| f(s));
    })
}

// ============================================================================================
// Breadcrumb
// ============================================================================================

struct Crumb {
    label: String,
    icon: Option<&'static Icon>,
    act: Option<Rc<dyn Fn(&mut Acts)>>,
    current: bool,
}

/// Hierarchical trail of links ending in the current page.
///
/// ```ignore
/// Breadcrumb::new()
///     .link("Home", |s: &mut App| s.go("home"))
///     .link("Projects", |s: &mut App| s.go("projects"))
///     .current("Rune")
///     .build(&theme)
/// ```
pub struct Breadcrumb {
    key: Option<String>,
    crumbs: Vec<Crumb>,
    separator: Option<String>,
    max_items: Option<usize>,
    pending_icon: Option<&'static Icon>,
}

impl Breadcrumb {
    pub fn new() -> Self {
        Self { key: None, crumbs: Vec::new(), separator: None, max_items: None, pending_icon: None }
    }

    /// A navigable earlier page.
    pub fn link<S: 'static>(mut self, label: impl Into<String>, f: impl Fn(&mut S) + 'static) -> Self {
        let icon = self.pending_icon.take();
        self.crumbs.push(Crumb { label: label.into(), icon, act: Some(press_action(f)), current: false });
        self
    }

    /// Leading icon for the next added crumb (call before `link`/`current`).
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.pending_icon = Some(icon);
        self
    }

    /// The current, non-navigable page.
    pub fn current(mut self, label: impl Into<String>) -> Self {
        let icon = self.pending_icon.take();
        self.crumbs.push(Crumb { label: label.into(), icon, act: None, current: true });
        self
    }

    /// Separator text (default `"/"`).
    pub fn separator(mut self, separator: impl Into<String>) -> Self {
        self.separator = Some(separator.into());
        self
    }

    /// Collapses middle crumbs into an ellipsis when there are more than `max`.
    pub fn max_items(mut self, max: usize) -> Self {
        self.max_items = Some(max.max(2));
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let separator = self.separator.unwrap_or_else(|| "/".to_owned());
        let mut crumbs = self.crumbs;
        let mut ellipsis_at: Option<usize> = None;
        if let Some(max) = self.max_items {
            if crumbs.len() > max {
                // Keep the first crumb, an ellipsis, and the trailing crumbs.
                let tail = max - 1;
                let keep_from = crumbs.len() - tail;
                crumbs.drain(1..keep_from);
                ellipsis_at = Some(1);
            }
        }
        let root_key = self.key.unwrap_or_else(|| "breadcrumb".to_owned());
        let mut trail =
            row().key(root_key.clone()).role("navigation").label("Breadcrumb").items_center().gap(6.0);
        let total = crumbs.len();
        for (index, crumb) in crumbs.into_iter().enumerate() {
            if index > 0 {
                trail = trail.child(
                    text(separator.clone())
                        .key(format!("{root_key}-sep-{index}"))
                        .font(t.typography.small)
                        .color(c.text_subtle)
                        .a11y_hidden(),
                );
            }
            if ellipsis_at == Some(index) {
                trail = trail
                    .child(
                        el()
                            .key(format!("{root_key}-ellipsis"))
                            .h(24.0)
                            .px(6.0)
                            .center()
                            .radius(t.radius.sm)
                            .child(text("…").font(t.typography.small).color(c.text_subtle)),
                    )
                    .child(
                        text(separator.clone())
                            .key(format!("{root_key}-sep-{index}-after"))
                            .font(t.typography.small)
                            .color(c.text_subtle)
                            .a11y_hidden(),
                    );
            }
            let mut inner = row().items_center().gap(4.0);
            if let Some(icon) = crumb.icon {
                inner = inner.child(glyph(icon, 13.0, if crumb.current { c.text } else { c.text_muted }));
            }
            inner = inner.child(
                text(crumb.label.clone())
                    .font(if crumb.current { t.typography.small_strong } else { t.typography.small })
                    .color(if crumb.current { c.text } else { c.text_muted }),
            );
            if let Some(act) = crumb.act {
                let mut acts = Acts::new();
                act(&mut acts);
                let button = HeadlessButton::new(
                    inner
                        .h(24.0)
                        .px(6.0)
                        .radius(t.radius.sm)
                        .hover_fill(c.surface_hover)
                        .press_fill(c.surface_active),
                )
                .label(crumb.label.clone())
                .with_acts(acts)
                .build()
                .key(format!("{root_key}-crumb-{}", key_slug(&crumb.label)));
                trail = trail.child(t.focus(button));
            } else {
                let mut item: El = inner.h(24.0).px(4.0);
                if crumb.current || index + 1 == total {
                    item = item.current(rune::Current::Location);
                }
                trail = trail.child(item.key(format!("{root_key}-crumb-{}", key_slug(&crumb.label))));
            }
        }
        trail
    }
}

impl Default for Breadcrumb {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================================
// Pagination
// ============================================================================================

type PageFn = Rc<dyn Fn(usize, &mut Acts)>;

/// Page navigator with sibling pages, ellipses, previous/next and an optional total summary.
///
/// ```ignore
/// Pagination::new("members", s.page, page_count)
///     .total(128, "members")
///     .on_change(|s: &mut App, page, _: &mut Tx| s.page = page)
///     .build(&theme)
/// ```
pub struct Pagination {
    key: String,
    page: usize,
    page_count: usize,
    siblings: usize,
    total: Option<(usize, String)>,
    on_change: Option<PageFn>,
}

impl Pagination {
    /// `page` is 1-based and clamped to `1..=page_count`.
    pub fn new(key: impl Into<String>, page: usize, page_count: usize) -> Self {
        let page_count = page_count.max(1);
        Self { key: key.into(), page: page.clamp(1, page_count), page_count, siblings: 1, total: None, on_change: None }
    }

    /// Pages shown on each side of the current page (default 1).
    pub fn siblings(mut self, siblings: usize) -> Self {
        self.siblings = siblings.min(4);
        self
    }

    /// Summary text before the pager, e.g. `total(128, "members")` renders `128 members`.
    pub fn total(mut self, count: usize, noun: impl Into<String>) -> Self {
        self.total = Some((count, noun.into()));
        self
    }

    /// Called with the requested 1-based page when a page button is pressed.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_change = Some(Rc::new(move |page: usize, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, page, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let pages = page_items(self.page, self.page_count, self.siblings);
        let mut bar = row().key(self.key.clone()).items_center().gap(4.0);
        if let Some((count, noun)) = &self.total {
            bar = bar.child(
                text(format!("{count} {noun}"))
                    .key(format!("{}-total", self.key))
                    .font(t.typography.small)
                    .color(c.text_muted)
                    .mr(8.0),
            );
        }
        let nav_button = |icon: &'static Icon, label: String, target: usize, disabled: bool, suffix: &str| -> El {
            let mut acts = Acts::new();
            if let Some(change) = &self.on_change {
                if !disabled {
                    change(target, &mut acts);
                }
            }
            IconButton::new(icon)
                .label(label)
                .variant(IconButtonVariant::Ghost)
                .size(ControlSize::Small)
                .disabled(disabled)
                .with_acts(acts)
                .build(t)
                .key(format!("{}-{suffix}", self.key))
        };
        bar = bar
            .child(nav_button(&rune_icons::CHEVRON_LEFT, t.labels.previous.clone(), self.page.saturating_sub(1).max(1), self.page <= 1, "prev"))
            .child(el().w_full().max_w(8.0));
        for item in pages {
            match item {
                PageSlot::Page(page) => {
                    let active = page == self.page;
                    let mut acts = Acts::new();
                    if let Some(change) = &self.on_change {
                        if !active {
                            change(page, &mut acts);
                        }
                    }
                    let cell = el()
                        .size(28.0, 28.0)
                        .center()
                        .radius(t.radius.sm)
                        .fill(if active { c.accent } else { Color::TRANSPARENT })
                        .border(1.0, if active { c.accent } else { Color::TRANSPARENT })
                        .child(
                            text(page.to_string())
                                .font(t.typography.small_strong)
                                .color(if active { c.text_on_accent } else { c.text_muted }),
                        );
                    let mut button = HeadlessButton::new(if active {
                        cell
                    } else {
                        cell.hover_fill(c.surface_hover).press_fill(c.surface_active)
                    })
                    .label(format!("{} {page}", t.labels.page))
                    .with_acts(acts)
                    .build()
                    .focusable(!active);
                    if active {
                        button = button.a11y_selected(true).current(rune::Current::Page);
                    }
                    bar = bar.child(t.focus(button).key(format!("{}-page-{page}", self.key)));
                }
                PageSlot::Ellipsis(side) => {
                    bar = bar.child(
                        el()
                            .key(format!("{}-ellipsis-{side}", self.key))
                            .size(24.0, 28.0)
                            .center()
                            .a11y_hidden()
                            .child(text("…").font(t.typography.small).color(c.text_subtle)),
                    );
                }
            }
        }
        bar = bar
            .child(el().w_full().max_w(8.0))
            .child(nav_button(
                &rune_icons::CHEVRON_RIGHT,
                t.labels.next.clone(),
                (self.page + 1).min(self.page_count),
                self.page >= self.page_count,
                "next",
            ));
        bar.role("navigation").label("Pagination")
    }
}

enum PageSlot {
    Page(usize),
    Ellipsis(&'static str),
}

fn page_items(page: usize, count: usize, siblings: usize) -> Vec<PageSlot> {
    if count <= 7 {
        return (1..=count).map(PageSlot::Page).collect();
    }
    let mut pages: Vec<usize> = vec![1, count];
    let start = page.saturating_sub(siblings).max(2);
    let end = (page + siblings).min(count - 1);
    for p in start..=end {
        pages.push(p);
    }
    pages.sort_unstable();
    pages.dedup();
    let mut out = Vec::new();
    let mut previous = 0usize;
    for p in pages {
        if previous != 0 && p > previous + 1 {
            out.push(PageSlot::Ellipsis(if previous == 1 { "start" } else { "end" }));
        }
        out.push(PageSlot::Page(p));
        previous = p;
    }
    out
}

// ============================================================================================
// Steps
// ============================================================================================

/// One step of a [`Steps`] indicator.
#[derive(Clone, Debug)]
pub struct StepItem {
    title: String,
    description: Option<String>,
    icon: Option<&'static Icon>,
}

impl StepItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), description: None, icon: None }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Horizontal or vertical step indicator with done / active / upcoming states.
///
/// ```ignore
/// Steps::new("checkout", [StepItem::new("Cart"), StepItem::new("Address"), StepItem::new("Payment")], s.step)
///     .on_select(|s: &mut App, index, _: &mut Tx| s.step = index)
///     .build(&theme)
/// ```
pub struct Steps {
    key: String,
    steps: Vec<StepItem>,
    current: usize,
    vertical: bool,
    on_select: Option<PageFn>,
}

impl Steps {
    /// `current` is the 0-based index of the active step.
    pub fn new(key: impl Into<String>, steps: impl IntoIterator<Item = StepItem>, current: usize) -> Self {
        Self { key: key.into(), steps: steps.into_iter().collect(), current, vertical: false, on_select: None }
    }

    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Makes completed and upcoming steps clickable.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |index: usize, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, index, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let total = self.steps.len();
        let current = self.current.min(total.saturating_sub(1));
        let mut root = if self.vertical {
            col().key(self.key.clone()).w_full().gap(0.0)
        } else {
            row().key(self.key.clone()).w_full().items_start().gap(0.0)
        };
        root = root.role("list").label(t.labels.step_of.replace("{n}", &(current + 1).to_string()).replace("{m}", &total.to_string()));
        for (index, step) in self.steps.into_iter().enumerate() {
            let done = index < current;
            let active = index == current;
            let label = t.labels.step_of.replace("{n}", &(index + 1).to_string()).replace("{m}", &total.to_string());
            let marker = el()
                .size(28.0, 28.0)
                .center()
                .radius(Radius::FULL)
                .fill(if active { c.accent } else if done { c.accent_soft } else { c.surface_sunken })
                .border(1.0, if active { c.accent } else if done { c.accent_soft_hover } else { c.border })
                .a11y_hidden()
                .child(match step.icon {
                    Some(icon) if active => glyph(icon, 14.0, c.text_on_accent),
                    _ if done => glyph(&rune_icons::CHECK, 14.0, c.text_accent),
                    Some(icon) => glyph(icon, 14.0, c.text_muted),
                    None => text((index + 1).to_string())
                        .font(t.typography.small_strong)
                        .color(if active { c.text_on_accent } else if done { c.text_accent } else { c.text_muted }),
                });
            let mut copy = col().gap(1.0).min_w(0.0);
            copy = copy.child(
                text(step.title.clone())
                    .font(if active { t.typography.ui_strong } else { t.typography.ui })
                    .color(if active || done { c.text } else { c.text_muted }),
            );
            if let Some(description) = &step.description {
                copy = copy.child(text(description.clone()).font(t.typography.caption).color(c.text_subtle).wrap());
            }
            let mut head = row().key(format!("{}-head-{index}", self.key)).items_center().gap(8.0).child(marker).child(copy);
            if self.on_select.is_some() && !active {
                head = head.radius(t.radius.md).hover_fill(c.surface_hover);
            }
            let step_key = format!("{}-step-{index}", self.key);
            let mut column = if self.vertical {
                let mut column = col().w_full().gap(0.0).items_start();
                if index > 0 {
                    column = column.child(
                        el()
                            .w_full()
                            .pl(13.0)
                            .child(el().w(2.0).h(12.0).fill(if done || active { c.accent } else { c.border_subtle }).a11y_hidden()),
                    );
                }
                column
            } else {
                col().items_start().gap(6.0).min_w(0.0)
            };
            let step_el = match &self.on_select {
                Some(select) => {
                    let mut acts = Acts::new();
                    if !active {
                        select(index, &mut acts);
                    }
                    let button = HeadlessButton::new(head)
                        .label(label.clone())
                        .disabled(active)
                        .with_acts(acts)
                        .build()
                        .role("listitem")
                        .a11y_selected(active)
                        .focus_selected(active);
                    t.focus(button).key(step_key.clone())
                }
                None => head.role("listitem").a11y_selected(active).key(step_key.clone()),
            };
            column = column.child(step_el);
            if index + 1 < total {
                if self.vertical {
                    column = column.child(
                        el()
                            .w_full()
                            .pl(13.0)
                            .child(el().w(2.0).h(14.0).fill(if done { c.accent } else { c.border_subtle }).a11y_hidden()),
                    );
                } else {
                    column = column.child(el().w_full().h(2.0).fill(if done { c.accent } else { c.border_subtle }).a11y_hidden());
                }
            }
            if self.vertical {
                root = root.child(column);
            } else {
                root = root.child(column.grow(1.0));
            }
        }
        root
    }
}

// ============================================================================================
// Sidebar
// ============================================================================================

/// One row of a [`Sidebar`].
#[derive(Clone, Debug)]
pub struct SidebarItem {
    id: String,
    label: String,
    icon: Option<&'static Icon>,
    badge: Option<String>,
    group: Option<String>,
    disabled: bool,
}

impl SidebarItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), icon: None, badge: None, group: None, disabled: false }
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Trailing count or text pill.
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Section heading shown above the first item of the group.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type SelectIdFn = Rc<dyn Fn(&str, &mut Acts)>;

/// Collapsible application sidebar with grouped rows, icons, badges and header/footer slots.
///
/// ```ignore
/// Sidebar::new("main-nav", &s.nav_items)
///     .selected(Some(s.page.as_str()))
///     .collapsed(s.sidebar_collapsed)
///     .collapsible(true)
///     .on_toggle(|s: &mut App| s.sidebar_collapsed = !s.sidebar_collapsed)
///     .on_select(|s: &mut App, id, _: &mut Tx| s.open(id))
///     .build(&theme)
/// ```
pub struct Sidebar<'a> {
    key: String,
    items: &'a [SidebarItem],
    selected: Option<String>,
    collapsed: bool,
    collapsible: bool,
    width: f32,
    header: Option<El>,
    footer: Option<El>,
    on_select: Option<SelectIdFn>,
    on_toggle: Option<Rc<dyn Fn(&mut Acts)>>,
}

impl<'a> Sidebar<'a> {
    pub fn new(key: impl Into<String>, items: &'a [SidebarItem]) -> Self {
        Self {
            key: key.into(),
            items,
            selected: None,
            collapsed: false,
            collapsible: false,
            width: 232.0,
            header: None,
            footer: None,
            on_select: None,
            on_toggle: None,
        }
    }

    pub fn selected(mut self, selected: Option<&str>) -> Self {
        self.selected = selected.map(str::to_owned);
        self
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Shows a collapse/expand toggle at the bottom.
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Expanded width in points (default 232); collapsed width is 56.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(160.0);
        self
    }

    pub fn header(mut self, header: El) -> Self {
        self.header = Some(header);
        self
    }

    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.collapsible = true;
        self.on_toggle = Some(press_action(f));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let collapsed = self.collapsed;
        let width = if collapsed { 56.0 } else { self.width };
        let mut nav = col().key("items").w_full().gap(2.0);
        let mut current_group: Option<&str> = None;
        for item in self.items {
            if let Some(group) = item.group.as_deref() {
                if !collapsed && current_group != Some(group) {
                    nav = nav.child(
                        text(group.to_owned())
                            .key(format!("group-{}", key_slug(group)))
                            .font(t.typography.caption.tracking(0.06))
                            .color(c.text_subtle)
                            .px(8.0)
                            .pt(10.0)
                            .pb(2.0),
                    );
                }
                current_group = Some(group);
            }
            let selected = self.selected.as_deref() == Some(item.id.as_str());
            let mut visual = row()
                .key(format!("item-{}", key_slug(&item.id)))
                .w_full()
                .h(32.0)
                .px(if collapsed { 0.0 } else { 10.0 })
                .gap(8.0)
                .items_center()
                .justify_center_or_start(collapsed)
                .radius(t.radius.md)
                .fill(if selected { c.accent_soft } else { Color::TRANSPARENT });
            if !item.disabled && !selected {
                visual = visual.hover_fill(c.surface_hover);
            }
            if let Some(icon) = item.icon {
                visual = visual.child(glyph(
                    icon,
                    16.0,
                    if item.disabled { c.text_disabled } else if selected { c.text_accent } else { c.text_muted },
                ));
            }
            if !collapsed {
                visual = visual.child(
                    text(item.label.clone())
                        .font(if selected { t.typography.ui_strong } else { t.typography.ui })
                        .color(if item.disabled { c.text_disabled } else if selected { c.text_accent } else { c.text })
                        .grow(1.0)
                        .truncate(),
                );
                if let Some(badge) = &item.badge {
                    visual = visual.child(
                        el()
                            .h(18.0)
                            .px(6.0)
                            .center()
                            .radius(Radius::FULL)
                            .fill(if selected { c.accent } else { c.surface_sunken })
                            .child(
                                text(badge.clone())
                                    .font(t.typography.caption)
                                    .color(if selected { c.text_on_accent } else { c.text_muted }),
                            ),
                    );
                }
            }
            let mut acts = Acts::new();
            if let Some(select) = &self.on_select {
                if !item.disabled {
                    select(&item.id, &mut acts);
                }
            }
            let mut button = HeadlessButton::new(visual)
                .label(item.label.clone())
                .disabled(item.disabled)
                .with_acts(acts)
                .build()
                .a11y_selected(selected)
                .focus_selected(selected);
            if collapsed {
                button = button.help(item.label.clone());
            }
            nav = nav.child(t.focus(button).key(format!("{}-{}", self.key, key_slug(&item.id))));
        }

        let mut sidebar = col()
            .key(self.key.clone())
            .h_full()
            .animated_width(width, t.motion.disclosure)
            .clip_x()
            .gap(8.0)
            .padding(if collapsed { 8.0 } else { 12.0 })
            .fill(c.canvas)
            .border_sides([0.0, 1.0, 0.0, 0.0], c.border_subtle);
        if let Some(header) = self.header {
            sidebar = sidebar.child(header);
        }
        let nav_key = format!("{}-nav-scroll", self.key);
        let viewport = col().key(&nav_key).scroll(rune::ScrollSpec { stick_bottom: false }).child(nav);
        sidebar = sidebar.child(with_scroll_bar(viewport, &nav_key, ScrollAxis::Vertical, t).grow(1.0).min_h(0.0));
        if let Some(footer) = self.footer {
            sidebar = sidebar.child(footer);
        }
        if self.collapsible {
            let mut acts = Acts::new();
            if let Some(toggle) = &self.on_toggle {
                toggle(&mut acts);
            }
            let icon_static: &'static Icon = if collapsed { &rune_icons::CHEVRON_RIGHT } else { &rune_icons::CHEVRON_LEFT };
            let button = row()
                .key(format!("{}-toggle", self.key))
                .role("button")
                .label(t.labels.toggle_sidebar.clone())
                .w_full()
                .h(32.0)
                .gap(8.0)
                .items_center()
                .justify_center_or_start(collapsed)
                .px(if collapsed { 0.0 } else { 10.0 })
                .radius(t.radius.md)
                .hover_fill(c.surface_hover)
                .press_fill(c.surface_active)
                .child(glyph(icon_static, 14.0, c.text_muted));
            let button = if collapsed {
                button
            } else {
                button.child(text(t.labels.collapse.clone()).font(t.typography.small).color(c.text_muted))
            };
            sidebar = sidebar.child(t.focus(acts.apply(button.focusable(true).press_on_return(), true)));
        }
        sidebar
    }
}

trait JustifyHelper {
    fn justify_center_or_start(self, centered: bool) -> Self;
}

impl JustifyHelper for El {
    fn justify_center_or_start(self, centered: bool) -> Self {
        if centered {
            self.justify_center()
        } else {
            self.items_center()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_slots_collapse_middle_pages() {
        let slots = page_items(10, 20, 1);
        let rendered: Vec<String> = slots
            .into_iter()
            .map(|s| match s {
                PageSlot::Page(p) => p.to_string(),
                PageSlot::Ellipsis(side) => format!("…{side}"),
            })
            .collect();
        assert_eq!(rendered, vec!["1", "…start", "9", "10", "11", "…end", "20"]);

        let small = page_items(2, 5, 1);
        assert_eq!(small.len(), 5);
        let edge = page_items(1, 12, 1);
        let rendered: Vec<String> = edge
            .into_iter()
            .map(|s| match s {
                PageSlot::Page(p) => p.to_string(),
                PageSlot::Ellipsis(_) => "…".to_owned(),
            })
            .collect();
        assert_eq!(rendered, vec!["1", "2", "…", "12"]);
    }
}

#[cfg(test)]
mod sidebar_tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    struct Nav {
        collapsed: bool,
        items: Vec<SidebarItem>,
    }

    fn nav_view(s: &Nav, _: &mut Cx<Nav>) -> El {
        let t = Theme::dark();
        row().key("root").size(400.0, 300.0).child(
            Sidebar::new("nav", &s.items)
                .collapsed(s.collapsed)
                .width(220.0)
                .on_toggle(|s: &mut Nav| s.collapsed = !s.collapsed)
                .build(&t),
        )
    }

    #[test]
    fn sidebar_collapse_animates_its_width() {
        let items = vec![
            SidebarItem::new("home", "Home").icon(&rune_icons::HOME),
            SidebarItem::new("inbox", "Inbox").icon(&rune_icons::INBOX).badge("3"),
        ];
        let mut rt = Runtime::new(Nav { collapsed: false, items }, nav_view, (400.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let mut t = 0.0;
        for _ in 0..3 {
            t += 1.0 / 60.0;
            rt.frame(t);
        }
        let expanded = rt.presented("nav").expect("sidebar").0;
        assert!((expanded[2] - 220.0).abs() < 1.0, "starts expanded: {expanded:?}");
        rt.click("nav-toggle");
        let mid = rt.presented("nav").expect("sidebar").0;
        for _ in 0..60 {
            t += 1.0 / 60.0;
            rt.frame(t);
        }
        let collapsed = rt.presented("nav").expect("sidebar").0;
        assert!((collapsed[2] - 56.0).abs() < 1.0, "settles at the collapsed width: {collapsed:?}");
        assert!(
            mid[2] > 56.5 && mid[2] < 219.5,
            "width is mid-flight right after the toggle: expanded {expanded:?}, mid {mid:?}, collapsed {collapsed:?}"
        );
    }
}
