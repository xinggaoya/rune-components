//! Guide page content, migrated from the previous static website.

/// One content block of a guide section.
pub enum Block {
    Paragraph(&'static str),
    Code {
        title: &'static str,
        code: &'static str,
    },
    Tip(&'static str),
}

pub struct GuideSection {
    pub id: &'static str,
    pub title: &'static str,
    pub blocks: &'static [Block],
}

const CARGO_TOML: &str = r#"[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "0d37cf922cfcb891d4fad74a70f79cd95b99cd72" }
rune-components = { git = "https://github.com/xinggaoya/rune-components", branch = "main" }

# 仅在需要 Theme::from_kit(&Kit) 时添加，开启 kit feature
rune-tokens = { git = "https://github.com/xinggaoya/rune-components", branch = "main", features = ["kit"] }"#;

const CLONE: &str = r#"git clone https://github.com/xinggaoya/rune-components.git
cd rune-components
cargo run -p rune-gallery   # 打开组件画廊
node scripts/website.mjs    # 构建并预览新官网 http://127.0.0.1:4173/"#;

const MINIMAL: &str = r#"use rune::{AppSpec, Cx, El, col, text};
use rune_components::{Button, ButtonVariant, Theme};

#[derive(Default)]
struct App {
    clicks: u32,
}

fn view(s: &App, _cx: &mut Cx<App>) -> El {
    let t = Theme::dark(); // 或 Theme::light()
    col()
        .padding(24.0)
        .gap(12.0)
        .fill(t.colors.canvas)
        .child(text(format!("Clicked {} times", s.clicks)).font(t.typography.body).color(t.colors.text))
        .child(
            Button::new("Click me")
                .variant(ButtonVariant::Primary)
                .on_press(|s: &mut App| s.clicks += 1)
                .build(&t),
        )
}

fn main() {
    rune::run(AppSpec::new("My App", (720.0, 480.0), App::default, view));
}"#;

const THEME: &str = r##"use rune::Color;
use rune_components::tokens::{PaletteSeed, Radius};
use rune_components::Theme;

let mut t = Theme::from_palette(PaletteSeed {
    bg: rune::hex("#080a10").unwrap(),
    fg: rune::hex("#edeff7").unwrap(),
    accent: rune::hex("#5662ee").unwrap(),
});
t.radius = Radius { xs: 4.0, sm: 6.0, md: 8.0, lg: 12.0, xl: 16.0 };
t.labels.close = "关闭".into();          // 内建文案全部可覆盖
t.metrics.button_height.regular = 36.0;  // 控件尺寸经 metrics 覆盖

// 与 rune-kit 互操作（rune-tokens 开启 feature "kit"）
// let t = Theme::from_kit(&kit);"##;

const FORM: &str = r#"use rune::{Tx, col};
use rune_components::{FieldValue, Form, FormActions, FormItem, Rule, TextInput};

let rules = || vec![Rule::required(), Rule::email(), Rule::max_len(80)];

Form::new("signup", &s.form, |s: &mut App| &mut s.form)
    .on_submit(|s: &mut App, tx: &mut Tx| s.submit(tx))
    .child(
        FormItem::new("email", "Email")
            .required(true)
            .help("We only use this for receipts.")
            .rules(rules())
            .value(FieldValue::text(s.email.text.clone()))
            .control(
                TextInput::new(&s.email)
                    .label("Email")
                    .placeholder("name@example.com")
                    .invalid(s.form.is_invalid("email"))
                    .on_edit(|s: &mut App| &mut s.email)
                    .on_blur(|s: &mut App, _: &mut Tx| {
                        s.form.validate_field("email", FieldValue::text(s.email.text.clone()), &rules(), &t.labels);
                    })
                    .on_change(|s: &mut App, _: &mut Tx| {
                        s.form.revalidate_field("email", FieldValue::text(s.email.text.clone()), &rules(), &t.labels);
                    })
                    .build(&t),
            ),
    )
    .footer(FormActions::new("Create account"))
    .build(&t);"#;

const OVERLAYS: &str = r#"use rune::{El, Tx, col};
use rune_components::{Dialog, OverlayHost, Select, SelectOption, ToastRegion};

let mut layer: Vec<El> = Vec::new();

let trigger = Select::new("role", [SelectOption::new("design", "Design"), SelectOption::new("eng", "Engineering")])
    .label("Role")
    .selected(Some(s.role.as_str()))
    .open(s.role_open)
    .searchable(&s.query)
    .on_search_edit(|s: &mut App| &mut s.query)
    .on_toggle(|s: &mut App| s.role_open = !s.role_open)
    .on_close(|s: &mut App| s.role_open = false)
    .on_choose(|s: &mut App, value, _: &mut Tx| { s.role = value.to_owned(); s.role_open = false; })
    .build(&t, &mut layer); // 返回触发器，放在你的布局中

Dialog::new("invite", "Invite teammate")
    .description("They will receive an email invitation.")
    .open(s.invite_open)
    .on_close(|s: &mut App| s.invite_open = false)
    .body_padded(true)
    .child(form_fields)
    .footer(footer_buttons)
    .build(&t, &mut layer);

if let Some(toast) = &s.toast {
    layer.push(ToastRegion::new().toast(toast.build(&t)).build());
}

OverlayHost::new(frame_with_trigger).overlays(layer).build()"#;

const GALLERY: &str = r#"cargo run -p rune-gallery                                        # 桌面窗口
cargo run -p rune-gallery -- --list-scenes                       # 列出无头场景
cargo run -p rune-gallery -- --scene forms --snap forms.png      # 2× 无头快照
cargo run -p rune-gallery -- --scene navigation \
    --script examples/gallery/scripts/navigation.json --tree out.json
node scripts/website.mjs                                         # 构建并预览官网
cargo run -p rune-website                                        # 桌面运行官网
cargo run -p rune-website -- --list-scenes                       # 官网无头场景"#;

const TESTING: &str = r#"cargo test --workspace              # tokens 对比度、icons 校验、FormState/Rule、TableState
cargo check -p rune-tokens --features kit  # rune-kit Kit → Theme
node examples/gallery/check.mjs     # 脚本交互回归 + 结构化断言（需先 build gallery）
cargo test -p rune-website          # 官网目录、路由、指南与 README 一致性
cargo run -p rune-website -- --scene home --snap website-home.png  # 官网无头快照"#;

pub const GUIDE: &[GuideSection] = &[
    GuideSection {
        id: "install",
        title: "安装与依赖",
        blocks: &[
            Block::Paragraph(
                "组件库位于公开仓库 github.com/xinggaoya/rune-components，尚未发布到 crates.io，当前通过 Git 依赖接入（需要 Rust 1.85+ / edition 2024），并与 Rune 本体固定在同一 rev。",
            ),
            Block::Code {
                title: "Cargo.toml",
                code: CARGO_TOML,
            },
            Block::Paragraph(
                "rune-components 已重导出 Theme、icons（图标集）与 tokens（完整 token 模块），一般只需依赖 rune 与 rune-components。生产项目建议把 branch = \"main\" 换成固定的 rev = \"<commit>\"。",
            ),
            Block::Code {
                title: "本地克隆并运行",
                code: CLONE,
            },
        ],
    },
    GuideSection {
        id: "first-component",
        title: "最小示例",
        blocks: &[
            Block::Paragraph(
                "与所有 Rune 应用一样：定义状态、写一个 fn(&State, &mut Cx<State>) -> El 视图、用 AppSpec 启动。组件只是返回 El 的构建器，并只读取 &Theme。",
            ),
            Block::Code {
                title: "src/main.rs",
                code: MINIMAL,
            },
            Block::Tip(
                "三种组件形态：展示 / 操作组件 .build(&theme) -> El；受控组件由应用持有 XxxState 并通过回调修改；浮层组件 .build(&theme, &mut layer) 把弹出层写入层列表，再由 OverlayHost 统一挂载。",
            ),
        ],
    },
    GuideSection {
        id: "theming",
        title: "主题与 Token",
        blocks: &[
            Block::Paragraph(
                "Theme 包含 colors（Palette）、typography、radius、spacing、elevation、motion、metrics 与 labels。所有字段公开，可用结构体更新语法局部覆盖。",
            ),
            Block::Paragraph(
                "入口：Theme::light() / Theme::dark() 是内置 Aurora 主题；Theme::from_palette(PaletteSeed) 由 bg / fg / accent 三个种子色推导整套语义 token；Theme::from_kit(&Kit)（feature kit）把 rune-kit 的 Kit 映射为 Theme；theme.colors.tone(Tone::Success) 解析 Badge / Alert / Toast 等使用的语义色调。",
            ),
            Block::Code {
                title: "自定义主题",
                code: THEME,
            },
            Block::Paragraph(
                "主要语义色角色 —— 表面：canvas · surface · surface_raised · surface_sunken · surface_hover · surface_active · surface_disabled · overlay · hover · active · scrim；文本：text · text_muted · text_subtle · text_disabled · text_on_accent · text_accent；边框：border_subtle · border · border_strong · border_focus · border_disabled；强调：accent · accent_hover · accent_active · accent_soft · accent_soft_hover · selection · track · knob；状态：success · warning · danger · info（各含 fg / bg / border / solid / on_solid）。",
            ),
            Block::Tip(
                "当前官网本身就用 Theme::light() / Theme::dark() 构建，右上角切换主题即可查看全部 token 的实时变化。",
            ),
        ],
    },
    GuideSection {
        id: "forms",
        title: "表单与校验",
        blocks: &[
            Block::Paragraph(
                "表单由应用持有的 FormState 驱动：Form 收集 FormItem 的规则与当前值，在提交时全量校验、写入错误、聚焦并滚动到首个无效字段，并显示 live region 错误汇总。on_submit 仅在全部规则通过后触发。",
            ),
            Block::Code {
                title: "表单：提交 + blur 时机校验",
                code: FORM,
            },
            Block::Paragraph(
                "常用规则：Rule::required / min_len / max_len / email / url / min / max / same_as / pattern / custom，均可用 .message(\"…\") 覆盖默认文案（默认文案来自 theme.labels.error_*）。",
            ),
            Block::Paragraph(
                "常用 FormState 方法：validate_field（校验并标记 touched）、validate_field_in（带跨字段值）、revalidate_field（仅当字段已失焦 / 已有错 / 表单提交过才复验，实现「首次出错后即时复验」）、validate_all、is_invalid / visible_error、set_error（异步 / 服务端错误）、reset。",
            ),
        ],
    },
    GuideSection {
        id: "selects-overlays",
        title: "选择器与浮层",
        blocks: &[
            Block::Paragraph(
                "所有浮层组件把弹出层写入调用方提供的 layer，由 OverlayHost 统一挂载在窗口根部，从而逃逸滚动裁剪并正确排序。弹层自带锚定定位、自动翻转夹紧、点击外部与 Esc 关闭；Dialog / Select / Dropdown 等模态浮层额外提供焦点圈闭与关闭后焦点归还，Popover 默认非模态，可用 .modal(true) 开启焦点圈闭。",
            ),
            Block::Code {
                title: "浮层挂载与 Select / Dialog",
                code: OVERLAYS,
            },
            Block::Tip(
                "触发器 key：Select / MultiSelect / Combobox / Dropdown 返回的触发器默认 key 为 {key}-trigger，请保留它（不要在 .build() 之后覆盖成与组件相同的 key），锚定定位依赖该 key。",
            ),
        ],
    },
    GuideSection {
        id: "gallery",
        title: "Gallery 与快照",
        blocks: &[
            Block::Paragraph(
                "Gallery 覆盖 14 个页面、40 个明暗场景，既是组件展示，也是视觉与交互测试台；新官网（website/ 目录下的 rune-website）则直接使用组件库构建，并提供同样的无头场景能力。",
            ),
            Block::Code {
                title: "Gallery 与官网命令（在仓库根目录下）",
                code: GALLERY,
            },
            Block::Paragraph(
                "场景命名：overview-dark/light、actions*、inputs*、selects*（含三个打开态）、forms*、display*、navigation*、overlays*（含 dialog / popover / dropdown / context / toast 打开态）、primitives*；带 * 的场景均有 -light 变体。官网场景：home、home-light、components、components-light、component-button、component-table、component-icon、guide、guide-light、tokens、tokens-light、not-found。",
            ),
        ],
    },
    GuideSection {
        id: "testing",
        title: "测试与门禁",
        blocks: &[
            Block::Paragraph(
                "统一门禁脚本 bash scripts/check.sh 依次运行单测、kit 互操作检查、全目标检查、Gallery 构建、脚本交互回归与官网校验（cargo test -p rune-website + 无头场景冒烟）。",
            ),
            Block::Code {
                title: "单独运行各层测试",
                code: TESTING,
            },
            Block::Paragraph(
                "测试金字塔：状态机与规则的纯单测 → Gallery 无头交互脚本（--script + --tree 断言）→ 双主题快照 → 官网目录 / 路由 / README 一致性校验。新增组件时的完成定义与流程见 docs/maintenance-plan.md。",
            ),
        ],
    },
    GuideSection {
        id: "deferred",
        title: "暂缓项与边界",
        blocks: &[
            Block::Paragraph(
                "v0.3.0 已按设计文档 §5 落地全部组件行（P0–P3），并持续收口交互细节与动效。以下条目带有明确边界，使用时请留意：",
            ),
            Block::Paragraph(
                "DataGrid：客户端管线（搜索 / 排序 / 聚合 / 分页 / 多选 / 列宽拖拽 / 列设置 / 内联编辑）；列重排、冻结列、导出与服务端查询在路线图中。",
            ),
            Block::Paragraph(
                "RichTextEditor / CodeEditor：前者是基于 Rune 富文本模型（marks / blocks）的所见即所得编辑，需绑定 .rich() 或 from_html 的 TextEdit，表格与嵌入块暂未提供；后者支持行号、语法高亮、自动缩进、Tab / Shift+Tab 行缩进与括号配对，代码折叠与补全在路线图中。",
            ),
            Block::Paragraph(
                "Upload / QRCode / Markdown / Cascader：Upload 的 .pick() 打开系统文件选择器（按 accept 过滤）；QRCode 为字节模式、ECC L、版本 1–6（最多 134 字节）；Markdown 支持标题、列表、引用、表格、代码块与行内样式，不含原始 HTML 与脚注；Cascader 支持多列级联与路径状态（含可搜索）。",
            ),
            Block::Paragraph(
                "Toast / Notification：自动消失由应用配合 Timeout 与 AppSpec::poll 驱动（组件渲染计时进度条）。BackTop：由 ScrollArea::on_scroll 驱动显隐并可用 scroll_to 平滑回顶。LoadingOverlay：延迟由应用状态控制。Charts：Line / Area / Bar 支持悬停十字线 / 高亮带与 tooltip，其余图表为静态矢量渲染，缩放属于后续增强。",
            ),
            Block::Tip("完整边界说明与完成定义见 README.md 与 docs/maintenance-plan.md。"),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guide_has_eight_unique_sections() {
        assert_eq!(GUIDE.len(), 8);
        let mut ids = std::collections::HashSet::new();
        for section in GUIDE {
            assert!(ids.insert(section.id), "duplicate guide id {}", section.id);
            assert!(!section.title.is_empty());
        }
    }

    #[test]
    fn each_section_has_paragraphs_and_codes_exist() {
        let mut code_blocks = 0;
        let mut tips = 0;
        for section in GUIDE {
            let paragraphs = section
                .blocks
                .iter()
                .filter(|b| matches!(b, Block::Paragraph(_)))
                .count();
            assert!(
                paragraphs >= 1,
                "guide section {} has no paragraph",
                section.id
            );
            for block in section.blocks {
                match block {
                    Block::Code { code, .. } => {
                        assert!(
                            !code.trim().is_empty(),
                            "empty code block in {}",
                            section.id
                        );
                        code_blocks += 1;
                    }
                    Block::Tip(text) => {
                        assert!(!text.is_empty());
                        tips += 1;
                    }
                    Block::Paragraph(text) => assert!(!text.is_empty()),
                }
            }
        }
        assert!(
            code_blocks >= 6,
            "expected code samples in the guide, got {code_blocks}"
        );
        assert!(tips >= 3, "expected tips in the guide, got {tips}");
    }

    #[test]
    fn guide_mentions_new_website_commands() {
        let all: String = GUIDE
            .iter()
            .flat_map(|s| s.blocks.iter())
            .map(|b| match b {
                Block::Paragraph(t) | Block::Tip(t) => (*t).to_owned(),
                Block::Code { code, .. } => (*code).to_owned(),
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(all.contains("node scripts/website.mjs"));
        assert!(all.contains("cargo test -p rune-website"));
        assert!(
            !all.contains("sync-assets"),
            "old website sync command must not be referenced"
        );
    }
}
