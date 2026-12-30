//! Tabs: an accessible tab strip with optional icons, counts and close buttons.

use std::rc::Rc;

use rune::{DragHandler, El, Icon, Live, Phase, StateAccess, Tx, TxHandler, row, text};
use rune_headless::{Acts, Button as HeadlessButton};
use rune_tokens::{Radius, Theme};

use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::{fill_template, glyph, hover_motion, key_slug};

/// One tab in a [`Tabs`] strip.
#[derive(Clone, Debug)]
pub struct TabItem {
    id: String,
    label: String,
    icon: Option<&'static Icon>,
    count: Option<String>,
    disabled: bool,
    closable: bool,
}

impl TabItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), icon: None, count: None, disabled: false, closable: false }
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Small counter pill after the label.
    pub fn count(mut self, count: impl Into<String>) -> Self {
        self.count = Some(count.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows a close button after the tab.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

/// Tab strip with underline indicator, roving arrow-key navigation and optional close buttons.
///
/// ```ignore
/// Tabs::new("workspace", [
///     TabItem::new("overview", "Overview"),
///     TabItem::new("members", "Members").count("8"),
///     TabItem::new("settings", "Settings").closable(true),
/// ], Some(s.tab.as_str()))
/// .on_select(|s: &mut App, id, _: &mut Tx| s.tab = id.to_owned())
/// .on_close(|s: &mut App, id, _: &mut Tx| s.close_tab(id))
/// .build(&theme)
/// ```
/// Alias of [`Tabs`], matching the `TabStrip` name used in the component catalog.
pub type TabStrip = Tabs;

pub struct Tabs {
    key: String,
    tabs: Vec<TabItem>,
    selected: Option<String>,
    on_select: Option<Rc<dyn Fn(&str, &mut Acts)>>,
    on_close: Option<Rc<dyn Fn(&str, &mut Acts)>>,
    on_reorder: Option<Rc<dyn Fn(&str, usize) -> TxHandler>>,
    stretch: bool,
    reorderable: bool,
    scrollable: bool,
}

impl Tabs {
    pub fn new(key: impl Into<String>, tabs: impl IntoIterator<Item = TabItem>, selected: Option<&str>) -> Self {
        Self {
            key: key.into(),
            tabs: tabs.into_iter().collect(),
            selected: selected.map(str::to_owned),
            on_select: None,
            on_close: None,
            on_reorder: None,
            stretch: false,
            reorderable: false,
            scrollable: false,
        }
    }

    /// Called with the tab id when a tab is activated. Also reveals the selected tab in a
    /// scrollable strip.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        let key = self.key.clone();
        self.on_select = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            let key = key.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                f(s, &id, tx);
                tx.scroll_into_view(format!("{}-tab-{}", key, key_slug(&id)));
            });
        }));
        self
    }

    /// Called with the tab id when its close button is pressed.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    /// Shares the strip width equally between tabs.
    pub fn stretch(mut self, stretch: bool) -> Self {
        self.stretch = stretch;
        self
    }

    /// Lets tabs be dragged sideways to a new slot (the dragged tab follows the pointer on a
    /// live offset and springs back on release); wire Tabs::on_reorder.
    pub fn reorderable(mut self, reorderable: bool) -> Self {
        self.reorderable = reorderable;
        self
    }

    /// Called with the dragged tab id and its new 0-based index when dropped in a new slot.
    pub fn on_reorder<S: 'static>(mut self, f: impl Fn(&mut S, &str, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_reorder = Some(Rc::new(move |id: &str, to: usize| {
            let f = f.clone();
            let id = id.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, to, tx))
        }));
        self
    }

    /// Puts the strip in a horizontal scroll viewport with edge fades when tabs overflow; the
    /// selected tab is scrolled into view on selection.
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut strip = row()
            .key(format!("{}-tabs", self.key))
            .role("tablist")
            .focus_group()
            .focus_group_wrap(true)
            .w_full()
            .gap(2.0)
            .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);

        let tab_count = self.tabs.len();
        for (tab_index, tab) in self.tabs.into_iter().enumerate() {
            let id = tab.id.clone();
            let selected = self.selected.as_deref() == Some(id.as_str());
            let slug = key_slug(&id);
            let mut visual = row()
                .key(format!("{}-tab-{}", self.key, slug))
                .h(36.0)
                .px(12.0)
                .gap(6.0)
                .items_center()
                .justify_center()
                .radius(t.radius.sm)
                .fill(rune::Color::TRANSPARENT)
                .border_sides([0.0, 0.0, 2.0, 0.0], if selected { c.accent } else { rune::Color::TRANSPARENT });
            if !tab.disabled {
                visual = visual.hover_fill(c.surface_hover).press_fill(c.surface_active);
            }
            let ink = if tab.disabled {
                c.text_disabled
            } else if selected {
                c.text
            } else {
                c.text_muted
            };
            if let Some(icon) = tab.icon {
                visual = visual.child(glyph(icon, 14.0, if selected { c.text_accent } else { ink }));
            }
            visual = visual.child(text(tab.label.clone()).font(t.typography.ui_strong).color(ink));
            if let Some(count) = &tab.count {
                visual = visual.child(
                    rune::el()
                        .h(16.0)
                        .px(5.0)
                        .center()
                        .radius(Radius::FULL)
                        .fill(if selected { c.accent_soft } else { c.surface_sunken })
                        .child(text(count.clone()).font(t.typography.caption).color(if selected { c.text_accent } else { c.text_muted })),
                );
            }
            if self.stretch {
                visual = visual.grow(1.0);
            }
            let visual = hover_motion(visual);

            let mut acts = Acts::new();
            if let Some(select) = &self.on_select {
                select(&id, &mut acts);
            }
            let mut button = HeadlessButton::new(visual)
                .label(tab.label.clone())
                .disabled(tab.disabled)
                .with_acts(acts)
                .build()
                .role("tab")
                .a11y_selected(selected)
                .focus_selected(selected)
                .controls(format!("{}-panel-{}", self.key, slug));
            button = t.focus(button);

            let mut item = row().key(format!("{}-item-{}", self.key, slug)).items_center().gap(0.0);
            if self.stretch {
                item = item.grow(1.0);
            }
            if self.reorderable && !tab.disabled && tab_count > 1 {
                // The dragged tab follows the pointer on a live offset; releasing sorts it into
                // the slot the pointer travelled to (pitch estimated from the tab's own width).
                let offset = Live::<[f32; 2]>::new([0.0, 0.0]);
                let live = offset.clone();
                let reorder = self.on_reorder.clone();
                let drag_id = id.clone();
                let drag = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| match d.phase {
                    Phase::Down => {}
                    Phase::Move => {
                        if d.dx.abs() < 6.0 && d.dy.abs() < 6.0 {
                            return;
                        }
                        live.set([d.dx, 0.0]);
                        tx.live_only();
                    }
                    Phase::Up => {
                        let moved = d.dx.abs() >= 6.0;
                        if !moved {
                            return;
                        }
                        live.snap([0.0, 0.0]);
                        let pitch = (d.w + 2.0).max(1.0);
                        let delta = (d.dx / pitch).round() as i32;
                        let target = (tab_index as i32 + delta).clamp(0, tab_count as i32 - 1) as usize;
                        if target != tab_index {
                            if let Some(factory) = &reorder {
                                factory(&drag_id, target).call(state, tx);
                            }
                        } else {
                            tx.live_only();
                        }
                    }
                });
                item = item
                    .live_offset(&offset)
                    .on_drag_handler(drag)
                    .claims_drag_axis(true)
                    .touch_drag_axis(true);
            }
            item = item.child(button);

            if tab.closable {
                let mut close_acts = Acts::new();
                if let Some(close) = &self.on_close {
                    close(&id, &mut close_acts);
                }
                let x = row()
                    .key(format!("{}-close-{}", self.key, slug))
                    .size(20.0, 20.0)
                    .center()
                    .radius(t.radius.xs)
                    .hover_fill(c.surface_hover)
                    .press_fill(c.surface_active)
                    .child(glyph(&rune_icons::X, 11.0, c.text_muted));
                let close_button = HeadlessButton::new(x)
                    .label(fill_template(&t.labels.close_tab, &[("{label}", &tab.label)]))
                    .disabled(tab.disabled)
                    .with_acts(close_acts)
                    .build()
                    .focus_group_item(false);
                item = item.child(t.focus(close_button));
            }
            strip = strip.child(item);
        }
        if self.scrollable {
            let scroll_key = format!("{}-scroller", self.key);
            let viewport = row()
                .key(&scroll_key)
                .scroll_x()
                .scroll_x_wheel(true)
                .scroll_edge_fade(20.0)
                .child(strip.w_full());
            with_scroll_bar(viewport, &scroll_key, ScrollAxis::Horizontal, t).w_full()
        } else {
            strip
        }
    }
}
