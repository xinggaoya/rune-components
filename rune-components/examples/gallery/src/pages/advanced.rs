//! Advanced page: vector charts and the heavy editor components.

use rune::{El, col, el, row, text};
use rune_components::{
    AnsiLog, BarChart, CalendarEvent, CodeEditor, DiffView, EventCalendar, Gantt, GanttTask, Gauge, GraphEdge, Heatmap,
    Kanban, LineChart, MediaViewer, NodeGraph, PieChart, RadarChart, RichTextEditor, ScatterChart, Series, Slice,
    Sparkline, Theme, TimelineClip, TimelineEditor,
};
use rune_tokens::{Tone};

use crate::state::State;
use crate::ui::{columns, page, panel, sample};

fn even_date(day: u32) -> rune_components::Date {
    rune_components::Date::new(2026, 12, day).unwrap_or(rune_components::Date { year: 2026, month: 12, day: 1 })
}

pub fn view(s: &State, t: &Theme) -> El {
    let x = &s.extra;
    let labels = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let line = LineChart::new("traffic", labels, [Series::new("Visits", [120.0, 180.0, 150.0, 220.0, 260.0, 210.0, 290.0]), Series::new("Signups", [18.0, 28.0, 22.0, 36.0, 44.0, 38.0, 52.0])]).area(true).height(190.0).build(t);
    let bars = BarChart::new("revenue", ["Q1", "Q2", "Q3", "Q4"], [Series::new("New", [42.0, 58.0, 64.0, 81.0]), Series::new("Renewals", [30.0, 36.0, 41.0, 48.0])]).height(190.0).build(t);
    let pie = PieChart::new("share", [Slice::new("Desktop", 52.0), Slice::new("Mobile", 31.0), Slice::new("Tablet", 11.0), Slice::new("Other", 6.0)]).donut(true).size(150.0).build(t);
    let scatter = ScatterChart::new("latency", [(12.0, 40.0), (18.0, 52.0), (24.0, 48.0), (31.0, 66.0), (38.0, 61.0), (45.0, 79.0), (52.0, 74.0), (60.0, 88.0)]).height(180.0).x_label("Requests (k)").y_label("p95 (ms)").build(t);
    let radar = RadarChart::new("quality", ["Perf", "A11y", "API", "Docs", "Motion"], [Series::new("Now", [0.8, 0.7, 0.85, 0.9, 0.75]), Series::new("Target", [0.95, 0.9, 0.9, 0.95, 0.9])]).size(190.0).build(t);
    let heat = Heatmap::new("heat", ["Mon", "Tue", "Wed", "Thu", "Fri"], ["00", "06", "12", "18"], vec![
        vec![2.0, 8.0, 42.0, 18.0],
        vec![3.0, 12.0, 50.0, 22.0],
        vec![1.0, 9.0, 46.0, 26.0],
        vec![4.0, 14.0, 55.0, 30.0],
        vec![2.0, 10.0, 38.0, 20.0],
    ]).build(t);
    let gauge = Gauge::new("storage", 0.72).label("Storage used").value_text("72%").tone(Tone::Warning).build(t);
    let spark = Sparkline::new([12.0, 18.0, 14.0, 22.0, 26.0, 21.0, 30.0, 34.0, 29.0, 38.0]).size(140.0, 36.0).color(t.colors.success.solid).build(t);

    let events = [
        CalendarEvent::new("standup", even_date(28), "Standup").time("09:30").tone(Tone::Accent),
        CalendarEvent::new("review", even_date(28), "Design review").time("14:00").tone(Tone::Info),
        CalendarEvent::new("release", even_date(30), "v0.2 release").tone(Tone::Success),
        CalendarEvent::new("plan", even_date(21), "Planning").tone(Tone::Warning),
        CalendarEvent::new("retro", even_date(18), "Retrospective"),
        CalendarEvent::new("sync", even_date(18), "Sync").time("11:00").tone(Tone::Info),
        CalendarEvent::new("demo", even_date(18), "Demo").time("16:00").tone(Tone::Accent),
    ];
    let gantt = Gantt::new("roadmap", [
        GanttTask::new("design", "Design tokens", 0, 4).progress(1.0).tone(Tone::Success),
        GanttTask::new("core", "Core components", 2, 9).progress(0.7),
        GanttTask::new("charts", "Charts & DataGrid", 6, 13).progress(0.35).tone(Tone::Info),
        GanttTask::new("docs", "Docs & website", 9, 16).tone(Tone::Warning),
    ]).today(Some(10)).build(t);

    let edges = [GraphEdge::new("in", "auth"), GraphEdge::new("auth", "cache"), GraphEdge::new("auth", "db"), GraphEdge::new("cache", "db")];
    let graph = NodeGraph::new("pipeline", &x.graph_nodes, &edges).selected(x.graph_selected.as_deref()).height(180.0).build(t);

    let clips = [
        TimelineClip::new("intro", 0, 0.0, 4.0, "Intro").tone(Tone::Accent),
        TimelineClip::new("demo", 0, 5.0, 9.0, "Demo").tone(Tone::Info),
        TimelineClip::new("outro", 0, 15.5, 4.0, "Outro").tone(Tone::Success),
        TimelineClip::new("music", 1, 0.0, 19.5, "Background music").tone(Tone::Warning),
    ];
    let timeline = TimelineEditor::new("timeline", &clips, 20.0).tracks(["Video", "Audio"]).playhead(x.timeline_playhead).zoom(26.0).on_seek(|s: &mut State, secs, _| s.extra.timeline_playhead = secs).build(t);

    let diff = "diff --git a/src/lib.rs b/src/lib.rs\n@@ -1,4 +1,4 @@\n fn main() {\n-    println!(\"hello\");\n+    println!(\"hello, rune\");\n }\n";
    let ansi = "\u{1b}[32m✔\u{1b}[0m 12 tests passed\n\u{1b}[33m⚠\u{1b}[0m 1 warning in table.rs\n\u{1b}[31m✖\u{1b}[0m build failed: \u{1b}[1;31mexit code 1\u{1b}[0m\n\u{1b}[36m→\u{1b}[0m run `cargo check` for details";

    page(
        t,
        "Advanced",
        "Vector charts, code & rich text editors, kanban, event calendar, gantt, node graph, timeline, media viewer, diff and ANSI log.",
        vec![
            columns(
                panel(t, "Line chart (area)", vec![line]),
                panel(t, "Bar chart", vec![bars]),
            ),
            columns(
                panel(t, "Donut chart", vec![pie]),
                panel(t, "Scatter chart", vec![scatter]),
            ),
            columns(
                panel(t, "Radar chart", vec![radar]),
                panel(t, "Heatmap", vec![heat]),
            ),
            columns(
                panel(t, "Gauge & sparkline", vec![row().gap(20.0).items_center().children([gauge, col().gap(6.0).children([spark, text("Weekly active users").font(t.typography.caption).color(t.colors.text_muted)])])]),
                panel(t, "Node graph", vec![graph]),
            ),
            columns(
                panel(t, "Kanban", vec![Kanban::new("board", &x.kanban).on_move(|s: &mut State, card, to_col, to_index, _| {
                    let mut moved = None;
                    for column in &mut s.extra.kanban {
                        if let Some(pos) = column.cards_pos(card) {
                            moved = Some(column.cards_remove(pos));
                            break;
                        }
                    }
                    if let (Some(card), Some(target)) = (moved, s.extra.kanban.iter_mut().find(|c| c.id() == to_col)) {
                        match to_index {
                            Some(index) => target.cards_insert(index.min(target.card_count()), card),
                            None => target.cards_push(card),
                        }
                    }
                }).build(t)]),
                panel(t, "Event calendar", vec![EventCalendar::new("schedule", &x.event_cal, even_date(28), &events).max_per_day(2).build(t)]),
            ),
            panel(t, "Gantt", vec![gantt]),
            columns(
                panel(t, "Code editor", vec![CodeEditor::new("code", &x.code, "rust").height(180.0).on_edit(|s: &mut State| &mut s.extra.code).build(t)]),
                panel(t, "Rich text editor", vec![RichTextEditor::new("rich", &x.rich).min_height(120.0).on_edit(|s: &mut State| &mut s.extra.rich).build(t)]),
            ),
            panel(t, "Timeline editor", vec![timeline]),
            columns(
                panel(t, "Media viewer", vec![MediaViewer::new("preview", col().size(220.0, 140.0).center().gap(4.0).radius(t.radius.md).fill(t.colors.accent_soft).child(text("Zoomable media").font(t.typography.subheading).color(t.colors.text_accent)).child(text("Drag to pan · use controls to zoom").font(t.typography.caption).color(t.colors.text_muted))).zoom(x.zoom).pan(x.pan[0], x.pan[1]).height(180.0).on_zoom(|s: &mut State, zoom, _| s.extra.zoom = zoom).on_pan(|s: &mut State, x, y, _| s.extra.pan = [x, y]).on_reset(|s: &mut State, _| { s.extra.zoom = 1.0; s.extra.pan = [0.0, 0.0]; }).build(t)]),
                panel(t, "Diff view", vec![DiffView::new(diff).build(t)]),
            ),
            panel(t, "ANSI log", vec![AnsiLog::new(ansi).max_height(120.0).build(t)]),
            sample(t, "", el().size(0.0, 0.0)),
        ],
    )
}
