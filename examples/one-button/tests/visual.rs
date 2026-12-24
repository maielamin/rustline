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
    let with = |n: u16| original.replace(".px(px(16.))", &format!(".px(px({n}.))"));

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
    // The app's half of a picture, without the panel, whose words change as things are saved.
    let app_side = |image: &image::RgbaImage| {
        let half = image.width() / 2;
        image::imageops::crop_imm(image, 0, 0, half, image.height()).to_image()
    };
    let none = Modifiers::default();
    let button = point(px(240.), px(240.));
    // The slider runs from 16 to 48 px across the panel, which starts at x = 480.
    let slider = |value: f32| point(px(513. + 415. * (value - 16.) / 32.), px(111.));
    // Save and Reset share the row under the slider, half each.
    let (save, reset) = (614., 826.);
    let press = |cx: &mut VisualTestAppContext, x: f32, y: f32| {
        cx.simulate_click(window, point(px(x), px(y)), none);
        draw(cx);
    };
    let drag = |cx: &mut VisualTestAppContext, from: f32, to: f32| {
        cx.simulate_mouse_down(window, slider(from), MouseButton::Left, none);
        cx.simulate_mouse_move(window, slider(to), MouseButton::Left, none);
        draw(cx);
        cx.simulate_mouse_up(window, slider(to), MouseButton::Left, none);
        draw(cx);
    };

    picture(&mut cx, "1-choose");
    cx.simulate_mouse_move(window, button, None, none);
    draw(&mut cx);
    cx.simulate_click(window, button, none);
    // Move away, so later pictures compare the button without its hover colour.
    cx.simulate_mouse_move(window, point(px(40.), px(40.)), None, none);
    let before = picture(&mut cx, "2-chosen");

    cx.simulate_mouse_down(window, slider(16.), MouseButton::Left, none);
    let mut slowest = 0;
    for value in 17..=24 {
        let started = Instant::now();
        cx.simulate_mouse_move(window, slider(value as f32), MouseButton::Left, none);
        draw(&mut cx);
        slowest = slowest.max(started.elapsed().as_millis());
    }
    assert_eq!(saved(), original, "nothing is saved during a drag");
    let during = picture(&mut cx, "3-dragging");
    assert!(before != during, "the button should move during a drag");

    cx.simulate_mouse_up(window, slider(24.), MouseButton::Left, none);
    let unsaved = picture(&mut cx, "4-unsaved");
    assert_eq!(saved(), original, "letting go saves nothing");
    assert!(
        app_side(&unsaved) != app_side(&before),
        "the new size stays on screen, waiting for Save"
    );

    press(&mut cx, save, 175.);
    picture(&mut cx, "5-saved");
    assert_eq!(saved(), with(24), "Save writes one number");

    // Pressing must show at once, before letting go.
    let at = point(px(reset), px(175.));
    cx.simulate_mouse_move(window, at, None, none);
    let resting = picture(&mut cx, "6-hover");
    cx.simulate_mouse_down(window, at, MouseButton::Left, none);
    let pressed = picture(&mut cx, "7-pressed");
    assert!(resting != pressed, "a press should show before letting go");
    cx.simulate_mouse_up(window, at, MouseButton::Left, none);
    draw(&mut cx);
    assert_eq!(saved(), original, "Reset puts the file back");

    // Dragging far past the end stops at the smallest size allowed.
    drag(&mut cx, 20., -50.);
    picture(&mut cx, "8-smallest");
    press(&mut cx, save, 175.);
    assert_eq!(saved(), original, "it stops at 16 px, so there is nothing to save");

    // Reset returns to the start, not one step.
    drag(&mut cx, 16., 24.);
    press(&mut cx, save, 175.);
    assert_eq!(saved(), with(24));
    drag(&mut cx, 24., 30.);
    press(&mut cx, save, 175.);
    assert_eq!(saved(), with(30), "a second Save writes the new number");
    press(&mut cx, reset, 175.);
    assert_eq!(saved(), original, "Reset returns to how it was built");
    cx.simulate_mouse_move(window, point(px(40.), px(40.)), None, none);
    let reset_picture = picture(&mut cx, "9-reset");
    assert!(
        app_side(&before) == app_side(&reset_picture),
        "the button should return to its first size"
    );

    // The app's own button reacts to a press too.
    cx.simulate_mouse_move(window, button, None, none);
    let resting = picture(&mut cx, "10-app-hover");
    cx.simulate_mouse_down(window, button, MouseButton::Left, none);
    let pressed = picture(&mut cx, "11-app-pressed");
    assert!(resting != pressed, "the app's button should show a press");
    cx.simulate_mouse_up(window, button, MouseButton::Left, none);

    // The background has no padding, so there is nothing to change.
    press(&mut cx, 720., 289.);
    cx.simulate_mouse_move(window, point(px(40.), px(40.)), None, none);
    draw(&mut cx);
    press(&mut cx, 40., 40.);
    picture(&mut cx, "12-nothing");
    assert_eq!(saved(), original);

    fs::remove_dir_all(&project).unwrap();
    assert!(slowest <= 100, "a drag step took {slowest} ms");
    println!("PASS: choose, drag, Save, Reset, press and limits. Slowest drag step: {slowest} ms");
}
