
use super::*;

/// Orientation of a [`SplitView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SplitOrientation {
    /// Panes side by side, divider draggable horizontally.
    #[default]
    Horizontal,
    /// Panes stacked, divider draggable vertically.
    Vertical,
}

pub(super) type RatioFn = Rc<dyn Fn(f32) -> TxHandler>;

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
    pub(super) key: String,
    pub(super) ratio: f32,
    pub(super) min_ratio: f32,
    pub(super) max_ratio: f32,
    pub(super) orientation: SplitOrientation,
    pub(super) first: Option<El>,
    pub(super) second: Option<El>,
    pub(super) resizable: bool,
    pub(super) handle_size: f32,
    pub(super) on_ratio: Option<RatioFn>,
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
