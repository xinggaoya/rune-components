//! Primitives page: layout helpers, presence, scroll area and accessibility helpers.

use rune::{El, col, el, row, text};
use rune_components::{
    Button, ButtonVariant, Center, Cluster, Flex, FlexJustify, ItemsAlign, Presence, ScrollArea, Space, Stack, Theme,
    visually_hidden,
};
use rune_tokens::ControlSize;

use crate::state::State;
use crate::ui::{page, panel};

pub fn view(s: &State, t: &Theme) -> El {
    page(
        t,
        "Primitives",
        "Layout helpers and behaviour primitives shared by every component.",
        vec![
            rune::row()
                .w_full()
                .gap(16.0)
                .items_start()
                .child(stack(t).grow(1.0))
                .child(cluster(t).grow(1.0)),
            rune::row()
                .w_full()
                .gap(16.0)
                .items_start()
                .child(center(t).grow(1.0))
                .child(presence(s, t).grow(1.0)),
            panel(t, "Space", vec![space_demo(t)]),
            panel(t, "Flex", vec![flex_demo(t)]),
            panel(t, "ScrollArea", vec![scroll_area(t)]),
            panel(t, "VisuallyHidden", vec![visually_hidden_demo(t)]),
        ],
    )
}

fn space_demo(t: &Theme) -> El {
    row()
        .w_full()
        .gap(24.0)
        .flex_wrap()
        .items_start()
        .child(
            Space::horizontal(8.0)
                .children([boxed(t, "Alpha", t.colors.accent_soft), boxed(t, "Beta", t.colors.surface_sunken), boxed(t, "Gamma", t.colors.surface_sunken)])
                .build(),
        )
        .child(
            Space::vertical(6.0)
                .align(ItemsAlign::Start)
                .children([
                    text("First row").font(t.typography.small).color(t.colors.text),
                    text("Second row").font(t.typography.small).color(t.colors.text_muted),
                    text("Third row").font(t.typography.small).color(t.colors.text_muted),
                ])
                .build(),
        )
}

fn flex_demo(t: &Theme) -> El {
    Flex::new()
        .gap(12.0)
        .wrap(true)
        .justify(FlexJustify::Between)
        .align(ItemsAlign::Center)
        .children([
            boxed(t, "Flex A", t.colors.accent_soft),
            boxed(t, "Flex B", t.colors.surface_sunken),
            boxed(t, "Flex C", t.colors.surface_sunken),
        ])
        .build()
        .w_full()
}

fn boxed(t: &Theme, label: &str, tint: rune::Color) -> El {
    el()
        .w_full()
        .padding(10.0)
        .radius(t.radius.md)
        .fill(tint)
        .child(text(label.to_owned()).font(t.typography.small_strong).color(t.colors.text_accent))
}

fn stack(t: &Theme) -> El {
    let body = Stack::new()
        .gap(8.0)
        .children([
            boxed(t, "Item one", t.colors.accent_soft),
            boxed(t, "Item two", t.colors.accent_soft),
            boxed(t, "Item three", t.colors.accent_soft),
        ])
        .build()
        .key("stack-demo");
    panel(t, "Stack", vec![body])
}

fn cluster(t: &Theme) -> El {
    let chips = (1..=9).map(|i| {
        el()
            .padding(8.0)
            .radius(t.radius.sm)
            .fill(t.colors.surface_sunken)
            .border(1.0, t.colors.border_subtle)
            .child(text(format!("Chip {i}")).font(t.typography.small).color(t.colors.text))
    });
    let body = Cluster::new().gap(8.0).children(chips).build().key("cluster-demo");
    panel(t, "Cluster", vec![body])
}

fn center(t: &Theme) -> El {
    let inner = el()
        .padding(14.0)
        .radius(t.radius.lg)
        .fill(t.colors.accent_soft)
        .child(text("Centered child").font(t.typography.ui_strong).color(t.colors.text_accent));
    let body = el()
        .w_full()
        .radius(t.radius.lg)
        .border(1.0, t.colors.border_subtle)
        .fill(t.colors.surface_sunken)
        .child(Center::new().min_height(120.0).child(inner).build());
    panel(t, "Center", vec![body])
}

fn presence(s: &State, t: &Theme) -> El {
    let toggle = Button::new(if s.presence_on { "Hide notice" } else { "Show notice" })
        .variant(ButtonVariant::Secondary)
        .size(ControlSize::Small)
        .on_press(|s: &mut State| s.presence_on = !s.presence_on)
        .build(t)
        .key("presence-toggle");
    let notice = el()
        .w_full()
        .padding(12.0)
        .radius(t.radius.md)
        .fill(t.colors.success.bg)
        .border(1.0, t.colors.success.border)
        .child(
            text("Mounted with Presence — fades in and out.")
                .font(t.typography.small)
                .color(t.colors.success.fg),
        );
    let body = Presence::new(s.presence_on).child(notice).build();
    panel(t, "Presence", vec![col().gap(10.0).items_start().child(toggle).child(body)])
}

fn scroll_area(t: &Theme) -> El {
    let rows = (1..=14).map(|i| {
        row()
            .w_full()
            .padding(10.0)
            .gap(10.0)
            .items_center()
            .child(
                el()
                    .size(24.0, 24.0)
                    .center()
                    .radius(12.0)
                    .fill(t.colors.accent_soft)
                    .child(text(format!("{i}")).font(t.typography.caption).color(t.colors.text_accent)),
            )
            .child(text(format!("Scrollable row {i}")).font(t.typography.small).color(t.colors.text))
    });
    let list = col().w_full().gap(2.0).padding(6.0).children(rows);
    let area = ScrollArea::vertical().edge_fade(24.0).child(list).build(t);
    el()
        .w_full()
        .h(170.0)
        .radius(t.radius.lg)
        .border(1.0, t.colors.border_subtle)
        .clip_rounded(t.radius.lg)
        .child(area.w_full().h_full())
}

fn visually_hidden_demo(t: &Theme) -> El {
    row()
        .items_center()
        .gap(8.0)
        .child(
            text("A screen-reader-only label is mounted next to this text.")
                .font(t.typography.small)
                .color(t.colors.text_muted),
        )
        .child(visually_hidden(
            text("Hidden description for assistive technology")
                .font(t.typography.small)
                .color(t.colors.text),
        ))
}
