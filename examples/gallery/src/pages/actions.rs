//! Actions page: buttons, icon buttons, links and toggle groups.

use rune::{El, col, row, text};
use rune_components::{
    Button, ButtonVariant, IconButton, IconButtonVariant, Link, SegmentedControl, Theme, ToggleGroup,
};
use rune_icons as ic;
use rune_tokens::ControlSize;

use crate::state::State;
use crate::ui::{caption, columns, page, panel};

pub fn view(s: &State, t: &Theme) -> El {
    page(
        t,
        "Actions",
        "Buttons, icon buttons, links and single- or multi-select toggle controls.",
        vec![
            panel(t, "Button variants", vec![variants(s, t)]),
            columns(sizes(t), states(t)),
            columns(icon_buttons(t), links(s, t)),
            columns(segmented(s, t), toggles(s, t)),
        ],
    )
}

fn variants(s: &State, t: &Theme) -> El {
    let row_of = |items: Vec<El>| row().w_full().flex_wrap().gap(10.0).items_center().children(items);
    let buttons = row_of(vec![
        Button::new("Primary").on_press(|s: &mut State| s.clicks += 1).build(t).key("btn-primary"),
        Button::new("Secondary").variant(ButtonVariant::Secondary).build(t),
        Button::new("Soft").variant(ButtonVariant::Soft).build(t),
        Button::new("Outline").variant(ButtonVariant::Outline).build(t),
        Button::new("Ghost").variant(ButtonVariant::Ghost).build(t),
        Button::new("Danger").variant(ButtonVariant::Danger).build(t),
        Button::new("Link").variant(ButtonVariant::Link).build(t),
    ]);
    let readout = row().items_center().gap(8.0).child(
        text(format!("Primary clicked {} times", s.clicks))
            .font(t.typography.small)
            .color(t.colors.text_muted)
            .key("clicks-count"),
    );
    col().w_full().gap(12.0).child(buttons).child(readout)
}

fn sizes(t: &Theme) -> El {
    let items = [
        (ControlSize::Mini, "Mini"),
        (ControlSize::Small, "Small"),
        (ControlSize::Regular, "Regular"),
        (ControlSize::Large, "Large"),
        (ControlSize::ExtraLarge, "Extra large"),
    ];
    let buttons = row()
        .flex_wrap()
        .gap(10.0)
        .items_center()
        .children(items.into_iter().map(|(size, label)| Button::new(label).size(size).build(t)));
    col().grow(1.0).child(panel(t, "Sizes", vec![buttons]))
}

fn states(t: &Theme) -> El {
    let items = row()
        .flex_wrap()
        .gap(10.0)
        .items_center()
        .child(Button::new("With icon").icon(&ic::CHECK).build(t))
        .child(Button::new("Trailing").variant(ButtonVariant::Secondary).trailing_icon(&ic::CHEVRON_DOWN).build(t))
        .child(Button::new("Loading").loading(true).build(t))
        .child(Button::new("Disabled").disabled(true).build(t))
        .child(Button::new("Save").variant(ButtonVariant::Soft).shortcut("ctrl+s").build(t));
    col().grow(1.0).child(panel(t, "Icons, loading & shortcuts", vec![items]))
}

fn icon_buttons(t: &Theme) -> El {
    let variants = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .items_center()
        .child(IconButton::new(&ic::CHECK).label("Confirm").variant(IconButtonVariant::Solid).build(t))
        .child(IconButton::new(&ic::PENCIL).label("Edit").variant(IconButtonVariant::Secondary).build(t))
        .child(IconButton::new(&ic::STAR).label("Favorite").variant(IconButtonVariant::Soft).build(t))
        .child(IconButton::new(&ic::BELL).label("Notifications").variant(IconButtonVariant::Ghost).build(t))
        .child(
            IconButton::new(&ic::X)
                .label("Remove")
                .variant(IconButtonVariant::Danger)
                .help("Remove item")
                .build(t),
        );
    let sizes = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .items_center()
        .child(IconButton::new(&ic::SEARCH).label("Search").size(ControlSize::Small).build(t))
        .child(IconButton::new(&ic::SEARCH).label("Search").size(ControlSize::Regular).build(t))
        .child(IconButton::new(&ic::SEARCH).label("Search").size(ControlSize::Large).build(t))
        .child(IconButton::new(&ic::CHECK).label("Selected").selected(true).build(t))
        .child(IconButton::new(&ic::REFRESH).label("Refresh").loading(true).build(t))
        .child(IconButton::new(&ic::LOCK).label("Locked").disabled(true).build(t));
    col().grow(1.0).child(panel(t, "Icon buttons", vec![variants, sizes]))
}

fn links(s: &State, t: &Theme) -> El {
    let row_of = row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .items_center()
        .child(
            Link::new("Documentation")
                .on_press(|s: &mut State| s.link_clicks += 1)
                .build(t)
                .key("link-docs"),
        )
        .child(Link::new("Rune repository").external(true).href("https://github.com/anomalyco/rune").build(t))
        .child(Link::new("With leading icon").icon(&ic::LINK).build(t))
        .child(Link::new("Small link").size(ControlSize::Small).build(t))
        .child(Link::new("Disabled").disabled(true).build(t));
    col()
        .grow(1.0)
        .child(panel(
            t,
            "Links",
            vec![row_of, text(format!("Documentation clicked {} times", s.link_clicks)).font(t.typography.small).color(t.colors.text_muted).key("link-count")],
        ))
}

fn segmented(s: &State, t: &Theme) -> El {
    let picker = SegmentedControl::new(["Day", "Week", "Month"], Some(s.segment))
        .label("Calendar range")
        .width(Some(260.0))
        .on_pick(|s: &mut State, index, _| s.segment = index)
        .build(t)
        .key("segmented-demo");
    let content = row().items_center().gap(10.0).child(picker).child(
        text(format!("Selected index {}", s.segment))
            .font(t.typography.small)
            .color(t.colors.text_muted)
            .key("segment-value"),
    );
    col().grow(1.0).child(panel(t, "Segmented control", vec![content]))
}

fn toggles(s: &State, t: &Theme) -> El {
    let group = ToggleGroup::new(["Bold", "Italic", "Underline"], &s.toggles)
        .label("Text formatting")
        .on_toggle(|s: &mut State, index, pressed, _| {
            if let Some(slot) = s.toggles.get_mut(index) {
                *slot = pressed;
            }
        })
        .build(t)
        .key("toggle-group-demo");
    let summary = s.toggles.iter().filter(|on| **on).count();
    col().grow(1.0).child(panel(
        t,
        "Toggle group",
        vec![group, caption(t, format!("{summary} of 3 active"))],
    ))
}
