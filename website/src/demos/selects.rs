//! Interactive demos: Select, MultiSelect, Combobox and DatePicker.

use rune::{El, Tx, col, text};
use rune_components::{Combobox, DatePicker, MultiSelect, Select, SelectOption, Theme};

use crate::demos::TODAY;
use crate::state::SiteState;
use crate::ui::demo_card;

const ROLES: [(&str, &str); 8] = [
    ("design", "设计"),
    ("engineering", "工程"),
    ("product", "产品"),
    ("marketing", "市场"),
    ("sales", "销售"),
    ("support", "支持"),
    ("finance", "财务"),
    ("legal", "法务"),
];

const LANGS: [(&str, &str); 6] = [
    ("rust", "Rust"),
    ("ts", "TypeScript"),
    ("go", "Go"),
    ("python", "Python"),
    ("elixir", "Elixir"),
    ("zig", "Zig"),
];

const CITIES: [(&str, &str); 6] = [
    ("berlin", "Berlin"),
    ("lisbon", "Lisbon"),
    ("london", "London"),
    ("tokyo", "Tokyo"),
    ("toronto", "Toronto"),
    ("new-york", "New York"),
];

const SELECT_CODE: &str = r#"Select::new("role", options)
    .label("角色")
    .placeholder("选择角色")
    .selected(Some(s.role.as_str()))
    .open(s.role_open)
    .searchable(&s.query)
    .clearable(true)
    .on_toggle(|s: &mut State| s.role_open = !s.role_open)
    .on_close(|s: &mut State| s.role_open = false)
    .on_choose(|s: &mut State, value, _: &mut Tx| s.role = value.to_owned())
    .build(&theme, &mut layer)"#;

const MULTI_CODE: &str = r#"MultiSelect::new("langs", options, &s.langs)
    .label("语言")
    .open(s.langs_open)
    .searchable(&s.query)
    .clearable()
    .on_change(|s: &mut State, value, selected, _: &mut Tx| {
        if selected { s.langs.push(value.to_owned()); }
        else { s.langs.retain(|v| v != value); }
    })
    .build(&theme, &mut layer)"#;

const COMBO_CODE: &str = r#"Combobox::new("city", &s.city_edit, options)
    .label("城市")
    .placeholder("输入以筛选城市…")
    .selected(Some(s.city.as_str()))
    .open(s.city_open)
    .on_edit(|s: &mut State| &mut s.city_edit)
    .on_choose(|s: &mut State, value, _: &mut Tx| s.city = value.to_owned())
    .build(&theme, &mut layer)"#;

const DATE_CODE: &str = r#"DatePicker::new("due", &s.date_cal, today)
    .label("日期")
    .open(s.date_open)
    .on_state(|s: &mut State| &mut s.date_cal)
    .on_toggle(|s: &mut State| s.date_open = !s.date_open)
    .on_close(|s: &mut State| s.date_open = false)
    .on_select(|s: &mut State, date, _| s.picked = Some(date))
    .on_clear(|s: &mut State| s.picked = None)
    .build(&theme, &mut layer)"#;

fn readout(t: &Theme, key: &'static str, message: String) -> El {
    text(message)
        .font(t.typography.small)
        .color(t.colors.text_muted)
        .key(key)
}

pub fn select(s: &SiteState, t: &Theme, layer: &mut Vec<El>) -> Vec<El> {
    let select = Select::new(
        "demo-role-select",
        ROLES.iter().map(|(value, label)| {
            SelectOption::new(*value, *label).description(format!("{label}团队"))
        }),
    )
    .label("角色")
    .placeholder("选择角色")
    .selected(Some(s.demo.role.as_str()))
    .open(s.demo.role_open)
    .searchable(&s.demo.select_search)
    .clearable(true)
    .popup_width(260.0)
    .on_search_edit(|s: &mut SiteState| &mut s.demo.select_search)
    .on_toggle(|s: &mut SiteState| s.demo.role_open = !s.demo.role_open)
    .on_close(|s: &mut SiteState| s.demo.role_open = false)
    .on_clear(|s: &mut SiteState| {
        s.demo.role.clear();
        s.demo.role_open = false;
        s.demo.select_search.clear();
    })
    .on_choose(|s: &mut SiteState, value, _: &mut Tx| {
        s.demo.role = value.to_owned();
        s.demo.role_open = false;
        s.demo.select_search.clear();
    })
    .build(t, layer);
    let selected = ROLES
        .iter()
        .find(|(v, _)| *v == s.demo.role)
        .map(|(_, l)| *l)
        .unwrap_or("未选择");
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(select)
        .child(readout(
            t,
            "demo-role-value",
            format!("已选角色：{selected}"),
        ));
    vec![demo_card(
        t,
        "select",
        "下拉选择",
        "可搜索、可清除的单选下拉；弹层写入 layer 由 OverlayHost 挂载。",
        preview,
        Some(SELECT_CODE),
    )]
}

pub fn multi_select(s: &SiteState, t: &Theme, layer: &mut Vec<El>) -> Vec<El> {
    let select = MultiSelect::new(
        "demo-lang-select",
        LANGS
            .iter()
            .map(|(value, label)| SelectOption::new(*value, *label)),
        &s.demo.langs,
    )
    .label("语言")
    .placeholder("选择语言")
    .open(s.demo.langs_open)
    .searchable(&s.demo.multi_search)
    .clearable()
    .popup_width(260.0)
    .on_search_edit(|s: &mut SiteState| &mut s.demo.multi_search)
    .on_toggle(|s: &mut SiteState| s.demo.langs_open = !s.demo.langs_open)
    .on_close(|s: &mut SiteState| s.demo.langs_open = false)
    .on_change(|s: &mut SiteState, value, selected, _: &mut Tx| {
        if selected {
            if !s.demo.langs.iter().any(|v| v == value) {
                s.demo.langs.push(value.to_owned());
            }
        } else {
            s.demo.langs.retain(|v| v != value);
        }
    })
    .on_clear(|s: &mut SiteState| s.demo.langs.clear())
    .build(t, layer);
    let summary = if s.demo.langs.is_empty() {
        "未选择".to_owned()
    } else {
        s.demo
            .langs
            .iter()
            .map(|v| {
                LANGS
                    .iter()
                    .find(|(value, _)| value == v)
                    .map(|(_, l)| *l)
                    .unwrap_or(v.as_str())
            })
            .collect::<Vec<_>>()
            .join("、")
    };
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(select)
        .child(readout(
            t,
            "demo-langs-value",
            format!("已选语言：{summary}"),
        ));
    vec![demo_card(
        t,
        "multi-select",
        "多选下拉",
        "多选摘要、搜索筛选与一键清除。",
        preview,
        Some(MULTI_CODE),
    )]
}

pub fn combobox(s: &SiteState, t: &Theme, layer: &mut Vec<El>) -> Vec<El> {
    let combo = Combobox::new(
        "demo-city-combo",
        &s.demo.city_edit,
        CITIES
            .iter()
            .map(|(value, label)| SelectOption::new(*value, *label)),
    )
    .label("城市")
    .placeholder("输入以筛选城市…")
    .selected(Some(s.demo.city.as_str()))
    .open(s.demo.city_open)
    .on_edit(|s: &mut SiteState| &mut s.demo.city_edit)
    .on_change(|s: &mut SiteState, _: &mut Tx| s.demo.city_open = true)
    .on_toggle(|s: &mut SiteState| s.demo.city_open = !s.demo.city_open)
    .on_close(|s: &mut SiteState| s.demo.city_open = false)
    .on_choose(|s: &mut SiteState, value, _: &mut Tx| {
        s.demo.city = value.to_owned();
        let label = CITIES
            .iter()
            .find(|(v, _)| *v == value)
            .map(|(_, l)| *l)
            .unwrap_or(value);
        s.demo.city_edit.replace_text(label);
        s.demo.city_open = false;
    })
    .build(t, layer);
    let chosen = CITIES
        .iter()
        .find(|(v, _)| *v == s.demo.city)
        .map(|(_, l)| *l)
        .unwrap_or("未选择");
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(combo)
        .child(readout(t, "demo-city-value", format!("已选城市：{chosen}")));
    vec![demo_card(
        t,
        "combobox",
        "可输入组合框",
        "输入即筛选候选项，选中后回填到输入框。",
        preview,
        Some(COMBO_CODE),
    )]
}

pub fn date_picker(s: &SiteState, t: &Theme, layer: &mut Vec<El>) -> Vec<El> {
    let trigger = DatePicker::new("demo-date-picker", &s.demo.date_cal, TODAY)
        .label("日期")
        .open(s.demo.date_open)
        .on_state(|s: &mut SiteState| &mut s.demo.date_cal)
        .on_toggle(|s: &mut SiteState| s.demo.date_open = !s.demo.date_open)
        .on_close(|s: &mut SiteState| s.demo.date_open = false)
        .on_select(|s: &mut SiteState, date, _| {
            s.demo.last_action = format!(
                "选择日期：{:04}-{:02}-{:02}",
                date.year, date.month, date.day
            );
        })
        .on_clear(|s: &mut SiteState| s.demo.last_action = "已清除日期".to_owned())
        .build(t, layer);
    let selected = s
        .demo
        .date_cal
        .selected
        .map(|d| format!("{:04}-{:02}-{:02}", d.year, d.month, d.day))
        .unwrap_or_else(|| "未选择".to_owned());
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(trigger)
        .child(readout(
            t,
            "demo-date-value",
            format!("已选日期：{selected}（方向键可在日历中导航）"),
        ));
    vec![demo_card(
        t,
        "date-picker",
        "日期选择",
        "日历弹层支持方向键网格导航、Home/End、PageUp/PageDown，并带清除按钮。",
        preview,
        Some(DATE_CODE),
    )]
}
