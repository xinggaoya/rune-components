//! 视图：把状态渲染成 rune-kit 组件组成的元素树。

use rune::{Color, Cx, El, Icon, ScrollSpec, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{
    Badge, BadgeVariant, Button, ButtonVariant, Card, Checkbox, ControlSize, Dialog, Field, IconButton,
    IconButtonVariant, Kit, Progress, ScrollBar, ScrollBarStyle, SegmentedControl, Select, SelectAppearance,
    Slider, Switch, TextArea, TextInput, Toast, ToastRegion,
};
use rune_theme_opencode::icons as ic;

use crate::state::{Filter, Notice, Page, Priority, State, Task};
use crate::theme;
use crate::transfer::Transfer;

/// 自绘的太阳 / 月亮图标，用于明暗主题切换。
static SUN: Icon = Icon {
    name: "sun",
    view: 16.0,
    body: r#"<circle cx="8" cy="8" r="3" stroke="currentColor"/><path d="M8 1.5v1.75M8 12.75v1.75M1.5 8h1.75M12.75 8h1.75M3.4 3.4l1.24 1.24M12.6 3.4l-1.24 1.24M11.36 11.36l1.24 1.24M4.64 11.36 3.4 12.6" stroke="currentColor" stroke-linecap="round"/>"#,
};
static MOON: Icon = Icon {
    name: "moon",
    view: 16.0,
    body: r#"<path d="M13.25 9.6A5.5 5.5 0 0 1 6.4 2.75 5.5 5.5 0 1 0 13.25 9.6Z" stroke="currentColor" stroke-linejoin="round"/>"#,
};

pub fn view(s: &State, _cx: &mut Cx<State>) -> El {
    let k = theme::kit(s.dark);
    let mut layer = Vec::new();

    let content = match s.page {
        Page::Tasks => tasks_page(s, k, &mut layer),
        Page::Transfer => transfer_page(s, k),
    };

    let frame = col()
        .key("frame")
        .w_full()
        .h_full()
        .fill(k.c.page)
        .child(header(s, k))
        .child(content);

    mount_dialog(s, k, &mut layer);
    if let Some(notice) = &s.notice {
        let mut region = ToastRegion::new().toast(toast(k, notice));
        if s.page == Page::Transfer {
            // 让开底部操作栏（Reset / Save），避免 Toast 盖住按钮。
            region = region.pin(None, None, Some(24.0), Some(88.0));
        }
        layer.push(region.build(k));
    }
    rune_kit::root(frame, layer)
}

fn tasks_page(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let main = col()
        .key("main")
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .gap(16.0)
        .child(stats(s, k))
        .child(task_panel(s, k));

    row()
        .key("content")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(20.0)
        .px(24.0)
        .pt(20.0)
        .pb(24.0)
        .child(main)
        .child(sidebar(s, k, layer))
}

fn transfer_page(s: &State, k: &Kit) -> El {
    let items = &s.member_items;
    let total = items.len();
    let assigned = s.members.assigned_count(items);
    col()
        .key("members")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(16.0)
        .px(24.0)
        .pt(20.0)
        .pb(24.0)
        .child(
            col()
                .gap(2.0)
                .child(text("Assign reviewers").font(TextStyle::new(20.0, 620.0).lh(26.0)).color(k.c.text_base))
                .child(
                    text("Choose who reviews the sprint demo before Friday.")
                        .font(k.ty.text_small)
                        .color(k.c.text_muted),
                ),
        )
        .child(
            Transfer::new("reviewers", items, &s.members, |s: &mut State| &mut s.members)
                .titles("Available", "Assigned")
                .build(k),
        )
        .child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(
                    text(format!("{assigned} of {total} members assigned"))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted),
                )
                .child(el().grow(1.0))
                .child(
                    Button::new("Reset")
                        .variant(ButtonVariant::Ghost)
                        .disabled(!s.members.is_dirty(items))
                        .on_press(|s: &mut State| s.members.reset())
                        .build(k)
                        .key("reviewers-reset"),
                )
                .child(
                    Button::new("Save")
                        .variant(ButtonVariant::Contrast)
                        .on_press(|s: &mut State, _: &mut Tx| s.save_reviewers())
                        .build(k)
                        .key("reviewers-save"),
                ),
        )
}

// ---------------------------------------------------------------- 顶栏

fn header(s: &State, k: &Kit) -> El {
    let (done, total) = s.counts();
    let toggle = if s.dark { &SUN } else { &MOON };
    let subtitle = match s.page {
        Page::Tasks => format!("{done} of {total} done"),
        Page::Transfer => "Workspace access".to_owned(),
    };
    let new_task = (s.page == Page::Tasks).then(|| {
        Button::new("New task")
            .variant(ButtonVariant::Contrast)
            .icon(&ic::PLUS)
            .shortcut("cmd+n")
            .show_shortcut()
            .on_press(|s: &mut State, tx: &mut Tx| s.open_dialog(tx))
            .build(k)
            .key("new-task")
    });
    row()
        .key("header")
        .w_full()
        .h(64.0)
        .px(24.0)
        .gap(12.0)
        .items_center()
        .border_sides([0.0, 0.0, 1.0, 0.0], k.c.border_weak)
        .child(
            el()
                .size(32.0, 32.0)
                .center()
                .radius(k.radius.md)
                .fill(k.c.bg_accent)
                .linear_gradient(std::f32::consts::PI * 0.75, [(0.0, Color::srgb(0x7c6cff)), (1.0, Color::srgb(0x4f8ff7))])
                .a11y_hidden()
                .child(icon(&ic::CHECKLIST, 18.0).color(Color::WHITE)),
        )
        .child(
            col()
                .gap(0.0)
                .child(text("Rune Tasks").font(TextStyle::new(16.5, 620.0).lh(22.0)).color(k.c.text_base))
                .child(text(subtitle).font(k.ty.small).color(k.c.text_faint)),
        )
        .child(el().grow(1.0))
        .child(
            SegmentedControl::new(&["Tasks", "Transfer"], Some(s.page.index()))
                .label("Page")
                .width(Some(200.0))
                .on_pick(|s: &mut State, i, _: &mut Tx| s.page = Page::from_index(i))
                .build(k)
                .key("page-switch"),
        )
        .child(
            IconButton::new(toggle)
                .label("Toggle theme")
                .variant(IconButtonVariant::Ghost)
                .help(if s.dark { "Switch to light theme" } else { "Switch to dark theme" })
                .on_press(|s: &mut State| s.dark = !s.dark)
                .build(k)
                .key("theme-toggle"),
        )
        .children(new_task)
}

// ---------------------------------------------------------------- 统计卡片

fn stats(s: &State, k: &Kit) -> El {
    let (done, total) = s.counts();
    let active = total - done;
    let ratio = if total == 0 { 0.0 } else { done as f32 / total as f32 };

    row()
        .key("stats")
        .w_full()
        .gap(12.0)
        .child(stat_tile(
            k,
            &ic::CHECKLIST,
            "Total",
            total.to_string(),
            k.c.text_strong,
            (k.c.layer_02, k.c.icon_base),
        ))
        .child(stat_tile(
            k,
            &ic::OUTLINE_ROTATE_CLOCKWISE,
            "In progress",
            active.to_string(),
            k.c.text_strong,
            (k.c.info.bg, k.c.info.fg),
        ))
        .child(stat_tile(
            k,
            &ic::CIRCLE_CHECK_BOLD,
            "Completed",
            done.to_string(),
            k.c.success.fg,
            (k.c.success.bg, k.c.success.fg),
        ))
        .child(tile(k).child(
            Progress::new(Some(ratio))
                .label("Completion")
                .show_value()
                .height(8.0)
                .color(k.c.success.fg)
                .build(k),
        ))
}

fn tile(k: &Kit) -> El {
    col()
        .grow(1.0)
        .h(92.0)
        .justify_center()
        .gap(6.0)
        .px(18.0)
        .radius(k.radius.xl)
        .fill(k.c.bg_base)
        .border(1.0, k.c.border_weak)
}

fn stat_tile(
    k: &Kit,
    glyph: &'static Icon,
    label: &str,
    value: String,
    value_color: Color,
    tint: (Color, Color),
) -> El {
    row()
        .grow(1.0)
        .h(92.0)
        .items_center()
        .gap(12.0)
        .px(18.0)
        .radius(k.radius.xl)
        .fill(k.c.bg_base)
        .border(1.0, k.c.border_weak)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(text(label.to_owned()).font(k.ty.small).color(k.c.text_weak))
                .child(text(value).font(TextStyle::new(26.0, 620.0).lh(30.0)).color(value_color)),
        )
        .child(
            el()
                .size(36.0, 36.0)
                .center()
                .radius(k.radius.md)
                .fill(tint.0)
                .a11y_hidden()
                .child(icon(glyph, 18.0).color(tint.1)),
        )
}

// ---------------------------------------------------------------- 任务列表

fn task_panel(s: &State, k: &Kit) -> El {
    let visible = s.visible_tasks();
    let body = if visible.is_empty() {
        empty_state(s, k)
    } else {
        let rows = visible.iter().map(|t| task_row(k, t));
        // 注意：`scroll_bar_styled` 会把视口包进外层容器，所以必须放在 `.child(...)` 之后。
        col()
            .key("task-scroll")
            .grow(1.0)
            .min_h(0.0)
            .w_full()
            .scroll(ScrollSpec { stick_bottom: false })
            .child(col().key("task-rows").w_full().children(rows))
            .scroll_bar_styled(ScrollBarStyle::scroll_view(k))
    };

    col()
        .key("task-panel")
        .grow(1.0)
        .min_h(0.0)
        .min_w(0.0)
        .w_full()
        .radius(k.radius.xl)
        .fill(k.c.bg_base)
        .border(1.0, k.c.border_weak)
        .clip_rounded(k.radius.xl)
        .child(toolbar(s, k))
        .child(el().key("toolbar-rule").w_full().h(1.0).fill(k.c.border_weak))
        .child(body)
        .child(composer(s, k))
}

fn toolbar(s: &State, k: &Kit) -> El {
    row()
        .key("toolbar")
        .w_full()
        .px(16.0)
        .py(12.0)
        .gap(12.0)
        .items_center()
        .child(
            SegmentedControl::new(&["All", "Active", "Done"], Some(s.filter.index()))
                .label("Filter tasks")
                .width(Some(228.0))
                .on_pick(|s: &mut State, i, _: &mut Tx| s.filter = Filter::from_index(i))
                .build(k)
                .key("filter"),
        )
        .child(el().grow(1.0))
        .child(
            TextInput::new(&s.search)
                .placeholder("Search tasks…")
                .label("Search tasks")
                .width(Some(220.0))
                .on_edit(|s: &mut State| &mut s.search)
                .build(k)
                .key("search"),
        )
}

fn task_row(k: &Kit, t: &Task) -> El {
    let id = t.id;
    let title_color = if t.done { k.c.text_faint } else { k.c.text_base };
    let note_color = if t.done { k.c.text_faint } else { k.c.text_muted };

    let mut info = col()
        .gap(1.0)
        .min_w(0.0)
        .child(text(t.title.clone()).font(k.ty.ui_medium).color(title_color).truncate());
    if !t.note.is_empty() {
        info = info.child(text(t.note.clone()).font(k.ty.text_xsmall).color(note_color).truncate());
    }

    row()
        .key(format!("task-{id}"))
        .w_full()
        .px(16.0)
        .py(10.0)
        .gap(12.0)
        .items_center()
        .hover_fill(k.c.hover)
        .child(
            Checkbox::new(t.done)
                .label(t.title.clone())
                .description(t.note.clone())
                .hide_label()
                .hide_description()
                .content(info)
                .on_toggle(move |s: &mut State| s.toggle(id))
                .build(k)
                .key(format!("check-{id}")),
        )
        .child(el().grow(1.0))
        .child(Badge::new(t.priority.label()).variant(priority_badge(t.priority)).build(k))
        .child(
            IconButton::new(&ic::TRASH)
                .label("Delete task")
                .variant(IconButtonVariant::GhostDanger)
                .help("Delete task")
                .on_press(move |s: &mut State| s.delete(id))
                .build(k)
                .key(format!("delete-{id}")),
        )
}

fn priority_badge(p: Priority) -> BadgeVariant {
    match p {
        Priority::High => BadgeVariant::Danger,
        Priority::Medium => BadgeVariant::Warning,
        Priority::Low => BadgeVariant::Neutral,
    }
}

fn empty_state(s: &State, k: &Kit) -> El {
    let (glyph, title, hint): (&'static Icon, &'static str, &'static str) = if s.tasks.is_empty() {
        (&ic::CHECKLIST, "No tasks yet", "Add your first task below.")
    } else if !s.search.text.trim().is_empty() {
        (&ic::MAGNIFYING_GLASS, "No matching tasks", "Try a different search.")
    } else {
        match s.filter {
            Filter::Active => (&ic::TASK, "Nothing in progress", "All tasks are complete."),
            Filter::Done => (&ic::CIRCLE_CHECK, "Nothing completed yet", "Check off a task to see it here."),
            Filter::All => (&ic::CHECKLIST, "No tasks yet", "Add your first task below."),
        }
    };
    col()
        .key("empty")
        .w_full()
        .grow(1.0)
        .center()
        .gap(6.0)
        .py(36.0)
        .child(icon(glyph, 22.0).color(k.c.icon_faint))
        .child(text(title).font(k.ty.body_medium).color(k.c.text_base))
        .child(text(hint).font(k.ty.text_xsmall).color(k.c.text_muted))
}

fn composer(s: &State, k: &Kit) -> El {
    row()
        .key("composer")
        .w_full()
        .px(16.0)
        .py(12.0)
        .gap(8.0)
        .items_center()
        .border_sides([1.0, 0.0, 0.0, 0.0], k.c.border_weak)
        .child(
            el().grow(1.0).min_w(0.0).child(
                TextInput::new(&s.new_title)
                    .placeholder("Add a task and press Enter…")
                    .label("New task title")
                    .width(None)
                    .on_edit(|s: &mut State| &mut s.new_title)
                    .on_submit(|s: &mut State, tx: &mut Tx| s.add_inline(tx))
                    .build(k)
                    .key("quick-add"),
            ),
        )
        .child(
            Button::new("Add")
                .variant(ButtonVariant::Contrast)
                .disabled(s.new_title.text.trim().is_empty())
                .on_press(|s: &mut State, tx: &mut Tx| s.add_inline(tx))
                .build(k)
                .key("quick-add-btn"),
        )
}

// ---------------------------------------------------------------- 侧栏

fn sidebar(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    col()
        .key("sidebar-scroll")
        .w(296.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(
            col()
                .key("sidebar")
                .w_full()
                .gap(16.0)
                .pb(2.0)
                .child(focus_card(s, k, layer))
                .child(built_with_card(k)),
        )
        .scroll_bar_styled(ScrollBarStyle::scroll_view(k))
}

fn panel_box(k: &Kit, child: El) -> El {
    col()
        .w_full()
        .radius(k.radius.xl)
        .fill(k.c.bg_base)
        .border(1.0, k.c.border_weak)
        .padding(8.0)
        .child(child)
}

fn focus_card(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let select = Select::new("default-priority", &["Low", "Medium", "High"])
        .label("Default priority")
        .appearance(SelectAppearance::Field)
        .control_size(ControlSize::Regular)
        .fill()
        .current(Some(s.default_priority.label()))
        .open(s.priority_open)
        .on_toggle(|s: &mut State| s.priority_open = !s.priority_open)
        .on_close(|s: &mut State| s.priority_open = false)
        .on_choose(|s: &mut State, v: &str, _: &mut Tx| {
            s.default_priority = Priority::from_label(v);
            s.priority_open = false;
        })
        .build(k, layer);

    let body = col()
        .w_full()
        .gap(14.0)
        .pt(4.0)
        .child(select)
        .child(
            col()
                .gap(4.0)
                .w_full()
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .center_y()
                        .child(text("Session length").font(k.ty.small).color(k.c.text_base))
                        .child(el().grow(1.0))
                        .child(text(format!("{:.0} min", s.focus_minutes)).font(k.ty.small).color(k.c.text_muted)),
                )
                .child(
                    Slider::new("focus-minutes", s.focus_minutes)
                        .range(15.0..=90.0)
                        .step(5.0)
                        .fill()
                        .label("Session length")
                        .hide_label()
                        .value_text(format!("{:.0} min", s.focus_minutes))
                        .on_change(|s: &mut State, v, _| s.focus_minutes = v)
                        .build(k),
                ),
        )
        .child(
            Switch::new(s.remind)
                .label("Reminders")
                .description("Session end alerts")
                .control_size(ControlSize::Regular)
                .on_toggle(|s: &mut State| s.remind = !s.remind)
                .build(k),
        );

    panel_box(
        k,
        Card::new()
            .title("Focus session", Some(&ic::OUTLINE_ROTATE_CLOCKWISE))
            .description("Defaults for new tasks")
            .child(body)
            .build(k),
    )
}

fn built_with_card(k: &Kit) -> El {
    const PARTS: [&str; 10] = [
        "Button", "Checkbox", "SegmentedControl", "Select", "Slider", "Switch", "Progress", "Dialog", "Toast",
        "Badge",
    ];
    let badges = row()
        .w_full()
        .flex_wrap()
        .gap(6.0)
        .pt(4.0)
        .children(PARTS.iter().map(|name| Badge::new(*name).variant(BadgeVariant::Subtle).build(k)));
    panel_box(
        k,
        Card::new()
            .title("Built with", Some(&ic::CUBE))
            .description("rune-kit components on this screen")
            .child(badges)
            .build(k),
    )
}

// ---------------------------------------------------------------- 浮层

fn mount_dialog(s: &State, k: &Kit, layer: &mut Vec<El>) {
    let can_create = !s.draft_title.text.trim().is_empty();
    let body = col()
        .w_full()
        .gap(14.0)
        .child(
            Field::new()
                .label("Title")
                .control(
                    TextInput::new(&s.draft_title)
                        .placeholder("What needs to be done?")
                        .label("Title")
                        .width(None)
                        .on_edit(|s: &mut State| &mut s.draft_title)
                        .on_submit(|s: &mut State, _: &mut Tx| s.create_task())
                        .build(k)
                        .key("draft-title"),
                )
                .build(k),
        )
        .child(
            Field::new()
                .label("Notes")
                .control(
                    TextArea::new(&s.draft_note)
                        .placeholder("Optional details")
                        .label("Notes")
                        .rows(3)
                        .width(None)
                        .on_edit(|s: &mut State| &mut s.draft_note)
                        .build(k)
                        .key("draft-notes"),
                )
                .build(k),
        )
        .child(
            Field::new()
                .label("Priority")
                .control(
                    SegmentedControl::new(&["Low", "Medium", "High"], Some(s.draft_priority.index()))
                        .label("Priority")
                        .width(None)
                        .on_pick(|s: &mut State, i, _: &mut Tx| s.draft_priority = Priority::from_index(i))
                        .build(k)
                        .key("draft-priority"),
                )
                .build(k),
        );

    let footer = row()
        .w_full()
        .px(20.0)
        .py(16.0)
        .gap(8.0)
        .justify_end()
        .child(
            Button::new("Cancel")
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut State| s.close_dialog())
                .build(k)
                .key("dialog-cancel"),
        )
        .child(
            Button::new("Create task")
                .variant(ButtonVariant::Contrast)
                .disabled(!can_create)
                .on_press(|s: &mut State, _: &mut Tx| s.create_task())
                .build(k)
                .key("dialog-create"),
        );

    Dialog::new("new-task-dialog", "New task")
        .description("Add a task to your list")
        .width(460.0)
        .fit()
        .body_padded(true)
        .open(s.dialog_open)
        .on_close(|s: &mut State| s.close_dialog())
        .child(body)
        .footer(footer)
        .build(k, layer);
}

fn toast(k: &Kit, notice: &Notice) -> El {
    match notice {
        Notice::Added(title) => Toast::new("task-toast", "Task added")
            .description(title.clone())
            .icon(k, &ic::PLUS)
            .on_close(|s: &mut State| s.notice = None)
            .build(k),
        Notice::Completed(title) => Toast::new("task-toast", "Task completed")
            .description(title.clone())
            .icon(k, &ic::CIRCLE_CHECK_BOLD)
            .on_close(|s: &mut State| s.notice = None)
            .build(k),
        Notice::Deleted { task, .. } => Toast::new("task-toast", "Task deleted")
            .description(task.title.clone())
            .icon(k, &ic::TRASH)
            .on_close(|s: &mut State| s.notice = None)
            .action(k, "Undo", false, |s: &mut State, _: &mut Tx| s.undo_delete())
            .build(k),
        Notice::Assigned(count) => Toast::new("task-toast", "Reviewers updated")
            .description(format!("{count} members assigned"))
            .icon(k, &ic::CIRCLE_CHECK_BOLD)
            .on_close(|s: &mut State| s.notice = None)
            .build(k),
    }
}
