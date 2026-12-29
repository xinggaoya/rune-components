
#[cfg(test)]
use super::*;

#[cfg(test)]
mod editor_tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime};

    struct EditorState {
        code: TextEdit,
    }

    fn editor_view(s: &EditorState, _: &mut Cx<EditorState>) -> El {
        let t = Theme::dark();
        col().key("root").size(600.0, 300.0).child(
            CodeEditor::new("code", &s.code, "rust")
                .height(240.0)
                .on_edit(|s: &mut EditorState| &mut s.code)
                .build(&t),
        )
    }

    fn press(rt: &mut Runtime<EditorState>, t: &mut f64, key: Key, mods: Mods) {
        rt.key(KeyEvent { key, mods });
        for _ in 0..2 {
            *t += 1.0 / 60.0;
            rt.frame(*t);
        }
    }

    fn type_text(rt: &mut Runtime<EditorState>, t: &mut f64, text: &str) {
        for ch in text.chars() {
            press(rt, t, Key::Text(ch.to_string()), Mods::NONE);
        }
    }

    #[test]
    fn code_editor_auto_indents_expands_braces_and_pairs_brackets() {
        let mut rt = Runtime::new(EditorState { code: TextEdit::new("fn main() {}") }, editor_view, (600.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let input_path = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("input")).expect("code input").path;
        rt.click(&input_path);
        rt.frame(0.02);
        rt.update(|s, _| s.code.set_caret(11));
        rt.frame(0.03);
        let mut t = 0.03;
        press(&mut rt, &mut t, Key::Enter, Mods::NONE);
        assert_eq!(rt.state.code.text, "fn main() {\n    \n}", "Enter expands a brace pair into an indented block");
        assert_eq!(rt.state.code.range(), (16, 16), "the caret lands on the indented middle line");

        type_text(&mut rt, &mut t, "let v = (");
        assert_eq!(rt.state.code.text, "fn main() {\n    let v = ()\n}", "an opening bracket closes itself");
        type_text(&mut rt, &mut t, "1");
        type_text(&mut rt, &mut t, ");");
        assert_eq!(rt.state.code.text, "fn main() {\n    let v = (1);\n}", "typing the closer steps over the auto-paired one");

        press(&mut rt, &mut t, Key::Enter, Mods::NONE);
        assert_eq!(rt.state.code.text, "fn main() {\n    let v = (1);\n    \n}", "Enter keeps the line's indentation");
    }

    #[test]
    fn code_key_indents_and_outdents_selected_lines() {
        let mut edit = TextEdit::new("a\nb\nc");
        edit.set_selection(0, 3);
        assert!(code_key(&mut edit, &KeyEvent { key: Key::Tab, mods: Mods::NONE }, 2));
        assert_eq!(edit.text, "  a\n  b\nc");
        assert_eq!(edit.range(), (0, 7), "the selection still covers the indented lines");
        assert!(code_key(&mut edit, &KeyEvent { key: Key::Tab, mods: Mods::SHIFT }, 2));
        assert_eq!(edit.text, "a\nb\nc");

        let mut edit = TextEdit::new("    x");
        edit.set_caret(5);
        assert!(code_key(&mut edit, &KeyEvent { key: Key::Tab, mods: Mods::SHIFT }, 4));
        assert_eq!(edit.text, "x");
        assert_eq!(edit.range(), (1, 1), "the caret follows the removed indent");

        let mut edit = TextEdit::new("x");
        edit.set_caret(0);
        assert!(code_key(&mut edit, &KeyEvent { key: Key::Tab, mods: Mods::NONE }, 4));
        assert_eq!(edit.text, "    x");
        assert!(!code_key(&mut edit, &KeyEvent { key: Key::Tab, mods: Mods::CTRL }, 4), "command chords stay with the app");
    }
}

#[cfg(test)]
mod rich_text_tests {
    use super::*;

    #[test]
    fn rich_text_toolbar_toggles_marks_and_blocks_without_markup() {
        let mut edit = TextEdit::new("hello world").rich();
        edit.set_selection(0, 5);
        RichTextAction::Bold.apply(&mut edit);
        assert!(edit.has_mark(&Mark::Bold));
        assert!(RichTextAction::Bold.is_active(&edit));
        RichTextAction::Underline.apply(&mut edit);
        assert!(edit.has_mark(&Mark::Underline));
        RichTextAction::Bold.apply(&mut edit);
        assert!(!edit.has_mark(&Mark::Bold), "toggling again removes the mark");

        edit.set_caret(8);
        RichTextAction::Heading.apply(&mut edit);
        assert!(matches!(edit.current_block(), Block::Heading(_)));
        assert!(RichTextAction::Heading.is_active(&edit));
        RichTextAction::Quote.apply(&mut edit);
        assert_eq!(edit.current_block(), Block::Quote);
        assert!(RichTextAction::Quote.is_active(&edit));
        assert!(!RichTextAction::Heading.is_active(&edit));
        RichTextAction::BulletList.apply(&mut edit);
        assert!(RichTextAction::BulletList.is_active(&edit));
        RichTextAction::BulletList.apply(&mut edit);
        assert_eq!(edit.current_block(), Block::Paragraph, "toggling a block again returns to a paragraph");
        assert_eq!(edit.text, "hello world", "formatting never inserts markup into the text");
    }

    #[test]
    fn rich_text_loaded_from_html_exports_back() {
        let edit = TextEdit::from_html("<h2>Title</h2><p><b>Bold</b> and <i>italic</i> with <a href=\"https://example.com\">link</a></p><ul><li>item</li></ul>");
        assert!(edit.is_rich());
        assert_eq!(edit.text, "Title\nBold and italic with link\nitem");
        let html = edit.to_html();
        assert!(html.contains("<strong>Bold</strong>"), "bold mark survives the round trip: {html}");
        assert!(html.contains("<em>italic</em>"), "italic mark survives: {html}");
        assert!(html.contains("<a href=\"https://example.com\">link</a>"), "link survives: {html}");
    }
}

#[cfg(test)]
mod polish_tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    struct Cut {
        playhead: f32,
    }

    fn timeline_view(s: &Cut, _: &mut Cx<Cut>) -> El {
        let t = Theme::dark();
        let clips = [TimelineClip::new("a", 0, 0.0, 3.0, "Intro"), TimelineClip::new("b", 0, 4.0, 2.0, "Outro")];
        col().key("root").size(520.0, 240.0).padding(16.0).child(
            TimelineEditor::new("tl", &clips, 10.0)
                .tracks(["Video"])
                .playhead(s.playhead)
                .zoom(20.0)
                .on_seek(|s: &mut Cut, secs, _| s.playhead = secs)
                .build(&t),
        )
    }

    #[test]
    fn timeline_ruler_click_and_drag_seeks() {
        let mut rt = Runtime::new(Cut { playhead: 0.0 }, timeline_view, (520.0, 240.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let seek = rt.presented("tl-seek").expect("ruler seek strip").0;
        let cy = seek[1] + seek[3] * 0.5;
        let two_secs = seek[0] + 40.0;
        rt.pointer_move(two_secs, cy);
        rt.pointer_down(two_secs, cy);
        rt.pointer_up(two_secs, cy);
        rt.frame(2.0 / 60.0);
        rt.frame(3.0 / 60.0);
        assert!((rt.state.playhead - 2.0).abs() < 0.3, "clicking the ruler seeks: {}", rt.state.playhead);

        rt.pointer_move(two_secs, cy);
        rt.pointer_down(two_secs, cy);
        rt.pointer_move(seek[0] + 120.0, cy);
        rt.frame(4.0 / 60.0);
        rt.pointer_up(seek[0] + 120.0, cy);
        rt.frame(5.0 / 60.0);
        rt.frame(6.0 / 60.0);
        assert!((rt.state.playhead - 6.0).abs() < 0.3, "dragging the ruler scrubs: {}", rt.state.playhead);
        let cap = rt.presented("tl-playhead-cap").expect("playhead cap").0;
        assert!(
            (cap[0] + cap[2] * 0.5 - (seek[0] + 120.0)).abs() < 2.0,
            "the playhead cap follows the seek: cap {cap:?}, seek {seek:?}"
        );
    }

    struct View {
        zoom: f32,
        pan: [f32; 2],
    }

    fn media_view(s: &View, _: &mut Cx<View>) -> El {
        let t = Theme::dark();
        col().key("root").size(460.0, 280.0).padding(16.0).child(
            MediaViewer::new("mv", el().size(160.0, 100.0).fill(t.colors.accent_soft))
                .height(160.0)
                .zoom(s.zoom)
                .pan(s.pan[0], s.pan[1])
                .on_zoom(|s: &mut View, zoom, _| s.zoom = zoom)
                .on_pan(|s: &mut View, x, y, _| s.pan = [x, y])
                .on_reset(|s: &mut View, _| {
                    s.zoom = 1.0;
                    s.pan = [0.0, 0.0];
                })
                .build(&t),
        )
    }

    #[test]
    fn media_viewer_reset_restores_zoom_and_pan() {
        let mut rt = Runtime::new(View { zoom: 2.0, pan: [24.0, -12.0] }, media_view, (460.0, 280.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.click("mv-zoom-reset");
        rt.frame(0.05);
        assert_eq!((rt.state.zoom, rt.state.pan), (1.0, [0.0, 0.0]), "the reset button restores zoom and pan");

        rt.update(|s, _| {
            s.zoom = 1.5;
            s.pan = [10.0, 6.0];
        });
        rt.frame(0.1);
        let vp = rt.presented("mv-viewport").expect("viewport").0;
        let (x, y) = (vp[0] + vp[2] * 0.5, vp[1] + vp[3] * 0.5);
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.13);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.16);
        assert_eq!((rt.state.zoom, rt.state.pan), (1.0, [0.0, 0.0]), "double-clicking the stage resets zoom and pan");
    }
}
