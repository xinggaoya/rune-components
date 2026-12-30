
use super::*;

/// One named data series.
#[derive(Clone, Debug)]
pub struct Series {
    pub(super) name: String,
    pub(super) values: Vec<f64>,
    pub(super) color: Option<Color>,
}

impl Series {
    pub fn new(name: impl Into<String>, values: impl IntoIterator<Item = f64>) -> Self {
        Self { name: name.into(), values: values.into_iter().collect(), color: None }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// One slice of a [`PieChart`].
#[derive(Clone, Debug)]
pub struct Slice {
    pub(super) label: String,
    pub(super) value: f64,
    pub(super) color: Option<Color>,
}

impl Slice {
    pub fn new(label: impl Into<String>, value: f64) -> Self {
        Self { label: label.into(), value: value.max(0.0), color: None }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

pub(super) fn palette(t: &Theme) -> [Color; 6] {
    [
        t.colors.accent,
        t.colors.info.solid,
        t.colors.success.solid,
        t.colors.warning.solid,
        t.colors.danger.solid,
        t.colors.accent.mix(t.colors.info.solid, 0.5),
    ]
}

pub(super) fn nice_range(min: f64, max: f64) -> (f64, f64) {
    if !min.is_finite() || !max.is_finite() {
        return (0.0, 1.0);
    }
    if max < min {
        return nice_range(max, min);
    }
    if (max - min).abs() < 1e-12 {
        let pad = if min.abs() > 1e-9 { min.abs() * 0.1 } else { 1.0 };
        return (min - pad, max + pad);
    }
    let pad = (max - min) * 0.08;
    (min.min(0.0) - if min < 0.0 { pad } else { 0.0 }, max + pad)
}

pub(super) fn legend_row(t: &Theme, entries: &[(String, Color)]) -> El {
    row()
        .key("legend")
        .gap(12.0)
        .items_center()
        .flex_wrap()
        .children(entries.iter().map(|(name, color)| {
            row()
                .gap(5.0)
                .items_center()
                .child(el().size(8.0, 8.0).radius(Radius::FULL).fill(*color).a11y_hidden())
                .child(text(name.clone()).font(t.typography.caption).color(t.colors.text_muted))
        }))
}

pub(super) fn chart_num(v: f64) -> String {
    if !v.is_finite() {
        return "–".to_owned();
    }
    if (v - v.round()).abs() < 1e-9 && v.abs() < 9.0e15 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

/// Visible category window `(start, len)` for a zoom factor (`1.0` shows every category) and a
/// normalised pan position (`0.0` start … `1.0` end).
pub(super) fn data_window(count: usize, zoom: f32, pan: f32) -> (usize, usize) {
    if count <= 1 {
        return (0, count);
    }
    let zoom = if zoom.is_finite() { zoom.clamp(1.0, count as f32) } else { 1.0 };
    let len = ((count as f32 / zoom).ceil() as usize).clamp(1, count);
    let max_start = count - len;
    let pan = if pan.is_finite() { pan.clamp(0.0, 1.0) } else { 0.0 };
    let start = ((pan * max_start as f32).round() as usize).min(max_start);
    (start, len)
}

/// Slices every series to the categories visible in the zoom window.
pub(super) fn window_series(series: &[Series], start: usize, len: usize) -> Vec<Series> {
    series
        .iter()
        .map(|s| Series {
            name: s.name.clone(),
            values: (0..len).map(|i| s.values.get(start + i).copied().unwrap_or(f64::NAN)).collect(),
            color: s.color,
        })
        .collect()
}

pub(super) const TIP_W: f32 = 156.0;
pub(super) const TIP_BASE_H: f32 = 48.0;
pub(super) const TIP_ROW_H: f32 = 17.0;

/// One hover tooltip card per category, shown and positioned through `Live` values so moving
/// across the plot never rebuilds the view.
#[derive(Clone)]
pub(super) struct ChartTips {
    pub(super) rects: Vec<Live<[f32; 4]>>,
    pub(super) ops: Vec<Live<f32>>,
    pub(super) last: Rc<Cell<usize>>,
    pub(super) height: f32,
}

impl ChartTips {
    pub(super) fn new(count: usize, rows: usize) -> Self {
        let height = TIP_BASE_H + TIP_ROW_H * rows as f32;
        Self {
            rects: (0..count).map(|_| Live::new([0.0, 0.0, TIP_W, height])).collect(),
            ops: (0..count).map(|_| Live::new(0.0)).collect(),
            last: Rc::new(Cell::new(usize::MAX)),
            height,
        }
    }

    pub(super) fn cards(&self, t: &Theme, key: &str, labels: &[String], rows: &[(String, Color, Vec<f64>)]) -> Vec<El> {
        let c = &t.colors;
        let mut out = Vec::with_capacity(self.rects.len());
        for i in 0..self.rects.len() {
            let title = labels.get(i).cloned().unwrap_or_else(|| format!("#{}", i + 1));
            let mut card = col()
                .key(format!("{key}-tip-{i}"))
                .absolute(0.0, 0.0)
                .live_rect(&self.rects[i])
                .live_opacity(&self.ops[i])
                .w(TIP_W)
                .padding(8.0)
                .gap(2.0)
                .radius(t.radius.sm)
                .fill(c.overlay)
                .border(1.0, c.border_subtle)
                .a11y_hidden()
                .child(text(title).font(t.typography.caption).color(c.text_muted).truncate());
            for (name, color, values) in rows {
                let value = values.get(i).copied().filter(|v| v.is_finite()).map(chart_num).unwrap_or_else(|| "–".to_owned());
                card = card.child(
                    row()
                        .w_full()
                        .gap(6.0)
                        .items_center()
                        .child(el().size(6.0, 6.0).radius(Radius::FULL).fill(*color).a11y_hidden())
                        .child(text(name.clone()).font(t.typography.caption).color(c.text_muted).grow(1.0).min_w(0.0).truncate())
                        .child(text(value).font(t.typography.caption).color(c.text)),
                );
            }
            out.push(t.elevate(card, ElevationLevel::Floating));
        }
        out
    }

    pub(super) fn show(&self, at: usize, anchor_x: f32, width: f32) {
        let right = anchor_x + 14.0 + TIP_W;
        let left = anchor_x - 14.0 - TIP_W;
        let x = if right > width - 4.0 { left.max(4.0) } else { right };
        let x = x.min((width - TIP_W - 4.0).max(4.0));
        self.show_at(at, x, 12.0);
    }

    /// Shows card `at` at a fixed local position (for grid / per-cell hover).
    pub(super) fn show_at(&self, at: usize, x: f32, y: f32) {
        let last = self.last.get();
        if last != at && last < self.ops.len() {
            self.ops[last].set(0.0);
        }
        self.last.set(at);
        if at < self.rects.len() {
            self.rects[at].set([x, y, TIP_W, self.height]);
            self.ops[at].set(1.0);
        }
    }

    pub(super) fn hide(&self) {
        let last = self.last.replace(usize::MAX);
        if last < self.ops.len() {
            self.ops[last].set(0.0);
        }
    }
}

/// Hover state of a [`LineChart`]: a vertical crosshair through the nearest category, a ringed
/// marker on every series at that category and a tooltip card for it.
pub(super) struct LineHover {
    pub(super) count: usize,
    pub(super) series: Vec<(String, Color, Vec<f64>)>,
    pub(super) lo: f64,
    pub(super) hi: f64,
    pub(super) cross_rect: Live<[f32; 4]>,
    pub(super) cross_op: Live<f32>,
    pub(super) markers: Vec<(Live<[f32; 4]>, Live<f32>)>,
    pub(super) tips: ChartTips,
}

impl LineHover {
    pub(super) fn hover(&self, x: f32, w: f32, h: f32) {
        let (left, right, top, bottom) = (10.0, 10.0, 10.0, 10.0);
        let pw = (w - left - right).max(1.0);
        let ph = (h - top - bottom).max(1.0);
        let count = self.count.max(1);
        let ix = if count <= 1 { 0 } else { (((x - left) / pw).clamp(0.0, 1.0) * (count - 1) as f32).round() as usize };
        let px = left + if count <= 1 { pw * 0.5 } else { pw * ix as f32 / (count - 1) as f32 };
        self.cross_rect.set([px - 0.5, top, 1.0, ph]);
        self.cross_op.set(1.0);
        for (si, (_, _, values)) in self.series.iter().enumerate() {
            let (rect, op) = &self.markers[si];
            match values.get(ix).copied().filter(|v| v.is_finite()) {
                Some(v) => {
                    let ny = top + (1.0 - ((v - self.lo) / (self.hi - self.lo)).clamp(0.0, 1.0)) as f32 * ph;
                    rect.set([px - 5.0, ny - 5.0, 10.0, 10.0]);
                    op.set(1.0);
                }
                None => {
                    op.set(0.0);
                }
            }
        }
        self.tips.show(ix, px, w);
    }

    pub(super) fn hide(&self) {
        self.cross_op.set(0.0);
        for (_, op) in &self.markers {
            op.set(0.0);
        }
        self.tips.hide();
    }
}

/// Hover state of a [`BarChart`]: the hovered category band and its tooltip card.
pub(super) struct BarHover {
    pub(super) count: usize,
    pub(super) band_rect: Live<[f32; 4]>,
    pub(super) band_op: Live<f32>,
    pub(super) tips: ChartTips,
}

impl BarHover {
    pub(super) fn hover(&self, x: f32, w: f32, h: f32) {
        let (left, right, top, bottom) = (10.0, 10.0, 10.0, 10.0);
        let pw = (w - left - right).max(1.0);
        let ph = (h - top - bottom).max(1.0);
        let count = self.count.max(1);
        let band = pw / count as f32;
        let raw = (x - left) / band;
        if !(0.0..count as f32).contains(&raw) {
            self.hide();
            return;
        }
        let ix = raw.floor() as usize;
        self.band_rect.set([left + ix as f32 * band, top, band, ph]);
        self.band_op.set(1.0);
        self.tips.show(ix, left + (ix as f32 + 0.5) * band, w);
    }

    pub(super) fn hide(&self) {
        self.band_op.set(0.0);
        self.tips.hide();
    }
}

// ============================================================================================
// Line / Area chart
// ============================================================================================
