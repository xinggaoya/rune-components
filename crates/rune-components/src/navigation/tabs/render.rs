//! Rendering for [`Tabs`]: variant visuals, placement geometry, close and add controls.

use rune::{
    BoolHandler, Color, DragHandler, El, FocusGroupAxis, Live, Phase, StateAccess, TextStyle, Tx,
    col, el, row, text,
};
use rune_headless::{Acts, Button as HeadlessButton};
use rune_tokens::{ControlSize, ElevationLevel, Radius, Theme};

use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::{fill_template, glyph, hover_motion, key_slug};

use super::{TabItem, TabJustify, TabPlacement, TabTrigger, TabVariant, Tabs};

struct Metrics {
    height: f32,
    pad_x: f32,
    icon: f32,
    font: TextStyle,
}

fn metrics(t: &Theme, size: ControlSize) -> Metrics {
    let (height, pad_x, icon) = match size {
        ControlSize::Mini => (28.0, 8.0, 12.0),
        ControlSize::Small => (32.0, 10.0, 13.0),
        ControlSize::Regular => (36.0, 12.0, 14.0),
        ControlSize::Large => (40.0, 14.0, 15.0),
        ControlSize::ExtraLarge => (44.0, 16.0, 16.0),
    };
    Metrics {
        height,
        pad_x,
        icon,
        font: t.control_font(size),
    }
}

fn is_vertical(placement: TabPlacement) -> bool {
    matches!(placement, TabPlacement::Left | TabPlacement::Right)
}

/// Border widths `[top, right, bottom, left]` for the indicator/divider on the placement edge.
fn edge_sides(placement: TabPlacement, width: f32) -> [f32; 4] {
    match placement {
        TabPlacement::Top => [0.0, 0.0, width, 0.0],
        TabPlacement::Bottom => [width, 0.0, 0.0, 0.0],
        TabPlacement::Left => [0.0, width, 0.0, 0.0],
        TabPlacement::Right => [0.0, 0.0, 0.0, width],
    }
}

/// Corner radii `[top_left, top_right, bottom_right, bottom_left]` rounding the outer side of a
/// card tab (opposite the edge that touches the content).
fn card_corners(placement: TabPlacement, r: f32) -> [f32; 4] {
    match placement {
        TabPlacement::Top => [r, r, 0.0, 0.0],
        TabPlacement::Bottom => [0.0, 0.0, r, r],
        TabPlacement::Left => [r, 0.0, 0.0, r],
        TabPlacement::Right => [0.0, r, r, 0.0],
    }
}

/// Border widths `[top, right, bottom, left]` of the selected card tab: its open edge (facing the
/// content) has no border so the card merges with the panel below it.
fn card_active_borders(placement: TabPlacement) -> [f32; 4] {
    match placement {
        TabPlacement::Top => [1.0, 1.0, 0.0, 1.0],
        TabPlacement::Bottom => [0.0, 1.0, 1.0, 1.0],
        TabPlacement::Left => [1.0, 0.0, 1.0, 1.0],
        TabPlacement::Right => [1.0, 1.0, 1.0, 0.0],
    }
}

/// The baseline segment drawn between and after card tabs.
fn card_gap(placement: TabPlacement, t: &Theme) -> El {
    let line = t.colors.border;
    match placement {
        TabPlacement::Top | TabPlacement::Bottom => el().w(4.0).h(1.0).fill(line),
        TabPlacement::Left => el().w(1.0).h(4.0).fill(line).self_end(),
        TabPlacement::Right => el().w(1.0).h(4.0).fill(line).self_start(),
    }
}

pub(super) fn build(tabs: Tabs, t: &Theme) -> El {
    let c = &t.colors;
    let variant = tabs.variant;
    let placement = if variant == TabVariant::Segment {
        TabPlacement::Top
    } else {
        tabs.placement
    };
    let vertical = is_vertical(placement);
    let m = metrics(t, tabs.size);
    let equal_width = tabs.stretch || variant == TabVariant::Segment;

    let mut strip = if vertical { col() } else { row() };
    strip = strip
        .key(format!("{}-tabs", tabs.key))
        .role("tablist")
        .focus_group()
        .focus_group_axis(if vertical {
            FocusGroupAxis::Vertical
        } else {
            FocusGroupAxis::Horizontal
        })
        .focus_group_wrap(true);
    strip = match variant {
        TabVariant::Segment => strip
            .w_full()
            .padding(3.0)
            .gap(2.0)
            .items_center()
            .radius(t.radius.md)
            .fill(c.surface_sunken)
            .border(1.0, c.border_subtle),
        TabVariant::Card => {
            let mut s = strip.w_full();
            if vertical {
                s = s.items_stretch();
            } else if placement == TabPlacement::Bottom {
                s = s.items_start();
            } else {
                s = s.items_end();
            }
            s
        }
        TabVariant::Line | TabVariant::Bar => {
            let mut s = strip.w_full().gap(2.0).items_center();
            if vertical {
                s = s.items_stretch();
            }
            if variant == TabVariant::Line {
                s = s.border_sides(edge_sides(placement, 1.0), c.border_subtle);
            }
            s
        }
    };
    if matches!(variant, TabVariant::Line | TabVariant::Bar)
        && let Some(justify) = tabs.justify
    {
        strip = match justify {
            TabJustify::Start => strip.justify_start(),
            TabJustify::Center => strip.justify_center(),
            TabJustify::End => strip.justify_end(),
            TabJustify::SpaceBetween => strip.justify_between(),
            TabJustify::SpaceAround => strip.justify_around(),
            TabJustify::SpaceEvenly => strip.justify_evenly(),
        };
    }

    let key = tabs.key.clone();
    let tab_count = tabs.tabs.len();
    for (tab_index, tab) in tabs.tabs.iter().enumerate() {
        let id = tab.id.as_str();
        let selected = tabs.selected.as_deref() == Some(id);
        let slug = key_slug(id);
        let disabled = tab.disabled;
        let closable = tabs.closable || tab.closable;

        let ink = if disabled {
            c.text_disabled
        } else if selected {
            if variant == TabVariant::Segment {
                c.text
            } else {
                c.text_accent
            }
        } else {
            c.text_muted
        };

        let mut content = row().h_full().gap(6.0).items_center();
        if let Some(icon) = tab.icon {
            let icon_color = if disabled {
                c.text_disabled
            } else if selected {
                c.text_accent
            } else {
                ink
            };
            content = content.child(glyph(icon, m.icon, icon_color));
        }
        content = content.child(text(tab.label.clone()).font(m.font).color(ink));
        if let Some(count) = &tab.count {
            let (chip_bg, chip_ink) = if disabled {
                (c.surface_disabled, c.text_disabled)
            } else if selected {
                (c.accent_soft, c.text_accent)
            } else if variant == TabVariant::Segment {
                (c.surface, c.text_muted)
            } else {
                (c.surface_sunken, c.text_muted)
            };
            content = content.child(
                el().h(16.0)
                    .px(5.0)
                    .center()
                    .radius(Radius::FULL)
                    .fill(chip_bg)
                    .child(
                        text(count.clone())
                            .font(t.typography.caption)
                            .color(chip_ink),
                    ),
            );
        }

        let mut acts = Acts::new();
        if let Some(select) = &tabs.on_select {
            select(id, &mut acts);
        }
        let hover_handler = if tabs.trigger == TabTrigger::Hover && !disabled && !selected {
            tabs.hover_select.as_ref().map(|factory| {
                let factory = factory.clone();
                let id = id.to_owned();
                BoolHandler::from_erased(
                    move |state: StateAccess<'_>, hovered: bool, tx: &mut Tx| {
                        if hovered {
                            factory(&id).call(state, tx);
                        }
                    },
                )
            })
        } else {
            None
        };

        if variant == TabVariant::Card && tab_index > 0 {
            strip = strip.child(card_gap(placement, t));
        }

        let item = match variant {
            TabVariant::Card => {
                let r = t.radius.md;
                let mut item = row()
                    .key(format!("{key}-item-{slug}"))
                    .h(m.height)
                    .items_center()
                    .corners(card_corners(placement, r))
                    .border_sides(
                        if selected {
                            card_active_borders(placement)
                        } else {
                            [1.0; 4]
                        },
                        c.border,
                    )
                    .pl(m.pad_x + 4.0)
                    .pr(if closable { 6.0 } else { m.pad_x + 4.0 });
                if selected {
                    item = item.fill(c.surface);
                } else {
                    item = item.fill(c.surface_sunken);
                    if !disabled {
                        item = item.hover_fill(c.surface_hover);
                    }
                }
                if !vertical && equal_width {
                    item = item.grow(1.0);
                }
                let visual = content.grow(1.0);
                let button = tab_button(
                    visual,
                    &tabs,
                    tab,
                    &slug,
                    selected,
                    disabled,
                    acts,
                    hover_handler,
                    t,
                );
                item = item.child(button);
                if closable {
                    item = item.child(
                        close_button(&tabs, tab, disabled, &slug, &m, t)
                            .key(format!("{key}-close-{slug}")),
                    );
                }
                hover_motion(item)
            }
            TabVariant::Segment => {
                let active_fill = if t.dark {
                    c.surface_active
                } else {
                    c.surface_raised
                };
                let mut v = row()
                    .h(m.height - 6.0)
                    .px(if equal_width { 8.0 } else { 10.0 })
                    .gap(6.0)
                    .items_center()
                    .justify_center()
                    .radius((t.radius.md - 2.0).max(2.0))
                    .fill(if selected {
                        active_fill
                    } else {
                        Color::TRANSPARENT
                    });
                if selected {
                    v = t.elevate(v.border(1.0, c.border_subtle), ElevationLevel::Raised);
                } else if !disabled {
                    v = v.hover_fill(c.surface_hover).press_fill(c.surface_active);
                }
                if equal_width {
                    v = v.grow(1.0);
                }
                let visual = hover_motion(v.child(content));
                let button = tab_button(
                    visual,
                    &tabs,
                    tab,
                    &slug,
                    selected,
                    disabled,
                    acts,
                    hover_handler,
                    t,
                );
                let mut item = row()
                    .key(format!("{key}-item-{slug}"))
                    .items_center()
                    .grow(1.0);
                item = item.child(button);
                if closable {
                    item = item.child(
                        close_button(&tabs, tab, disabled, &slug, &m, t)
                            .key(format!("{key}-close-{slug}")),
                    );
                }
                drag_item(
                    item, &tabs, id, tab_index, tab_count, disabled, vertical, 2.0,
                )
            }
            TabVariant::Line | TabVariant::Bar => {
                let indicator = if variant == TabVariant::Bar { 3.0 } else { 2.0 };
                let mut v = if vertical {
                    row()
                        .h(m.height)
                        .px(m.pad_x)
                        .gap(6.0)
                        .items_center()
                        .justify_start()
                } else {
                    row()
                        .h(m.height)
                        .px(m.pad_x)
                        .gap(6.0)
                        .items_center()
                        .justify_center()
                };
                v = v.radius(t.radius.sm).fill(Color::TRANSPARENT).border_sides(
                    edge_sides(placement, indicator),
                    if selected {
                        c.accent
                    } else {
                        Color::TRANSPARENT
                    },
                );
                if !disabled {
                    v = v.hover_fill(c.surface_hover).press_fill(c.surface_active);
                }
                if equal_width || vertical {
                    v = v.grow(1.0);
                }
                let visual = hover_motion(v.child(content));
                let button = tab_button(
                    visual,
                    &tabs,
                    tab,
                    &slug,
                    selected,
                    disabled,
                    acts,
                    hover_handler,
                    t,
                );
                let mut item = row().key(format!("{key}-item-{slug}")).items_center();
                if !vertical && equal_width {
                    item = item.grow(1.0);
                }
                if vertical {
                    item = item.w_full();
                }
                item = item.child(button);
                if closable {
                    item = item.child(
                        close_button(&tabs, tab, disabled, &slug, &m, t)
                            .key(format!("{key}-close-{slug}")),
                    );
                }
                drag_item(
                    item, &tabs, id, tab_index, tab_count, disabled, vertical, 2.0,
                )
            }
        };
        strip = strip.child(item);
    }

    if tabs.addable {
        if variant == TabVariant::Card && tab_count > 0 {
            strip = strip.child(card_gap(placement, t));
        }
        let mut acts = Acts::new();
        if let Some(add) = &tabs.on_add {
            add(&mut acts);
        }
        let add_key = format!("{key}-add");
        let add = match variant {
            TabVariant::Card => {
                let add_visual = row()
                    .key(&add_key)
                    .h(m.height)
                    .px(m.pad_x + 4.0)
                    .items_center()
                    .justify_center()
                    .corners(card_corners(placement, t.radius.md))
                    .border_sides([1.0; 4], c.border)
                    .fill(c.surface)
                    .hover_fill(c.surface_hover)
                    .press_fill(c.surface_active)
                    .child(glyph(&rune_icons::PLUS, m.icon, c.text_muted));
                add_button(add_visual, acts, t)
            }
            _ => {
                let side = (m.height - 8.0).max(22.0);
                let add_visual = row()
                    .key(&add_key)
                    .size(side, side)
                    .center()
                    .radius(t.radius.sm)
                    .fill(Color::TRANSPARENT)
                    .hover_fill(c.surface_hover)
                    .press_fill(c.surface_active)
                    .child(glyph(&rune_icons::PLUS, m.icon, c.text_muted));
                add_button(add_visual, acts, t)
            }
        };
        strip = strip.child(add);
    }
    if variant == TabVariant::Card && !vertical {
        strip = strip.child(el().grow(1.0).min_w(0.0).h(1.0).fill(c.border));
    }

    let scrollable = tabs.scrollable;
    let key = tabs.key;
    if scrollable && tab_count > 0 {
        let scroll_key = format!("{key}-scroller");
        if vertical {
            let viewport = col()
                .key(&scroll_key)
                .scroll(rune::ScrollSpec {
                    stick_bottom: false,
                })
                .scroll_edge_fade(20.0)
                .child(strip);
            with_scroll_bar(viewport, &scroll_key, ScrollAxis::Vertical, t)
        } else {
            let viewport = row()
                .key(&scroll_key)
                .scroll_x()
                .scroll_x_wheel(true)
                .scroll_edge_fade(20.0)
                .child(strip);
            with_scroll_bar(viewport, &scroll_key, ScrollAxis::Horizontal, t).w_full()
        }
    } else {
        strip
    }
}

#[allow(clippy::too_many_arguments)]
fn tab_button(
    visual: El,
    tabs: &Tabs,
    tab: &TabItem,
    slug: &str,
    selected: bool,
    disabled: bool,
    acts: Acts,
    hover: Option<BoolHandler>,
    t: &Theme,
) -> El {
    let mut button = HeadlessButton::new(visual)
        .label(tab.label.clone())
        .disabled(disabled)
        .with_acts(acts)
        .build()
        .role("tab")
        .a11y_selected(selected)
        .focus_selected(selected)
        .controls(format!("{}-panel-{}", tabs.key, slug))
        .key(format!("{}-tab-{}", tabs.key, slug));
    button = t.focus(button);
    if let Some(handler) = hover {
        button = button.on_hover_change_handler(handler);
    }
    button
}

fn add_button(visual: El, acts: Acts, t: &Theme) -> El {
    let button = HeadlessButton::new(visual)
        .label(t.labels.add.clone())
        .with_acts(acts)
        .build()
        .focus_group_item(false);
    t.focus(button)
}

fn close_button(
    tabs: &Tabs,
    tab: &TabItem,
    disabled: bool,
    slug: &str,
    m: &Metrics,
    t: &Theme,
) -> El {
    let c = &t.colors;
    let box_size = (m.height * 0.55).clamp(18.0, 24.0);
    let x = row()
        .key(format!("{}-close-{}", tabs.key, slug))
        .size(box_size, box_size)
        .center()
        .radius(t.radius.xs)
        .fill(Color::TRANSPARENT)
        .hover_fill(c.surface_hover)
        .press_fill(c.surface_active)
        .child(glyph(
            &rune_icons::X,
            (box_size * 0.55).clamp(10.0, 13.0),
            c.text_muted,
        ));
    let mut acts = Acts::new();
    if let Some(close) = &tabs.on_close {
        close(&tab.id, &mut acts);
    }
    let button = HeadlessButton::new(x)
        .label(fill_template(
            &t.labels.close_tab,
            &[("{label}", &tab.label)],
        ))
        .disabled(disabled)
        .with_acts(acts)
        .build()
        .focus_group_item(false);
    t.focus(button)
}

#[allow(clippy::too_many_arguments)]
fn drag_item(
    item: El,
    tabs: &Tabs,
    id: &str,
    tab_index: usize,
    tab_count: usize,
    disabled: bool,
    vertical: bool,
    gap: f32,
) -> El {
    if !tabs.reorderable || disabled || tab_count <= 1 {
        return item;
    }
    // The dragged tab follows the pointer on a live offset; releasing sorts it into the slot the
    // pointer travelled to (pitch estimated from the tab's own size).
    let offset = Live::<[f32; 2]>::new([0.0, 0.0]);
    let live = offset.clone();
    let reorder = tabs.on_reorder.clone();
    let drag_id = id.to_owned();
    let drag = DragHandler::from_erased(
        move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| match d.phase {
            Phase::Down => {}
            Phase::Move => {
                let (major, minor) = if vertical { (d.dy, d.dx) } else { (d.dx, d.dy) };
                if major.abs() < 6.0 && minor.abs() < 6.0 {
                    return;
                }
                live.set(if vertical { [0.0, major] } else { [major, 0.0] });
                tx.live_only();
            }
            Phase::Up => {
                let delta_px = if vertical { d.dy } else { d.dx };
                if delta_px.abs() < 6.0 {
                    return;
                }
                live.snap([0.0, 0.0]);
                let pitch = ((if vertical { d.h } else { d.w }) + gap).max(1.0);
                let delta = (delta_px / pitch).round() as i32;
                let target = (tab_index as i32 + delta).clamp(0, tab_count as i32 - 1) as usize;
                if target != tab_index {
                    if let Some(factory) = &reorder {
                        factory(&drag_id, target).call(state, tx);
                    }
                } else {
                    tx.live_only();
                }
            }
        },
    );
    item.live_offset(&offset)
        .on_drag_handler(drag)
        .claims_drag_axis(!vertical)
        .touch_drag_axis(!vertical)
}
