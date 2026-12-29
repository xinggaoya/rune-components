
use super::*;

/// Pins a cell to the inline edge and fills its background so scrolled cells stay covered.
pub(super) fn pin_cell(el: El, pin: Option<&(ColumnPin, f32)>, background: Color) -> El {
    match pin {
        Some((ColumnPin::Left, offset)) => el.sticky_left(*offset).fill(background),
        Some((ColumnPin::Right, offset)) => el.sticky_right(*offset).fill(background),
        None => el,
    }
}

/// Drag handle on the right edge of a column header: a hairline fades in on hover, dragging
/// moves a live accent guide and commits the new width on release, double-clicking resets it.
pub(super) fn resize_handle(key: &str, column: &str, start_width: f32, factory: &ResizeFn, t: &Theme) -> El {
    let c = &t.colors;
    let slug = key_slug(column);
    let hovered = Rc::new(Cell::new(false));
    let dragging = Rc::new(Cell::new(false));
    let line_op: Live<f32> = Live::new(0.0);
    let guide: Live<[f32; 4]> = Live::new([4.0, 0.0, 2.0, HEADER_H]);
    let guide_op: Live<f32> = Live::new(0.0);

    let hover_line = line_op.clone();
    let hover_drag = dragging.clone();
    let hover_flag = hovered.clone();
    let on_hover = move |inside: bool, tx: &mut Tx| {
        tx.live_only();
        hover_flag.set(inside);
        hover_line.set(if hover_drag.get() { 1.0 } else if inside { 0.55 } else { 0.0 });
    };

    let drag_hovered = hovered.clone();
    let drag_line = line_op.clone();
    let drag_dragging = dragging.clone();
    let drag_guide = guide.clone();
    let drag_guide_op = guide_op.clone();
    let factory = factory.clone();
    let col_key = column.to_owned();
    let handler = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut Drag, tx: &mut Tx| {
        match d.phase {
            Phase::Down => {
                if d.clicks >= 2 {
                    d.data_rect[0] = -1.0;
                    factory(&col_key, None).call(state, tx);
                    return;
                }
                d.data_rect[0] = start_width;
                drag_dragging.set(true);
                drag_line.set(1.0);
                drag_guide.set([4.0, 0.0, 2.0, HEADER_H]);
                drag_guide_op.set(1.0);
                tx.live_only();
            }
            Phase::Move => {
                if d.data_rect[0] < 0.0 {
                    return;
                }
                let w = (start_width + d.dx).clamp(RESIZE_MIN, RESIZE_MAX);
                drag_guide.set([w - start_width + 4.0, 0.0, 2.0, HEADER_H]);
                tx.live_only();
            }
            Phase::Up => {
                let reset = d.data_rect[0] < 0.0;
                d.data_rect[0] = 0.0;
                drag_dragging.set(false);
                drag_line.set(if drag_hovered.get() { 0.55 } else { 0.0 });
                drag_guide_op.set(0.0);
                if !reset && d.dx.abs() >= 1.0 {
                    let w = (start_width + d.dx).clamp(RESIZE_MIN, RESIZE_MAX);
                    factory(&col_key, Some(w)).call(state, tx);
                } else {
                    tx.live_only();
                }
            }
        }
    });

    el().key(format!("{key}-resize-{slug}"))
        .pin(None, Some(0.0), Some(-5.0), Some(0.0))
        .w(10.0)
        .claims_drag_axis(true)
        .on_hover_change_any(on_hover)
        .on_drag_handler(handler)
        .child(
            el().key(format!("{key}-resize-line-{slug}"))
                .pin(Some(4.5), Some(10.0), None, Some(10.0))
                .w(1.0)
                .fill(c.border_strong)
                .live_opacity(&line_op)
                .a11y_hidden(),
        )
        .child(
            el().key(format!("{key}-resize-guide-{slug}"))
                .absolute(0.0, 0.0)
                .live_rect(&guide)
                .live_opacity(&guide_op)
                .fill(c.accent)
                .a11y_hidden(),
        )
}

pub(super) fn aggregate_value(aggregate: TableAggregate, values: &[&str]) -> Option<String> {
    match aggregate {
        TableAggregate::None => None,
        TableAggregate::Count => Some(values.iter().filter(|v| !v.trim().is_empty()).count().to_string()),
        _ => {
            let nums: Vec<f64> = values.iter().filter_map(|v| v.trim().parse::<f64>().ok()).collect();
            if nums.is_empty() {
                return Some("–".to_owned());
            }
            let value = match aggregate {
                TableAggregate::Sum => nums.iter().sum(),
                TableAggregate::Avg => nums.iter().sum::<f64>() / nums.len() as f64,
                TableAggregate::Min => nums.iter().cloned().fold(f64::INFINITY, f64::min),
                TableAggregate::Max => nums.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                _ => 0.0,
            };
            let text = if (value - value.round()).abs() < 1e-9 { format!("{}", value.round() as i64) } else { format!("{value:.2}") };
            Some(format!("{} {text}", aggregate.prefix()))
        }
    }
}

pub(super) fn align_cell(el: El, align: TableAlign) -> El {
    match align {
        TableAlign::Start => el,
        TableAlign::Center => el.justify_center(),
        TableAlign::End => el.justify_end(),
    }
}
