//! 自定义主题 "Aurora"：组件只读 `Kit` 里的语义 token，这里从三个种子色推导出整套 token 后，
//! 再钉住品牌色、圆角、字号和控件尺寸。

use std::sync::OnceLock;

use rune::{Color, TextStyle};
use rune_kit::{
    BadgeMetrics, ButtonMetrics, CheckboxColors, DialogMetrics, FieldMetrics, IconButtonMetrics, Kit, PaletteFocus,
    PaletteSeed, PopupRowMetrics, Radius, SegmentedLook, SegmentedMetrics, SwitchLook,
};

fn hex(s: &str) -> Color {
    rune::color::hex(s).expect("valid hex colour")
}

/// 按明暗返回缓存的 `Kit`。
pub fn kit(dark: bool) -> &'static Kit {
    static DARK: OnceLock<Kit> = OnceLock::new();
    static LIGHT: OnceLock<Kit> = OnceLock::new();
    if dark {
        DARK.get_or_init(|| build(true))
    } else {
        LIGHT.get_or_init(|| build(false))
    }
}

fn build(dark: bool) -> Kit {
    // (bg, fg, accent, page, bg_deep, bg_base, layer_01..layer_04)
    let (bg, fg, accent, page, deep, base, l1, l2, l3, l4) = if dark {
        (
            hex("#0e1017"),
            hex("#edeff8"),
            hex("#6d5ef0"),
            hex("#0b0d13"),
            hex("#080a0f"),
            hex("#141826"),
            hex("#1a1f30"),
            hex("#222840"),
            hex("#2b3250"),
            hex("#363e63"),
        )
    } else {
        (
            hex("#f3f4f9"),
            hex("#161925"),
            hex("#5b53e8"),
            hex("#f1f2f8"),
            hex("#e7e9f2"),
            hex("#ffffff"),
            hex("#ffffff"),
            hex("#f4f5fb"),
            hex("#eceef7"),
            hex("#e2e5f1"),
        )
    };

    let mut k = Kit::from_palette_focus(PaletteSeed { bg, fg, accent }, PaletteFocus::Accent);

    // 表面层级：页面最深，面板、卡片、输入框逐级抬升。
    k.c.page = page;
    k.c.bg_deep = deep;
    k.c.bg_base = base;
    k.c.layer_01 = l1;
    k.c.layer_02 = l2;
    k.c.layer_03 = l3;
    k.c.layer_04 = l4;
    k.c.surface_base = l2;
    k.c.surface_weak = l2;
    k.c.surface_raised = l1;
    k.c.surface_raised_base = l1;
    k.c.surface_raised_hover = l2;
    k.c.surface_disabled = l2;

    // 强调色：主按钮、开关、滑杆、复选框统一走 accent。
    k.c.bg_contrast = accent;
    k.c.bg_icon_button_contrast = accent;
    k.c.text_contrast = Color::WHITE;
    k.c.icon_contrast = Color::WHITE;
    k.c.submit_fg = Color::WHITE;
    k.c.submit_icon = Color::WHITE;
    k.c.submit_highlight = Color::WHITE.alpha(0.16);
    k.c.submit_hover = Color::WHITE.alpha(0.10);
    k.c.contrast_hover = Color::WHITE.alpha(0.12);
    k.c.contrast_pressed = Color::WHITE.alpha(0.24);
    k.c.border_active = accent;
    k.c.knob = Color::WHITE;
    k.c.knob_on = Color::WHITE;
    k.c.scrim = Color::BLACK.alpha(if dark { 0.55 } else { 0.35 });
    k.c.bg_button_neutral = l2;

    // 圆角与字号：比默认更圆润，字重略加重。
    k.radius = Radius { xs: 4.0, sm: 6.0, md: 10.0, lg: 12.0, xl: 16.0 };
    let ui = |size: f32, weight: f32, lh: f32| TextStyle::new(size, weight).lh(lh);
    k.ty.ui = ui(13.0, 440.0, 20.0).tracking(-0.02);
    k.ty.ui_medium = ui(13.0, 560.0, 20.0).tracking(-0.02);
    k.ty.ui_compact = ui(13.0, 440.0, 16.0);
    k.ty.small = ui(11.0, 460.0, 14.0).tracking(0.02);
    k.ty.small_medium = ui(11.0, 560.0, 14.0).tracking(0.02);
    k.ty.body = ui(14.0, 420.0, 21.0);
    k.ty.body_medium = ui(14.5, 580.0, 21.0).tracking(-0.05);
    k.ty.text_small = ui(13.0, 420.0, 19.5);
    k.ty.text_small_medium = ui(13.0, 540.0, 19.5);
    k.ty.text_xsmall = ui(12.0, 430.0, 18.0);
    k.ty.text_xsmall_medium = ui(12.0, 540.0, 18.0);
    k.ty.mono = TextStyle::new(12.0, 430.0).mono().lh(18.0);

    // 控件尺寸：常规按钮、图标按钮、输入框、分段控件统一 32pt。
    let mut btn = ButtonMetrics::kit(&k);
    btn.small.height = 28.0;
    btn.small.padding_x = 11.0;
    btn.regular.height = 32.0;
    btn.regular.padding_x = 14.0;
    btn.large.height = 36.0;
    btn.large.padding_x = 16.0;
    k.metrics.button = Some(btn);

    let mut ib = IconButtonMetrics::kit(&k);
    ib.small.size = 28.0;
    ib.regular.size = 32.0;
    ib.large.size = 36.0;
    k.metrics.icon_button = Some(ib);

    let mut field = FieldMetrics::kit(&k);
    field.height = 32.0;
    field.large_height = 36.0;
    field.padding_x = 10.0;
    k.metrics.field = Some(field);

    let mut seg = SegmentedMetrics::kit(&k);
    seg.height = 32.0;
    k.metrics.segmented = Some(seg);
    // 凹槽轨道 + 浮起滑块。
    let mut seg_look = SegmentedLook::recessed(&k);
    seg_look.track_border_width = 0.0;
    if !dark {
        seg_look.track_fill = l3;
        seg_look.indicator_fill = Color::WHITE;
        seg_look.indicator_border_width = 0.5;
        seg_look.indicator_border_color = k.c.border_weak;
    } else {
        seg_look.indicator_border_width = 0.0;
    }
    k.metrics.segmented_look = Some(seg_look);

    // 复选框：选中时 accent 填充 + 白色对勾。
    k.metrics.checkbox = Some(CheckboxColors {
        fill: accent,
        border: accent,
        mark: Color::WHITE,
        unchecked_fill: None,
        unchecked_border: None,
        size: 18.0,
        radius: k.radius.sm,
        border_width: 1.5,
    });

    // 开关去掉高光与旋钮厚度，扁平风格。
    k.metrics.switch_look = Some(SwitchLook::flat(&k));

    // 徽章做成胶囊形。
    k.metrics.badge = Some(BadgeMetrics { height: 20.0, padding_x: 7.0, radius: 999.0, border_width: 1.0 });

    k.metrics.popup_row = Some(PopupRowMetrics { height: 32.0, radius: k.radius.sm, selected_fill: None });

    let mut dialog = DialogMetrics::kit(&k);
    dialog.radius = k.radius.xl;
    dialog.padding = 20.0;
    k.metrics.dialog = Some(dialog);

    k.invalid_text = true;
    k.legible_text()
}
