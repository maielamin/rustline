//! Draws the gallery in a hidden window and measures each component from the picture.
//! Set RUSTLINE_PICTURES to a folder to keep the pictures.

#[cfg(not(all(target_os = "macos", debug_assertions)))]
fn main() {
    println!("SKIPPED: needs a Mac and a development build");
}

#[cfg(all(target_os = "macos", debug_assertions))]
fn main() {
    use std::path::PathBuf;

    use gallery::{Gallery, HEIGHT, PAPER, WIDTH};
    use gpui::{AnyWindowHandle, VisualTestAppContext, prelude::*, px, size};
    use image::RgbaImage;
    use rustline_design::component::button_small;

    let mut cx = VisualTestAppContext::new(gpui_platform::current_platform(false));
    let window: AnyWindowHandle = cx
        .open_offscreen_window(size(px(WIDTH), px(HEIGHT)), |_, cx| cx.new(|_| Gallery))
        .unwrap()
        .into();
    cx.run_until_parked();
    // A hidden window has no screen to redraw for, so ask for each frame.
    for _ in 0..2 {
        cx.update_window(window, |_, window, cx| window.draw(cx).clear(cx)).unwrap();
        cx.run_until_parked();
    }
    let image: RgbaImage = cx.capture_screenshot(window).unwrap();
    if let Some(folder) = std::env::var_os("RUSTLINE_PICTURES").map(PathBuf::from) {
        image.save(folder.join("button-small.png")).unwrap();
    }
    let scale = image.width() as f32 / WIDTH;
    let paper = [(PAPER >> 16) as u8, (PAPER >> 8) as u8, PAPER as u8];
    let is_paper = |x: u32, y: u32| {
        let p = image.get_pixel(x, y).0;
        p[0].abs_diff(paper[0]) <= 2 && p[1].abs_diff(paper[1]) <= 2 && p[2].abs_diff(paper[2]) <= 2
    };
    let logical = |pixels: u32| pixels as f32 / scale;

    // Rows of the picture that hold anything, grouped into bands: a title, the buttons, the captions.
    let mut bands: Vec<(u32, u32)> = Vec::new();
    for y in 0..image.height() {
        let filled = (0..image.width()).any(|x| !is_paper(x, y));
        match bands.last_mut() {
            Some(band) if filled && band.1 == y => band.1 = y + 1,
            _ if filled => bands.push((y, y + 1)),
            _ => {}
        }
    }
    let want = button_small::CONTAINER_HEIGHT;
    let (top, bottom) = *bands
        .iter()
        .min_by(|a, b| {
            let da = (logical(a.1 - a.0) - want).abs();
            let db = (logical(b.1 - b.0) - want).abs();
            da.partial_cmp(&db).unwrap()
        })
        .expect("the picture should not be blank");

    // Columns of that band that hold anything, grouped into one box per button.
    let mut boxes: Vec<(u32, u32)> = Vec::new();
    let gap = (8. * scale) as u32;
    for x in 0..image.width() {
        let filled = (top..bottom).any(|y| !is_paper(x, y));
        match boxes.last_mut() {
            Some(b) if filled && x - b.1 <= gap => b.1 = x + 1,
            _ if filled => boxes.push((x, x + 1)),
            _ => {}
        }
    }
    assert_eq!(boxes.len(), 5, "five states, five buttons: {boxes:?}");

    let height = logical(bottom - top);
    assert!((height - want).abs() <= 0.5, "button height {height} px, want {want}");
    let widths: Vec<f32> = boxes.iter().map(|b| logical(b.1 - b.0)).collect();
    for w in &widths {
        assert!((w - widths[0]).abs() <= 1., "every state is the same width: {widths:?}");
    }

    // Side padding: from the edge of the enabled button to its first light pixel, measured across
    // the middle of the button where the fill is solid and the letters sit. Letters have a little
    // space of their own on each side, so allow up to 3 px over the token.
    let (x0, x1) = boxes[0];
    let third = (bottom - top) / 3;
    let middle = top + third..bottom - third;
    // The edge pixel of a round end is a blend of ink and paper, so start from the first solid ink.
    let dark = |x: u32, y: u32| image.get_pixel(x, y).0.iter().take(3).all(|&c| c < 80);
    let light = |x: u32, y: u32| image.get_pixel(x, y).0.iter().take(3).all(|&c| c > 200);
    let ink_from = (x0..x1).find(|&x| middle.clone().all(|y| dark(x, y))).unwrap();
    let ink_to = (x0..x1).rev().find(|&x| middle.clone().all(|y| dark(x, y))).unwrap();
    let first = (ink_from..x1).find(|&x| middle.clone().any(|y| light(x, y))).unwrap();
    let last = (x0..=ink_to).rev().find(|&x| middle.clone().any(|y| light(x, y))).unwrap();
    let left = logical(first - x0);
    let right = logical(x1 - 1 - last);
    for (side, got, want) in [
        ("left", left, button_small::LEADING_SPACE),
        ("right", right, button_small::TRAILING_SPACE),
    ] {
        assert!(got >= want - 0.5 && got <= want + 3., "{side} padding {got} px, want {want}");
    }

    // Shape: a fully round end is empty 3 px in from the corner. The pressed corner, 8 px, is not.
    let inset = (3. * scale) as u32;
    let corner = |b: (u32, u32)| !is_paper(b.0 + inset, top + inset);
    assert!(!corner(boxes[0]), "the enabled button has fully round ends");
    assert!(corner(boxes[3]), "the pressed button has 8 px corners");

    // Colour: each state layer shows. Focused and pressed share Material's 10%, so only the shape
    // tells them apart, and we measured that above.
    let sample = |b: (u32, u32)| image.get_pixel(b.0 + (6. * scale) as u32, (top + bottom) / 2).0;
    let [enabled, hovered, focused, pressed, disabled] = [0, 1, 2, 3, 4].map(|i| sample(boxes[i]));
    assert_ne!(enabled, hovered, "hover shows");
    assert_ne!(enabled, focused, "focus shows");
    assert_ne!(hovered, pressed, "press is stronger than hover");
    assert_ne!(enabled, disabled, "disabled shows");

    println!(
        "PASS: 5 states, {height} px tall, {left} px left and {right} px right padding, round and pressed corners, 4 distinct state colours"
    );
}
