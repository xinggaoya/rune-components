use super::*;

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
        let size = self.size;
        let tip_labels = vec![self.label.clone().unwrap_or_else(|| t.labels.gauge.clone())];
        let tips = ChartTips::new(1, 1);
        let tip_rows = vec![("Percent".to_owned(), arc_color, vec![value as f64 * 100.0])];
        let mut labels = col().items_center().gap(0.0).child(text(caption).font(caption_style).color(c.text));
        if let Some(label) = &self.label {
            labels = labels.child(text(label.clone()).font(t.typography.caption).color(c.text_subtle));
        }
        let mut root = el()
            .key(self.key.clone())
            .size(size, size)
            .child(chart)
            .child(el().absolute(0.0, 0.0).w_full().h_full().center().pt(size * 0.12).child(labels));
        for card in tips.cards(t, &self.key, &tip_labels, &tip_rows) {
            root = root.child(card);
        }
        let (tips_show, tips_hide) = (tips.clone(), tips.clone());
        root.on_hover_change_any(move |inside, tx| {
            tx.live_only();
            if inside {
                tips_show.show_at(0, size * 0.62, 4.0);
            } else {
                tips_hide.hide();
            }
        })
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
        let hover_values = self.values.clone();
        let fill = self.fill;
        let (width, height) = (self.width, self.height);
        let key = self.key.unwrap_or_else(|| "sparkline".to_owned());
        let line = el().key("line").absolute(0.0, 0.0).w_full().h_full().shape_with(move |[w, h], _| {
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
        });
        let indexed: Vec<(usize, f64)> =
            hover_values.iter().enumerate().filter(|(_, v)| v.is_finite()).map(|(i, v)| (i, *v)).collect();
        let (lo, hi) = indexed
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), (_, v)| (l.min(*v), h.max(*v)));
        let span = if hi > lo { hi - lo } else { 1.0 };
        let denom = hover_values.len().saturating_sub(1).max(1) as f32;
        let labels: Vec<String> = (0..hover_values.len()).map(|i| format!("Index {}", i + 1)).collect();
        let tips = ChartTips::new(hover_values.len(), 1);
        let tip_rows = vec![("Value".to_owned(), color, hover_values)];
        let marker_rect = Live::new([0.0, 0.0, 7.0, 7.0]);
        let marker_op = Live::new(0.0);
        let mut root = el()
            .key(key.clone())
            .size(width, height)
            .child(line)
            .child(
                el().key(format!("{key}-dot"))
                    .absolute(0.0, 0.0)
                    .live_rect(&marker_rect)
                    .live_opacity(&marker_op)
                    .radius(Radius::FULL)
                    .fill(color)
                    .border(1.5, t.colors.surface)
                    .a11y_hidden(),
            );
        for card in tips.cards(t, &key, &labels, &tip_rows) {
            root = root.child(card);
        }
        let (tips_move, tips_leave) = (tips.clone(), tips.clone());
        let (rect_move, rect_leave) = (marker_rect.clone(), marker_rect.clone());
        let (op_move, op_leave) = (marker_op.clone(), marker_op.clone());
        let probe = el()
            .key(format!("{key}-hover"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .on_pointer_move_any(move |p, tx| {
                tx.live_only();
                if indexed.is_empty() {
                    op_move.set(0.0);
                    tips_move.hide();
                    return;
                }
                let target = ((p.x / p.w.max(1.0)) * denom).round().clamp(0.0, denom) as usize;
                let chosen = indexed
                    .iter()
                    .min_by_key(|(i, _)| (*i as isize - target as isize).unsigned_abs())
                    .copied();
                if let Some((i, v)) = chosen {
                    let px = p.w.max(1.0) * i as f32 / denom;
                    let py = 2.0 + (1.0 - ((v - lo) / span) as f32) * (p.h.max(1.0) - 4.0);
                    rect_move.set([px - 3.5, py - 3.5, 7.0, 7.0]);
                    op_move.set(1.0);
                    tips_move.show(i, px, p.w);
                } else {
                    op_move.set(0.0);
                    tips_move.hide();
                }
            })
            .on_hover_change_any(move |inside, tx| {
                tx.live_only();
                if !inside {
                    rect_leave.set([0.0, 0.0, 7.0, 7.0]);
                    op_leave.set(0.0);
                    tips_leave.hide();
                }
            });
        root.child(probe)
    }
}

