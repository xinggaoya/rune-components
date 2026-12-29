
use super::*;

/// One task bar of a [`Gantt`] chart (day offsets from the timeline start).
#[derive(Clone, Debug)]
pub struct GanttTask {
    pub(super) id: String,
    pub(super) label: String,
    pub(super) start: i32,
    pub(super) end: i32,
    pub(super) progress: f32,
    pub(super) tone: Tone,
}

impl GanttTask {
    /// `start` and `end` are inclusive day offsets from the timeline's first day.
    pub fn new(id: impl Into<String>, label: impl Into<String>, start: i32, end: i32) -> Self {
        Self { id: id.into(), label: label.into(), start, end: end.max(start), progress: 0.0, tone: Tone::Accent }
    }

    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress.clamp(0.0, 1.0);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// Timeline bar chart: task rows on the left, day columns with progress bars on the right.
pub struct Gantt {
    pub(super) key: String,
    pub(super) tasks: Vec<GanttTask>,
    pub(super) day_width: f32,
    pub(super) label_width: f32,
    pub(super) row_height: f32,
    pub(super) today: Option<i32>,
    pub(super) dependencies: Vec<(String, String)>,
}

impl Gantt {
    pub fn new(key: impl Into<String>, tasks: impl IntoIterator<Item = GanttTask>) -> Self {
        Self { key: key.into(), tasks: tasks.into_iter().collect(), day_width: 26.0, label_width: 160.0, row_height: 36.0, today: None, dependencies: Vec::new() }
    }

    pub fn day_width(mut self, width: f32) -> Self {
        self.day_width = width.clamp(12.0, 64.0);
        self
    }

    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = width.clamp(80.0, 320.0);
        self
    }

    /// Highlights today's column at this day offset with a vertical marker line.
    pub fn today(mut self, day_offset: Option<i32>) -> Self {
        self.today = day_offset;
        self
    }

    /// Draws dependency connectors between task ids `(from, to)`.
    pub fn dependencies(mut self, pairs: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>) -> Self {
        self.dependencies = pairs.into_iter().map(|(a, b)| (a.into(), b.into())).collect();
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let max_end = self.tasks.iter().map(|task| task.end).max().unwrap_or(0).max(0);
        let days = max_end + 2;
        let timeline_width = days as f32 * self.day_width;
        let total_width = self.label_width + timeline_width + 16.0;

        let task_info: Vec<(String, i32, i32)> = self.tasks.iter().map(|task| (task.id.clone(), task.start.max(0), task.end)).collect();
        let dep_overlay = if self.dependencies.is_empty() {
            None
        } else {
            let deps = self.dependencies.clone();
            let row_h = self.row_height;
            let day_w = self.day_width;
            let info_for_shape = task_info.clone();
            let line_color = c.text_subtle;
            Some(
                el()
                    .key("gantt-dependencies")
                    .absolute(self.label_width, 28.0)
                    .w(timeline_width)
                    .h(row_h * task_info.len() as f32)
                    .a11y_hidden()
                    .shape_with(move |_wh, _| {
                        let mut shape = Shape::new();
                        for (from, to) in &deps {
                            let (Some(fi), Some(ti)) = (
                                info_for_shape.iter().position(|(id, _, _)| id == from),
                                info_for_shape.iter().position(|(id, _, _)| id == to),
                            ) else {
                                continue;
                            };
                            let (_, _, fend) = info_for_shape[fi];
                            let (_, tstart, _) = info_for_shape[ti];
                            let x1 = (fend + 1).max(0) as f32 * day_w;
                            let y1 = fi as f32 * row_h + row_h * 0.5;
                            let x2 = tstart.max(0) as f32 * day_w;
                            let y2 = ti as f32 * row_h + row_h * 0.5;
                            let mid = if x2 >= x1 + 10.0 { x1 + 8.0 } else { x1 + 10.0 };
                            let cap = rune::LineCap::Butt;
                            shape = shape
                                .line([x1, y1], [mid, y1], 1.2, cap, line_color)
                                .line([mid, y1], [mid, y2], 1.2, cap, line_color)
                                .line([mid, y2], [x2.max(mid), y2], 1.2, cap, line_color);
                            if x2 < mid {
                                shape = shape.line([mid, y2], [x2, y2], 1.2, cap, line_color);
                            }
                        }
                        shape
                    }),
            )
        };
        // Header: day ticks.
        let mut header = row().key("header").h(28.0).items_center().w(self.label_width + timeline_width);
        header = header.child(el().w(self.label_width).px(10.0).child(text(t.labels.task.clone()).font(t.typography.caption).color(c.text_subtle)));
        let mut ticks = row().gap(0.0);
        for day in 0..days {
            ticks = ticks.child(
                el()
                    .w(self.day_width)
                    .justify_center()
                    .child(text(format!("{}", day + 1)).font(t.typography.caption).color(c.text_subtle)),
            );
        }
        header = header.child(ticks);

        let mut rows = col().key("rows").w_full().gap(0.0);
        let bar_h = (self.row_height * 0.5).clamp(12.0, 24.0);
        let today = self.today;
        let day_w = self.day_width;
        for (index, task) in self.tasks.iter().enumerate() {
            let color = tone_color(t, task.tone);
            let track = c.surface_sunken;
            let today_color = c.danger.solid;
            let grid = c.border_subtle;
            let start = task.start.max(0);
            let clipped_end = task.end;
            let visible = clipped_end >= start;
            let span = (clipped_end - start + 1).max(0);
            let progress = task.progress;
            let timeline = el()
                .key(format!("bar-{}", key_slug(&task.id)))
                .w(timeline_width)
                .h(self.row_height)
                .shape_with(move |[w, h], _| {
                    let mut shape = Shape::new();
                    for d in 0..=days {
                        shape = shape.rect([d as f32 * day_w, 0.0, 1.0, h], grid);
                    }
                    if visible {
                        let x = start as f32 * day_w + 3.0;
                        let bw = span as f32 * day_w - 6.0;
                        let y = (h - bar_h) * 0.5;
                        shape = shape.rounded_rect([x, y, bw, bar_h], bar_h * 0.5, track);
                        if progress > 0.0 {
                            shape = shape.rounded_rect([x, y, (bw * progress).max(bar_h), bar_h], bar_h * 0.5, color);
                        } else {
                            shape = shape.rounded_rect([x, y, bw, bar_h], bar_h * 0.5, color.alpha(0.22));
                        }
                    }
                    if let Some(today) = today {
                        let tx = today as f32 * day_w + day_w * 0.5;
                        shape = shape.rect([tx - 1.0, 0.0, 2.0, h], today_color.alpha(0.7));
                    }
                    let _ = w;
                    shape
                });
            let row_el = row()
                .key(format!("{}-row-{}", self.key, key_slug(&task.id)))
                .w(self.label_width + timeline_width)
                .h(self.row_height)
                .items_center()
                .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
                .child(
                    el()
                        .w(self.label_width)
                        .px(10.0)
                        .child(text(task.label.clone()).font(t.typography.small).color(c.text).truncate()),
                )
                .child(timeline)
                .label(fill_template(&t.labels.gantt_task_summary, &[("{label}", &task.label), ("{start}", &(task.start + 1).to_string()), ("{end}", &(task.end + 1).to_string()), ("{percent}", &(task.progress * 100.0).round().to_string())]));
            let _ = index;
            rows = rows.child(row_el);
        }
        let mut content = col().key("content").gap(0.0).w(total_width).child(header).child(rows);
        if let Some(overlay) = dep_overlay {
            content = content.child(overlay);
        }
        let scroll_key = format!("{}-scroll", self.key);
        let viewport = row().key(&scroll_key).scroll_x().child(content);
        with_scroll_bar(viewport, &scroll_key, ScrollAxis::Horizontal, t)
            .key(self.key.clone())
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg)
    }
}

// ============================================================================================
// NodeGraph
// ============================================================================================
