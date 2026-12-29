//! Overlays page: dialog, popover, dropdown, context menu and tooltips.

use rune::{El, Tx, col, el, row, text};
use rune_components::{
    Button, ButtonVariant, Checkbox, ContextMenu, Dialog, Dropdown, IconButton, IconButtonVariant, MenuItem,
    Popover, Switch, TextInput, Theme, Tooltip, context_menu_target,
};
use rune_icons as ic;
use rune_tokens::ControlSize;

use crate::state::{State, ToastKind};
use crate::ui::{caption, columns, page, panel};

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    page(
        t,
        "Overlays",
        "Dialogs, popovers, menus and tooltips mounted into the overlay host.",
        vec![
            columns(dialogs(s, t, layer), popovers(s, t, layer)),
            columns(dropdowns(s, t, layer), context_menus(s, t, layer)),
            columns(tooltips(s, t), toast_triggers(t)),
        ],
    )
}

fn dialogs(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let open = Button::new("Open dialog")
        .variant(ButtonVariant::Primary)
        .on_press(|s: &mut State| s.dialog_open = true)
        .build(t)
        .key("open-dialog");
    let description = caption(t, "Modal dialog with focus trap, Escape dismissal and focus return.");

    let name_input = TextInput::new(&s.dialog_name)
        .label("Workspace name")
        .placeholder("Acme Inc.")
        .width(None)
        .on_edit(|s: &mut State| &mut s.dialog_name)
        .build(t)
        .key("dialog-name-input");
    let body = col().w_full().gap(12.0).child(
        text("Workspaces keep projects, members and billing together.")
            .font(t.typography.small)
            .color(t.colors.text_muted)
            .wrap(),
    );
    let footer = row()
        .gap(8.0)
        .items_center()
        .justify_end()
        .child(
            Button::new("Cancel")
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut State| s.dialog_open = false)
                .build(t)
                .key("dialog-cancel"),
        )
        .child(
            Button::new("Create workspace")
                .variant(ButtonVariant::Primary)
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    s.dialog_open = false;
                    s.last_action = "Dialog confirmed".to_owned();
                    s.toast = Some(ToastKind::Success);
                    tx.instant();
                })
                .build(t)
                .key("dialog-confirm"),
        );

    Dialog::new("create-workspace", "Create workspace")
        .description("Workspaces keep projects, members and billing together.")
        .open(s.dialog_open)
        .on_close(|s: &mut State| s.dialog_open = false)
        .width(440.0)
        .body_padded(true)
        .focus_return("open-dialog")
        .child(text("Workspace").font(t.typography.label).color(t.colors.text))
        .child(name_input)
        .children([body])
        .footer(footer)
        .build(t, layer);

    col().grow(1.0).child(panel(t, "Dialog", vec![row().items_center().gap(10.0).child(open), description]))
}

fn popovers(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let trigger = Button::new("Filters")
        .variant(ButtonVariant::Secondary)
        .icon(&ic::FILTER)
        .on_press(|s: &mut State| s.popover_open = !s.popover_open)
        .build(t)
        .key("popover-trigger");
    let filters = col().w_full().gap(10.0).children([
        Checkbox::new(true).label("Only my tasks").build(t),
        Checkbox::new(false).label("Due this week").build(t),
        Switch::new(true).label("Show completed").build(t),
        row().gap(8.0).items_center().justify_end().child(
            Button::new("Apply")
                .variant(ButtonVariant::Soft)
                .size(ControlSize::Small)
                .on_press(|s: &mut State| {
                    s.popover_open = false;
                    s.last_action = "Filters applied".to_owned();
                })
                .build(t)
                .key("popover-apply"),
        ),
    ]);
    let trigger_el = Popover::new("filters-popover")
        .trigger(trigger)
        .title("Filters")
        .description("Refine the results list.")
        .open(s.popover_open)
        .on_close(|s: &mut State| s.popover_open = false)
        .width(260.0)
        .child(filters)
        .build(t, layer);
    let description = caption(t, "Anchored rich panel that flips to stay inside the window.");
    col().grow(1.0).child(panel(t, "Popover", vec![row().child(trigger_el), description]))
}

fn dropdowns(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let trigger = IconButton::new(&ic::MORE_HORIZONTAL)
        .label("Workspace actions")
        .variant(IconButtonVariant::Secondary)
        .on_press(|s: &mut State| s.dropdown_open = !s.dropdown_open)
        .build(t)
        .key("dropdown-trigger");
    let trigger_el = Dropdown::new("workspace-menu")
        .trigger(trigger)
        .label("Workspace actions")
        .open(s.dropdown_open)
        .width(220.0)
        .on_close(|s: &mut State| s.dropdown_open = false)
        .group("Workspace")
        .item(MenuItem::new("rename", "Rename").icon(&ic::PENCIL).shortcut("F2"))
        .item(MenuItem::new("duplicate", "Duplicate").icon(&ic::COPY))
        .item(MenuItem::new("notifications", "Notifications").icon(&ic::BELL).checked(s.notify))
        .separator()
        .item(MenuItem::new("delete", "Delete workspace").icon(&ic::TRASH).danger(true))
        .on_select(|s: &mut State, id, _: &mut Tx| {
            s.dropdown_open = false;
            s.last_action = format!("Menu: {id}");
            if id == "notifications" {
                s.notify = !s.notify;
            }
        })
        .build(t, layer);

    let readout = text(format!("Last action: {}", s.last_action))
        .font(t.typography.small)
        .color(t.colors.text_muted)
        .key("last-action");
    col().grow(1.0).child(panel(
        t,
        "Dropdown menu",
        vec![
            row().items_center().gap(10.0).child(trigger_el).child(caption(t, "Anchored menu with groups, shortcuts, checkable and danger items.")),
            readout,
        ],
    ))
}

fn context_menus(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let area = el()
        .w_full()
        .h(96.0)
        .center()
        .radius(t.radius.lg)
        .fill(t.colors.surface_sunken)
        .border(1.0, t.colors.border_subtle)
        .child(
            text("Right-click anywhere in this area")
                .font(t.typography.small)
                .color(t.colors.text_muted),
        );
    let target = context_menu_target(area, |s: &mut State, x, y, _: &mut Tx| {
        s.context_at = Some((x, y));
        s.last_action = format!("Context opened at ({x:.0}, {y:.0})");
    })
    .key("context-target");

    ContextMenu::new("canvas-menu", s.context_at)
        .label("Canvas actions")
        .width(210.0)
        .on_close(|s: &mut State| s.context_at = None)
        .group("Canvas")
        .item(MenuItem::new("paste", "Paste").icon(&ic::COPY).shortcut("ctrl+v"))
        .item(MenuItem::new("select-all", "Select all").shortcut("ctrl+a"))
        .separator()
        .item(MenuItem::new("delete", "Delete").icon(&ic::TRASH).danger(true))
        .on_select(|s: &mut State, id, _: &mut Tx| {
            s.context_at = None;
            s.last_action = format!("Context: {id}");
        })
        .build(t, layer);

    col().grow(1.0).child(panel(t, "Context menu", vec![target]))
}

fn tooltips(s: &State, t: &Theme) -> El {
    let _ = s;
    let copy = Button::new("Copy")
        .variant(ButtonVariant::Secondary)
        .icon(&ic::COPY)
        .build(t)
        .key("tooltip-copy");
    let with_tip = Tooltip::new("Copy to clipboard").shortcut("ctrl+c").trigger(copy).build(t);
    let info = Tooltip::new("Tooltips appear after the pointer rests on the trigger.").build(t);
    let save = Button::new("Save")
        .variant(ButtonVariant::Soft)
        .build(t)
        .key("tooltip-save");
    let with_keys = Tooltip::new("Save changes").shortcut("ctrl+s").trigger(save).build(t);
    col().grow(1.0).child(panel(
        t,
        "Tooltips",
        vec![
            row().items_center().gap(12.0).child(with_tip).child(with_keys),
            row().items_center().gap(8.0).child(info).child(caption(t, "Hover the icons and buttons above.")),
        ],
    ))
}

fn toast_triggers(t: &Theme) -> El {
    let trigger = |label: &'static str, key: &'static str, kind: ToastKind, variant: ButtonVariant| {
        Button::new(label)
            .variant(variant)
            .size(ControlSize::Small)
            .on_press(move |s: &mut State| {
                s.toast_count += 1;
                s.toast = Some(kind);
            })
            .build(t)
            .key(key)
    };
    col().grow(1.0).child(panel(
        t,
        "Toasts",
        vec![
            caption(t, "Transient notifications in the bottom-right region."),
            row().flex_wrap().gap(8.0).items_center().children([
                trigger("Info", "toast-info", ToastKind::Info, ButtonVariant::Secondary),
                trigger("Warning", "toast-warning", ToastKind::Warning, ButtonVariant::Soft),
                trigger("Danger", "toast-danger", ToastKind::Danger, ButtonVariant::Danger),
                trigger("Undo", "toast-undo", ToastKind::Undo, ButtonVariant::Secondary),
            ]),
        ],
    ))
}

