//! Drives the panel when the padding comes from a token: letting go asks whether the change is
//! for this one element or for all of them. Set RUSTLINE_PICTURES to a folder to keep pictures.

#[cfg(not(all(target_os = "macos", debug_assertions)))]
fn main() {
    println!("SKIPPED: needs a Mac and a development build");
}

#[cfg(all(target_os = "macos", debug_assertions))]
fn main() {
    use std::{fs, path::PathBuf, time::SystemTime};

    use gpui::{
        AnyWindowHandle, Modifiers, MouseButton, VisualTestAppContext, point, prelude::*, px, size,
    };
    use one_button::OneButton;

    // A copy of the project where the button's padding reads a token, as a real app's would.
    // The running app was built from the plain number; the editor only reads the files.
    const FILE: &str = "examples/one-button/src/lib.rs";
    const TOKENS: &str = concat!(
        "//! Spacing tokens.\n",
        "pub const SPACE_200: f32 = 16.;\n",
        "pub mod button_small {\n",
        "    pub const LEADING_SPACE: f32 = super::SPACE_200;\n",
        "}\n",
    );
    let project = std::env::temp_dir().join(format!("rustline-token-{}", std::process::id()));
    let copy = project.join(FILE);
    let tokens = project.join("examples/one-button/src/tokens.rs");
    let original = include_str!("../src/lib.rs")
        .replace(".px(px(16.))", ".px(px(crate::tokens::button_small::LEADING_SPACE))");
    fs::create_dir_all(copy.parent().unwrap()).unwrap();
    fs::write(&copy, &original).unwrap();
    fs::write(&tokens, TOKENS).unwrap();
    let app = || fs::read_to_string(&copy).unwrap();
    let defined = || fs::read_to_string(&tokens).unwrap();
    let detached = |n: u16| {
        original.replace("px(crate::tokens::button_small::LEADING_SPACE)", &format!("px({n}.)"))
    };
    let shared = |n: u16| TOKENS.replace("= super::SPACE_200;", &format!("= {n}.;"));

    let mut cx = VisualTestAppContext::new(gpui_platform::current_platform(false));
    let editor = rustline::Editor::new(&project, SystemTime::now(), 16..=48).unwrap();
    cx.update(|cx| rustline::init(editor, cx));
    let window: AnyWindowHandle = cx
        .open_offscreen_window(size(px(960.), px(480.)), |window, cx| {
            rustline::show(window, cx);
            cx.new(|_| OneButton)
        })
        .unwrap()
        .into();
    cx.run_until_parked();

    let pictures = std::env::var_os("RUSTLINE_PICTURES").map(PathBuf::from);
    let draw = |cx: &mut VisualTestAppContext| {
        for _ in 0..2 {
            cx.update_window(window, |_, window, cx| window.draw(cx).clear(cx)).unwrap();
            cx.run_until_parked();
        }
    };
    let picture = |cx: &mut VisualTestAppContext, name: &str| {
        draw(cx);
        let image = cx.capture_screenshot(window).unwrap();
        if let Some(folder) = &pictures {
            image.save(folder.join(format!("{name}.png"))).unwrap();
        }
        image
    };
    let none = Modifiers::default();
    let button = point(px(240.), px(240.));
    let slider = |value: f32| point(px(513. + 415. * (value - 16.) / 32.), px(111.));
    // Save and Reset share the row under the slider, half each. When Save asks, the two
    // answers take the same two places.
    let (left, right) = (614., 826.);
    let drag = |cx: &mut VisualTestAppContext, from: f32, to: f32| {
        cx.simulate_mouse_down(window, slider(from), MouseButton::Left, none);
        cx.simulate_mouse_move(window, slider(to), MouseButton::Left, none);
        draw(cx);
        cx.simulate_mouse_up(window, slider(to), MouseButton::Left, none);
        draw(cx);
    };
    let press = |cx: &mut VisualTestAppContext, x: f32, y: f32| {
        cx.simulate_click(window, point(px(x), px(y)), none);
        draw(cx);
    };

    cx.simulate_mouse_move(window, button, None, none);
    draw(&mut cx);
    cx.simulate_click(window, button, none);
    cx.simulate_mouse_move(window, point(px(40.), px(40.)), None, none);
    picture(&mut cx, "1-token-chosen");

    // Save on a token saves nothing yet. It asks.
    drag(&mut cx, 16., 24.);
    assert_eq!(app(), original, "nothing is saved by letting go");
    press(&mut cx, left, 175.);
    let asked = picture(&mut cx, "2-asked");
    assert_eq!(app(), original, "nothing is saved until the person chooses");
    assert_eq!(defined(), TOKENS);

    press(&mut cx, left, 175.);
    picture(&mut cx, "3-this-one");
    assert_eq!(app(), detached(24), "This one only writes a number in the button's own line");
    assert_eq!(defined(), TOKENS, "and leaves the token alone");

    // Reset puts the token back, and the next Save asks again.
    press(&mut cx, right, 175.);
    assert_eq!(app(), original, "Reset returns the token");
    drag(&mut cx, 16., 20.);
    press(&mut cx, left, 175.);
    let asked_again = picture(&mut cx, "asked-again");
    assert_eq!(app(), original);
    assert!(asked_again != asked, "the question shows the new value");
    press(&mut cx, right, 175.);
    picture(&mut cx, "4-all");
    assert_eq!(defined(), shared(20), "All of them writes the number into the token's own line");
    assert_eq!(app(), original, "and leaves the button reading the token");

    press(&mut cx, right, 175.);
    assert_eq!(defined(), TOKENS, "Reset returns the token's own line too");
    assert_eq!(app(), original);

    fs::remove_dir_all(&project).unwrap();
    println!(
        "PASS: Save on a token asks; This one only writes the line, All of them writes the token, Reset returns both"
    );
}
