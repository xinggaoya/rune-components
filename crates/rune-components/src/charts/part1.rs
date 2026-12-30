
use super::*;

/// Line chart with optional area fill, grid, point markers and legend.
///
/// ```ignore
/// LineChart::new("traffic", ["Mon", "Tue", "Wed"], [Series::new("Visits", [120.0, 180.0, 150.0])])
///     .area(true)
///     .build(&theme)
/// ```
pub struct LineChart {
    pub(super) key: String,
    pub(super) labels: Vec<String>,
    pub(super) series: Vec<Series>,
    pub(super) height: f32,
    pub(super) area: bool,
    pub(super) dots: bool,
    pub(super) grid: bool,
    pub(super) legend: bool,
    pub(super) y_range: Option<(f64, f64)>,
    pub(super) zoom: f32,
    pub(super) pan: f32,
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
            zoom: 1.0,
            pan: 0.0,
        }
    }

    /// Shows a window of categories: `1.0` shows all, `2.0` half, clamped to `1..=count`.
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = if zoom.is_finite() { zoom.max(1.0) } else { 1.0 };
        self
    }

    /// Normalised window position (`0.0` = start, `1.0` = end) used when zoomed.
    pub fn pan(mut self, pan: f32) -> Self {
        self.pan = if pan.is_finite() { pan.clamp(0.0, 1.0) } else { 0.0 };
        self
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
        let total_count = self.labels.len().max(self.series.iter().map(|s| s.values.len()).max().unwrap_or(0)).max(1);
        let (start, len) = data_window(total_count, self.zoom, self.pan);
        let labels: Vec<String> = (0..len).map(|i| self.labels.get(start + i).cloned().unwrap_or_default()).collect();
        let series = window_series(&self.series, start, len);
        let entries: Vec<(String, Color)> = series
            .iter()
            .enumerate()
            .map(|(i, s)| (s.name.clone(), s.color.unwrap_or(colors[i % colors.len()])))
            .collect();
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for s in &series {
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
        let count = len;
        let show_area = self.area;
        let show_dots = self.dots;
        let show_grid = self.grid;
        let grid_color = c.border_subtle;
        let dot_ring = c.surface;
        let legend_entries = entries.clone();
        let hover_series = series.clone();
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
            .map(|(i, (name, color))| (name.clone(), *color, hover_series.get(i).map(|s| s.values.clone()).unwrap_or_default()))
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
        for card in hover.tips.cards(t, &self.key, &labels, &hover_rows) {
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
        if !labels.is_empty() {
            let mut axis = row().w_full().justify_between().px(10.0);
            for index in 0..count {
                let label = labels.get(index).cloned().unwrap_or_default();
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
    pub(super) key: String,
    pub(super) labels: Vec<String>,
    pub(super) series: Vec<Series>,
    pub(super) height: f32,
    pub(super) grid: bool,
    pub(super) legend: bool,
    pub(super) stacked: bool,
    pub(super) zoom: f32,
    pub(super) pan: f32,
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
            zoom: 1.0,
            pan: 0.0,
        }
    }

    /// Shows a window of categories: `1.0` shows all, `2.0` half, clamped to `1..=count`.
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = if zoom.is_finite() { zoom.max(1.0) } else { 1.0 };
        self
    }

    /// Normalised window position (`0.0` = start, `1.0` = end) used when zoomed.
    pub fn pan(mut self, pan: f32) -> Self {
        self.pan = if pan.is_finite() { pan.clamp(0.0, 1.0) } else { 0.0 };
        self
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
        let total_count = self.labels.len().max(self.series.iter().map(|s| s.values.len()).max().unwrap_or(0)).max(1);
        let (start, len) = data_window(total_count, self.zoom, self.pan);
        let labels: Vec<String> = (0..len).map(|i| self.labels.get(start + i).cloned().unwrap_or_default()).collect();
        let series = window_series(&self.series, start, len);
        let labels_count = len;
        let entries: Vec<(String, Color)> = series.iter().enumerate().map(|(i, s)| (s.name.clone(), s.color.unwrap_or(colors[i % colors.len()]))).collect();
        let max_pos = if self.stacked {
            (0..labels_count)
                .map(|i| series.iter().map(|s| s.values.get(i).copied().unwrap_or(0.0).max(0.0)).sum::<f64>())
                .fold(0.0, f64::max)
        } else {
            series
                .iter()
                .flat_map(|s| s.values.iter())
                .cloned()
                .filter(|v| v.is_finite())
                .fold(0.0, f64::max)
        };
        let min_neg = if self.stacked {
            0.0
        } else {
            series
                .iter()
                .flat_map(|s| s.values.iter())
                .cloned()
                .filter(|v| v.is_finite())
                .fold(0.0, f64::min)
        };
        let top_val = if max_pos > 0.0 { max_pos * 1.1 } else { 1.0 };
        let bottom_val = if min_neg < 0.0 { min_neg * 1.1 } else { 0.0 };
        let span = top_val - bottom_val;
        let stacked = self.stacked;
        let show_grid = self.grid;
        let grid_color = c.border_subtle;
        let hover_series = series.clone();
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
            .map(|(i, (name, color))| (name.clone(), *color, hover_series.get(i).map(|s| s.values.clone()).unwrap_or_default()))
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
        for card in hover.tips.cards(t, &self.key, &labels, &hover_rows) {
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
        if !labels.is_empty() {
            let mut axis = row().w_full().px(10.0).gap(0.0);
            for index in 0..labels_count {
                let label = labels.get(index).cloned().unwrap_or_default();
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
