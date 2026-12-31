//! Scroll viewport that triggers a load callback when scrolled near its end.

use std::rc::Rc;

use rune::{El, Tx, row, col, el, text};
use rune_tokens::Theme;

use super::scroll_area::ScrollArea;
use crate::style::spinner;

#[derive(Clone, Copy)]
struct LoadConfig {
    has_more: bool,
    loading: bool,
    threshold: f32,
}

type LoadAttach = Rc<dyn Fn(ScrollArea, LoadConfig) -> ScrollArea>;

/// Vertical scroll area that calls `on_load` once the viewport is within `threshold` points of
/// the bottom, with a loading spinner footer while `loading(true)` and an optional end label when
/// `has_more(false)`.
///
/// ```ignore
/// InfiniteScroll::new("feed")
///     .height(260.0)
///     .has_more(s.has_more)
///     .loading(s.loading)
///     .on_load(|s: &mut App, _: &mut Tx| s.load_more())
///     .children(rows)
///     .build(&theme)
/// ```
pub struct InfiniteScroll {
    key: String,
    children: Vec<El>,
    has_more: bool,
    loading: bool,
    threshold: f32,
    height: Option<f32>,
    end_label: Option<String>,
    load_attach: Option<LoadAttach>,
}

impl InfiniteScroll {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            children: Vec::new(),
            has_more: true,
            loading: false,
            threshold: 120.0,
            height: None,
            end_label: None,
            load_attach: None,
        }
    }

    /// Whether more items can still be loaded (default `true`).
    pub fn has_more(mut self, has_more: bool) -> Self {
        self.has_more = has_more;
        self
    }

    /// Shows the loading footer and suppresses further `on_load` calls while `true`.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Distance from the bottom edge, in points, that triggers `on_load` (default `120`).
    pub fn threshold(mut self, threshold: f32) -> Self {
        self.threshold = if threshold.is_finite() { threshold.max(0.0) } else { 120.0 };
        self
    }

    /// Explicit viewport height; unset fills a bounded parent.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Footer label shown when `has_more(false)` and not loading.
    pub fn end_label(mut self, label: impl Into<String>) -> Self {
        self.end_label = Some(label.into());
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

    /// Called when the content is scrolled within [`InfiniteScroll::threshold`] of the bottom
    /// while `has_more` is true and `loading` is false. Typical handler: set `loading = true` and
    /// append a page of items.
    pub fn on_load<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.load_attach = Some(Rc::new(move |area: ScrollArea, cfg: LoadConfig| {
            let f = f.clone();
            area.on_scroll(move |s: &mut S, pos: rune::ScrollPos, tx: &mut Tx| {
                if cfg.has_more && !cfg.loading && pos.max[1] - pos.offset[1] <= cfg.threshold {
                    f(s, tx);
                }
            })
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let InfiniteScroll { key, children, has_more, loading, threshold, height, end_label, load_attach } = self;
        let cfg = LoadConfig { has_more, loading, threshold };
        let mut content = col().key(format!("{key}-content")).w_full().children(children);
        if loading {
            content = content.child(
                row()
                    .key(format!("{key}-loading"))
                    .w_full()
                    .py(12.0)
                    .center()
                    .gap(8.0)
                    .child(spinner(14.0, c.text_muted))
                    .child(text(t.labels.loading.clone()).font(t.typography.small).color(c.text_muted)),
            );
        } else if !has_more && let Some(label) = end_label {
            content = content.child(
                row()
                    .key(format!("{key}-end"))
                    .w_full()
                    .py(12.0)
                    .center()
                    .child(text(label).font(t.typography.small).color(c.text_subtle)),
            );
        }
        let mut area = ScrollArea::vertical().key(format!("{key}-scroll")).edge_fade(16.0);
        if let Some(attach) = load_attach {
            area = attach(area, cfg);
        }
        let area = area.child(content).build(t);
        let mut root = el().key(format!("{key}-root")).w_full().child(area.w_full().h_full());
        if let Some(height) = height {
            root = root.h(height);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col};

    struct FeedState {
        count: usize,
        loads: usize,
    }

    fn view(s: &FeedState, _: &mut Cx<FeedState>) -> El {
        let t = Theme::light();
        let items = (0..s.count)
            .map(|i| {
                el().key(format!("row-{i}"))
                    .h(40.0)
                    .w_full()
                    .child(text(format!("Row {i}")).font(t.typography.small).color(t.colors.text))
            })
            .collect::<Vec<_>>();
        col().key("root").padding(20.0).child(
            InfiniteScroll::new("feed")
                .height(200.0)
                .on_load(|s: &mut FeedState, _| {
                    s.loads += 1;
                    s.count += 20;
                })
                .children(items)
                .build(&t),
        )
    }

    #[test]
    fn scrolling_near_the_bottom_triggers_on_load() {
        let mut rt = Runtime::new(FeedState { count: 40, loads: 0 }, view, (420.0, 300.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        for i in 1..=60 {
            if rt.state.loads > 0 {
                break;
            }
            rt.wheel(200.0, 140.0, -160.0);
            for j in 0..4 {
                rt.frame((i * 4 + j) as f64 / 60.0);
            }
        }
        assert!(rt.state.loads >= 1, "wheel to the bottom triggers on_load");
    }
}
