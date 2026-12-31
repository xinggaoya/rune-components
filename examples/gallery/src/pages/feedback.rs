//! Feedback page: confirm dialog, drawer, sheet, popconfirm, hover card, notifications, tour,
//! loading overlay and the command palette.

use rune::{El, col, row, text};
use rune_components::{
    Button, ButtonVariant, CommandItem, CommandPalette, ConfirmDialog, Drawer, DrawerSide, HoverCard, IconButton,
    LoadingBar, LoadingOverlay, Notification, NotificationRegion, Popconfirm, Sheet, Theme, ToastRegion, Tour,
};
use rune_icons as ic;
use rune_tokens::Tone;

use crate::state::State;
use crate::ui::{columns, page, panel, sample};

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let x = &s.extra;

    // ---- overlay mounts ----
    LoadingBar::new("feedback-loading").progress(0.62).visible(x.loading_bar).build(t, layer);

    ConfirmDialog::new("remove-member", "Remove member?")
        .description("Maya will lose access to this workspace and its projects.")
        .confirm_label("Remove")
        .danger(true)
        .open(x.confirm_open)
        .on_confirm(|s: &mut State, _| {
            s.extra.confirm_open = false;
            s.last_action = "Member removed".to_owned();
        })
        .on_close(|s: &mut State| s.extra.confirm_open = false)
        .build(t, layer);

    Drawer::new("filters-drawer", "Filters")
        .side(DrawerSide::Right)
        .width(320.0)
        .description("Narrow the member list by team and status.")
        .open(x.drawer_open)
        .on_close(|s: &mut State| s.extra.drawer_open = false)
        .child(text("Team: Platform · Status: Active").font(t.typography.small).color(t.colors.text_muted))
        .footer(
            row().gap(8.0).children([
                Button::new("Reset").variant(ButtonVariant::Secondary).on_press(|s: &mut State| s.extra.drawer_open = false).build(t).key("drawer-reset"),
                Button::new("Apply").on_press(|s: &mut State| {
                    s.extra.drawer_open = false;
                    s.last_action = "Filters applied".to_owned();
                }).build(t).key("drawer-apply"),
            ]),
        )
        .build(t, layer);

    Sheet::new("share-sheet", "Share workspace")
        .open(x.sheet_open)
        .on_close(|s: &mut State| s.extra.sheet_open = false)
        .child(text("Anyone with the link can view this workspace.").font(t.typography.small).color(t.colors.text_muted))
        .footer(Button::new("Copy link").on_press(|s: &mut State| { s.extra.sheet_open = false; s.last_action = "Link copied".to_owned(); }).build(t))
        .build(t, layer);

    Tour::new("onboarding", "feedback-drawer-btn", x.tour_step, 3)
        .open(x.tour_open)
        .title(["Drawer", "Sheet", "Command palette"][x.tour_step.min(2)])
        .description("Each overlay mounts into the same host above the page.")
        .on_step(|s: &mut State, step, _| s.extra.tour_step = step)
        .on_finish(|s: &mut State| s.extra.tour_open = false)
        .on_skip(|s: &mut State| s.extra.tour_open = false)
        .build(t, layer);

    LoadingOverlay::new("saving", x.loading).label("Saving changes…").build(t, layer);

    if x.notify_on {
        layer.push(
            NotificationRegion::new()
                .notification(
                    Notification::new("Deployment finished")
                        .description("api-service v2.14 is live in EU West.")
                        .tone(Tone::Success)
                        .action("View logs", false, |s: &mut State, _| { s.extra.notify_on = false; s.last_action = "Opened logs".to_owned(); })
                        .on_close(|s: &mut State| s.extra.notify_on = false)
                        .progress(0.72)
                        .build(t),
                )
                .build(),
        );
    }
    if !x.palette_last.is_empty() && x.palette_last != "None" {
        layer.push(ToastRegion::new().toast(rune_components::Toast::new(format!("Command: {}", x.palette_last)).tone(Tone::Accent).build(t)).build());
    }

    let commands: Vec<CommandItem> = crate::extra::ExtraState::palette_commands()
        .into_iter()
        .map(|(id, label, group, shortcut)| {
            let mut item = CommandItem::new(id, label).group(group);
            if let Some(shortcut) = shortcut {
                item = item.shortcut(shortcut);
            }
            item
        })
        .collect();
    CommandPalette::new("palette", &x.palette_query, commands)
        .open(x.palette_open)
        .active(x.palette_active.as_deref())
        .on_edit(|s: &mut State| &mut s.extra.palette_query)
        .on_active(|s: &mut State, value, _| s.extra.palette_active = value.map(str::to_owned))
        .on_run(|s: &mut State, id, _| s.extra.palette_last = id.to_owned())
        .on_close(|s: &mut State| s.extra.palette_open = false)
        .build(t, layer);

    page(
        t,
        "Feedback",
        "Confirmation, drawer, sheet, popconfirm, hover card, notifications, tour, loading and command palette.",
        vec![
            panel(t, "Overlays", vec![
                row().gap(8.0).flex_wrap().children([
                    Button::new("Confirm dialog").variant(ButtonVariant::Danger).on_press(|s: &mut State| s.extra.confirm_open = true).build(t).key("btn-confirm"),
                    Button::new("Drawer").variant(ButtonVariant::Secondary).on_press(|s: &mut State| s.extra.drawer_open = true).build(t).key("feedback-drawer-btn"),
                    Button::new("Sheet").variant(ButtonVariant::Secondary).on_press(|s: &mut State| s.extra.sheet_open = true).build(t).key("btn-sheet"),
                    Button::new("Tour").variant(ButtonVariant::Secondary).on_press(|s: &mut State| { s.extra.tour_open = true; s.extra.tour_step = 0; }).build(t).key("btn-tour"),
                    Button::new("Command palette").variant(ButtonVariant::Soft).on_press(|s: &mut State| { s.extra.palette_open = true; s.extra.palette_query.clear(); s.extra.palette_active = None; }).build(t).key("btn-palette"),
                    Button::new(if x.loading { "Stop loading" } else { "Loading overlay" }).variant(ButtonVariant::Secondary).on_press(|s: &mut State| s.extra.loading = !s.extra.loading).build(t).key("btn-loading"),
                    Button::new(if x.loading_bar { "Hide loading bar" } else { "Show loading bar" }).variant(ButtonVariant::Secondary).on_press(|s: &mut State| s.extra.loading_bar = !s.extra.loading_bar).build(t).key("btn-loading-bar"),
                    Button::new(if x.notify_on { "Hide notification" } else { "Show notification" }).variant(ButtonVariant::Secondary).on_press(|s: &mut State| s.extra.notify_on = !s.extra.notify_on).build(t).key("btn-notify"),
                ]),
                text(format!("Last action: {}", s.last_action)).font(t.typography.small).color(t.colors.text_muted).key("feedback-last"),
            ]),
            columns(
                panel(t, "Popconfirm & hover card", vec![
                    sample(t, "Popconfirm (opens upward)", Popconfirm::new("pop-remove", "Delete this draft?").description("This cannot be undone.").danger(true).confirm_label("Delete").open(x.pop_open).trigger(Button::new("Delete draft").variant(ButtonVariant::Secondary).build(t)).on_confirm(|s: &mut State, _| { s.extra.pop_open = false; s.last_action = "Draft deleted".to_owned(); }).on_close(|s: &mut State| s.extra.pop_open = false).build(t, layer)),
                    HoverCard::new("member-card").trigger(Button::new("Hover for preview").variant(ButtonVariant::Ghost).build(t)).open(x.hover_open).on_open(|s: &mut State, hovered, _| s.extra.hover_open = hovered).title("Maya Chen").description("Staff engineer · Design systems").child(text("Owner of the component library and design tokens.").font(t.typography.small).color(t.colors.text_muted)).build(t, layer),
                ]),
                panel(t, "Toggle popconfirm", vec![
                    Button::new(if x.pop_open { "Close popconfirm" } else { "Open popconfirm" }).variant(ButtonVariant::Secondary).on_press(|s: &mut State| s.extra.pop_open = !s.extra.pop_open).build(t).key("btn-pop"),
                    row().gap(8.0).items_center().children([
                        IconButton::new(&ic::BELL).label("Notifications").variant(rune_components::IconButtonVariant::Ghost).on_press(|s: &mut State| s.extra.notify_on = !s.extra.notify_on).build(t),
                        text("Notification region is pinned top-right.").font(t.typography.small).color(t.colors.text_muted),
                    ]),
                    col().gap(4.0).child(text(format!("Palette choice: {}", x.palette_last)).font(t.typography.small).color(t.colors.text_muted).key("palette-last")),
                ]),
            ),
            sample(t, "Popconfirm variant", row().gap(8.0).items_center().children([
                Button::new("Show popconfirm").variant(ButtonVariant::Outline).on_press(|s: &mut State| s.extra.pop_open = true).build(t).key("btn-pop-show"),
            ])),
        ],
    )
}
