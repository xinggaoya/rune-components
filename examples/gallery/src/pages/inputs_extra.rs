//! Inputs+ page: transfer, rating, colour picker, tags, OTP, date/time pickers, cascader,
//! tree select, mentions, upload, shortcut recorder and find bar.

use rune::{Color, El, col, el, row, text};
use rune_components::{
    Calendar, Cascader, CascaderOption, ColorPicker, Date, DatePicker, DateRangePicker, DateTimePicker, FindBar,
    MaskedInput, MentionItem, Mentions, MonthField, MonthPicker, OTPInput, PasswordInput, Rating, SearchInput,
    ShortcutRecorder, TagsInput, Theme, TimePicker, Transfer, TransferItem, TreeSelect, Upload, UploadFile,
    UploadStatus, YearPicker, mention_query, TreeNode,
};

use crate::state::State;
use crate::ui::{caption, columns, page, panel, sample};

fn transfer_items() -> Vec<TransferItem> {
    vec![
        TransferItem::new("maya", "Maya Chen").description("Staff engineer"),
        TransferItem::new("tomas", "Tomas Rivera").description("Designer"),
        TransferItem::new("lena", "Lena Fischer").description("Product manager"),
        TransferItem::new("arjun", "Arjun Patel").description("Engineer"),
        TransferItem::new("bot", "Release bot").description("Automation").disabled(true),
    ]
}

fn cascader_options() -> Vec<CascaderOption> {
    vec![
        CascaderOption::new("asia", "Asia")
            .child(CascaderOption::new("cn", "China").child(CascaderOption::new("sh", "Shanghai")).child(CascaderOption::new("bj", "Beijing")))
            .child(CascaderOption::new("jp", "Japan").child(CascaderOption::new("tk", "Tokyo"))),
        CascaderOption::new("eu", "Europe")
            .child(CascaderOption::new("de", "Germany").child(CascaderOption::new("be", "Berlin")).child(CascaderOption::new("mu", "Munich")))
            .child(CascaderOption::new("pt", "Portugal").child(CascaderOption::new("li", "Lisbon"))),
    ]
}

fn tree_nodes() -> Vec<TreeNode> {
    vec![
        TreeNode::new("design", "Design")
            .child(TreeNode::new("tokens", "Tokens"))
            .child(TreeNode::new("icons", "Icons")),
        TreeNode::new("engineering", "Engineering")
            .child(TreeNode::new("frontend", "Frontend").child(TreeNode::new("web", "Web")).child(TreeNode::new("desktop", "Desktop")))
            .child(TreeNode::new("backend", "Backend")),
    ]
}

fn mentions() -> Vec<MentionItem> {
    vec![
        MentionItem::new("maya", "maya").description("Maya Chen"),
        MentionItem::new("marco", "marco").description("Marco Silva"),
        MentionItem::new("tomas", "tomas").description("Tomas Rivera"),
    ]
}

fn upload_files() -> Vec<UploadFile> {
    vec![
        UploadFile::new("f1", "brief.pdf", UploadStatus::Done).size("1.2 MB"),
        UploadFile::new("f2", "hero.png", UploadStatus::Uploading(0.62)).size("3.4 MB"),
        UploadFile::new("f3", "archive.zip", UploadStatus::Error("File is larger than 10 MB".to_owned())).size("18 MB"),
        UploadFile::new("f4", "notes.md", UploadStatus::Queued).size("4 KB"),
    ]
}

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let x = &s.extra;
    page(
        t,
        "Inputs+",
        "Advanced inputs: transfer, rating, colour, tags, OTP, date & time pickers, cascader and more.",
        vec![
            panel(t, "Transfer", vec![Transfer::new("reviewers", &transfer_items(), &x.transfer).titles("Available", "Reviewers").on_state(|s: &mut State| &mut s.extra.transfer).build(t)]),
            columns(
                panel(t, "Rating & password & search", vec![
                    sample(t, "Rating (half stars, clearable)", Rating::new("score", x.rating, 5).allow_half(true).clearable(true).show_value().on_change(|s: &mut State, value, _| s.extra.rating = value).build(t)),
                    sample(t, "Password with strength meter", PasswordInput::new(&x.pw).label("Password").visible(x.pw_visible).show_strength(true).on_toggle(|s: &mut State| s.extra.pw_visible = !s.extra.pw_visible).on_edit(|s: &mut State| &mut s.extra.pw).build(t)),
                    sample(t, "Search with shortcut hint", SearchInput::new(&x.search_edit).shortcut("cmd+k").width(None).on_edit(|s: &mut State| &mut s.extra.search_edit).build(t)),
                    sample(t, "Masked phone", MaskedInput::new(&x.masked).mask("(999) 999-9999").label("Phone").placeholder("(___) ___-____").on_edit(|s: &mut State| &mut s.extra.masked).build(t)),
                    sample(t, "OTP code", OTPInput::new("otp", &x.otp, 6).label("Verification code").on_edit(|s: &mut State| &mut s.extra.otp).on_complete(|s: &mut State, _code, _| s.extra.otp_verified = true).build(t)),
                ]),
                panel(t, "Color picker", vec![
                    ColorPicker::new("brand", &x.picker).label("Brand colour").presets([Color::srgb(0x5b53e8), Color::srgb(0x0ea5e9), Color::srgb(0x10b981), Color::srgb(0xf59e0b), Color::srgb(0xef4444)]).show_alpha(true).on_state(|s: &mut State| &mut s.extra.picker).build(t),
                ]),
            ),
            columns(
                panel(t, "Tags input", vec![
                    TagsInput::new("topics", &x.tag_list, &x.tag_draft).label("Topics").placeholder("Add a topic…").max(5).on_edit(|s: &mut State| &mut s.extra.tag_draft).on_add(|s: &mut State, tag, _| { if !s.extra.tag_list.iter().any(|t| t == tag) { s.extra.tag_list.push(tag.to_owned()); } }).on_remove(|s: &mut State, tag, _| s.extra.tag_list.retain(|t| t != tag)).build(t),
                ]),
                panel(t, "Shortcut recorder & find bar", vec![
                    sample(t, "Shortcut", ShortcutRecorder::new("shortcut", x.shortcut.as_deref()).recording(x.shortcut_recording).on_start(|s: &mut State| s.extra.shortcut_recording = true).on_change(|s: &mut State, chord, _| { s.extra.shortcut = chord.map(str::to_owned); s.extra.shortcut_recording = false; }).on_clear(|s: &mut State| s.extra.shortcut = None).build(t)),
                    FindBar::new("find", &x.find_edit).matches(x.find_total, x.find_current).on_edit(|s: &mut State| &mut s.extra.find_edit).on_next(|s: &mut State| s.extra.find_current = s.extra.find_current % s.extra.find_total.max(1) + 1).on_prev(|s: &mut State| s.extra.find_current = if s.extra.find_current > 1 { s.extra.find_current - 1 } else { s.extra.find_total }).on_close(|s: &mut State| s.extra.find_total = 0).build(t),
                ]),
            ),
            panel(t, "Month & year pickers", vec![
                row().w_full().gap(24.0).items_start().flex_wrap().child(
                        col().gap(8.0).child(
                            text("Month field").font(t.typography.small_strong).color(t.colors.text),
                        ).child(
                            el().w(220.0).child(
                                MonthField::new("month-field", &x.month_field_state, x.month_field_picked)
                                    .label("Month field")
                                    .placeholder("Select month")
                                    .open(x.month_field_open)
                                    .on_state(|s: &mut State| &mut s.extra.month_field_state)
                                    .on_toggle(|s: &mut State| s.extra.month_field_open = !s.extra.month_field_open)
                                    .on_close(|s: &mut State| s.extra.month_field_open = false)
                                    .on_select(|s: &mut State, y, m, _| {
                                        s.extra.month_field_picked = Some((y, m));
                                        s.extra.month_field_open = false;
                                    })
                                    .on_clear(|s: &mut State| s.extra.month_field_picked = None)
                                    .build(t, layer),
                            ),
                        ).child(
                            text(format!(
                                "Selected: {}",
                                x.month_field_picked
                                    .map(|(y, m)| format!("{y:04}-{m:02}"))
                                    .unwrap_or_else(|| "none".to_owned())
                            ))
                            .font(t.typography.small)
                            .color(t.colors.text_muted),
                        ),
                    ).child(
                        MonthPicker::new("month", &x.month_state, x.month_picked).on_state(|s: &mut State| &mut s.extra.month_state).on_select(|s: &mut State, y, m, _| s.extra.month_picked = Some((y, m))).build(t),
                    ).child(
                        YearPicker::new("year", &x.year_state, x.year_picked).on_state(|s: &mut State| &mut s.extra.year_state).on_select(|s: &mut State, y, _| s.extra.year_picked = Some(y)).build(t),
                    ),
                ]),
            columns(
                panel(t, "Date & time pickers", vec![
                    sample(t, "Date picker", DatePicker::new("due", &x.date_cal, Date { year: 2026, month: 12, day: 28 }).label("Due date").open(x.date_open).on_state(|s: &mut State| &mut s.extra.date_cal).on_toggle(|s: &mut State| s.extra.date_open = !s.extra.date_open).on_close(|s: &mut State| s.extra.date_open = false).build(t, layer)),
                    sample(t, "Date range picker", DateRangePicker::new("range", &x.range_cal, Date { year: 2026, month: 12, day: 28 }).label("Range").open(x.range_open).on_state(|s: &mut State| &mut s.extra.range_cal).on_toggle(|s: &mut State| s.extra.range_open = !s.extra.range_open).on_close(|s: &mut State| s.extra.range_open = false).build(t, layer)),
                    sample(t, "Time picker", TimePicker::new("time", x.time).label("Time").open(x.time_open).on_toggle(|s: &mut State| s.extra.time_open = !s.extra.time_open).on_close(|s: &mut State| s.extra.time_open = false).on_select(|s: &mut State, value, _| { s.extra.time = Some(value); s.extra.time_open = false; }).build(t, layer)),
                    sample(t, "Date & time picker", DateTimePicker::new("dt", &x.dt_cal, Date { year: 2026, month: 12, day: 28 }).label("Starts at").time(x.dt_time).open(x.dt_open).on_state(|s: &mut State| &mut s.extra.dt_cal).on_toggle(|s: &mut State| s.extra.dt_open = !s.extra.dt_open).on_close(|s: &mut State| s.extra.dt_open = false).on_time(|s: &mut State, value, _| s.extra.dt_time = Some(value)).build(t, layer)),
                ]),
                panel(t, "Calendar", vec![Calendar::new("cal", &x.date_cal, Date { year: 2026, month: 12, day: 28 }).on_state(|s: &mut State| &mut s.extra.date_cal).build(t)]),
            ),
            panel(t, "Cascader, tree select & mentions", vec![
                row().w_full().gap(16.0).items_start().flex_wrap().children([
                    sample(t, "Cascader", Cascader::new("region", &cascader_options(), &x.cascader).label("Region").open(x.cascader_open).searchable(&x.cascader_search).on_search_edit(|s: &mut State| &mut s.extra.cascader_search).on_state(|s: &mut State| &mut s.extra.cascader).on_toggle(|s: &mut State| s.extra.cascader_open = !s.extra.cascader_open).on_close(|s: &mut State| { s.extra.cascader_open = false; s.extra.cascader_search.clear(); }).on_change(|s: &mut State, path, _| { s.extra.cascader_search.clear(); s.last_action = format!("Region: {}", path.join(" / ")); }).build(t, layer)).grow(1.0).min_w(220.0),
                    sample(t, "Tree select", TreeSelect::new("category", &tree_nodes(), &x.tree_select).label("Category").open(x.tree_select_open).on_state(|s: &mut State| &mut s.extra.tree_select).on_toggle(|s: &mut State| s.extra.tree_select_open = !s.extra.tree_select_open).on_close(|s: &mut State| s.extra.tree_select_open = false).on_select(|s: &mut State, id, _| { s.extra.tree_select_label = id.to_owned(); }).build(t, layer)).grow(1.0).min_w(220.0),
                    sample(t, "Mentions", Mentions::new("comment", &x.mention_edit, &mentions()).open(x.mention_open).active(x.mention_active).on_edit(|s: &mut State| &mut s.extra.mention_edit).on_change(|s: &mut State, _| s.extra.mention_open = mention_query(&s.extra.mention_edit.text).is_some()).on_active(|s: &mut State, index, _| s.extra.mention_active = index).on_select(|s: &mut State, _index, _| s.extra.mention_open = false).on_close(|s: &mut State| s.extra.mention_open = false).build(t, layer)).grow(1.0).min_w(220.0),
                ]),
            ]),
            panel(t, "Upload", vec![Upload::new("attachments", &upload_files()).title("Drop files to upload").hint("PNG, PDF, ZIP up to 10 MB").accept(["png", "pdf", "zip", "md"]).on_drop(|s: &mut State, paths, _| { s.last_action = format!("Dropped {} file(s)", paths.len()); }).on_remove(|s: &mut State, id, _| s.last_action = format!("Remove {id}")).on_retry(|s: &mut State, id, _| s.last_action = format!("Retry {id}")).pick().build(t)]),
            caption(t, ""),
        ],
    )
}

