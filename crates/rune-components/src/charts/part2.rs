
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
    pub(super) key: String,
    pub(super) value: f32,
    pub(super) size: f32,
    pub(super) thickness: f32,
    pub(super) label: Option<String>,
    pub(super) value_text: Option<String>,
    pub(super) tone: Option<Tone>,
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
            .label(self.label.clone().unwrap_or_else(|| t.labels.gauge.clone()))
    }
}

/// Compact inline trend line without axes.
pub struct Sparkline {
    pub(super) values: Vec<f64>,
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) color: Option<Color>,
    pub(super) fill: bool,
    pub(super) key: Option<String>,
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

