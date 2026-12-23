//! Drives the example in a hidden window: click the button, drag, save, undo.
//! Set RUSTLINE_PICTURES to a folder to keep pictures.

#[cfg(not(all(target_os = "macos", debug_assertions)))]
fn main() {
    println!("SKIPPED: needs a Mac and a development build");
}

#[cfg(all(target_os = "macos", debug_assertions))]
fn main() {
    use std::{
        fs,
        path::PathBuf,
        time::{Instant, SystemTime},
    };

    use gpui::{
        AnyWindowHandle, Modifiers, MouseButton, VisualTestAppContext, point, prelude::*, px, size,
    };
    use one_button::OneButton;

    // Work on a copy, so the test never changes the real file.
    const FILE: &str = "examples/one-button/src/lib.rs";
    let project = std::env::temp_dir().join(format!("rustline-visual-{}", std::process::id()));
    let copy = project.join(FILE);
    let original = include_str!("../src/lib.rs");
    fs::create_dir_all(copy.parent().unwrap()).unwrap();
    fs::write(&copy, original).unwrap();
    let saved = || fs::read_to_string(&copy).unwrap();
    let with = |n: u16| original.replace(".px(px(8.))", &format!(".px(px({n}.))"));

    let mut cx = VisualTestAppContext::new(gpui_platform::current_platform(false));
    let editor = rustline::Editor::new(&project, SystemTime::now()).unwrap();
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
    // A hidden window has no screen to redraw for, so ask for each frame.
    // Two frames: the first can set up a change that the second one shows.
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
    // The slider runs from 0 to 48 px across the panel, which starts at x = 480.
    let slider = |value: f32| point(px(513. + 415. * value / 48.), px(94.));

    picture(&mut cx, "1-choose");
    cx.simulate_mouse_move(window, button, None, none);
    draw(&mut cx);
    cx.simulate_click(window, button, none);
    let before = picture(&mut cx, "2-chosen");

    cx.simulate_mouse_down(window, slider(8.), MouseButton::Left, none);
    let mut slowest = 0;
    for value in 9..=24 {
        let started = Instant::now();
        cx.simulate_mouse_move(window, slider(value as f32), MouseButton::Left, none);
        draw(&mut cx);
        slowest = slowest.max(started.elapsed().as_millis());
    }
    assert_eq!(saved(), original, "nothing is saved during a drag");
    let during = picture(&mut cx, "3-dragging");
    assert!(before != during, "the button should move during a drag");

    cx.simulate_mouse_up(window, slider(24.), MouseButton::Left, none);
    picture(&mut cx, "4-saved");
    assert_eq!(saved(), with(24), "letting go saves one number");

    let press = |cx: &mut VisualTestAppContext, x: f32, y: f32| {
        cx.simulate_click(window, point(px(x), px(y)), none);
        draw(cx);
    };
    let (less, more, undo) = (546., 625., 706.);
    press(&mut cx, more, 169.);
    assert_eq!(saved(), with(25), "More adds one");
    press(&mut cx, less, 169.);
    press(&mut cx, less, 169.);
    assert_eq!(saved(), with(23), "Less takes one away");
    for _ in 0..4 {
        press(&mut cx, undo, 169.);
    }
    assert_eq!(saved(), original, "Undo returns to the start");
    let undone = picture(&mut cx, "5-undone");
    assert!(before == undone, "the button should return to its first size");

    // The background has no padding, so there is nothing to change.
    press(&mut cx, 720., 279.);
    cx.simulate_mouse_move(window, point(px(40.), px(40.)), None, none);
    draw(&mut cx);
    press(&mut cx, 40., 40.);
    picture(&mut cx, "6-nothing");
    assert_eq!(saved(), original);

    fs::remove_dir_all(&project).unwrap();
    assert!(slowest <= 100, "a drag step took {slowest} ms");
    println!("PASS: choose, drag, save, Less, More and Undo. Slowest drag step: {slowest} ms");
}
