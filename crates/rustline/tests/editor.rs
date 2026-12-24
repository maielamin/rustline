#![cfg(debug_assertions)]

use std::{fs, path::PathBuf, time::SystemTime};

use rustline::{Editor, Error, Place};

const APP: &str = "fn view() {\n    div()\n        .id(\"save\")\n        .px(px(8.))\n        .py(px(8.))\n        .child(\"é\");\n}\n";

struct Project(PathBuf);

impl Project {
    fn new(name: &str, text: &str) -> Self {
        let root = std::env::temp_dir().join(format!("rustline-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("app")).unwrap();
        fs::write(root.join("app/main.rs"), text).unwrap();
        Self(root)
    }
    fn editor(&self) -> Editor {
        Editor::new(self.0.join("app"), SystemTime::now(), 0..=100).unwrap()
    }
    fn text(&self) -> String {
        fs::read_to_string(self.0.join("app/main.rs")).unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn place(file: &str, line: usize, column: usize) -> Place {
    Place { file: file.into(), line, column }
}

#[test]
fn ten_changes_then_ten_undos() {
    let project = Project::new("undo", APP);
    let mut editor = project.editor();
    let button = place("main.rs", 2, 5);
    let mut versions = vec![project.text()];
    for pixels in [9, 10, 12, 16, 100, 0, 7, 24, 31, 48] {
        editor.set_side_padding(&button, pixels).unwrap();
        assert_eq!(project.text(), APP.replace(".px(px(8.))", &format!(".px(px({pixels}.))")));
        versions.push(project.text());
    }
    versions.pop();
    while let Some(expected) = versions.pop() {
        editor.undo().unwrap();
        assert_eq!(project.text(), expected);
    }
    assert_eq!(project.text(), APP);
    assert!(!editor.can_undo());
}

#[test]
fn refuses_files_outside_the_project() {
    let project = Project::new("outside", APP);
    let outside = project.0.join("other.rs");
    fs::write(&outside, APP).unwrap();
    std::os::unix::fs::symlink(&outside, project.0.join("app/link.rs")).unwrap();
    let mut editor = project.editor();
    for file in ["../other.rs", "link.rs", outside.to_str().unwrap()] {
        let result = editor.set_side_padding(&place(file, 2, 5), 16);
        assert!(matches!(result, Err(Error::OutsideProject)), "{file}: {result:?}");
    }
    assert_eq!(fs::read_to_string(&outside).unwrap(), APP);
}

#[test]
fn refuses_after_a_hand_edit() {
    let project = Project::new("hand", APP);
    let mut editor = project.editor();
    let button = place("main.rs", 2, 5);
    editor.set_side_padding(&button, 16).unwrap();
    let edited = project.text() + "// a person was here\n";
    fs::write(project.0.join("app/main.rs"), &edited).unwrap();
    assert!(matches!(editor.set_side_padding(&button, 20), Err(Error::FileChanged)));
    assert!(matches!(editor.undo(), Err(Error::FileChanged)));
    assert_eq!(project.text(), edited);
}

#[test]
fn refuses_sizes_outside_the_design_limits() {
    let project = Project::new("limits", APP);
    let mut editor = Editor::new(project.0.join("app"), SystemTime::now(), 16..=48).unwrap();
    let button = place("main.rs", 2, 5);
    for pixels in [0, 15, 49] {
        let result = editor.set_side_padding(&button, pixels);
        assert!(matches!(result, Err(Error::OutsideLimits(_))), "{pixels}: {result:?}");
        assert_eq!(project.text(), APP);
    }
    for pixels in [16, 48] {
        editor.set_side_padding(&button, pixels).unwrap();
    }
}

#[test]
fn refuses_code_newer_than_the_app() {
    let project = Project::new("newer", APP);
    let mut editor = Editor::new(project.0.join("app"), SystemTime::UNIX_EPOCH, 0..=100).unwrap();
    let result = editor.set_side_padding(&place("main.rs", 2, 5), 16);
    assert!(matches!(result, Err(Error::FileChanged)));
    assert_eq!(project.text(), APP);
}

#[test]
fn refuses_what_it_cannot_change_safely() {
    for code in [
        "div().px(px(GAP))",
        "div().px(px(4. + 4.))",
        "div().px_2()",
        "div().px(px(8.)).px(px(9.))",
        "div().px(rems(8.))",
        "div().px(px(8e0))",
    ] {
        let text = format!("fn view() {{ {code}; }}\n");
        let project = Project::new("unsafe", &text);
        let result = project.editor().set_side_padding(&place("main.rs", 1, 13), 16);
        assert!(matches!(result, Err(Error::NoPadding)), "{code}: {result:?}");
        assert_eq!(project.text(), text);
    }
}

#[test]
fn finds_the_right_element_when_an_edit_moves_the_line() {
    let text = "fn view() { div().px(px(8.)).child(div().px(px(8.0))); }\n";
    let project = Project::new("moved", text);
    let mut editor = project.editor();
    editor.set_side_padding(&place("main.rs", 1, 13), 100).unwrap();
    editor.set_side_padding(&place("main.rs", 1, 36), 12).unwrap();
    assert_eq!(project.text(), "fn view() { div().px(px(100.)).child(div().px(px(12.0))); }\n");
}

#[test]
fn keeps_comments_and_spacing_and_drags_back_exactly() {
    let text = concat!(
        "fn view() {\n",
        "    // keep this comment\n",
        "    div() // and this one\n",
        "        .px( px(8.0) )\n",
        "        .py(px(8.));\n",
        "}\n",
    );
    let project = Project::new("round-trip", text);
    let mut editor = project.editor();
    let button = place("main.rs", 3, 5);
    editor.set_side_padding(&button, 24).unwrap();
    assert_eq!(project.text(), text.replace("px( px(8.0) )", "px( px(24.0) )"));
    editor.set_side_padding(&button, 8).unwrap();
    assert_eq!(project.text(), text);
}
