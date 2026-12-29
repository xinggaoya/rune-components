
use super::*;

/// Pins its child to the top (or bottom) of the nearest scroll viewport once it would scroll past.
///
/// ```ignore
/// Sticky::new(0.0).child(header_row).build(&theme)
/// ```
/// Alias of [`Sticky`], matching the `Affix` name used in the design document.
pub type Affix = Sticky;

pub struct Sticky {
    pub(super) top: f32,
    pub(super) bottom: Option<f32>,
    pub(super) shadow: Option<rune::Shadow>,
    pub(super) child: Option<El>,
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
    pub(super) key: String,
    pub(super) visible: bool,
    pub(super) label: Option<String>,
    pub(super) bottom: f32,
    pub(super) right: f32,
    pub(super) on_press: Option<Rc<dyn Fn(&mut Acts)>>,
    pub(super) scroll_to: Option<String>,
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
