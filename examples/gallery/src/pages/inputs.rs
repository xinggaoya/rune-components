//! Inputs page: text fields, text area, checkboxes, radios, switches and sliders.

use rune::{El, Orientation, col, row, text};
use rune_components::{
    Checkbox, CheckboxGroup, RadioGroup, RangeSlider, Slider, Switch, TextArea, TextInput, Theme,
};
use rune_icons as ic;
use rune_tokens::ControlSize;

use crate::state::State;
use crate::ui::{caption, columns, page, panel, sample};

pub fn view(s: &State, t: &Theme) -> El {
    page(
        t,
        "Inputs",
        "Text fields, choice controls and sliders bound to application state.",
        vec![
            panel(t, "Text inputs", vec![text_inputs(s, t)]),
            columns(text_areas(s, t), checkboxes(s, t)),
            columns(radios(s, t), switches(s, t)),
            panel(t, "Sliders", vec![sliders(s, t)]),
        ],
    )
}

fn text_inputs(s: &State, t: &Theme) -> El {
    let readout = row().items_center().gap(8.0).child(
        text(format!("Value: \"{}\"", s.search.text))
            .font(t.typography.small)
            .color(t.colors.text_muted)
            .key("search-value"),
    );

    let standard = sample(
        t,
        "With leading icon, clear button and counter",
        TextInput::new(&s.search)
            .label("Search components")
            .placeholder("Search components…")
            .leading_icon(&ic::SEARCH)
            .clearable()
            .show_count()
            .max_len(40)
            .on_edit(|s: &mut State| &mut s.search)
            .build(t)
            .key("input-search"),
    );

    let invalid = sample(
        t,
        "Invalid with message",
        TextInput::new(&s.email)
            .label("Email")
            .placeholder("name@example.com")
            .leading_icon(&ic::MAIL)
            .error("Enter a valid email address.")
            .on_edit(|s: &mut State| &mut s.email)
            .build(t)
            .key("input-email"),
    );

    let row_of = row().w_full().gap(14.0).items_start().child(standard.grow(1.0)).child(invalid.grow(1.0));

    let small = sample(
        t,
        "Small",
        TextInput::new(&s.search)
            .label("Small input")
            .placeholder("Small")
            .size(ControlSize::Small)
            .on_edit(|s: &mut State| &mut s.search)
            .build(t),
    );
    let large = sample(
        t,
        "Large",
        TextInput::new(&s.search)
            .label("Large input")
            .placeholder("Large")
            .size(ControlSize::Large)
            .on_edit(|s: &mut State| &mut s.search)
            .build(t),
    );
    let disabled = sample(t, "Disabled", TextInput::new(&s.disabled_text).label("Disabled").disabled(true).build(t));
    let readonly = sample(
        t,
        "Read only",
        TextInput::new(&s.readonly_text).label("Read only").read_only(true).build(t),
    );
    let row_two = row().w_full().gap(14.0).items_start().children([
        small.grow(1.0),
        large.grow(1.0),
        disabled.grow(1.0),
        readonly.grow(1.0),
    ]);

    col().w_full().gap(14.0).child(row_of).child(row_two).child(readout)
}

fn text_areas(s: &State, t: &Theme) -> El {
    let area = TextArea::new(&s.bio)
        .label("Project brief")
        .placeholder("Tell us about your project…")
        .rows(4)
        .on_edit(|s: &mut State| &mut s.bio)
        .build(t)
        .key("input-bio");
    let count = s.bio.text.chars().count();
    col().grow(1.0).child(panel(
        t,
        "Text area",
        vec![area, caption(t, format!("{count} characters"))],
    ))
}

fn checkboxes(s: &State, t: &Theme) -> El {
    let single = Checkbox::new(s.remember)
        .label("Remember this device")
        .description("Skip verification for 30 days")
        .on_toggle(|s: &mut State| s.remember = !s.remember)
        .build(t)
        .key("check-remember");
    let indeterminate = Checkbox::new(false).indeterminate(true).label("Partially selected").build(t);
    let disabled = Checkbox::new(true).label("Disabled option").disabled(true).build(t);
    let group = CheckboxGroup::new(["Design", "Engineering", "Product"], &s.teams)
        .label("Teams")
        .select_all(true)
        .on_change(|s: &mut State, next| s.teams = next.to_vec())
        .build(t)
        .key("check-teams");
    col().grow(1.0).child(panel(
        t,
        "Checkboxes",
        vec![single, row().gap(20.0).items_center().child(indeterminate).child(disabled), group],
    ))
}

fn radios(s: &State, t: &Theme) -> El {
    let vertical = RadioGroup::new(
        [
            rune_components::RadioOption::new("free", "Free"),
            rune_components::RadioOption::new("pro", "Pro").description("Unlimited projects"),
            rune_components::RadioOption::new("enterprise", "Enterprise").description("SSO and audit logs"),
        ],
        Some(s.plan.as_str()),
    )
    .label("Plan")
    .on_select(|s: &mut State, value, _| s.plan = value.to_owned())
    .build(t)
    .key("radio-plan");

    let options = vec![
        rune_components::RadioOption::new("monthly", "Monthly"),
        rune_components::RadioOption::new("yearly", "Yearly").description("Save 20%"),
        rune_components::RadioOption::new("lifetime", "Lifetime").disabled(true),
    ];
    let horizontal = RadioGroup::new(options, Some(s.billing.as_str()))
        .label("Billing")
        .orientation(Orientation::Horizontal)
        .on_select(|s: &mut State, value, _| s.billing = value.to_owned())
        .build(t)
        .key("radio-billing");

    col().grow(1.0).child(panel(t, "Radio groups", vec![vertical, el_sep(), horizontal]))
}

fn el_sep() -> El {
    rune::el().h(2.0)
}

fn switches(s: &State, t: &Theme) -> El {
    let standard = Switch::new(s.notify)
        .label("Notifications")
        .description("Product updates and tips")
        .on_toggle(|s: &mut State| s.notify = !s.notify)
        .build(t)
        .key("switch-notify");
    let trailing = Switch::new(true).label("Label after track").label_leading(false).build(t);
    let disabled = Switch::new(false).label("Disabled").disabled(true).build(t);
    let bare = row().items_center().gap(10.0).child(Switch::new(true).label("Bare").hide_label().build(t)).child(
        text("Standalone switch").font(t.typography.small).color(t.colors.text_muted),
    );
    col().grow(1.0).child(panel(
        t,
        "Switches",
        vec![standard, row().w_full().gap(20.0).items_center().child(trailing).child(disabled), bare],
    ))
}

fn sliders(s: &State, t: &Theme) -> El {
    let volume = sample(
        t,
        "Single value",
        Slider::new("volume", s.volume)
            .range(0.0..=100.0)
            .step(5.0)
            .label("Volume")
            .show_value()
            .width(Some(320.0))
            .on_change(|s: &mut State, value, _| s.volume = value)
            .build(t)
            .key("slider-volume"),
    );
    let budget = sample(
        t,
        "Range",
        RangeSlider::new("budget", s.budget_low, s.budget_high)
            .range(0.0..=1000.0)
            .step(50.0)
            .label("Budget")
            .show_value()
            .width(Some(320.0))
            .on_change(|s: &mut State, handle, value, _| match handle {
                rune_components::RangeHandle::Low => s.budget_low = value,
                rune_components::RangeHandle::High => s.budget_high = value,
            })
            .build(t)
            .key("slider-budget"),
    );
    let disabled = sample(
        t,
        "Disabled",
        Slider::new("disabled-slider", 40.0)
            .range(0.0..=100.0)
            .label("Disabled")
            .show_value()
            .width(Some(320.0))
            .disabled(true)
            .build(t),
    );
    row().w_full().gap(20.0).items_start().children([volume.grow(1.0), budget.grow(1.0), disabled.grow(1.0)])
}
