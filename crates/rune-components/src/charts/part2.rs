
use super::*;

/// Pie or donut chart with a side legend.
pub struct PieChart {
    pub(super) key: String,
    pub(super) slices: Vec<Slice>,
    pub(super) size: f32,
    pub(super) donut: bool,
    pub(super) legend: bool,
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
        let slice_labels: Vec<String> = self.slices.iter().map(|s| s.label.clone()).collect();
        let shares: Vec<f64> = self
            .slices
            .iter()
            .map(|s| if total > 0.0 { s.value / total * 100.0 } else { 0.0 })
            .collect();
        let raw_values: Vec<f64> = self.slices.iter().map(|s| s.value).collect();
        let tips = ChartTips::new(self.slices.len(), 2);
        let tip_rows = vec![
            ("Share %".to_owned(), c.info.solid, shares),
            ("Value".to_owned(), c.accent, raw_values),
        ];
        let mut ranges: Vec<(usize, f32, f32)> = Vec::new();
        if total > 0.0 {
            let mut acc = 0.0f32;
            for (i, slice) in self.slices.iter().enumerate() {
                let sweep = (slice.value / total) as f32;
                if sweep <= 0.0 {
                    continue;
                }
                ranges.push((i, acc, (acc + sweep).min(1.0)));
                acc += sweep;
            }
        }
        let ranges = Rc::new(ranges);
        let (ranges_move, tips_move) = (ranges.clone(), tips.clone());
        let tips_leave = tips.clone();
        let probe = el()
            .key(format!("{}-hover", self.key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .on_pointer_move_any(move |p, tx| {
                tx.live_only();
                let w = p.w.max(1.0);
                let h = p.h.max(1.0);
                let (cx, cy) = (w * 0.5, h * 0.5);
                let (dx, dy) = (p.x - cx, p.y - cy);
                let dist = (dx * dx + dy * dy).sqrt();
                let r = w.min(h) * 0.5 - 2.0;
                if dist > r || dist < hole {
                    tips_move.hide();
                    return;
                }
                let frac = (dy.atan2(dx) + PI / 2.0).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
                if let Some(&(index, _, _)) = ranges_move.iter().find(|(_, a, b)| frac >= *a && frac < *b) {
                    tips_move.show(index, p.x, w);
                } else {
                    tips_move.hide();
                }
            })
            .on_hover_change_any(move |inside, tx| {
                tx.live_only();
                if !inside {
                    tips_leave.hide();
                }
            });
        let mut plot = el().key(format!("{}-plot", self.key)).size(size, size).child(pie);
        for card in tips.cards(t, &self.key, &slice_labels, &tip_rows) {
            plot = plot.child(card);
        }
        plot = plot.child(probe);
        let mut root = row().key(self.key.clone()).gap(16.0).items_center().child(plot);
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
    pub(super) key: String,
    pub(super) points: Vec<(f64, f64)>,
    pub(super) height: f32,
    pub(super) dot: f32,
    pub(super) color: Option<Color>,
    pub(super) x_label: Option<String>,
    pub(super) y_label: Option<String>,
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
        let hover_pts = pts.clone();
        let hover_labels: Vec<String> = pts.iter().map(|(x, y)| format!("({}, {})", chart_num(*x), chart_num(*y))).collect();
        let xs: Vec<f64> = pts.iter().map(|p| p.0).collect();
        let ys: Vec<f64> = pts.iter().map(|p| p.1).collect();
        let tips = ChartTips::new(pts.len(), 2);
        let tip_rows = vec![("X".to_owned(), color, xs), ("Y".to_owned(), color, ys)];
        let marker_rect = Live::new([0.0, 0.0, 12.0, 12.0]);
        let marker_op = Live::new(0.0);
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
        let mut plot = el()
            .key(format!("{}-plot", self.key))
            .w_full()
            .h(self.height)
            .child(canvas)
            .child(
                el().key(format!("{}-marker", self.key))
                    .absolute(0.0, 0.0)
                    .live_rect(&marker_rect)
                    .live_opacity(&marker_op)
                    .radius(Radius::FULL)
                    .fill(c.surface)
                    .border(2.0, color)
                    .a11y_hidden(),
            );
        for card in tips.cards(t, &self.key, &hover_labels, &tip_rows) {
            plot = plot.child(card);
        }
        let (tips_move, tips_leave) = (tips.clone(), tips.clone());
        let (rect_move, rect_leave) = (marker_rect.clone(), marker_rect.clone());
        let (op_move, op_leave) = (marker_op.clone(), marker_op.clone());
        let probe = el()
            .key(format!("{}-hover", self.key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .on_pointer_move_any(move |p, tx| {
                tx.live_only();
                let pw = (p.w - 20.0).max(1.0);
                let ph = (p.h - 20.0).max(1.0);
                let threshold = (r + 7.0).max(11.0);
                let mut best: Option<(usize, f32, f32, f32)> = None;
                for (i, (x, y)) in hover_pts.iter().enumerate() {
                    if !x.is_finite() || !y.is_finite() {
                        continue;
                    }
                    let px = 10.0 + ((x - x0) / (x1 - x0)).clamp(0.0, 1.0) as f32 * pw;
                    let py = 10.0 + (1.0 - ((y - y0) / (y1 - y0)).clamp(0.0, 1.0) as f32) * ph;
                    let d = ((p.x - px).powi(2) + (p.y - py).powi(2)).sqrt();
                    if d <= threshold && best.is_none_or(|b| d < b.3) {
                        best = Some((i, px, py, d));
                    }
                }
                if let Some((i, px, py, _)) = best {
                    rect_move.set([px - 6.0, py - 6.0, 12.0, 12.0]);
                    op_move.set(1.0);
                    tips_move.show(i, p.x, p.w);
                } else {
                    op_move.set(0.0);
                    tips_move.hide();
                }
            })
            .on_hover_change_any(move |inside, tx| {
                tx.live_only();
                if !inside {
                    rect_leave.set([0.0, 0.0, 12.0, 12.0]);
                    op_leave.set(0.0);
                    tips_leave.hide();
                }
            });
        plot = plot.child(probe);
        let mut root = col().key(self.key.clone()).w_full().gap(4.0).child(plot);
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
    pub(super) key: String,
    pub(super) axes: Vec<String>,
    pub(super) series: Vec<Series>,
    pub(super) max: Option<f64>,
    pub(super) size: f32,
    pub(super) legend: bool,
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
        let hover_series = series.clone();
        let grid = c.border_subtle;
        let size = self.size;
        let axis_names: Vec<String> = (0..axes).map(|i| self.axes.get(i).cloned().unwrap_or_else(|| format!("#{}", i + 1))).collect();
        let mut vertex_labels = Vec::new();
        let mut vertex_values = Vec::new();
        for s in &hover_series {
            for (ai, axis) in axis_names.iter().enumerate() {
                vertex_labels.push(format!("{} · {}", axis, s.name));
                vertex_values.push(s.values.get(ai).copied().unwrap_or(0.0));
            }
        }
        let tips = ChartTips::new(vertex_labels.len(), 1);
        let tip_rows = vec![("Value".to_owned(), c.accent, vertex_values)];
        let marker_rect = Live::new([0.0, 0.0, 10.0, 10.0]);
        let marker_op = Live::new(0.0);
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
        let mut plot = el()
            .key(format!("{}-plot", self.key))
            .size(size, size)
            .child(chart)
            .child(
                el().key(format!("{}-marker", self.key))
                    .absolute(0.0, 0.0)
                    .live_rect(&marker_rect)
                    .live_opacity(&marker_op)
                    .radius(Radius::FULL)
                    .fill(c.surface)
                    .border(2.0, c.accent)
                    .a11y_hidden(),
            );
        for card in tips.cards(t, &self.key, &vertex_labels, &tip_rows) {
            plot = plot.child(card);
        }
        let (tips_move, tips_leave) = (tips.clone(), tips.clone());
        let (rect_move, rect_leave) = (marker_rect.clone(), marker_rect.clone());
        let (op_move, op_leave) = (marker_op.clone(), marker_op.clone());
        let probe = el()
            .key(format!("{}-hover", self.key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .on_pointer_move_any(move |p, tx| {
                tx.live_only();
                let (w, h) = (p.w.max(1.0), p.h.max(1.0));
                let (cx, cy) = (w * 0.5, h * 0.5);
                let r = w.min(h) * 0.5 - 14.0;
                let mut best: Option<(usize, f32, f32, f32)> = None;
                for (si, s) in hover_series.iter().enumerate() {
                    for ai in 0..axes {
                        let frac = (s.values.get(ai).copied().unwrap_or(0.0) / max).clamp(0.0, 1.0) as f32;
                        let a = -PI / 2.0 + std::f32::consts::TAU * ai as f32 / axes as f32;
                        let px = cx + a.cos() * r * frac;
                        let py = cy + a.sin() * r * frac;
                        let d = ((p.x - px).powi(2) + (p.y - py).powi(2)).sqrt();
                        if d <= 12.0 && best.is_none_or(|b| d < b.3) {
                            best = Some((si * axes + ai, px, py, d));
                        }
                    }
                }
                if let Some((index, px, py, _)) = best {
                    rect_move.set([px - 5.0, py - 5.0, 10.0, 10.0]);
                    op_move.set(1.0);
                    tips_move.show(index, p.x, p.w);
                } else {
                    op_move.set(0.0);
                    tips_move.hide();
                }
            })
            .on_hover_change_any(move |inside, tx| {
                tx.live_only();
                if !inside {
                    rect_leave.set([0.0, 0.0, 10.0, 10.0]);
                    op_leave.set(0.0);
                    tips_leave.hide();
                }
            });
        plot = plot.child(probe);
        let mut root = col().key(self.key.clone()).gap(6.0).items_center().child(plot);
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
    pub(super) key: String,
    pub(super) rows: Vec<String>,
    pub(super) columns: Vec<String>,
    pub(super) values: Vec<Vec<f64>>,
    pub(super) cell: f32,
    pub(super) low: Option<Color>,
    pub(super) high: Option<Color>,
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
        let mut cell_labels = Vec::new();
        let mut cell_values = Vec::new();
        for (r, row_values) in self.values.iter().enumerate() {
            for (ci, value) in row_values.iter().enumerate() {
                let row_name = self.rows.get(r).cloned().unwrap_or_else(|| format!("#{}", r + 1));
                let col_name = self.columns.get(ci).cloned().unwrap_or_else(|| format!("#{}", ci + 1));
                cell_labels.push(format!("{row_name} · {col_name}"));
                cell_values.push(*value);
            }
        }
        let tips = ChartTips::new(cell_labels.len(), 1);
        let tip_rows = vec![("Value".to_owned(), high, cell_values)];
        let mut grid = col().key(format!("{}-heatmap", self.key)).gap(3.0);
        let mut flat_index = 0usize;
        for (r, row_values) in self.values.iter().enumerate() {
            let mut row_el = row().gap(3.0).items_center();
            if let Some(label) = self.rows.get(r) {
                row_el = row_el.child(text(label.clone()).font(t.typography.caption).color(c.text_muted).w(64.0).truncate());
            }
            for (ci, value) in row_values.iter().enumerate() {
                let cell_idx = flat_index;
                flat_index += 1;
                let frac = if !value.is_finite() {
                    0.0
                } else if span > 0.0 {
                    ((value - min) / span).clamp(0.0, 1.0) as f32
                } else {
                    0.5
                };
                let fill = low.mix(high, frac);
                let ink = if c.text.contrast(fill) >= c.text_on_accent.contrast(fill) { c.text } else { c.text_on_accent };
                let cell_tips = tips.clone();
                row_el = row_el.child(
                    el()
                        .key(format!("{}-cell-{r}-{ci}", self.key))
                        .size(self.cell, self.cell)
                        .center()
                        .radius(t.radius.xs)
                        .fill(fill)
                        .hover_scale(1.06)
                        .label(format!("{}: {value}", self.columns.get(ci).cloned().unwrap_or_default()))
                        .child(text(format!("{value:.0}")).font(t.typography.caption).color(ink))
                        .on_hover_change_any(move |inside, tx| {
                            tx.live_only();
                            if inside {
                                cell_tips.show_at(cell_idx, 72.0, 4.0);
                            } else {
                                cell_tips.hide();
                            }
                        }),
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
        let mut root = col().key(self.key.clone()).gap(4.0).child(header).child(grid);
        for card in tips.cards(t, &self.key, &cell_labels, &tip_rows) {
            root = root.child(card);
        }
        root
    }
}
