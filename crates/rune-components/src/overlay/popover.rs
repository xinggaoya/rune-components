//! Anchored rich popover.

use std::rc::Rc;

use rune::{El, Transition, TxHandler, col, text};
use rune_headless::{Placement, Popover as HeadlessPopover};
use rune_tokens::{ElevationLevel, Theme};

/// Anchored floating panel opened by a trigger element. Mounts into the overlay layer passed to
/// [`crate::OverlayHost`].
///
/// ```ignore
/// let trigger = Button::new("Filters").open(s.filters_open)...
/// Popover::new("filters")
///     .trigger(trigger)
///     .title("Filters")
///     .open(s.filters_open)
///     .on_close(|s: &mut App| s.filters_open = false)
///     .child(filter_controls)
///     .build(&theme, &mut layer);
/// ```
pub struct Popover {
    key: String,
    trigger: Option<El>,
    children: Vec<El>,
    title: Option<String>,
    description: Option<String>,
    open: bool,
    placement: Placement,
    gap: f32,
    width: Option<f32>,
    padded: bool,
    modal: bool,
    focus_return: bool,
    on_close: Option<Rc<dyn Fn() -> TxHandler>>,
}

impl Popover {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            trigger: None,
            children: Vec::new(),
            title: None,
            description: None,
            open: false,
            placement: Placement::BottomStart,
            gap: 6.0,
            width: None,
            padded: true,
            modal: false,
            focus_return: false,
            on_close: None,
        }
    }

    /// Traps focus and dismisses outside presses modal-style (default `false`).
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Returns focus to the trigger when the popover closes (default `false`).
    pub fn focus_return(mut self, focus_return: bool) -> Self {
        self.focus_return = focus_return;
        self
    }

    /// Trigger element rendered in place; it receives `aria-expanded` / `aria-controls`.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Optional heading inside the panel (also the accessible name).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preferred placement relative to the trigger (default `BottomStart`); flips when it does
    /// not fit.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Distance in points between trigger and panel.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Fixed panel width in points; unset sizes to the content (minimum 220).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Panel padding (default `true`, 14 pt).
    pub fn padded(mut self, padded: bool) -> Self {
        self.padded = padded;
        self
    }

    /// Called on Escape or an outside press; usually sets `open` to `false`.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut rune::Tx| f(s))
        }));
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

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let close = self.on_close.as_ref().map(|f| f());

        let mut panel = col().key("panel").gap(10.0).padding(if self.padded { 14.0 } else { 0.0 });
        if let Some(title) = &self.title {
            panel = panel.child(text(title.clone()).font(t.typography.subheading).color(c.text));
        }
        if let Some(description) = &self.description {
            panel = panel.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
        }
        panel = panel.children(self.children);
        panel = match self.width {
            Some(w) => panel.w(w),
            None => panel.min_w(220.0),
        };
        let panel = t.elevate(
            panel.fill(c.overlay).border(1.0, c.border).radius(t.radius.lg).clip_rounded(t.radius.lg),
            ElevationLevel::Floating,
        );

        let mut pop = HeadlessPopover::new(&self.key)
            .role("dialog")
            .open(self.open)
            .modal(self.modal)
            .focus_return(self.focus_return)
            .placement(self.placement)
            .gap(self.gap)
            .wrap_trigger(false)
            .label(self.title.clone().unwrap_or_else(|| t.labels.popover.clone()));
        if let Some(description) = &self.description {
            pop = pop.description(description.clone());
        }
        if let Some(trigger) = self.trigger {
            pop = pop.trigger(trigger);
        }
        if let Some(close) = close {
            pop = pop.on_close_handler(close);
        }
        pop.content(panel).transition(Transition::scale(0.97)).build(layer)
    }
}
