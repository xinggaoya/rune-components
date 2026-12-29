//! Vector charts drawn with `Shape` geometry: line/area, bar, pie/donut, scatter, radar, heatmap,
//! gauge and sparkline.

use std::cell::Cell;
use std::f32::consts::PI;
use std::rc::Rc;

use rune::shape::Shape;
use rune::{Color, El, Live, col, el, row, text};
use rune_tokens::{ElevationLevel, Radius, Theme, Tone};

use crate::style::glyph;

/// One named data series.
#[derive(Clone, Debug)]
pub struct Series {
    name: String,
    values: Vec<f64>,
    color: Option<Color>,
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
    label: String,
    value: f64,
    color: Option<Color>,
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

fn palette(t: &Theme) -> [Color; 6] {
    [
        t.colors.accent,
        t.colors.info.solid,
        t.colors.success.solid,
        t.colors.warning.solid,
        t.colors.danger.solid,
        t.colors.accent.mix(t.colors.info.solid, 0.5),
    ]
}

fn nice_range(min: f64, max: f64) -> (f64, f64) {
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

fn legend_row(t: &Theme, entries: &[(String, Color)]) -> El {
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

fn chart_num(v: f64) -> String {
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

const TIP_W: f32 = 156.0;
const TIP_BASE_H: f32 = 48.0;
const TIP_ROW_H: f32 = 17.0;

/// One hover tooltip card per category, shown and positioned through `Live` values so moving
/// across the plot never rebuilds the view.
struct ChartTips {
    rects: Vec<Live<[f32; 4]>>,
    ops: Vec<Live<f32>>,
    last: Rc<Cell<usize>>,
    height: f32,
}

impl ChartTips {
    fn new(count: usize, rows: usize) -> Self {
        let height = TIP_BASE_H + TIP_ROW_H * rows as f32;
        Self {
            rects: (0..count).map(|_| Live::new([0.0, 0.0, TIP_W, height])).collect(),
            ops: (0..count).map(|_| Live::new(0.0)).collect(),
            last: Rc::new(Cell::new(usize::MAX)),
            height,
        }
    }

    fn cards(&self, t: &Theme, key: &str, labels: &[String], rows: &[(String, Color, Vec<f64>)]) -> Vec<El> {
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

    fn show(&self, at: usize, anchor_x: f32, width: f32) {
        let last = self.last.get();
        if last != at && last < self.ops.len() {
            self.ops[last].set(0.0);
        }
        self.last.set(at);
        if at < self.rects.len() {
            let right = anchor_x + 14.0 + TIP_W;
            let left = anchor_x - 14.0 - TIP_W;
            let x = if right > width - 4.0 { left.max(4.0) } else { right };
            let x = x.min((width - TIP_W - 4.0).max(4.0));
            self.rects[at].set([x, 12.0, TIP_W, self.height]);
            self.ops[at].set(1.0);
        }
    }

    fn hide(&self) {
        let last = self.last.replace(usize::MAX);
        if last < self.ops.len() {
            self.ops[last].set(0.0);
        }
    }
}

/// Hover state of a [`LineChart`]: a vertical crosshair through the nearest category, a ringed
/// marker on every series at that category and a tooltip card for it.
struct LineHover {
    count: usize,
    series: Vec<(String, Color, Vec<f64>)>,
    lo: f64,
    hi: f64,
    cross_rect: Live<[f32; 4]>,
    cross_op: Live<f32>,
    markers: Vec<(Live<[f32; 4]>, Live<f32>)>,
    tips: ChartTips,
}

impl LineHover {
    fn hover(&self, x: f32, w: f32, h: f32) {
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

    fn hide(&self) {
        self.cross_op.set(0.0);
        for (_, op) in &self.markers {
            op.set(0.0);
        }
        self.tips.hide();
    }
}

/// Hover state of a [`BarChart`]: the hovered category band and its tooltip card.
struct BarHover {
    count: usize,
    band_rect: Live<[f32; 4]>,
    band_op: Live<f32>,
    tips: ChartTips,
}

impl BarHover {
    fn hover(&self, x: f32, w: f32, h: f32) {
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

    fn hide(&self) {
        self.band_op.set(0.0);
        self.tips.hide();
    }
}

// ============================================================================================
// Line / Area chart
// ============================================================================================

/// Line chart with optional area fill, grid, point markers and legend.
///
/// ```ignore
/// LineChart::new("traffic", ["Mon", "Tue", "Wed"], [Series::new("Visits", [120.0, 180.0, 150.0])])
///     .area(true)
///     .build(&theme)
/// ```
pub struct LineChart {
    key: String,
    labels: Vec<String>,
    series: Vec<Series>,
    height: f32,
    area: bool,
    dots: bool,
    grid: bool,
    legend: bool,
    y_range: Option<(f64, f64)>,
}

impl LineChart {
    pub fn new(key: impl Into<String>, labels: impl IntoIterator<Item = impl Into<String>>, series: impl IntoIterator<Item = Series>) -> Self {
        Self {
            key: key.into(),
            labels: labels.into_iter().map(Into::into).collect(),
            series: series.into_iter().collect(),
            height: 220.0,
            area: false,
            dots: true,
            grid: true,
            legend: true,
            y_range: None,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(80.0);
        self
    }

    /// Fills the area under each line.
    pub fn area(mut self, area: bool) -> Self {
        self.area = area;
        self
    }

    pub fn dots(mut self, dots: bool) -> Self {
        self.dots = dots;
        self
    }

    pub fn grid(mut self, grid: bool) -> Self {
        self.grid = grid;
        self
    }

    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = legend;
        self
    }

    pub fn y_range(mut self, min: f64, max: f64) -> Self {
        self.y_range = Some((min, max));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let colors = palette(t);
        let entries: Vec<(String, Color)> = self
            .series
            .iter()
            .enumerate()
            .map(|(i, s)| (s.name.clone(), s.color.unwrap_or(colors[i % colors.len()])))
            .collect();
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for s in &self.series {
            for v in s.values.iter().filter(|v| v.is_finite()) {
                lo = lo.min(*v);
                hi = hi.max(*v);
            }
        }
        if !lo.is_finite() || !hi.is_finite() {
            lo = 0.0;
            hi = 1.0;
        }
        let (lo, hi) = match self.y_range {
            Some((min, max)) if min.is_finite() && max.is_finite() && max > min => (min, max),
            _ => nice_range(lo, hi),
        };
        let count = self.labels.len().max(self.series.iter().map(|s| s.values.len()).max().unwrap_or(0)).max(1);
        let series = self.series.clone();
        let show_area = self.area;
        let show_dots = self.dots;
        let show_grid = self.grid;
        let grid_color = c.border_subtle;
        let dot_ring = c.surface;
        let legend_entries = entries.clone();
        let chart = el()
            .key(format!("{}-canvas", self.key))
            .w_full()
            .h(self.height)
            .shape_with(move |[w, h], _| {
                let left = 10.0;
                let right = 10.0;
                let top = 10.0;
                let bottom = 10.0;
                let pw = (w - left - right).max(1.0);
                let ph = (h - top - bottom).max(1.0);
                let x_at = |i: usize| left + if count <= 1 { pw * 0.5 } else { pw * i as f32 / (count - 1) as f32 };
                let y_at = |v: f64| top + (1.0 - ((v - lo) / (hi - lo)).clamp(0.0, 1.0)) as f32 * ph;
                let mut shape = Shape::new();
                if show_grid {
                    for g in 0..=4 {
                        let y = top + ph * g as f32 / 4.0;
                        shape = shape.rect([left, y, pw, 1.0], grid_color);
                    }
                }
                for (si, s) in series.iter().enumerate() {
                    let color = s.color.unwrap_or(colors[si % colors.len()]);
                    let pts: Vec<[f32; 2]> = s.values.iter().enumerate().filter(|(_, v)| v.is_finite()).map(|(i, v)| [x_at(i), y_at(*v)]).collect();
                    if pts.len() < 2 {
                        if let Some(p) = pts.first() {
                            shape = shape.rect([p[0] - 3.0, p[1] - 3.0, 6.0, 6.0], color);
                        }
                        continue;
                    }
                    if show_area {
                        let base = top + ph;
                        let mut poly = pts.clone();
                        poly.push([pts[pts.len() - 1][0], base]);
                        poly.push([pts[0][0], base]);
                        shape = shape.fill(poly, color.alpha(0.16));
                    }
                    shape = shape.stroke(pts.clone(), 2.0, color);
                    if show_dots {
                        for p in &pts {
                            shape = shape.rect([p[0] - 3.5, p[1] - 3.5, 7.0, 7.0], dot_ring);
                            shape = shape.rect([p[0] - 2.2, p[1] - 2.2, 4.4, 4.4], color);
                        }
                    }
                }
                shape
            });
        let hover_rows: Vec<(String, Color, Vec<f64>)> = entries
            .iter()
            .enumerate()
            .map(|(i, (name, color))| (name.clone(), *color, self.series.get(i).map(|s| s.values.clone()).unwrap_or_default()))
            .collect();
        let hover = Rc::new(LineHover {
            count,
            series: hover_rows.clone(),
            lo,
            hi,
            cross_rect: Live::new([0.0, 10.0, 1.0, (self.height - 20.0).max(1.0)]),
            cross_op: Live::new(0.0),
            markers: (0..hover_rows.len()).map(|_| (Live::new([0.0, 0.0, 10.0, 10.0]), Live::new(0.0))).collect(),
            tips: ChartTips::new(count, hover_rows.len()),
        });
        let mut plot = el().key(format!("{}-plot", self.key)).w_full().h(self.height).child(chart);
        plot = plot.child(
            el().key(format!("{}-crosshair", self.key))
                .absolute(0.0, 0.0)
                .live_rect(&hover.cross_rect)
                .live_opacity(&hover.cross_op)
                .fill(c.border_strong.alpha(0.45))
                .a11y_hidden(),
        );
        for (si, (rect, op)) in hover.markers.iter().enumerate() {
            let color = hover_rows.get(si).map(|r| r.1).unwrap_or(c.accent);
            plot = plot.child(
                el().key(format!("{}-marker-{si}", self.key))
                    .absolute(0.0, 0.0)
                    .live_rect(rect)
                    .live_opacity(op)
                    .radius(Radius::FULL)
                    .fill(c.surface)
                    .border(2.0, color)
                    .a11y_hidden(),
            );
        }
        for card in hover.tips.cards(t, &self.key, &self.labels, &hover_rows) {
            plot = plot.child(card);
        }
        let (move_hover, leave_hover) = (hover.clone(), hover);
        plot = plot.child(
            el().key(format!("{}-hover", self.key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .on_pointer_move_any(move |p, tx| {
                    tx.live_only();
                    move_hover.hover(p.x, p.w, p.h);
                })
                .on_hover_change_any(move |inside, tx| {
                    tx.live_only();
                    if !inside {
                        leave_hover.hide();
                    }
                }),
        );
        let mut root = col().key(self.key.clone()).w_full().gap(6.0).child(plot);
        if !self.labels.is_empty() {
            let mut axis = row().w_full().justify_between().px(10.0);
            for index in 0..count {
                let label = self.labels.get(index).cloned().unwrap_or_default();
                axis = axis.child(text(label).font(t.typography.caption).color(c.text_subtle));
            }
            root = root.child(axis);
        }
        if self.legend && legend_entries.len() > 1 {
            root = root.child(legend_row(t, &legend_entries));
        }
        root
    }
}

// ============================================================================================
// Bar chart
// ============================================================================================

/// Grouped vertical bar chart.
pub struct BarChart {
    key: String,
    labels: Vec<String>,
    series: Vec<Series>,
    height: f32,
    grid: bool,
    legend: bool,
    stacked: bool,
}

impl BarChart {
    pub fn new(key: impl Into<String>, labels: impl IntoIterator<Item = impl Into<String>>, series: impl IntoIterator<Item = Series>) -> Self {
        Self {
            key: key.into(),
            labels: labels.into_iter().map(Into::into).collect(),
            series: series.into_iter().collect(),
            height: 220.0,
            grid: true,
            legend: true,
            stacked: false,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(80.0);
        self
    }

    pub fn grid(mut self, grid: bool) -> Self {
        self.grid = grid;
        self
    }

    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = legend;
        self
    }

    /// Stacks series on top of each other instead of placing them side by side.
    pub fn stacked(mut self, stacked: bool) -> Self {
        self.stacked = stacked;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let colors = palette(t);
        let labels_count = self.labels.len().max(self.series.iter().map(|s| s.values.len()).max().unwrap_or(0)).max(1);
        let entries: Vec<(String, Color)> = self.series.iter().enumerate().map(|(i, s)| (s.name.clone(), s.color.unwrap_or(colors[i % colors.len()]))).collect();
        let max_pos = if self.stacked {
            (0..labels_count)
                .map(|i| self.series.iter().map(|s| s.values.get(i).copied().unwrap_or(0.0).max(0.0)).sum::<f64>())
                .fold(0.0, f64::max)
        } else {
            self.series
                .iter()
                .flat_map(|s| s.values.iter())
                .cloned()
                .filter(|v| v.is_finite())
                .fold(0.0, f64::max)
        };
        let min_neg = if self.stacked {
            0.0
        } else {
            self.series
                .iter()
                .flat_map(|s| s.values.iter())
                .cloned()
                .filter(|v| v.is_finite())
                .fold(0.0, f64::min)
        };
        let top_val = if max_pos > 0.0 { max_pos * 1.1 } else { 1.0 };
        let bottom_val = if min_neg < 0.0 { min_neg * 1.1 } else { 0.0 };
        let span = top_val - bottom_val;
        let series = self.series.clone();
        let stacked = self.stacked;
        let show_grid = self.grid;
        let grid_color = c.border_subtle;
        let chart = el()
            .key(format!("{}-canvas", self.key))
            .w_full()
            .h(self.height)
            .shape_with(move |[w, h], _| {
                let (left, right, top_pad, bottom) = (10.0, 10.0, 10.0, 10.0);
                let pw = (w - left - right).max(1.0);
                let ph = (h - top_pad - bottom).max(1.0);
                let band = pw / labels_count as f32;
                let mut shape = Shape::new();
                if show_grid {
                    for g in 0..=4 {
                        let y = top_pad + ph * g as f32 / 4.0;
                        shape = shape.rect([left, y, pw, 1.0], grid_color);
                    }
                }
                let base = top_pad + ph * (top_val / span) as f32;
                let n = series.len().max(1);
                for (si, s) in series.iter().enumerate() {
                    let color = s.color.unwrap_or(colors[si % colors.len()]);
                    for i in 0..labels_count {
                        let raw = s.values.get(i).copied().unwrap_or(0.0);
                        if stacked {
                            let v = raw.max(0.0);
                            let bh = (v / top_val) as f32 * ph;
                            let below: f64 = series[..si].iter().map(|prev| prev.values.get(i).copied().unwrap_or(0.0).max(0.0)).sum();
                            let y = base - ((below + v) / top_val) as f32 * ph;
                            let bw = band * 0.56;
                            let x = left + band * i as f32 + (band - bw) * 0.5;
                            shape = shape.rounded_rect([x, y, bw, bh.max(0.0)], 3.0_f32.min(bw * 0.25), color);
                        } else {
                            let v = if raw.is_finite() { raw } else { 0.0 };
                            let bh = (v.abs() / span) as f32 * ph;
                            let y = if v >= 0.0 { base - bh } else { base };
                            let group_w = band * 0.68;
                            let bw = group_w / n as f32;
                            let x = left + band * i as f32 + (band - group_w) * 0.5 + bw * si as f32;
                            shape = shape.rounded_rect([x, y, (bw - 2.0).max(1.0), bh], 2.0_f32.min(bw * 0.25), color);
                        }
                    }
                }
                shape
            });
        let hover_rows: Vec<(String, Color, Vec<f64>)> = entries
            .iter()
            .enumerate()
            .map(|(i, (name, color))| (name.clone(), *color, self.series.get(i).map(|s| s.values.clone()).unwrap_or_default()))
            .collect();
        let hover = Rc::new(BarHover {
            count: labels_count,
            band_rect: Live::new([10.0, 10.0, 10.0, (self.height - 20.0).max(1.0)]),
            band_op: Live::new(0.0),
            tips: ChartTips::new(labels_count, hover_rows.len()),
        });
        let mut plot = el().key(format!("{}-plot", self.key)).w_full().h(self.height).child(chart);
        plot = plot.child(
            el().key(format!("{}-band", self.key))
                .absolute(0.0, 0.0)
                .live_rect(&hover.band_rect)
                .live_opacity(&hover.band_op)
                .fill(c.hover)
                .a11y_hidden(),
        );
        for card in hover.tips.cards(t, &self.key, &self.labels, &hover_rows) {
            plot = plot.child(card);
        }
        let (move_hover, leave_hover) = (hover.clone(), hover);
        plot = plot.child(
            el().key(format!("{}-hover", self.key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .on_pointer_move_any(move |p, tx| {
                    tx.live_only();
                    move_hover.hover(p.x, p.w, p.h);
                })
                .on_hover_change_any(move |inside, tx| {
                    tx.live_only();
                    if !inside {
                        leave_hover.hide();
                    }
                }),
        );
        let mut root = col().key(self.key.clone()).w_full().gap(6.0).child(plot);
        if !self.labels.is_empty() {
            let mut axis = row().w_full().px(10.0).gap(0.0);
            for index in 0..labels_count {
                let label = self.labels.get(index).cloned().unwrap_or_default();
                axis = axis.child(el().grow(1.0).justify_center().child(text(label).font(t.typography.caption).color(c.text_subtle)));
            }
            root = root.child(axis);
        }
        if self.legend && entries.len() > 1 {
            root = root.child(legend_row(t, &entries));
        }
        root
    }
}

// ============================================================================================
// Pie / Donut chart
// ============================================================================================

/// Pie or donut chart with a side legend.
pub struct PieChart {
    key: String,
    slices: Vec<Slice>,
    size: f32,
    donut: bool,
    legend: bool,
}

impl PieChart {
    pub fn new(key: impl Into<String>, slices: impl IntoIterator<Item = Slice>) -> Self {
        Self { key: key.into(), slices: slices.into_iter().collect(), size: 160.0, donut: false, legend: true }
    }

    /// Diameter in points (default 160).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(60.0, 640.0);
        self
    }

    /// Leaves a hole in the middle (donut).
    pub fn donut(mut self, donut: bool) -> Self {
        self.donut = donut;
        self
    }

    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = legend;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let colors = palette(t);
        let total: f64 = self.slices.iter().map(|s| s.value).sum();
        let slices = self.slices.clone();
        let hole = if self.donut { self.size * 0.28 } else { 0.0 };
        let hole_fill = c.surface;
        let empty_fill = c.border_subtle;
        let size = self.size;
        let pie = el()
            .key(format!("{}-pie", self.key))
            .size(size, size)
            .shape_with(move |[w, h], _| {
                let mut shape = Shape::new();
                let (cx, cy) = (w * 0.5, h * 0.5);
                let r = w.min(h) * 0.5 - 2.0;
                if total <= 0.0 {
                    let steps = 48usize;
                    let circle = |radius: f32| -> Vec<[f32; 2]> {
                        (0..steps)
                            .map(|i| {
                                let a = std::f32::consts::TAU * i as f32 / steps as f32;
                                [cx + a.cos() * radius, cy + a.sin() * radius]
                            })
                            .collect()
                    };
                    let mut shape = shape.fill(circle(r), empty_fill);
                    if hole > 0.0 {
                        shape = shape.fill(circle(hole), hole_fill);
                    }
                    return shape;
                }
                let mut start = -PI / 2.0;
                for (i, slice) in slices.iter().enumerate() {
                    let sweep = (slice.value / total) as f32 * std::f32::consts::TAU;
                    if sweep <= 0.0 {
                        continue;
                    }
                    let color = slice.color.unwrap_or(colors[i % colors.len()]);
                    let steps = ((sweep / 0.12).ceil() as usize).max(2);
                    let mut pts: Vec<[f32; 2]> = vec![[cx, cy]];
                    for s in 0..=steps {
                        let a = start + sweep * s as f32 / steps as f32;
                        pts.push([cx + a.cos() * r, cy + a.sin() * r]);
                    }
                    shape = shape.fill(pts, color);
                    start += sweep;
                }
                if hole > 0.0 {
                    let steps = 48usize;
                    let pts: Vec<[f32; 2]> = (0..steps)
                        .map(|i| {
                            let a = std::f32::consts::TAU * i as f32 / steps as f32;
                            [cx + a.cos() * hole, cy + a.sin() * hole]
                        })
                        .collect();
                    shape = shape.fill(pts, hole_fill);
                }
                shape
            });
        let mut root = row().key(self.key.clone()).gap(16.0).items_center().child(pie);
        if self.legend {
            let mut list = col().key("legend").gap(6.0);
            for (i, slice) in self.slices.iter().enumerate() {
                let color = slice.color.unwrap_or(colors[i % colors.len()]);
                let share = if total > 0.0 { slice.value / total * 100.0 } else { 0.0 };
                list = list.child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(el().size(10.0, 10.0).radius(Radius::FULL).fill(color).a11y_hidden())
                        .child(text(slice.label.clone()).font(t.typography.small).color(c.text).min_w(70.0))
                        .child(text(format!("{share:.0}%")).font(t.typography.small_strong).color(c.text_muted)),
                );
            }
            root = root.child(list);
        }
        root
    }
}

// ============================================================================================
// Scatter chart
// ============================================================================================

/// Scatter plot of `(x, y)` points.
pub struct ScatterChart {
    key: String,
    points: Vec<(f64, f64)>,
    height: f32,
    dot: f32,
    color: Option<Color>,
    x_label: Option<String>,
    y_label: Option<String>,
}

impl ScatterChart {
    pub fn new(key: impl Into<String>, points: impl IntoIterator<Item = (f64, f64)>) -> Self {
        Self { key: key.into(), points: points.into_iter().collect(), height: 220.0, dot: 4.0, color: None, x_label: None, y_label: None }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(80.0);
        self
    }

    /// Dot radius in points (default 4).
    pub fn dot(mut self, dot: f32) -> Self {
        self.dot = dot.clamp(1.5, 16.0);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn x_label(mut self, label: impl Into<String>) -> Self {
        self.x_label = Some(label.into());
        self
    }

    pub fn y_label(mut self, label: impl Into<String>) -> Self {
        self.y_label = Some(label.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let color = self.color.unwrap_or(c.accent);
        let pts = self.points.clone();
        let (mut x0, mut x1, mut y0, mut y1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for (x, y) in &pts {
            x0 = x0.min(*x);
            x1 = x1.max(*x);
            y0 = y0.min(*y);
            y1 = y1.max(*y);
        }
        let (x0, x1) = nice_range(if x0.is_finite() { x0 } else { 0.0 }, if x1.is_finite() { x1 } else { 1.0 });
        let (y0, y1) = nice_range(if y0.is_finite() { y0 } else { 0.0 }, if y1.is_finite() { y1 } else { 1.0 });
        let r = self.dot;
        let grid = c.border_subtle;
        let canvas = el()
            .key(format!("{}-canvas", self.key))
            .w_full()
            .h(self.height)
            .shape_with(move |[w, h], _| {
                let (left, right, top, bottom) = (10.0, 10.0, 10.0, 10.0);
                let pw = (w - left - right).max(1.0);
                let ph = (h - top - bottom).max(1.0);
                let mut shape = Shape::new();
                for g in 0..=4 {
                    shape = shape.rect([left, top + ph * g as f32 / 4.0, pw, 1.0], grid);
                    shape = shape.rect([left + pw * g as f32 / 4.0, top, 1.0, ph], grid);
                }
                for (x, y) in &pts {
                    if !x.is_finite() || !y.is_finite() {
                        continue;
                    }
                    let px = left + ((x - x0) / (x1 - x0)).clamp(0.0, 1.0) as f32 * pw;
                    let py = top + (1.0 - ((y - y0) / (y1 - y0)).clamp(0.0, 1.0) as f32) * ph;
                    shape = shape.rect([px - r, py - r, r * 2.0, r * 2.0], color.alpha(0.85));
                }
                shape
            });
        let mut root = col().key(self.key.clone()).gap(4.0).child(canvas);
        if self.x_label.is_some() || self.y_label.is_some() {
            let mut labels = row().w_full().justify_between();
            labels = labels.child(text(self.y_label.clone().unwrap_or_default()).font(t.typography.caption).color(c.text_subtle));
            if let Some(x) = &self.x_label {
                labels = labels.child(text(x.clone()).font(t.typography.caption).color(c.text_subtle));
            }
            root = root.child(labels);
        }
        root
    }
}

// ============================================================================================
// Radar chart
// ============================================================================================

/// Radar (spider) chart with polygon grid rings and overlapping series.
pub struct RadarChart {
    key: String,
    axes: Vec<String>,
    series: Vec<Series>,
    max: Option<f64>,
    size: f32,
    legend: bool,
}

impl RadarChart {
    pub fn new(key: impl Into<String>, axes: impl IntoIterator<Item = impl Into<String>>, series: impl IntoIterator<Item = Series>) -> Self {
        Self { key: key.into(), axes: axes.into_iter().map(Into::into).collect(), series: series.into_iter().collect(), max: None, size: 200.0, legend: true }
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max.max(1e-6));
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(100.0, 480.0);
        self
    }

    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = legend;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let colors = palette(t);
        let axes = self.axes.len().max(3);
        let max = self.max.unwrap_or_else(|| self.series.iter().flat_map(|s| s.values.iter()).cloned().fold(0.0, f64::max).max(1.0));
        let series = self.series.clone();
        let grid = c.border_subtle;
        let size = self.size;
        let chart = el()
            .key(format!("{}-radar", self.key))
            .size(size, size)
            .shape_with(move |[w, h], _| {
                let (cx, cy) = (w * 0.5, h * 0.5);
                let r = w.min(h) * 0.5 - 14.0;
                let mut shape = Shape::new();
                let point = |i: usize, frac: f32| -> [f32; 2] {
                    let a = -PI / 2.0 + std::f32::consts::TAU * i as f32 / axes as f32;
                    [cx + a.cos() * r * frac, cy + a.sin() * r * frac]
                };
                for ring in 1..=4 {
                    let frac = ring as f32 / 4.0;
                    let pts: Vec<[f32; 2]> = (0..axes).map(|i| point(i, frac)).collect();
                    let mut closed = pts.clone();
                    closed.push(pts[0]);
                    shape = shape.stroke(closed, 1.0, grid);
                }
                for i in 0..axes {
                    shape = shape.stroke(vec![[cx, cy], point(i, 1.0)], 1.0, grid);
                }
                for (si, s) in series.iter().enumerate() {
                    let color = s.color.unwrap_or(colors[si % colors.len()]);
                    let pts: Vec<[f32; 2]> = (0..axes).map(|i| point(i, (s.values.get(i).copied().unwrap_or(0.0) / max).clamp(0.0, 1.0) as f32)).collect();
                    shape = shape.fill(pts.clone(), color.alpha(0.18));
                    let mut closed = pts.clone();
                    closed.push(pts[0]);
                    shape = shape.stroke(closed, 2.0, color);
                }
                shape
            });
        let mut root = col().key(self.key.clone()).gap(6.0).items_center().child(chart);
        if !self.axes.is_empty() {
            let mut labels = row().w_full().gap(12.0).justify_center().flex_wrap();
            for index in 0..axes {
                let name = self.axes.get(index).cloned().unwrap_or_default();
                labels = labels.child(text(name).font(t.typography.caption).color(c.text_muted));
            }
            root = root.child(labels);
        }
        if self.legend && self.series.len() > 1 {
            let entries: Vec<(String, Color)> = self.series.iter().enumerate().map(|(i, s)| (s.name.clone(), s.color.unwrap_or(colors[i % colors.len()]))).collect();
            root = root.child(legend_row(t, &entries));
        }
        root
    }
}

// ============================================================================================
// Heatmap
// ============================================================================================

/// Grid heatmap with a smooth low→high colour scale.
pub struct Heatmap {
    key: String,
    rows: Vec<String>,
    columns: Vec<String>,
    values: Vec<Vec<f64>>,
    cell: f32,
    low: Option<Color>,
    high: Option<Color>,
}

impl Heatmap {
    pub fn new(
        key: impl Into<String>,
        rows: impl IntoIterator<Item = impl Into<String>>,
        columns: impl IntoIterator<Item = impl Into<String>>,
        values: Vec<Vec<f64>>,
    ) -> Self {
        Self {
            key: key.into(),
            rows: rows.into_iter().map(Into::into).collect(),
            columns: columns.into_iter().map(Into::into).collect(),
            values,
            cell: 28.0,
            low: None,
            high: None,
        }
    }

    /// Cell edge length in points (default 28).
    pub fn cell(mut self, cell: f32) -> Self {
        self.cell = cell.clamp(12.0, 64.0);
        self
    }

    /// Colour scale endpoints (defaults to accent-soft → accent).
    pub fn scale(mut self, low: Color, high: Color) -> Self {
        self.low = Some(low);
        self.high = Some(high);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let low = self.low.unwrap_or_else(|| c.accent.mix(c.surface, 0.88));
        let high = self.high.unwrap_or(c.accent);
        let (mut data_min, mut data_max) = (f64::INFINITY, f64::NEG_INFINITY);
        for value in self.values.iter().flatten().filter(|v| v.is_finite()) {
            data_min = data_min.min(*value);
            data_max = data_max.max(*value);
        }
        let (min, max) = if data_min.is_finite() && data_max.is_finite() { (data_min, data_max) } else { (0.0, 0.0) };
        let span = max - min;
        let mut grid = col().key(format!("{}-heatmap", self.key)).gap(3.0);
        for (r, row_values) in self.values.iter().enumerate() {
            let mut row_el = row().gap(3.0).items_center();
            if let Some(label) = self.rows.get(r) {
                row_el = row_el.child(text(label.clone()).font(t.typography.caption).color(c.text_muted).w(64.0).truncate());
            }
            for (ci, value) in row_values.iter().enumerate() {
                let frac = if !value.is_finite() {
                    0.0
                } else if span > 0.0 {
                    ((value - min) / span).clamp(0.0, 1.0) as f32
                } else {
                    0.5
                };
                let fill = low.mix(high, frac);
                let ink = if c.text.contrast(fill) >= c.text_on_accent.contrast(fill) { c.text } else { c.text_on_accent };
                row_el = row_el.child(
                    el()
                        .key(format!("{}-cell-{r}-{ci}", self.key))
                        .size(self.cell, self.cell)
                        .center()
                        .radius(t.radius.xs)
                        .fill(fill)
                        .label(format!("{}: {value}", self.columns.get(ci).cloned().unwrap_or_default()))
                        .child(text(format!("{value:.0}")).font(t.typography.caption).color(ink)),
                );
            }
            grid = grid.child(row_el);
        }
        let mut header = row().gap(3.0);
        header = header.child(el().w(64.0));
        for column in &self.columns {
            header = header.child(
                el()
                    .w(self.cell)
                    .justify_center()
                    .child(text(column.clone()).font(t.typography.caption).color(c.text_subtle)),
            );
        }
        col().key(self.key.clone()).gap(4.0).child(header).child(grid)
    }
}

// ============================================================================================
// Gauge / Sparkline
// ============================================================================================

/// Circular gauge (0..=1) with a centre value and caption.
pub struct Gauge {
    key: String,
    value: f32,
    size: f32,
    thickness: f32,
    label: Option<String>,
    value_text: Option<String>,
    tone: Option<Tone>,
}

impl Gauge {
    /// `value` is clamped to `0.0..=1.0`.
    pub fn new(key: impl Into<String>, value: f32) -> Self {
        Self { key: key.into(), value: if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 }, size: 140.0, thickness: 10.0, label: None, value_text: None, tone: None }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(64.0, 480.0);
        self
    }

    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness.clamp(2.0, 40.0);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Text shown instead of the percentage (e.g. `"82 GB"`).
    pub fn value_text(mut self, text: impl Into<String>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let value = self.value;
        let arc_color = match self.tone {
            Some(tone) => t.tone(tone).solid,
            None => c.accent,
        };
        let track = c.surface_sunken;
        let thickness = self.thickness;
        let chart = el().key(format!("{}-arc", self.key)).absolute(0.0, 0.0).w_full().h_full().shape_with(move |[w, h], _| {
            let (cx, cy) = (w * 0.5, h * 0.5);
            let r = (w.min(h) * 0.5 - thickness * 0.5 - 1.0).max(1.0);
            let arc = |fraction: f32| -> Vec<[f32; 2]> {
                let sweep = std::f32::consts::PI * 1.5 * fraction;
                let start = PI * 0.75;
                let steps = ((sweep / 0.06).ceil() as usize).max(1);
                (0..=steps).map(|s| {
                    let a = start + sweep * s as f32 / steps as f32;
                    [cx + a.cos() * r, cy + a.sin() * r]
                }).collect()
            };
            let mut shape = Shape::new();
            shape = shape.stroke(arc(1.0), thickness, track);
            if value > 0.0 {
                shape = shape.stroke(arc(value), thickness, arc_color);
            }
            shape
        });
        let caption = self.value_text.clone().unwrap_or_else(|| format!("{:.0}%", value * 100.0));
        let caption_style = if self.size >= 140.0 { t.typography.title } else { t.typography.heading };
        let mut labels = col().items_center().gap(0.0).child(text(caption).font(caption_style).color(c.text));
        if let Some(label) = &self.label {
            labels = labels.child(text(label.clone()).font(t.typography.caption).color(c.text_subtle));
        }
        el().key(self.key.clone())
            .size(self.size, self.size)
            .child(chart)
            .child(el().absolute(0.0, 0.0).w_full().h_full().center().pt(self.size * 0.12).child(labels))
            .role("meter")
            .label(self.label.clone().unwrap_or_else(|| "Gauge".to_owned()))
    }
}

/// Compact inline trend line without axes.
pub struct Sparkline {
    values: Vec<f64>,
    width: f32,
    height: f32,
    color: Option<Color>,
    fill: bool,
    key: Option<String>,
}

impl Sparkline {
    pub fn new(values: impl IntoIterator<Item = f64>) -> Self {
        Self { values: values.into_iter().collect(), width: 96.0, height: 28.0, color: None, fill: true, key: None }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(24.0);
        self.height = height.max(12.0);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let color = self.color.unwrap_or(t.colors.accent);
        let values = self.values.clone();
        let fill = self.fill;
        let key = self.key.unwrap_or_else(|| "sparkline".to_owned());
        el().key(key).size(self.width, self.height).shape_with(move |[w, h], _| {
            let mut shape = Shape::new();
            let indexed: Vec<(usize, f64)> =
                values.iter().enumerate().filter(|(_, v)| v.is_finite()).map(|(i, v)| (i, *v)).collect();
            if indexed.len() < 2 {
                return shape;
            }
            let (lo, hi) = indexed
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), (_, v)| (l.min(*v), h.max(*v)));
            let span = if hi > lo { hi - lo } else { 1.0 };
            let denom = values.len().saturating_sub(1).max(1) as f32;
            let pts: Vec<[f32; 2]> = indexed
                .iter()
                .map(|(i, v)| {
                    let x = w * *i as f32 / denom;
                    let y = 2.0 + (1.0 - ((*v - lo) / span) as f32) * (h - 4.0);
                    [x, y]
                })
                .collect();
            if fill {
                let mut poly = pts.clone();
                poly.push([pts.last().map_or(w, |p| p[0]), h]);
                poly.push([pts.first().map_or(0.0, |p| p[0]), h]);
                shape = shape.fill(poly, color.alpha(0.14));
            }
            shape.stroke(pts, 1.75, color)
        })
    }
}

#[allow(dead_code)]
fn _unused(icon: &'static rune::Icon) {
    let _ = glyph(icon, 1.0, Color::BLACK);
}

#[cfg(test)]
mod hover_tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    fn line_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        LineChart::new(
            "traffic",
            ["Mon", "Tue", "Wed"],
            [Series::new("Visits", [10.0, 30.0, 20.0]), Series::new("Signups", [5.0, 15.0, 10.0])],
        )
        .height(200.0)
        .build(&t)
    }

    fn bar_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        BarChart::new(
            "revenue",
            ["Q1", "Q2", "Q3", "Q4"],
            [Series::new("New", [42.0, 58.0, 64.0, 81.0]), Series::new("Renewals", [30.0, 36.0, 41.0, 48.0])],
        )
        .height(200.0)
        .build(&t)
    }

    fn step(rt: &mut Runtime<()>, t: &mut f64, n: usize) {
        for _ in 0..n {
            *t += 1.0 / 60.0;
            rt.frame(*t);
        }
    }

    #[test]
    fn nice_range_centers_constant_series_and_charts_handle_edge_data() {
        let (lo, hi) = nice_range(5.0, 5.0);
        assert!(lo < 5.0 && hi > 5.0);
        assert!(((lo + hi) * 0.5 - 5.0).abs() < 1e-9, "constant series sits centred: {lo}..{hi}");
        assert_eq!(nice_range(f64::NAN, 1.0), (0.0, 1.0));
        let swapped = nice_range(10.0, 2.0);
        assert!(swapped.0 < swapped.1);

        let t = Theme::dark();
        let _ = Heatmap::new("h", ["r"], ["c"], vec![vec![5.0, 5.0]]).build(&t);
        let _ = PieChart::new("p", Vec::<Slice>::new()).build(&t);
        let _ = BarChart::new("b", ["A", "B"], [Series::new("s", [-4.0, 2.0])]).build(&t);
        let _ = Sparkline::new([1.0, f64::NAN, 3.0]).key("s").build(&t);
    }

    #[test]
    fn line_chart_hover_shows_crosshair_markers_and_tooltip() {
        let mut rt = Runtime::new((), line_view, (400.0, 260.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        step(&mut rt, &mut t, 1);
        let canvas = rt.presented("traffic-canvas").expect("canvas").0;
        let x = canvas[0] + canvas[2] * 0.5;
        let y = canvas[1] + canvas[3] * 0.5;
        rt.pointer_move(x, y);
        step(&mut rt, &mut t, 6);
        let (cross, cross_op) = rt.presented("traffic-crosshair").expect("crosshair");
        assert!(cross_op > 0.9, "crosshair shows on hover: {cross_op}");
        let expect_x = canvas[0] + 10.0 + (canvas[2] - 20.0) * 0.5;
        assert!((cross[0] + cross[2] * 0.5 - expect_x).abs() < 2.0, "crosshair sits on the middle category: {cross:?}");
        let (tip, tip_op) = rt.presented("traffic-tip-1").expect("tooltip");
        assert!(tip_op > 0.9, "tooltip for the hovered category shows: {tip_op}");
        assert!(tip[2] > 100.0 && tip[3] > 40.0, "tooltip has a card rect: {tip:?}");
        let (_, other) = rt.presented("traffic-tip-0").expect("tooltip 0");
        assert!(other < 0.05, "other tooltips stay hidden: {other}");
        let (marker, marker_op) = rt.presented("traffic-marker-0").expect("marker");
        assert!(marker_op > 0.9, "series marker shows at the hovered point: {marker_op}");
        assert!(marker[1] >= canvas[1] + 5.0 && marker[1] <= canvas[1] + canvas[3], "marker lies in the plot: {marker:?}");

        rt.pointer_move(canvas[0] + canvas[2] - 12.0, y);
        step(&mut rt, &mut t, 2);
        let (_, tip_last) = rt.presented("traffic-tip-2").expect("tooltip 2");
        assert!(tip_last > 0.9, "the last category's tooltip shows near the right edge: {tip_last}");
        let (tip_rect, tip_prev) = rt.presented("traffic-tip-1").expect("tooltip 1");
        assert!(tip_prev < 0.05, "the previous tooltip hides: {tip_prev}");
        let last_rect = rt.presented("traffic-tip-2").expect("tooltip 2").0;
        assert!(last_rect[0] + last_rect[2] <= canvas[0] + canvas[2], "the last tooltip stays inside the chart: {last_rect:?}");
        let _ = tip_rect;

        rt.pointer_move(390.0, 250.0);
        step(&mut rt, &mut t, 2);
        assert!(rt.presented("traffic-crosshair").expect("crosshair").1 < 0.05, "crosshair hides on leave");
        assert!(rt.presented("traffic-tip-2").expect("tooltip 2").1 < 0.05, "tooltip hides on leave");
        assert!(rt.presented("traffic-marker-0").expect("marker 0").1 < 0.05, "markers hide on leave");
    }

    #[test]
    fn bar_chart_hover_highlights_the_band_and_shows_a_tooltip() {
        let mut rt = Runtime::new((), bar_view, (400.0, 260.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        step(&mut rt, &mut t, 1);
        let canvas = rt.presented("revenue-canvas").expect("canvas").0;
        let band = (canvas[2] - 20.0) / 4.0;
        rt.pointer_move(canvas[0] + 10.0 + band * 1.5, canvas[1] + canvas[3] * 0.5);
        step(&mut rt, &mut t, 6);
        let (band_rect, band_op) = rt.presented("revenue-band").expect("band");
        assert!(band_op > 0.9, "hover band shows: {band_op}");
        assert!((band_rect[0] - (canvas[0] + 10.0 + band)).abs() < 1.0, "band covers the Q2 column: {band_rect:?}");
        assert!((band_rect[2] - band).abs() < 1.0, "band width matches the category: {band_rect:?}");
        let (_, tip_op) = rt.presented("revenue-tip-1").expect("tooltip");
        assert!(tip_op > 0.9, "Q2 tooltip shows: {tip_op}");
        let (_, other) = rt.presented("revenue-tip-0").expect("tooltip 0");
        assert!(other < 0.05, "other tooltips stay hidden: {other}");
        rt.pointer_move(390.0, 250.0);
        step(&mut rt, &mut t, 2);
        let (_, gone) = rt.presented("revenue-band").expect("band");
        assert!(gone < 0.05, "band hides when the pointer leaves: {gone}");
    }
}
