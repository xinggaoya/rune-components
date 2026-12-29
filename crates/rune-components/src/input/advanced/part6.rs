
#[cfg(test)]
use super::*;

#[cfg(test)]
mod upload_tests {
    use super::*;
    use rune::{Cx, Env, Runtime};
    use rune_tokens::Theme;

    struct UploadState {
        files: Vec<UploadFile>,
        picked: Vec<PathBuf>,
    }

    fn upload_view(s: &UploadState, _: &mut Cx<UploadState>) -> El {
        let t = Theme::dark();
        Upload::new("attachments", &s.files)
            .title("Drop files")
            .accept(["png", "pdf"])
            .pick()
            .on_drop(|s: &mut UploadState, paths, _| s.picked.extend(paths.iter().cloned()))
            .build(&t)
    }

    #[test]
    fn upload_native_picker_feeds_chosen_files_to_on_drop() {
        let mut rt = Runtime::new(
            UploadState { files: Vec::new(), picked: Vec::new() },
            upload_view,
            (600.0, 260.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.click("attachments-browse");
        rt.frame(1.0 / 60.0);
        rt.resolve_file_dialog_files(Some(vec![PathBuf::from("a.png"), PathBuf::from("b.pdf")]))
            .expect("the picker opened a multi-file dialog");
        rt.frame(2.0 / 60.0);
        assert_eq!(rt.state.picked, vec![PathBuf::from("a.png"), PathBuf::from("b.pdf")], "chosen paths flow into on_drop");
    }
}
