//! Interactive demos: TextInput, NumberInput, PasswordInput, TagsInput, Checkbox, RadioGroup,
//! Switch, Slider and Rating.

use rune::{El, Orientation, col, text};
use rune_components::{
    Checkbox, CheckboxGroup, NumberInput, PasswordInput, RadioGroup, RadioOption, Rating, Slider,
    Switch, TagsInput, TextInput, Theme,
};
use rune_icons as ic;

use crate::state::SiteState;
use crate::ui::demo_card;

const TEXT_CODE: &str = r#"TextInput::new(&s.search)
    .label("搜索组件")
    .placeholder("例如 Table、DatePicker…")
    .leading_icon(&icons::SEARCH)
    .clearable()
    .on_edit(|s: &mut State| &mut s.search)
    .build(&theme)"#;

const NUMBER_CODE: &str = r#"NumberInput::new(&s.number)
    .label("数量")
    .min(0.0)
    .max(999.0)
    .step(1.0)
    .precision(0)
    .on_edit(|s: &mut State| &mut s.number)
    .build(&theme)"#;

const PASSWORD_CODE: &str = r#"PasswordInput::new(&s.password)
    .label("密码")
    .visible(s.password_visible)
    .show_strength(true)
    .on_toggle(|s: &mut State| s.password_visible = !s.password_visible)
    .on_edit(|s: &mut State| &mut s.password)
    .build(&theme)"#;

const TAGS_CODE: &str = r#"TagsInput::new("topics", &s.tags, &s.draft)
    .label("主题")
    .placeholder("输入后回车添加…")
    .max(5)
    .on_edit(|s: &mut State| &mut s.draft)
    .on_add(|s: &mut State, tag, _| s.tags.push(tag.to_owned()))
    .on_remove(|s: &mut State, tag, _| s.tags.retain(|t| t != tag))
    .build(&theme)"#;

const CHECK_CODE: &str = r#"Checkbox::new(s.remember)
    .label("记住此设备")
    .description("30 天内免验证")
    .on_toggle(|s: &mut State| s.remember = !s.remember)
    .build(&theme)"#;

const RADIO_CODE: &str = r#"RadioGroup::new(
    [
        RadioOption::new("free", "Free"),
        RadioOption::new("pro", "Pro").description("无限项目"),
        RadioOption::new("enterprise", "Enterprise").description("SSO 与审计日志"),
    ],
    Some(s.plan.as_str()),
)
.label("方案")
.on_select(|s: &mut State, value, _| s.plan = value.to_owned())
.build(&theme)"#;

const SWITCH_CODE: &str = r#"Switch::new(s.notify)
    .label("通知")
    .description("产品更新与提示")
    .on_toggle(|s: &mut State| s.notify = !s.notify)
    .build(&theme)"#;

const SLIDER_CODE: &str = r#"Slider::new("volume", s.volume)
    .range(0.0..=100.0)
    .step(5.0)
    .label("音量")
    .show_value()
    .on_change(|s: &mut State, value, _| s.volume = value)
    .build(&theme)"#;

const RATING_CODE: &str = r#"Rating::new("score", s.rating, 5)
    .allow_half(true)
    .clearable(true)
    .show_value()
    .on_change(|s: &mut State, value, _| s.rating = value)
    .build(&theme)"#;

fn readout(t: &Theme, key: &'static str, message: String) -> El {
    text(message)
        .font(t.typography.small)
        .color(t.colors.text_muted)
        .key(key)
}

pub fn text_input(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(
            TextInput::new(&s.demo.search)
                .label("搜索组件")
                .placeholder("例如 Table、DatePicker…")
                .leading_icon(&ic::SEARCH)
                .clearable()
                .on_edit(|s: &mut SiteState| &mut s.demo.search)
                .build(t)
                .key("demo-text-input"),
        )
        .child(readout(
            t,
            "demo-text-value",
            format!("当前值：\"{}\"", s.demo.search.text),
        ));
    vec![demo_card(
        t,
        "text-input",
        "文本输入",
        "受控输入框：前置图标、清除按钮与实时回显。",
        preview,
        Some(TEXT_CODE),
    )]
}

pub fn number_input(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(
            NumberInput::new(&s.demo.number)
                .label("数量")
                .min(0.0)
                .max(999.0)
                .step(1.0)
                .precision(0)
                .width(Some(220.0))
                .on_edit(|s: &mut SiteState| &mut s.demo.number)
                .build(t)
                .key("demo-number-input"),
        )
        .child(readout(
            t,
            "demo-number-value",
            format!("当前值：{}", s.demo.number.text),
        ));
    vec![demo_card(
        t,
        "number-input",
        "数字输入",
        "带步进按钮与范围约束的数值输入。",
        preview,
        Some(NUMBER_CODE),
    )]
}

pub fn password_input(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(
            PasswordInput::new(&s.demo.password)
                .label("密码")
                .visible(s.demo.password_visible)
                .show_strength(true)
                .on_toggle(|s: &mut SiteState| s.demo.password_visible = !s.demo.password_visible)
                .on_edit(|s: &mut SiteState| &mut s.demo.password)
                .build(t)
                .key("demo-password-input"),
        )
        .child(readout(
            t,
            "demo-password-value",
            if s.demo.password_visible {
                "状态：明文显示".to_owned()
            } else {
                "状态：已隐藏".to_owned()
            },
        ));
    vec![demo_card(
        t,
        "password-input",
        "密码输入",
        "显隐切换与四段强度条随输入实时更新。",
        preview,
        Some(PASSWORD_CODE),
    )]
}

pub fn tags_input(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(
            TagsInput::new("demo-topics", &s.demo.tags_list, &s.demo.tags_draft)
                .label("主题")
                .placeholder("输入后回车添加…")
                .max(5)
                .on_edit(|s: &mut SiteState| &mut s.demo.tags_draft)
                .on_add(|s: &mut SiteState, tag, _| {
                    if !s.demo.tags_list.iter().any(|t| t == tag) {
                        s.demo.tags_list.push(tag.to_owned());
                    }
                })
                .on_remove(|s: &mut SiteState, tag, _| s.demo.tags_list.retain(|t| t != tag))
                .build(t)
                .key("demo-tags-input"),
        )
        .child(readout(
            t,
            "demo-tags-value",
            format!("已添加 {} / 5 个主题", s.demo.tags_list.len()),
        ));
    vec![demo_card(
        t,
        "tags-input",
        "标签输入",
        "回车或逗号提交、退格删除末项、自动去重并限制上限。",
        preview,
        Some(TAGS_CODE),
    )]
}

pub fn checkbox(s: &SiteState, t: &Theme) -> Vec<El> {
    let team_count = s.demo.teams.iter().filter(|on| **on).count();
    let preview = col()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(
            Checkbox::new(s.demo.remember)
                .label("记住此设备")
                .description("30 天内免验证")
                .on_toggle(|s: &mut SiteState| s.demo.remember = !s.demo.remember)
                .build(t)
                .key("demo-checkbox"),
        )
        .child(
            CheckboxGroup::new(["设计", "工程", "产品"], &s.demo.teams)
                .label("团队")
                .select_all(true)
                .on_change(|s: &mut SiteState, next| s.demo.teams = next.to_vec())
                .build(t)
                .key("demo-checkbox-group"),
        )
        .child(readout(
            t,
            "demo-checkbox-value",
            format!(
                "记住设备：{} · 已选团队 {} 个",
                if s.demo.remember { "是" } else { "否" },
                team_count
            ),
        ));
    vec![demo_card(
        t,
        "checkbox",
        "复选框",
        "单个开关、带全选的分组，以及不确定态与禁用态。",
        preview,
        Some(CHECK_CODE),
    )]
}

pub fn radio_group(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(14.0)
        .items_start()
        .child(
            RadioGroup::new(
                [
                    RadioOption::new("free", "Free"),
                    RadioOption::new("pro", "Pro").description("无限项目"),
                    RadioOption::new("enterprise", "Enterprise").description("SSO 与审计日志"),
                ],
                Some(s.demo.plan.as_str()),
            )
            .label("方案")
            .on_select(|s: &mut SiteState, value, _| s.demo.plan = value.to_owned())
            .build(t)
            .key("demo-radios"),
        )
        .child(
            RadioGroup::new(
                [
                    RadioOption::new("monthly", "按月"),
                    RadioOption::new("yearly", "按年").description("省 20%"),
                    RadioOption::new("lifetime", "买断").disabled(true),
                ],
                Some(s.demo.billing.as_str()),
            )
            .label("计费周期")
            .orientation(Orientation::Horizontal)
            .on_select(|s: &mut SiteState, value, _| s.demo.billing = value.to_owned())
            .build(t)
            .key("demo-radios-billing"),
        )
        .child(readout(
            t,
            "demo-radio-value",
            format!("方案：{} · 周期：{}", s.demo.plan, s.demo.billing),
        ));
    vec![demo_card(
        t,
        "radio",
        "单选组",
        "纵向与横向两种排布，可带说明与禁用项。",
        preview,
        Some(RADIO_CODE),
    )]
}

pub fn switch(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(
            Switch::new(s.demo.notify)
                .label("通知")
                .description("产品更新与提示")
                .on_toggle(|s: &mut SiteState| s.demo.notify = !s.demo.notify)
                .build(t)
                .key("demo-switch"),
        )
        .child(Switch::new(false).label("禁用开关").disabled(true).build(t))
        .child(readout(
            t,
            "demo-switch-value",
            format!("通知：{}", if s.demo.notify { "开启" } else { "关闭" }),
        ));
    vec![demo_card(
        t,
        "switch",
        "开关",
        "滑块弹簧位移与受控状态。",
        preview,
        Some(SWITCH_CODE),
    )]
}

pub fn slider(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(
            Slider::new("demo-volume", s.demo.volume)
                .range(0.0..=100.0)
                .step(5.0)
                .label("音量")
                .show_value()
                .width(Some(340.0))
                .on_change(|s: &mut SiteState, value, _| s.demo.volume = value)
                .build(t)
                .key("demo-slider"),
        )
        .child(readout(
            t,
            "demo-slider-value",
            format!("当前音量：{:.0}", s.demo.volume),
        ));
    vec![demo_card(
        t,
        "slider",
        "滑块",
        "悬停或拖动时在上方显示数值气泡。",
        preview,
        Some(SLIDER_CODE),
    )]
}

pub fn rating(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(
            Rating::new("demo-rating", s.demo.rating, 5)
                .allow_half(true)
                .clearable(true)
                .show_value()
                .on_change(|s: &mut SiteState, value, _| s.demo.rating = value)
                .build(t)
                .key("demo-rating"),
        )
        .child(readout(
            t,
            "demo-rating-value",
            format!("当前评分：{:.1}", s.demo.rating),
        ));
    vec![demo_card(
        t,
        "rating",
        "评分",
        "支持半星与再次点击清除。",
        preview,
        Some(RATING_CODE),
    )]
}
