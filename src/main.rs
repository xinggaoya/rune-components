//! Rune Tasks：用 rune-kit 组件库搭建的任务管理 demo。
//!
//! ```sh
//! cargo run                                                   # 打开桌面窗口
//! cargo run -- --list-scenes                                  # 列出可用的无头场景
//! cargo run -- --snap out.png --scene light                   # 无头渲染快照
//! cargo run -- --script script.json --frames 60 --strip s.png # 回放输入脚本
//! ```

#![forbid(unsafe_code)]

mod state;
mod theme;
mod transfer;
mod view;

use rune::{AppSpec, KeyEvent, Tx};
use state::{Page, State};

fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    // Ctrl/Cmd+N 打开「新建任务」对话框（脚本与系统事件可能给 Key::Command 或 Key::Text，用 is_command 统一匹配）。
    if ev.is_command('n') && !ev.mods.shift && !ev.mods.alt && !s.dialog_open {
        s.open_dialog(tx);
        return true;
    }
    false
}

fn main() {
    rune::run(AppSpec::<State> {
        fonts: rune_theme_opencode::FONTS,
        families: rune_theme_opencode::FAMILIES,
        scenes: &[
            ("default", |_| {}),
            ("light", |s| s.dark = false),
            ("dialog", |s| {
                s.draft_priority = s.default_priority;
                s.dialog_open = true;
            }),
            ("toast", |s| s.delete(3)),
            ("empty", |s| s.tasks.clear()),
            ("transfer", |s| s.page = Page::Transfer),
            ("transfer-light", |s| {
                s.page = Page::Transfer;
                s.dark = false;
            }),
        ],
        min_size: Some((900.0, 600.0)),
        on_key: Some(on_key),
        ..AppSpec::new("Rune Tasks", (1080.0, 720.0), State::default, view::view)
    });
}
