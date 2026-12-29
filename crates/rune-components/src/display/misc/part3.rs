
use super::*;

/// Virtualized vertical list: builds and mounts only the rows in (and near) the viewport.
///
/// ```ignore
/// VirtualList::new("log", s.rows.len(), 28.0, |i| text(format!("row {i}")).into())
///     .height(320.0)
///     .build(&theme)
/// ```
pub struct VirtualList {
    pub(super) key: String,
    pub(super) count: usize,
    pub(super) row_height: f32,
    pub(super) overscan: Option<(f32, f32)>,
    pub(super) keep_mounted_up_to: Option<usize>,
    pub(super) item_key: Option<Rc<dyn Fn(usize) -> String>>,
    pub(super) heights: Option<Rc<dyn Fn(usize) -> f32>>,
    pub(super) build: Rc<dyn Fn(usize) -> El>,
}

impl VirtualList {
    /// `build` runs lazily for visible rows only and receives the row index.
    pub fn new(key: impl Into<String>, count: usize, row_height: f32, build: impl Fn(usize) -> El + 'static) -> Self {
        Self {
            key: key.into(),
            count,
            row_height: row_height.max(1.0),
            overscan: None,
            keep_mounted_up_to: None,
            item_key: None,
            heights: None,
            build: Rc::new(build),
        }
    }

    /// Points of rows kept mounted beyond the viewport on each side.
    pub fn overscan(mut self, before: f32, after: f32) -> Self {
        self.overscan = Some((before.max(0.0), after.max(0.0)));
        self
    }

    /// Mounts every row when the count is at most `cap`.
    pub fn keep_mounted_up_to(mut self, cap: usize) -> Self {
        self.keep_mounted_up_to = Some(cap);
        self
    }

    /// Supplies a stable row key function (defaults to `{key}-row-{index}`).
    pub fn item_key(mut self, f: impl Fn(usize) -> String + 'static) -> Self {
        self.item_key = Some(Rc::new(f));
        self
    }

    /// Per-row height in points for variable-height virtual lists.
    pub fn variable_height(mut self, f: impl Fn(usize) -> f32 + 'static) -> Self {
        self.heights = Some(Rc::new(f));
        self
    }

    /// Builds the scroll viewport. Inside a bounded parent, the viewport fills it with `.grow(1.0)`.
    pub fn build(self, t: &Theme) -> El {
        let key = self.key;
        let build = self.build;
        let key_clone = key.clone();
        let item_key = self.item_key.clone();
        let mut list = col()
            .key(format!("{key}-rows"))
            .w_full()
            .virtual_rows_erased(
                self.count,
                self.row_height,
                move |_, i| match &item_key {
                    Some(f) => f(i).into(),
                    None => format!("{key_clone}-row-{i}").into(),
                },
                move |_, i| build(i),
            );
        if let Some(heights) = self.heights.clone() {
            list = list.virtual_row_heights_erased(move |_, i| heights(i));
        }
        if let Some((before, after)) = self.overscan {
            list = list.virtual_overscan(before, after);
        }
        if let Some(cap) = self.keep_mounted_up_to {
            list = list.virtual_keep_mounted_up_to(cap);
        }
        let viewport = col().key(key.clone()).scroll(ScrollSpec { stick_bottom: false }).child(list);
        with_scroll_bar(viewport, &key, ScrollAxis::Vertical, t).w_full().grow(1.0).min_h(0.0)
    }
}

/// Virtualized uniform grid (windowed rows and columns).
pub struct VirtualGrid {
    pub(super) key: String,
    pub(super) count: usize,
    pub(super) cell: (f32, f32),
    pub(super) cols: Option<usize>,
    pub(super) height: f32,
    pub(super) item_key: Option<Rc<dyn Fn(usize) -> String>>,
    pub(super) build: Rc<dyn Fn(usize) -> El>,
}

impl VirtualGrid {
    pub fn new(key: impl Into<String>, count: usize, cell_w: f32, cell_h: f32, build: impl Fn(usize) -> El + 'static) -> Self {
        Self { key: key.into(), count, cell: (cell_w.max(1.0), cell_h.max(1.0)), cols: None, height: 320.0, item_key: None, build: Rc::new(build) }
    }

    /// Number of columns (defaults to as many as fit the viewport width).
    pub fn columns(mut self, cols: usize) -> Self {
        self.cols = Some(cols.max(1));
        self
    }

    /// Viewport height in points (default 320).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(80.0);
        self
    }

    /// Supplies a stable cell key function (defaults to `{key}-cell-{index}`).
    pub fn item_key(mut self, f: impl Fn(usize) -> String + 'static) -> Self {
        self.item_key = Some(Rc::new(f));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let key = self.key;
        let build = self.build;
        let key_clone = key.clone();
        let item_key = self.item_key.clone();
        let mut grid = col().key(format!("{key}-cells")).w_full().virtual_grid_erased(
            self.count,
            self.cell,
            move |_, i| match &item_key {
                Some(f) => f(i).into(),
                None => format!("{key_clone}-cell-{i}").into(),
            },
            move |_, i| build(i),
        );
        if let Some(cols) = self.cols {
            grid = grid.virtual_grid_cols(cols);
        }
        let viewport = col().key(key.clone()).scroll(ScrollSpec { stick_bottom: false }).child(grid);
        with_scroll_bar(viewport, &key, ScrollAxis::Vertical, t).w_full().h(self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    fn view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        col().key("root").w_full().h_full().child(
            el().key("host").h(220.0).w_full().child(
                VirtualList::new("rows", 50, 30.0, |i| el().key(format!("row-{i}")).w_full().h(30.0)).build(&t),
            ),
        )
    }

    #[test]
    fn virtual_list_stacks_rows_vertically_and_scrolls() {
        let mut rt = Runtime::new((), view, (400.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let r0 = rt.presented("rows-row-0").expect("first row").0;
        let r1 = rt.presented("rows-row-1").expect("second row").0;
        assert!((r0[0] - r1[0]).abs() < 0.5, "rows share the same left edge: {r0:?} vs {r1:?}");
        assert!((r1[1] - (r0[1] + 30.0)).abs() < 0.5, "rows stack vertically: {r0:?} vs {r1:?}");
        let (_, bar) = rt.presented("rows-scrollbar").expect("bar track");
        assert!(bar > 0.99, "bar shows while the list overflows: {bar}");
        rt.wheel(200.0, 100.0, -120.0);
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        let moved = rt.presented("rows-row-0").map(|v| v.0).unwrap_or([0.0; 4]);
        assert!(moved[1] < r0[1] - 40.0, "wheel scrolls the virtual list: {r0:?} -> {moved:?}");
    }
}
