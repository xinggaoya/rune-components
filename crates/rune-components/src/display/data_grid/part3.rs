
#[cfg(test)]
use super::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::table::TableAggregate;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime};

    #[derive(Clone)]
    struct Row {
        id: String,
        name: String,
        role: String,
        team: String,
    }

    struct GridApp {
        grid: DataGridState,
        rows: Vec<Row>,
    }

    fn grid_view(s: &GridApp, _: &mut Cx<GridApp>) -> El {
        DataGrid::new("grid", &s.grid, &s.rows)
            .columns([
                DataGridColumn::new("name", "Name", |r: &Row| r.name.clone()).width(120.0).editable(true).footer(TableAggregate::Count),
                DataGridColumn::new("role", "Role", |r: &Row| r.role.clone()).width(120.0).editable(true),
                DataGridColumn::new("team", "Team", |r: &Row| r.team.clone()).editable(true),
            ])
            .row_key(|r: &Row| r.id.clone())
            .resizable(true)
            .on_column_resize(|s: &mut GridApp, column, width, _| match width {
                Some(w) => s.grid.set_column_width(column, w),
                None => s.grid.reset_column_width(column),
            })
            .on_column_settings(|s: &mut GridApp, action, _| match action {
                DataGridColumnAction::ToggleVisible(column) => s.grid.toggle_column(&column),
                DataGridColumnAction::MoveColumn(column, delta) => s.grid.move_column(&column, delta),
                DataGridColumnAction::SetMenuOpen(open) => s.grid.set_columns_open(open),
            })
            .editing(
                |s: &mut GridApp| &mut s.grid,
                |s, row, column, value, _tx| {
                    if let Some(r) = s.rows.iter_mut().find(|r| r.id == row) {
                        match column {
                            "name" => r.name = value.to_owned(),
                            "role" => r.role = value.to_owned(),
                            "team" => r.team = value.to_owned(),
                            _ => {}
                        }
                    }
                },
            )
            .build(&Theme::dark())
    }

    fn app() -> GridApp {
        GridApp {
            grid: DataGridState::new(),
            rows: vec![
                Row { id: "a".into(), name: "Ada".into(), role: "Engineer".into(), team: "Core".into() },
                Row { id: "b".into(), name: "Ben".into(), role: "Designer".into(), team: "Design".into() },
            ],
        }
    }

    fn frames(rt: &mut Runtime<GridApp>, t: &mut f64, n: usize) {
        for _ in 0..n {
            *t += 1.0 / 60.0;
            rt.frame(*t);
        }
    }

    #[test]
    fn column_settings_opens_toggles_visibility_and_collapses() {
        let mut rt = Runtime::new(app(), grid_view, (700.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let mut t = 0.0;
        frames(&mut rt, &mut t, 2);
        assert!(rt.presented("grid-columns-panel-host").expect("panel host").0[3] < 1.0, "panel starts collapsed");

        rt.click("grid-columns-toggle");
        frames(&mut rt, &mut t, 50);
        assert!(rt.state.grid.columns_open(), "the columns button expands the panel");
        let height = rt.presented("grid-columns-panel-host").expect("panel host").0[3];
        assert!(height > 20.0, "the panel animates to its content height: {height}");

        rt.click("grid-column-role");
        frames(&mut rt, &mut t, 3);
        assert!(rt.state.grid.is_column_hidden("role"), "the checkbox hides the column");
        assert!(rt.presented("grid-sort-role").is_none(), "the hidden column leaves the header");

        rt.click("grid-columns-toggle");
        frames(&mut rt, &mut t, 60);
        assert!(!rt.state.grid.columns_open(), "the columns button collapses the panel");
        assert!(rt.presented("grid-columns-panel-host").expect("panel host").0[3] < 1.0, "the panel collapses back to zero height");
    }

    #[test]
    fn column_resize_drag_shows_a_guide_and_commits_the_width() {
        let mut rt = Runtime::new(app(), grid_view, (700.0, 300.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        frames(&mut rt, &mut t, 2);
        let handle = rt.presented("grid-resize-name").expect("name resize handle").0;
        let (hx, hy) = (handle[0] + handle[2] * 0.5, handle[1] + handle[3] * 0.5);
        let role_before = rt.presented("grid-edit-a-role").expect("role cell").0;
        rt.pointer_move(hx, hy);
        frames(&mut rt, &mut t, 2);
        rt.pointer_down(hx, hy);
        rt.pointer_move(hx + 30.0, hy);
        frames(&mut rt, &mut t, 2);
        let (_, guide_op) = rt.presented("grid-resize-guide-name").expect("resize guide");
        assert!(guide_op > 0.9, "the live guide shows while dragging: {guide_op}");
        rt.pointer_move(hx + 60.0, hy);
        frames(&mut rt, &mut t, 2);
        rt.pointer_up(hx + 60.0, hy);
        frames(&mut rt, &mut t, 3);
        assert_eq!(rt.state.grid.column_width("name"), Some(180.0), "the drag commits 120 + 60 pt");
        assert!(rt.presented("grid-resize-guide-name").expect("resize guide").1 < 0.05, "the guide hides on release");
        let role_after = rt.presented("grid-edit-a-role").expect("role cell").0;
        assert!((role_after[0] - role_before[0] - 60.0).abs() < 1.0, "the following column shifts by the dragged width: {role_before:?} -> {role_after:?}");
    }

    #[test]
    fn inline_editing_commits_cancels_and_tabs_between_cells() {
        let mut rt = Runtime::new(app(), grid_view, (700.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let mut t = 0.0;
        frames(&mut rt, &mut t, 2);

        rt.click("grid-edit-a-name");
        frames(&mut rt, &mut t, 2);
        assert_eq!(rt.state.grid.editing(), Some(("a", "name")));
        assert_eq!(rt.presented_focus_key(), Some("grid-cell-edit"), "the editor takes focus");
        assert_eq!(rt.state.grid.edit().selected(), "Ada", "the seeded value is selected");
        for ch in "Grace".chars() {
            rt.key(KeyEvent { key: Key::Text(ch.to_string()), mods: Mods::NONE });
            frames(&mut rt, &mut t, 1);
        }
        assert_eq!(rt.state.grid.edit().text, "Grace", "typing replaces the selected value");
        rt.key(KeyEvent { key: Key::Enter, mods: Mods::NONE });
        frames(&mut rt, &mut t, 2);
        assert_eq!(rt.state.rows[0].name, "Grace", "Enter commits the draft");
        assert_eq!(rt.state.grid.editing(), None);
        assert!(rt.presented("grid-edit-a-name").is_some(), "the cell returns to its display button");

        rt.click("grid-edit-a-role");
        frames(&mut rt, &mut t, 2);
        rt.key(KeyEvent { key: Key::Text("X".to_string()), mods: Mods::NONE });
        frames(&mut rt, &mut t, 1);
        rt.key(KeyEvent { key: Key::Escape, mods: Mods::NONE });
        frames(&mut rt, &mut t, 2);
        assert_eq!(rt.state.rows[0].role, "Engineer", "Escape discards the draft");
        assert_eq!(rt.state.grid.editing(), None);

        rt.click("grid-edit-a-role");
        frames(&mut rt, &mut t, 2);
        rt.key(KeyEvent { key: Key::Tab, mods: Mods::NONE });
        frames(&mut rt, &mut t, 2);
        assert_eq!(rt.state.grid.editing(), Some(("a", "team")), "Tab commits and moves to the next editable cell");
        assert_eq!(rt.presented_focus_key(), Some("grid-cell-edit"), "the next editor takes focus");
        assert_eq!(rt.state.grid.edit().selected(), "Core");
        rt.key(KeyEvent { key: Key::Tab, mods: Mods::SHIFT });
        frames(&mut rt, &mut t, 2);
        assert_eq!(rt.state.grid.editing(), Some(("a", "role")), "Shift+Tab moves back to the previous editable cell");
        assert_eq!(rt.state.grid.edit().selected(), "Engineer");
    }
}
