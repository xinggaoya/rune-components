//! Gallery frame: header, section navigation, scrollable content and overlay host.

use std::sync::OnceLock;

use rune::{Color, Cx, El, Tx, col, el, icon, row, text};
use rune_components::{
    BackTop, Badge, IconButton, IconButtonVariant, ListRow, OverlayHost, ScrollArea, Theme, Toast, ToastRegion,
};
use rune_icons as ic;
use rune_tokens::Tone;

use crate::pages;
use crate::state::{Page, State, ToastKind};

/// Cached dark / light themes.
pub fn theme(dark: bool) -> &'static Theme {
    static DARK: OnceLock<Theme> = OnceLock::new();
    static LIGHT: OnceLock<Theme> = OnceLock::new();
    if dark { DARK.get_or_init(Theme::dark) } else { LIGHT.get_or_init(Theme::light) }
}

pub fn view(s: &State, _cx: &mut Cx<State>) -> El {
    let t = theme(s.dark);
    let mut layer: Vec<El> = Vec::new();
    let content = match s.page {
        Page::Overview => pages::overview::view(s, t),
        Page::Actions => pages::actions::view(s, t),
        Page::Inputs => pages::inputs::view(s, t),
        Page::Selects => pages::selects::view(s, t, &mut layer),
        Page::Forms => pages::forms::view(s, t, &mut layer),
        Page::Display => pages::display::view(s, t),
        Page::Navigation => pages::navigation::view(s, t),
        Page::Overlays => pages::overlays::view(s, t, &mut layer),
        Page::Primitives => pages::primitives::view(s, t),
        Page::InputsExtra => pages::inputs_extra::view(s, t, &mut layer),
        Page::DisplayExtra => pages::display_extra::view(s, t),
        Page::Feedback => pages::feedback::view(s, t, &mut layer),
        Page::Layout => pages::layout::view(s, t, &mut layer),
        Page::Advanced => pages::advanced::view(s, t),
    };

    let scroller = ScrollArea::vertical()
        .key("gallery-scroll")
        .edge_fade(20.0)
        .on_scroll(|s: &mut State, pos, tx| {
            let show = pos.offset[1] > 280.0;
            if s.back_top != show {
                s.back_top = show;
            } else {
                tx.live_only();
            }
        })
        .child(
            col()
                .key("content-column")
                .w_full()
                .items_center()
                .padding(28.0)
                .pb(56.0)
                .child(col().w_full().max_w(1080.0).child(content)),
        )
        .build(t);

    let frame = col()
        .key("frame")
        .w_full()
        .h_full()
        .fill(t.colors.canvas)
        .child(header(s, t))
        .child(
            row()
                .key("body")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(sidebar(s, t))
                .child(
                    col()
                        .key("content")
                        .grow(1.0)
                        .min_w(0.0)
                        .min_h(0.0)
                        .child(scroller.w_full().grow(1.0).min_h(0.0)),
                ),
        );

    if let Some(kind) = s.toast {
        layer.push(ToastRegion::new().toast(toast(t, kind)).build());
    }
    BackTop::new("back-top").visible(s.back_top).scroll_to("gallery-scroll").build(t, &mut layer);
    OverlayHost::new(frame).overlays(layer).build()
}

fn toast(t: &Theme, kind: ToastKind) -> El {
    let close = |s: &mut State| s.toast = None;
    match kind {
        ToastKind::Success => Toast::new("Workspace created")
            .description("Your new workspace is ready.")
            .tone(Tone::Success)
            .on_close(close)
            .build(t),
        ToastKind::Info => Toast::new("Heads up")
            .description("Invites are sent when you press Create.")
            .tone(Tone::Info)
            .on_close(close)
            .build(t),
        ToastKind::Warning => Toast::new("Storage almost full")
            .description("92% of your plan's storage is in use.")
            .tone(Tone::Warning)
            .on_close(close)
            .build(t),
        ToastKind::Danger => Toast::new("Deployment failed")
            .description("Build exited with status 1.")
            .tone(Tone::Danger)
            .on_close(close)
            .build(t),
        ToastKind::Undo => Toast::new("Item deleted")
            .description("Q3 roadmap")
            .tone(Tone::Neutral)
            .icon(Some(&ic::TRASH))
            .action("Undo", false, |s: &mut State, tx: &mut Tx| {
                s.last_action = "Undone".to_owned();
                s.toast = None;
                tx.instant();
            })
            .on_close(close)
            .build(t),
    }
}

fn header(s: &State, t: &Theme) -> El {
    let c = &t.colors;
    let theme_icon = if s.dark { &ic::SUN } else { &ic::MOON };
    row()
        .key("header")
        .w_full()
        .h(58.0)
        .px(20.0)
        .gap(12.0)
        .items_center()
        .fill(c.canvas)
        .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
        .child(
            el()
                .size(30.0, 30.0)
                .center()
                .radius(t.radius.md)
                .fill(c.accent)
                .linear_gradient(
                    std::f32::consts::PI * 0.75,
                    [(0.0, c.accent.mix(Color::WHITE, 0.14)), (1.0, c.accent.mix(c.info.solid, 0.6))],
                )
                .a11y_hidden()
                .child(icon(&ic::LAYOUT_GRID, 16.0).color(Color::WHITE)),
        )
        .child(text("Rune Components").font(t.typography.subheading).color(c.text))
        .child(Badge::new("v0.3.0").tone(Tone::Neutral).build(t))
        .child(el().grow(1.0))
        .child(
            text(format!("{} · {}", t.name, s.page.title()))
                .font(t.typography.small)
                .color(c.text_subtle),
        )
        .child(
            IconButton::new(theme_icon)
                .label("Toggle theme")
                .variant(IconButtonVariant::Ghost)
                .help(if s.dark { "Switch to light theme" } else { "Switch to dark theme" })
                .on_press(|s: &mut State| s.dark = !s.dark)
                .build(t)
                .key("theme-toggle"),
        )
}

fn sidebar(s: &State, t: &Theme) -> El {
    let c = &t.colors;
    let mut nav = col().key("nav").w_full().gap(2.0);
    for page in Page::ALL {
        let selected = s.page == page;
        let item = ListRow::new(page.title())
            .leading(el().size(18.0, 18.0).center().child(
                icon(page.icon(), 15.0).color(if selected { c.text_accent } else { c.text_muted }),
            ))
            .key(format!("nav-{}", page.slug()))
            .selected(selected)
            .on_press(move |s: &mut State| s.page = page)
            .build(t);
        nav = nav.child(item);
    }

    col()
        .key("sidebar")
        .w(224.0)
        .h_full()
        .padding(12.0)
        .gap(10.0)
        .fill(c.canvas)
        .border_sides([0.0, 1.0, 0.0, 0.0], c.border_subtle)
        .child(
            text("COMPONENTS")
                .font(t.typography.caption.tracking(0.08))
                .color(c.text_subtle)
                .padding(8.0)
                .pb(2.0),
        )
        .child(nav)
        .child(el().grow(1.0))
        .child(
            col()
                .key("sidebar-footer")
                .w_full()
                .gap(4.0)
                .padding(12.0)
                .radius(t.radius.lg)
                .fill(c.surface)
                .border(1.0, c.border_subtle)
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(el().size(8.0, 8.0).radius(4.0).fill(c.success.solid).a11y_hidden())
                        .child(text("Theme").font(t.typography.small_strong).color(c.text)),
                )
                .child(text(t.name.clone()).font(t.typography.caption).color(c.text_muted)),
        )
}
