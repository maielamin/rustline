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
        "    pub const CONTAINER_HEIGHT: f32 = 40.;\n",
        "    pub const LEADING_SPACE: f32 = super::SPACE_200;\n",
        "}\n",
    );
    let project = std::env::temp_dir().join(format!("rustline-token-{}", std::process::id()));
    let copy = project.join(FILE);
    let tokens = project.join("examples/one-button/src/tokens.rs");
    // Two rows: side padding and height, both from tokens.
    let original = include_str!("../src/lib.rs")
        .replace(".px(px(16.))", ".px(px(crate::tokens::button_small::LEADING_SPACE))")
        .replace(".h(px(m3::HEIGHT))", ".h(px(crate::tokens::button_small::CONTAINER_HEIGHT))");
    fs::create_dir_all(copy.parent().unwrap()).unwrap();
    fs::write(&copy, &original).unwrap();
    fs::write(&tokens, TOKENS).unwrap();
    let app = || fs::read_to_string(&copy).unwrap();
    let defined = || fs::read_to_string(&tokens).unwrap();
    let detached = |n: u16| {
        original.replace("px(crate::tokens::button_small::LEADING_SPACE)", &format!("px({n}.)"))
    };
    let shared = |n: u16| TOKENS.replace("= super::SPACE_200;", &format!("= {n}.;"));
    let taller = |n: u16| {
        TOKENS.replace("CONTAINER_HEIGHT: f32 = 40.", &format!("CONTAINER_HEIGHT: f32 = {n}."))
    };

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

    // The panel's rows move as captions and questions come and go, so find them in the picture.
    // Sliders: the track crosses x = 850, clear of every word, grey where empty and orange where
    // filled. Buttons: a face crosses x = 530, inside the left button and clear of its label;
    // a filled face is one tall run, an outlined one two thin runs 40 px apart.
    let scan = |cx: &mut VisualTestAppContext, x: f32| -> Vec<(f32, f32, [u8; 3])> {
        let image = picture(cx, "scan");
        let scale = image.height() as f32 / 480.;
        let column = (x * scale) as u32;
        // Each run of non-white pixels, with the colour at its middle, clear of soft edges.
        let mut runs: Vec<(u32, u32)> = Vec::new();
        for y in 0..image.height() {
            let white = image.get_pixel(column, y).0[..3].iter().all(|&c| c >= 0xf4);
            match runs.last_mut() {
                Some(run) if !white && run.1 == y => run.1 = y + 1,
                _ if !white => runs.push((y, y + 1)),
                _ => {}
            }
        }
        runs.into_iter()
            .map(|(a, b)| {
                let p = image.get_pixel(column, (a + b) / 2).0;
                (a as f32 / scale, b as f32 / scale, [p[0], p[1], p[2]])
            })
            .collect()
    };
    let is_track = |c: [u8; 3]| {
        let grey = c.iter().all(|&v| (0xc8..=0xe8).contains(&v)) && c[0].abs_diff(c[2]) <= 0x10;
        let orange = c[0] >= 0xa0 && c[1] <= 0x60 && c[2] <= 0x40;
        grey || orange
    };
    let sliders = |cx: &mut VisualTestAppContext| -> Vec<f32> {
        scan(cx, 850.)
            .into_iter()
            .filter(|&(a, b, c)| is_track(c) && (1.5..=6.0).contains(&(b - a)))
            .map(|(a, b, _)| (a + b) / 2.)
            .collect()
    };
    let buttons = |cx: &mut VisualTestAppContext| -> Vec<f32> {
        let runs = scan(cx, 530.);
        let mut found = Vec::new();
        let mut i = 0;
        while i < runs.len() {
            let (a, b, _) = runs[i];
            if b - a >= 30. {
                found.push((a + b) / 2.);
                i += 1;
            } else if i + 1 < runs.len()
                && b - a <= 3.
                && runs[i + 1].1 - runs[i + 1].0 <= 3.
                && (36.0..=44.0).contains(&(runs[i + 1].1 - a))
            {
                found.push((a + runs[i + 1].1) / 2.);
                i += 2;
            } else {
                i += 1;
            }
        }
        found
    };
    // Side padding runs from 16 to 48 px, height from 32 to 56 px, each on its own track.
    let padding_at = |value: f32, y: f32| point(px(513. + 415. * (value - 16.) / 32.), px(y));
    let height_at = |value: f32, y: f32| point(px(513. + 415. * (value - 32.) / 24.), px(y));
    // Save and Reset share one row, half each. The two answers take the same two places,
    // under the row they are about.
    let (left, right) = (614., 826.);
    let drag = |cx: &mut VisualTestAppContext, from: f32, to: f32| {
        let y = sliders(cx)[0];
        cx.simulate_mouse_down(window, padding_at(from, y), MouseButton::Left, none);
        cx.simulate_mouse_move(window, padding_at(to, y), MouseButton::Left, none);
        draw(cx);
        cx.simulate_mouse_up(window, padding_at(to, y), MouseButton::Left, none);
        draw(cx);
    };
    let press_row = |cx: &mut VisualTestAppContext, x: f32| {
        let rows = buttons(cx);
        assert_eq!(rows.len(), 1, "one row of buttons at a time: {rows:?}");
        cx.simulate_click(window, point(px(x), px(rows[0])), none);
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
    press_row(&mut cx, left);
    let asked = picture(&mut cx, "2-asked");
    assert_eq!(app(), original, "nothing is saved until the person chooses");
    assert_eq!(defined(), TOKENS);

    press_row(&mut cx, left);
    picture(&mut cx, "3-this-one");
    assert_eq!(app(), detached(24), "This one only writes a number in the button's own line");
    assert_eq!(defined(), TOKENS, "and leaves the token alone");

    // Reset puts the token back, and the next Save asks again.
    press_row(&mut cx, right);
    assert_eq!(app(), original, "Reset returns the token");
    drag(&mut cx, 16., 20.);
    press_row(&mut cx, left);
    let asked_again = picture(&mut cx, "asked-again");
    assert_eq!(app(), original);
    assert!(asked_again != asked, "the question shows the new value");
    press_row(&mut cx, right);
    picture(&mut cx, "4-all");
    assert_eq!(defined(), shared(20), "All of them writes the number into the token's own line");
    assert_eq!(app(), original, "and leaves the button reading the token");

    press_row(&mut cx, right);
    assert_eq!(defined(), TOKENS, "Reset returns the token's own line too");
    assert_eq!(app(), original);

    // A second row: height. Both rows unsaved, Save asks about each in turn.
    let tracks = sliders(&mut cx);
    assert_eq!(tracks.len(), 2, "two rows, two tracks: {tracks:?}");
    cx.simulate_mouse_down(window, height_at(40., tracks[1]), MouseButton::Left, none);
    cx.simulate_mouse_move(window, height_at(48., tracks[1]), MouseButton::Left, none);
    draw(&mut cx);
    cx.simulate_mouse_up(window, height_at(48., tracks[1]), MouseButton::Left, none);
    draw(&mut cx);
    drag(&mut cx, 16., 20.);
    picture(&mut cx, "5-two-rows-unsaved");
    assert_eq!(defined(), TOKENS, "nothing is saved by letting go of either slider");
    press_row(&mut cx, left);
    picture(&mut cx, "6-asks-padding-first");
    press_row(&mut cx, left);
    assert_eq!(app(), detached(20), "padding first, this one only");
    picture(&mut cx, "7-asks-height-next");
    press_row(&mut cx, right);
    picture(&mut cx, "8-height-for-all");
    assert_eq!(defined(), taller(48), "then height, for all of them");
    press_row(&mut cx, right);
    assert_eq!(app(), original, "Reset returns both files");
    assert_eq!(defined(), TOKENS);

    fs::remove_dir_all(&project).unwrap();
    println!(
        "PASS: Save on a token asks; This one only writes the line, All of them writes the token, Reset returns both; two rows ask in turn"
    );
}
