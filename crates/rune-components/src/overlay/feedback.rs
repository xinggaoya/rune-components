//! Feedback overlays: hover cards, confirmation dialogs, drawers, sheets, popconfirms,
//! notifications, tours and loading overlays.

use std::rc::Rc;

use rune::{Align, BoolHandler, Edge, El, HasPopup, Icon, Side, StateAccess, Transition, Tx, TxHandler, col, el, row, text};
use rune_headless::{Acts, Dialog as HeadlessDialog, Placement, Popover as HeadlessPopover};
use rune_tokens::{ControlSize, ElevationLevel, Radius, Theme, Tone};

use crate::button::{Button, ButtonVariant, IconButton, IconButtonVariant};
use crate::display::Spinner;
use crate::overlay::dialog::{Dialog, DialogRole};
use crate::primitives::ScrollArea;
use crate::style::{glyph, key_slug};

type CloseFactory = Rc<dyn Fn() -> TxHandler>;
type BoolFactory = Rc<dyn Fn(bool) -> TxHandler>;

fn close_factory<S: 'static>(f: impl Fn(&mut S) + 'static) -> CloseFactory {
    let f = Rc::new(f);
    Rc::new(move || {
        let f = f.clone();
        TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
    })
}

fn close_tx_factory<S: 'static>(f: impl Fn(&mut S, &mut Tx) + 'static) -> CloseFactory {
    let f = Rc::new(f);
    Rc::new(move || {
        let f = f.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, tx))
    })
}

// ============================================================================================
// HoverCard
// ============================================================================================

/// Rich preview card shown while the pointer rests on a trigger.
///
/// ```ignore
/// HoverCard::new("member-card")
///     .trigger(Avatar::new("Maya Chen").build(&theme))
///     .open(s.hover_open)
///     .on_open(|s: &mut App, hovered, _: &mut Tx| s.hover_open = hovered)
///     .title("Maya Chen")
///     .description("Staff engineer · Design systems")
///     .build(&theme, &mut layer);
/// ```
pub struct HoverCard {
    key: String,
    trigger: Option<El>,
    open: bool,
    title: Option<String>,
    description: Option<String>,
    children: Vec<El>,
    placement: Placement,
    gap: f32,
    width: Option<f32>,
    padded: bool,
    on_open: Option<BoolFactory>,
}

impl HoverCard {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            trigger: None,
            open: false,
            title: None,
            description: None,
            children: Vec::new(),
            placement: Placement::BottomStart,
            gap: 6.0,
            width: Some(280.0),
            padded: true,
            on_open: None,
        }
    }

    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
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

    pub fn padded(mut self, padded: bool) -> Self {
        self.padded = padded;
        self
    }

    /// Called with the hover state of the trigger (`true` while hovered).
    pub fn on_open<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_open = Some(Rc::new(move |hovered: bool| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, hovered, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let mut panel = col().key("panel").gap(6.0).padding(if self.padded { 14.0 } else { 0.0 });
        if let Some(title) = &self.title {
            panel = panel.child(text(title.clone()).font(t.typography.subheading).color(c.text));
        }
        if let Some(description) = &self.description {
            panel = panel.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
        }
        panel = panel.children(self.children);
        panel = match self.width {
            Some(w) => panel.w(w),
            None => panel.min_w(200.0),
        };
        let panel = t.elevate(
            panel.fill(c.overlay).border(1.0, c.border).radius(t.radius.lg).clip_rounded(t.radius.lg),
            ElevationLevel::Floating,
        );
        let mut trigger = self.trigger;
        if let (Some(trigger_el), Some(factory)) = (trigger.take(), self.on_open.clone()) {
            let handler = BoolHandler::from_erased(move |state: StateAccess<'_>, hovered: bool, tx: &mut Tx| {
                factory(hovered).call(state, tx);
            });
            trigger = Some(trigger_el.on_hover_change_handler(handler));
        }
        let mut pop = HeadlessPopover::new(&self.key)
            .role("tooltip")
            .open(self.open)
            .placement(self.placement)
            .gap(self.gap)
            .wrap_trigger(false)
            .modal(false)
            .focus_return(false)
            .label(self.title.clone().unwrap_or_else(|| "Preview".to_owned()))
            .transition(Transition::scale(0.97))
            .content(panel);
        if let Some(trigger) = trigger {
            pop = pop.trigger(trigger);
        }
        pop.build(layer)
    }
}

// ============================================================================================
// ConfirmDialog
// ============================================================================================

/// Confirmation dialog (`role="alertdialog"`) with Cancel / Confirm actions.
///
/// ```ignore
/// ConfirmDialog::new("delete-workspace", "Delete workspace?")
///     .description("This removes every project inside it.")
///     .confirm_label("Delete")
///     .danger(true)
///     .open(s.confirm_delete)
///     .on_confirm(|s: &mut App, _: &mut Tx| s.delete())
///     .on_close(|s: &mut App| s.confirm_delete = false)
///     .build(&theme, &mut layer);
/// ```
pub struct ConfirmDialog {
    key: String,
    title: String,
    description: Option<String>,
    open: bool,
    confirm_label: Option<String>,
    cancel_label: Option<String>,
    danger: bool,
    loading: bool,
    width: f32,
    on_confirm: Option<CloseFactory>,
    on_close: Option<CloseFactory>,
    body: Vec<El>,
}

impl ConfirmDialog {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            open: false,
            confirm_label: None,
            cancel_label: None,
            danger: false,
            loading: false,
            width: 420.0,
            on_confirm: None,
            on_close: None,
            body: Vec::new(),
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn confirm_label(mut self, label: impl Into<String>) -> Self {
        self.confirm_label = Some(label.into());
        self
    }

    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = Some(label.into());
        self
    }

    /// Styles the confirm button as destructive.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// Shows a spinner on the confirm button and disables both actions.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Extra body content shown under the description.
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    /// Called when the confirm button is pressed (the dialog stays open; clear `open` in the
    /// handler, or let [`ConfirmDialog::on_close`] run when `on_confirm` is unset).
    pub fn on_confirm<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_confirm = Some(close_tx_factory(f));
        self
    }

    /// Called on Cancel, Escape, an outside press or the close button.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_factory(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let close = self.on_close.as_ref().map(|f| f());
        let cancel_label = self.cancel_label.clone().unwrap_or_else(|| t.labels.cancel.clone());
        let confirm_label = self.confirm_label.clone().unwrap_or_else(|| t.labels.confirm.clone());
        let mut cancel_acts = Acts::new();
        if let Some(close) = &close {
            cancel_acts.press_handler(close.clone());
        }
        let cancel = Button::new(cancel_label)
            .variant(ButtonVariant::Secondary)
            .disabled(self.loading)
            .with_acts(cancel_acts)
            .build(t)
            .key(format!("{}-cancel", self.key));
        let mut confirm_acts = Acts::new();
        if let Some(confirm) = &self.on_confirm {
            confirm_acts.press_handler(confirm());
        }
        let confirm_button = Button::new(confirm_label)
            .variant(if self.danger { ButtonVariant::Danger } else { ButtonVariant::Primary })
            .loading(self.loading)
            .disabled(self.loading)
            .with_acts(confirm_acts)
            .build(t);
        let confirm_button = match (&self.on_confirm, &close) {
            (_, Some(close)) if !self.loading => confirm_button.chain_on_press(close.clone()),
            _ => confirm_button,
        }
        .key(format!("{}-confirm", self.key));

        let footer = row().gap(8.0).items_center().justify_end().child(cancel).child(confirm_button);
        let mut dialog = Dialog::new(&self.key, self.title.clone())
            .role(DialogRole::Alert)
            .width(self.width)
            .open(self.open)
            .closable(false)
            .close_on_outside(false);
        if let Some(description) = &self.description {
            dialog = dialog.description(description.clone());
        }
        for child in self.body {
            dialog = dialog.child(child);
        }
        if let Some(close) = self.on_close.as_ref().filter(|_| !self.loading) {
            dialog = dialog.on_close_factory(close.clone());
        }
        dialog.footer(footer).build(t, layer)
    }
}

// ============================================================================================
// Drawer / Sheet
// ============================================================================================

/// Edge a [`Drawer`] slides in from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerSide {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

/// Edge-anchored panel that slides over the page with a scrim.
///
/// ```ignore
/// Drawer::new("filters", "Filters")
///     .side(DrawerSide::Right)
///     .width(360.0)
///     .open(s.drawer_open)
///     .on_close(|s: &mut App| s.drawer_open = false)
///     .child(filter_body)
///     .footer(apply_row)
///     .build(&theme, &mut layer);
/// ```
pub struct Drawer {
    key: String,
    title: Option<String>,
    description: Option<String>,
    side: DrawerSide,
    width: f32,
    open: bool,
    modal: bool,
    closable: bool,
    close_label: Option<String>,
    padded: bool,
    children: Vec<El>,
    footer: Option<El>,
    on_close: Option<CloseFactory>,
}

impl Drawer {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: Some(title.into()),
            description: None,
            side: DrawerSide::Right,
            width: 360.0,
            open: false,
            modal: true,
            closable: true,
            close_label: None,
            padded: true,
            children: Vec::new(),
            footer: None,
            on_close: None,
        }
    }

    pub fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }

    /// Panel width (Left/Right) or height (Top/Bottom) in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(120.0);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn padded(mut self, padded: bool) -> Self {
        self.padded = padded;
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

    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Called on Escape, an outside press or the close button.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_factory(f));
        self
    }

    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(close_tx_factory(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let close = self.on_close.as_ref().map(|f| f());
        let horizontal = matches!(self.side, DrawerSide::Left | DrawerSide::Right);
        let (edge, transition) = match self.side {
            DrawerSide::Right => (Edge::Trailing, Transition::move_edge(Edge::Trailing)),
            DrawerSide::Left => (Edge::Leading, Transition::move_edge(Edge::Leading)),
            DrawerSide::Top => (Edge::Top, Transition::move_edge(Edge::Top)),
            DrawerSide::Bottom => (Edge::Bottom, Transition::move_edge(Edge::Bottom)),
        };
        let _ = edge;
        let mut panel = col().key("panel").fill(c.overlay).border(1.0, c.border).transition(transition);
        panel = if horizontal {
            let p = panel.h_full().w(self.width).border_sides(match self.side {
                DrawerSide::Right => [0.0, 0.0, 0.0, 1.0],
                _ => [0.0, 1.0, 0.0, 0.0],
            }, c.border);
            p
        } else {
            panel.w_full().h(self.width).border_sides(match self.side {
                DrawerSide::Top => [0.0, 0.0, 1.0, 0.0],
                _ => [1.0, 0.0, 0.0, 0.0],
            }, c.border)
        };
        panel = t.elevate(panel, ElevationLevel::Overlay);

        if self.title.is_some() || self.closable {
            let mut header = row().key("header").w_full().px(20.0).pt(18.0).pb(12.0).gap(12.0).items_start();
            let mut titles = col().key("titles").grow(1.0).min_w(0.0).gap(2.0);
            if let Some(title) = &self.title {
                titles = titles.child(text(title.clone()).font(t.typography.title).color(c.text));
            }
            if let Some(description) = &self.description {
                titles = titles.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
            }
            header = header.child(titles);
            if self.closable {
                let mut acts = Acts::new();
                if let Some(close) = &close {
                    acts.press_handler(close.clone());
                }
                let label = self.close_label.clone().unwrap_or_else(|| t.labels.close.clone());
                let button = IconButton::new(&rune_icons::X)
                    .label(label)
                    .variant(IconButtonVariant::Ghost)
                    .size(ControlSize::Small)
                    .with_acts(acts)
                    .build(t)
                    .key("close");
                header = header.child(button);
            }
            panel = panel.child(header);
        }
        let body = if self.padded {
            col().key("body").w_full().px(20.0).pb(18.0).gap(12.0)
        } else {
            col().key("body").w_full().gap(0.0)
        };
        let body = ScrollArea::vertical()
            .key(format!("{}-body-scroll", self.key))
            .child(body.children(self.children))
            .build(t)
            .w_full()
            .grow(1.0)
            .min_h(0.0);
        panel = panel.child(body);
        if let Some(footer) = self.footer {
            panel = panel
                .child(el().key("footer-rule").w_full().h(1.0).fill(c.border_subtle))
                .child(row().key("footer").w_full().px(20.0).py(14.0).gap(8.0).items_center().justify_end().child(footer));
        }

        let layer_box = match self.side {
            DrawerSide::Right => row().justify_end().items_start(),
            DrawerSide::Left => row().justify_start().items_start(),
            DrawerSide::Top => col().justify_start().items_center(),
            DrawerSide::Bottom => col().justify_end().items_center(),
        };
        let mut builder = HeadlessDialog::new(&self.key)
            .open(self.open)
            .modal(self.modal)
            .role("dialog")
            .click_outside(self.closable && self.modal)
            .escape_dismiss(self.closable)
            .close_disabled(false)
            .label(self.title.clone().unwrap_or_else(|| "Drawer".to_owned()))
            .scrim(el().fill(c.scrim).transition(Transition::opacity()))
            .layer_box(layer_box)
            .content(panel);
        if let Some(description) = &self.description {
            builder = builder.description(description.clone());
        }
        if let Some(handler) = close {
            builder = builder.on_close_handler(handler);
        }
        builder.build(layer);
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}

/// Bottom sheet: a [`Drawer`] docked to the bottom edge with a grab handle.
pub struct Sheet {
    key: String,
    title: Option<String>,
    open: bool,
    height: f32,
    children: Vec<El>,
    footer: Option<El>,
    on_close: Option<CloseFactory>,
}

impl Sheet {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: Some(title.into()),
            open: false,
            height: 320.0,
            children: Vec::new(),
            footer: None,
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sheet height in points (default 320).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(120.0);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_factory(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let close = self.on_close.as_ref().map(|f| f());
        let mut panel = col()
            .key("panel")
            .w_full()
            .h(self.height)
            .fill(c.overlay)
            .border_sides([1.0, 0.0, 0.0, 0.0], c.border)
            .radius(t.radius.xl)
            .clip_rounded(t.radius.xl)
            .transition(Transition::move_edge(Edge::Bottom));
        panel = t.elevate(panel, ElevationLevel::Overlay);
        panel = panel.child(
            row()
                .key("handle-row")
                .w_full()
                .pt(10.0)
                .pb(6.0)
                .justify_center()
                .child(el().key("handle").w(36.0).h(4.0).radius(Radius::FULL).fill(c.border_strong).a11y_hidden()),
        );
        if let Some(title) = &self.title {
            panel = panel.child(
                row()
                    .key("header")
                    .w_full()
                    .px(20.0)
                    .pb(10.0)
                    .gap(8.0)
                    .items_center()
                    .child(text(title.clone()).font(t.typography.title).color(c.text).grow(1.0)),
            );
        }
        panel = panel.child(col().key("body").w_full().grow(1.0).min_h(0.0).px(20.0).pb(16.0).gap(12.0).children(self.children));
        if let Some(footer) = self.footer {
            panel = panel.child(row().key("footer").w_full().px(20.0).py(12.0).gap(8.0).items_center().justify_end().child(footer));
        }
        let mut builder = HeadlessDialog::new(&self.key)
            .open(self.open)
            .modal(true)
            .role("dialog")
            .click_outside(true)
            .escape_dismiss(true)
            .label(self.title.clone().unwrap_or_else(|| "Sheet".to_owned()))
            .scrim(el().fill(c.scrim).transition(Transition::opacity()))
            .layer_box(col().justify_end().items_center())
            .content(panel);
        if let Some(handler) = close {
            builder = builder.on_close_handler(handler);
        }
        builder.build(layer);
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}

// ============================================================================================
// Popconfirm
// ============================================================================================

/// Small anchored confirmation bubble opened by a trigger.
///
/// ```ignore
/// Popconfirm::new("remove-tag", "Remove this tag?")
///     .trigger(IconButton::new(&icons::TRASH).label("Delete").build(&theme))
///     .open(s.popconfirm_open)
///     .on_confirm(|s: &mut App, _: &mut Tx| s.remove())
///     .on_close(|s: &mut App| s.popconfirm_open = false)
///     .build(&theme, &mut layer);
/// ```
pub struct Popconfirm {
    key: String,
    title: String,
    description: Option<String>,
    trigger: Option<El>,
    open: bool,
    confirm_label: Option<String>,
    cancel_label: Option<String>,
    danger: bool,
    placement: Placement,
    on_confirm: Option<CloseFactory>,
    on_close: Option<CloseFactory>,
}

impl Popconfirm {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            trigger: None,
            open: false,
            confirm_label: None,
            cancel_label: None,
            danger: false,
            placement: Placement::Top,
            on_confirm: None,
            on_close: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn confirm_label(mut self, label: impl Into<String>) -> Self {
        self.confirm_label = Some(label.into());
        self
    }

    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = Some(label.into());
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn on_confirm<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_confirm = Some(close_tx_factory(f));
        self
    }

    /// Called on Cancel, Escape or an outside press.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_factory(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let close = self.on_close.as_ref().map(|f| f());
        let mut panel = col().key("panel").gap(6.0).padding(12.0).w(240.0);
        panel = panel.child(text(self.title.clone()).font(t.typography.ui_strong).color(c.text).wrap());
        if let Some(description) = &self.description {
            panel = panel.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
        }
        let mut cancel_acts = Acts::new();
        if let Some(close) = &close {
            cancel_acts.press_handler(close.clone());
        }
        let cancel = Button::new(self.cancel_label.clone().unwrap_or_else(|| t.labels.cancel.clone()))
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Small)
            .disabled(close.is_none())
            .with_acts(cancel_acts)
            .build(t);
        let mut confirm_acts = Acts::new();
        if let Some(confirm) = &self.on_confirm {
            confirm_acts.press_handler(confirm());
        }
        let mut confirm = Button::new(self.confirm_label.clone().unwrap_or_else(|| t.labels.confirm.clone()))
            .variant(if self.danger { ButtonVariant::Danger } else { ButtonVariant::Primary })
            .size(ControlSize::Small)
            .disabled(self.on_confirm.is_none())
            .with_acts(confirm_acts)
            .build(t);
        if let (Some(_), Some(close)) = (&self.on_confirm, &close) {
            confirm = confirm.chain_on_press(close.clone());
        }
        panel = panel.child(
            row()
                .key("actions")
                .w_full()
                .gap(6.0)
                .items_center()
                .justify_end()
                .pt(4.0)
                .child(cancel.key(format!("{}-cancel", self.key)))
                .child(confirm.key(format!("{}-confirm", self.key))),
        );
        let panel = t.elevate(
            panel.fill(c.overlay).border(1.0, c.border).radius(t.radius.lg).clip_rounded(t.radius.lg),
            ElevationLevel::Floating,
        );
        let mut pop = HeadlessPopover::new(&self.key)
            .role("alertdialog")
            .has_popup(Some(HasPopup::Dialog))
            .open(self.open)
            .placement(self.placement)
            .gap(6.0)
            .wrap_trigger(false)
            .label(self.title.clone())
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

// ============================================================================================
// Notification
// ============================================================================================

/// Corner notification card: like a toast but with a title, body copy and persistent styling.
pub struct Notification {
    key: Option<String>,
    title: String,
    description: Option<String>,
    tone: Tone,
    icon: Option<&'static Icon>,
    action: Option<(String, bool, Rc<dyn Fn(&mut Acts)>)>,
    close: Option<Rc<dyn Fn(&mut Acts)>>,
    closable: bool,
    width: f32,
    progress: Option<f32>,
}

impl Notification {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            key: None,
            title: title.into(),
            description: None,
            tone: Tone::Neutral,
            icon: None,
            action: None,
            closable: true,
            width: 340.0,
            progress: None,
            close: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn action<S: 'static>(mut self, label: impl Into<String>, primary: bool, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.action = Some((
            label.into(),
            primary,
            Rc::new(move |acts: &mut Acts| {
                let f = f.clone();
                acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, tx));
            }),
        ));
        self
    }

    /// Shows the close button with a handler.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.closable = true;
        self.close = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Drains a bottom timer track to `fraction` (0..=1).
    pub fn progress(mut self, fraction: f32) -> Self {
        self.progress = Some(if fraction.is_finite() { fraction.clamp(0.0, 1.0) } else { 0.0 });
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let tc = t.tone(self.tone);
        let default_icon: Option<&'static Icon> = match self.tone {
            Tone::Success => Some(&rune_icons::CHECK_CIRCLE),
            Tone::Warning => Some(&rune_icons::ALERT_TRIANGLE),
            Tone::Danger => Some(&rune_icons::ALERT_CIRCLE),
            Tone::Info | Tone::Accent => Some(&rune_icons::INFO),
            Tone::Neutral => None,
        };
        let icon = self.icon.or(default_icon);
        let mut content = row().key("content").w_full().gap(10.0).items_start().padding(12.0);
        if let Some(icon) = icon {
            content = content.child(
                el()
                    .size(26.0, 26.0)
                    .center()
                    .radius(Radius::FULL)
                    .fill(if self.tone == Tone::Neutral { c.surface_sunken } else { tc.bg })
                    .a11y_hidden()
                    .child(glyph(icon, 14.0, if self.tone == Tone::Neutral { c.text_muted } else { tc.fg })),
            );
        }
        let mut body = col().key("body").grow(1.0).min_w(0.0).gap(2.0);
        body = body.child(text(self.title.clone()).font(t.typography.ui_strong).color(c.text).wrap());
        if let Some(description) = &self.description {
            body = body.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
        }
        if let Some((label, primary, factory)) = &self.action {
            let mut acts = Acts::new();
            factory(&mut acts);
            body = body.child(
                row().pt(6.0).child(
                    Button::new(label.clone())
                        .variant(if *primary { ButtonVariant::Soft } else { ButtonVariant::Ghost })
                        .size(ControlSize::Small)
                        .with_acts(acts)
                        .build(t),
                ),
            );
        }
        content = content.child(body);
        if self.closable {
            let mut acts = Acts::new();
            if let Some(close) = &self.close {
                close(&mut acts);
            }
            content = content.child(
                IconButton::new(&rune_icons::X)
                    .label(t.labels.close.clone())
                    .variant(IconButtonVariant::Ghost)
                    .size(ControlSize::Small)
                    .with_acts(acts)
                    .build(t)
                    .key("close"),
            );
        }
        let mut card = col()
            .key("notification")
            .role("status")
            .w(self.width)
            .radius(t.radius.lg)
            .fill(c.overlay)
            .border(1.0, c.border)
            .clip_rounded(t.radius.lg)
            .live_region(rune::LiveRegion::Polite)
            .child(content);
        card = t.elevate(card, ElevationLevel::Floating);
        if let Some(fraction) = self.progress {
            card = card.child(
                row()
                    .key("progress")
                    .w_full()
                    .h(3.0)
                    .fill(c.surface_sunken)
                    .a11y_hidden()
                    .child(el().h(3.0).w_frac(fraction).fill(match self.tone {
                        Tone::Neutral => c.accent,
                        _ => tc.solid,
                    })),
            );
        }
        let key = self.key.unwrap_or_else(|| format!("notification-{}", key_slug(&self.title)));
        card.key(key).transition(Transition::offset(12.0, 0.0))
    }
}

/// Corner stack of [`Notification`]s (top-right by default).
pub struct NotificationRegion {
    key: Option<String>,
    notifications: Vec<El>,
    pin: (Option<f32>, Option<f32>, Option<f32>, Option<f32>),
}

impl NotificationRegion {
    pub fn new() -> Self {
        Self { key: None, notifications: Vec::new(), pin: (None, Some(24.0), Some(24.0), None) }
    }

    pub fn pin(mut self, left: Option<f32>, top: Option<f32>, right: Option<f32>, bottom: Option<f32>) -> Self {
        self.pin = (left, top, right, bottom);
        self
    }

    pub fn notification(mut self, notification: El) -> Self {
        self.notifications.push(notification);
        self
    }

    pub fn notifications(mut self, notifications: impl IntoIterator<Item = El>) -> Self {
        self.notifications.extend(notifications);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self) -> El {
        let (l, t, r, b) = self.pin;
        col()
            .key(self.key.unwrap_or_else(|| "notification-region".to_owned()))
            .role("region")
            .label("Notifications")
            .gap(8.0)
            .pin(l, t, r, b)
            .children(self.notifications)
    }
}

impl Default for NotificationRegion {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================================
// Tour
// ============================================================================================

/// Guided tour step card anchored to a keyed target element, with a scrim and navigation.
///
/// ```ignore
/// Tour::new("onboarding", "nav-inputs", s.tour_step, 4)
///     .open(s.tour_open)
///     .title("Inputs")
///     .description("Every field shares one set of tokens.")
///     .placement(Side::Bottom)
///     .on_step(|s: &mut App, step, _: &mut Tx| s.tour_step = step)
///     .on_finish(|s: &mut App| s.tour_open = false)
///     .on_skip(|s: &mut App| s.tour_open = false)
///     .build(&theme, &mut layer);
/// ```
pub struct Tour {
    key: String,
    target: String,
    step: usize,
    total: usize,
    open: bool,
    title: String,
    description: Option<String>,
    side: Side,
    width: f32,
    on_step: Option<Rc<dyn Fn(usize, &mut Acts)>>,
    on_finish: Option<CloseFactory>,
    on_skip: Option<CloseFactory>,
}

impl Tour {
    /// `step` is 0-based; `total` is the number of steps.
    pub fn new(key: impl Into<String>, target_key: impl Into<String>, step: usize, total: usize) -> Self {
        Self {
            key: key.into(),
            target: target_key.into(),
            step,
            total: total.max(1),
            open: false,
            title: String::new(),
            description: None,
            side: Side::Bottom,
            width: 300.0,
            on_step: None,
            on_finish: None,
            on_skip: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn placement(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Called with the requested step index when Back/Next is pressed.
    pub fn on_step<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_step = Some(Rc::new(move |step: usize, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, step, tx));
        }));
        self
    }

    /// Called on the last step's Finish button.
    pub fn on_finish<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_finish = Some(close_factory(f));
        self
    }

    /// Called on Skip or Escape.
    pub fn on_skip<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_skip = Some(close_factory(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        if !self.open {
            return el().key(format!("{}-slot", self.key)).hidden(true);
        }
        let step = self.step.min(self.total.saturating_sub(1));
        let last = step + 1 >= self.total;
        let skip = self.on_skip.as_ref().map(|f| f());
        let finish = self.on_finish.as_ref().map(|f| f());
        let scrim_key = format!("{}-scrim", self.key);
        let mut scrim = el().key(scrim_key.clone()).fill(c.scrim.alpha(0.35)).transition(Transition::opacity());
        if let Some(skip) = skip.clone() {
            scrim = scrim.on_press(skip.clone()).on_escape_handler(skip);
        } else {
            scrim = scrim.on_press(TxHandler::any(|_| {}));
        }
        layer.push(scrim.absolute(0.0, 0.0).w_full().h_full());

        let mut card = col().key("panel").w(self.width).gap(8.0).padding(14.0);
        card = card
            .child(
                row()
                    .items_center()
                    .gap(8.0)
                    .child(
                        text(format!("{} / {}", step + 1, self.total))
                            .font(t.typography.caption)
                            .color(c.text_subtle)
                            .grow(1.0),
                    )
                    .child(
                        row()
                            .key(format!("{}-dots", self.key))
                            .gap(4.0)
                            .a11y_hidden()
                            .children((0..self.total).map(|i| {
                                el().size(if i == step { 14.0 } else { 6.0 }, 6.0).radius(Radius::FULL).fill(if i == step { c.accent } else { c.border_strong })
                            })),
                    ),
            )
            .child(text(self.title.clone()).font(t.typography.subheading).color(c.text).wrap());
        if let Some(description) = &self.description {
            card = card.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
        }
        let mut actions = row().key("actions").w_full().gap(6.0).items_center().pt(4.0);
        let mut skip_acts = Acts::new();
        if let Some(skip) = &skip {
            skip_acts.press_handler(skip.clone());
        }
        actions = actions.child(
            Button::new(t.labels.skip.clone())
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Small)
                .with_acts(skip_acts)
                .build(t)
                .key(format!("{}-skip", self.key)),
        );
        actions = actions.child(el().grow(1.0));
        if step > 0 {
            let mut acts = Acts::new();
            if let Some(on_step) = &self.on_step {
                on_step(step - 1, &mut acts);
            }
            actions = actions.child(
                Button::new(t.labels.previous.clone())
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .with_acts(acts)
                    .build(t)
                    .key(format!("{}-prev", self.key)),
            );
        }
        let next_label = if last { t.labels.done.clone() } else { t.labels.next.clone() };
        let mut next_acts = Acts::new();
        if last {
            if let Some(finish) = &finish {
                next_acts.press_handler(finish.clone());
            }
        } else if let Some(on_step) = &self.on_step {
            on_step(step + 1, &mut next_acts);
        }
        actions = actions.child(
            Button::new(next_label)
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Small)
                .with_acts(next_acts)
                .build(t)
                .key(format!("{}-next", self.key)),
        );
        card = card.child(actions);
        if let Some(skip) = &skip {
            card = card.on_escape_handler(skip.clone());
        }
        let card = t.elevate(
            card.fill(c.overlay).border(1.0, c.border).radius(t.radius.lg).clip_rounded(t.radius.lg),
            ElevationLevel::Overlay,
        );
        let anchored = card
            .key(format!("{}-card", self.key))
            .anchored(self.target.clone(), self.side, Align::Start, 12.0)
            .transition(Transition::scale(0.97));
        layer.push(anchored);
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}

// ============================================================================================
// LoadingOverlay
// ============================================================================================

/// Scrim with a spinner shown while a region or the whole window is busy.
///
/// ```ignore
/// LoadingOverlay::new("saving", s.saving).label("Saving changes…").build(&theme, &mut layer);
/// ```
pub struct LoadingOverlay {
    key: String,
    open: bool,
    label: Option<String>,
    blur: bool,
    scrim: Option<f32>,
    delay_ms: u64,
}

impl LoadingOverlay {
    pub fn new(key: impl Into<String>, open: bool) -> Self {
        Self { key: key.into(), open, label: None, blur: true, scrim: None, delay_ms: 0 }
    }

    /// Text shown under the spinner (also the accessible busy label).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Blurs the content behind the overlay (default `true`).
    pub fn blur(mut self, blur: bool) -> Self {
        self.blur = blur;
        self
    }

    /// Scrim opacity 0..=1 (defaults to the theme's scrim).
    pub fn scrim(mut self, opacity: f32) -> Self {
        self.scrim = Some(opacity.clamp(0.0, 1.0));
        self
    }

    /// Keeps the overlay hidden for the first `ms` milliseconds after it opens so brief work
    /// does not flash a spinner.
    pub fn delay_ms(mut self, ms: u64) -> Self {
        self.delay_ms = ms;
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        if !self.open {
            return el().key(format!("{}-slot", self.key)).hidden(true);
        }
        let shade = match self.scrim {
            Some(opacity) => c.scrim.alpha(opacity),
            None => c.scrim.alpha(c.scrim.a * 0.6),
        };
        let mut scrim = el()
            .key(format!("{}-overlay", self.key))
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .fill(shade)
            .center()
            .role("status")
            .busy(true)
            .live_region(rune::LiveRegion::Polite)
            .transition(Transition::opacity());
        if self.delay_ms > 0 {
            scrim = scrim.enter_delay(self.delay_ms as f32 / 1000.0);
        }
        if self.blur {
            scrim = scrim.backdrop_blur(6.0);
        }
        let card = col()
            .key(format!("{}-card", self.key))
            .gap(10.0)
            .items_center()
            .padding(18.0)
            .radius(t.radius.lg)
            .fill(c.overlay)
            .border(1.0, c.border)
            .child(Spinner::new().size(24.0).build(t))
            .child(
                text(self.label.clone().unwrap_or_else(|| t.labels.loading.clone()))
                    .font(t.typography.small_strong)
                    .color(c.text),
            );
        let card = t.elevate(card, ElevationLevel::Floating);
        layer.push(scrim.child(card));
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}

