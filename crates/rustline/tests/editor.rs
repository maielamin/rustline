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

const TOKENS: &str = concat!(
    "//! Spacing tokens.\n",
    "pub const SPACE_200: f32 = 16.;\n",
    "pub mod button_small {\n",
    "    pub const LEADING_SPACE: f32 = super::SPACE_200;\n",
    "}\n",
);
const TOKEN_APP: &str = concat!(
    "mod tokens;\n",
    "fn view() {\n",
    "    div()\n",
    "        .px(px(tokens::button_small::LEADING_SPACE))\n",
    "        .py(px(8.));\n",
    "}\n",
);

fn token_project(name: &str) -> Project {
    let project = Project::new(name, TOKEN_APP);
    fs::write(project.0.join("app/tokens.rs"), TOKENS).unwrap();
    project
}

#[test]
fn reads_a_padding_through_a_token() {
    let project = token_project("read");
    let mut editor = project.editor();
    let button = place("main.rs", 3, 5);
    assert_eq!(editor.side_padding(&button).unwrap(), 16.);
    let token = editor.token(&button).unwrap().unwrap();
    assert_eq!(token.name, "tokens::button_small::LEADING_SPACE");
    assert_eq!(token.file, PathBuf::from("tokens.rs"));
    assert_eq!(token.value, 16.);
    let result = editor.set_side_padding(&button, 24);
    assert!(matches!(result, Err(Error::Token(_))), "a token needs a choice first: {result:?}");
    assert_eq!(project.text(), TOKEN_APP);
}

#[test]
fn detaches_a_token_for_one_element() {
    let project = token_project("detach");
    let mut editor = project.editor();
    let button = place("main.rs", 3, 5);
    editor.detach(&button, 24).unwrap();
    let detached = TOKEN_APP.replace("px(tokens::button_small::LEADING_SPACE)", "px(24.)");
    assert_eq!(project.text(), detached);
    assert_eq!(fs::read_to_string(project.0.join("app/tokens.rs")).unwrap(), TOKENS);
    assert_eq!(editor.token(&button).unwrap(), None, "a number now, not a token");
    editor.set_side_padding(&button, 25).unwrap();
    editor.undo().unwrap();
    editor.undo().unwrap();
    assert_eq!(project.text(), TOKEN_APP);
}

#[test]
fn sets_a_token_for_every_element() {
    let project = token_project("set");
    let mut editor = project.editor();
    let button = place("main.rs", 3, 5);
    editor.set_token(&button, 24).unwrap();
    assert_eq!(project.text(), TOKEN_APP, "the element still reads the token");
    let tokens = fs::read_to_string(project.0.join("app/tokens.rs")).unwrap();
    assert_eq!(
        tokens,
        TOKENS.replace("= super::SPACE_200;", "= 24.;"),
        "the token holds the number"
    );
    assert_eq!(editor.side_padding(&button).unwrap(), 24.);
    editor.set_token(&button, 20).unwrap();
    let tokens = fs::read_to_string(project.0.join("app/tokens.rs")).unwrap();
    assert_eq!(tokens, TOKENS.replace("= super::SPACE_200;", "= 20.;"));
    editor.undo().unwrap();
    editor.undo().unwrap();
    assert_eq!(fs::read_to_string(project.0.join("app/tokens.rs")).unwrap(), TOKENS);
}

#[test]
fn refuses_a_token_it_cannot_follow() {
    let project = token_project("unknown");
    let mut editor = project.editor();
    let button = place("main.rs", 3, 5);
    let sum = TOKENS.replace("SPACE_200: f32 = 16.", "SPACE_200: f32 = 8. * 2.");
    fs::write(project.0.join("app/tokens.rs"), &sum).unwrap();
    assert!(matches!(editor.set_token(&button, 24), Err(Error::UnknownToken(_))));
    let mut strict = Editor::new(project.0.join("app"), SystemTime::now(), 16..=48).unwrap();
    assert!(matches!(strict.detach(&button, 8), Err(Error::OutsideLimits(_))), "limits hold");
    assert!(matches!(strict.set_token(&button, 49), Err(Error::OutsideLimits(_))));
    assert_eq!(project.text(), TOKEN_APP);
    assert_eq!(fs::read_to_string(project.0.join("app/tokens.rs")).unwrap(), sum);

    // Written short, as after a `use`, the name could mean either of two definitions.
    let short = TOKEN_APP.replace("tokens::button_small::LEADING_SPACE", "LEADING_SPACE");
    let project = Project::new("many", &short);
    let two = TOKENS.replace("//! Spacing tokens.", "pub const LEADING_SPACE: f32 = 8.;");
    fs::write(project.0.join("app/tokens.rs"), &two).unwrap();
    let mut editor = project.editor();
    assert!(matches!(editor.set_token(&button, 24), Err(Error::ManyTokens(_))));
    assert!(matches!(editor.side_padding(&button), Err(Error::ManyTokens(_))));
    assert_eq!(project.text(), short);
}

#[test]
fn reset_returns_the_file_and_the_token_as_built() {
    let project = token_project("reset");
    let mut editor = project.editor();
    let button = place("main.rs", 3, 5);
    assert!(!editor.has_changes(&button));
    editor.set_token(&button, 24).unwrap();
    editor.detach(&button, 30).unwrap();
    editor.set_side_padding(&button, 32).unwrap();
    assert!(editor.has_changes(&button));
    editor.reset(&button).unwrap();
    assert_eq!(project.text(), TOKEN_APP);
    assert_eq!(fs::read_to_string(project.0.join("app/tokens.rs")).unwrap(), TOKENS);
    assert!(!editor.has_changes(&button));
    assert!(!editor.can_undo());
}

use rustline::Property;

const ROWS: &str = concat!(
    "mod tokens;\n",
    "fn view() {\n",
    "    div()\n",
    "        .h(px(tokens::button_small::CONTAINER_HEIGHT))\n",
    "        .px(px(16.))\n",
    "        .gap(px(8.))\n",
    "        .rounded(px(12.))\n",
    "        .child(div().rounded_full().px(px(4.)).px(px(5.)));\n",
    "}\n",
);
const ROW_TOKENS: &str = "pub mod button_small {\n    pub const CONTAINER_HEIGHT: f32 = 40.;\n}\n";

fn rows_project(name: &str) -> Project {
    let project = Project::new(name, ROWS);
    fs::write(project.0.join("app/tokens.rs"), ROW_TOKENS).unwrap();
    project
}

#[test]
fn lists_the_properties_an_element_has_in_reading_order() {
    let project = rows_project("rows");
    let mut editor = project.editor();
    let outer = place("main.rs", 3, 5);
    assert_eq!(
        editor.properties(&outer).unwrap(),
        vec![Property::SidePadding, Property::Height, Property::Gap, Property::CornerRadius]
    );
    assert_eq!(editor.value(&outer, Property::Height).unwrap(), 40.);
    assert_eq!(editor.value(&outer, Property::Gap).unwrap(), 8.);
    assert_eq!(editor.value(&outer, Property::CornerRadius).unwrap(), 12.);
    let token = editor.token_of(&outer, Property::Height).unwrap().unwrap();
    assert_eq!(token.name, "tokens::button_small::CONTAINER_HEIGHT");
    // The inner div is fully round, so it has no radius to change, and its padding is set twice.
    let inner = place("main.rs", 8, 16);
    assert_eq!(editor.properties(&inner).unwrap(), vec![]);
    assert!(matches!(editor.value(&inner, Property::SidePadding), Err(Error::NoPadding)));
    assert!(matches!(editor.value(&inner, Property::CornerRadius), Err(Error::NoPadding)));
}

#[test]
fn changes_each_property_on_its_own_line_within_its_own_limits() {
    let project = rows_project("each");
    let mut editor = project.editor();
    let outer = place("main.rs", 3, 5);
    editor.set(&outer, Property::Gap, 12).unwrap();
    editor.set(&outer, Property::CornerRadius, 8).unwrap();
    assert_eq!(
        project.text(),
        ROWS.replace(".gap(px(8.))", ".gap(px(12.))")
            .replace(".rounded(px(12.))", ".rounded(px(8.))")
    );
    // Height comes from a token: Save must ask, and the defaults hold until an app sets limits.
    assert!(matches!(editor.set(&outer, Property::Height, 44), Err(Error::Token(_))));
    assert!(matches!(
        editor.set_token_of(&outer, Property::Height, 60),
        Err(Error::OutsideLimits(_))
    ));
    assert_eq!(editor.limits_of(Property::Height), 32..=56);
    editor.set_token_of(&outer, Property::Height, 44).unwrap();
    assert_eq!(
        fs::read_to_string(project.0.join("app/tokens.rs")).unwrap(),
        ROW_TOKENS.replace("40.", "44.")
    );
    let mut strict = Editor::new(project.0.join("app"), SystemTime::now(), 16..=48)
        .unwrap()
        .with_limits(Property::Gap, 4..=8);
    assert!(matches!(strict.set(&outer, Property::Gap, 12), Err(Error::OutsideLimits(_))));
    assert!(matches!(strict.set(&outer, Property::CornerRadius, 29), Err(Error::OutsideLimits(_))));
    editor.reset(&outer).unwrap();
    assert_eq!(project.text(), ROWS);
    assert_eq!(fs::read_to_string(project.0.join("app/tokens.rs")).unwrap(), ROW_TOKENS);
}
