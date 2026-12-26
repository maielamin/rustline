//! Draws the gallery in a hidden window and measures each component from the picture.
//! Set RUSTLINE_PICTURES to a folder to keep the pictures.

#[cfg(not(all(target_os = "macos", debug_assertions)))]
fn main() {
    println!("SKIPPED: needs a Mac and a development build");
}

#[cfg(all(target_os = "macos", debug_assertions))]
fn main() {
    use std::path::PathBuf;

    use gallery::{Assets, Gallery, HEIGHT, PAPER, SEGMENT_SELECTED, WIDTH};
    use gpui::{
        AnyWindowHandle, Modifiers, MouseButton, ScrollDelta, ScrollEvent, ScrollSource,
        TouchPhase, VisualTestAppContext, point, prelude::*, px, size,
    };
    use image::RgbaImage;
    use rustline_design::component::{button_small, segmented_button as segmented};

    /// A box in the picture, in picture pixels.
    #[derive(Clone, Copy, Debug)]
    struct Box {
        left: u32,
        right: u32,
        top: u32,
        bottom: u32,
    }

    /// What can be measured from one picture.
    struct Picture {
        image: RgbaImage,
        scale: f32,
        /// The gallery's own width in picture pixels. The Rustline panel sits to the right of it.
        width: u32,
    }

    impl Picture {
        fn is_paper(&self, x: u32, y: u32) -> bool {
            let paper = [(PAPER >> 16) as u8, (PAPER >> 8) as u8, PAPER as u8];
            let p = self.image.get_pixel(x, y).0;
            (0..3).all(|i| p[i].abs_diff(paper[i]) <= 2)
        }

        fn logical(&self, pixels: u32) -> f32 {
            pixels as f32 / self.scale
        }

        /// Rows that hold anything, grouped into bands, kept if they are about `height` px tall.
        fn bands(&self, height: f32) -> Vec<(u32, u32)> {
            let mut bands: Vec<(u32, u32)> = Vec::new();
            for y in 0..self.image.height() {
                let filled = (0..self.width).any(|x| !self.is_paper(x, y));
                match bands.last_mut() {
                    Some(band) if filled && band.1 == y => band.1 = y + 1,
                    _ if filled => bands.push((y, y + 1)),
                    _ => {}
                }
            }
            bands.retain(|b| (self.logical(b.1 - b.0) - height).abs() <= 1.);
            bands
        }

        /// Columns of a band that hold anything, grouped into one box per thing.
        fn boxes(&self, (top, bottom): (u32, u32)) -> Vec<Box> {
            let mut boxes: Vec<Box> = Vec::new();
            let gap = (8. * self.scale) as u32;
            for x in 0..self.width {
                let filled = (top..bottom).any(|y| !self.is_paper(x, y));
                match boxes.last_mut() {
                    Some(b) if filled && x - b.right <= gap => b.right = x + 1,
                    _ if filled => boxes.push(Box { left: x, right: x + 1, top, bottom }),
                    _ => {}
                }
            }
            boxes
        }

        /// Side padding: from the edge of the button to its first light pixel, measured across the
        /// middle of the button where the fill is solid and the letters sit. The edge pixel of a
        /// round end is a blend of ink and paper, so the search starts from the first solid ink.
        fn padding(&self, b: Box) -> (f32, f32) {
            let third = (b.bottom - b.top) / 3;
            let middle = b.top + third..b.bottom - third;
            let dark =
                |x: u32, y: u32| self.image.get_pixel(x, y).0.iter().take(3).all(|&c| c < 80);
            let light =
                |x: u32, y: u32| self.image.get_pixel(x, y).0.iter().take(3).all(|&c| c > 200);
            let ink_from = (b.left..b.right).find(|&x| middle.clone().all(|y| dark(x, y))).unwrap();
            let ink_to =
                (b.left..b.right).rev().find(|&x| middle.clone().all(|y| dark(x, y))).unwrap();
            let first = (ink_from..b.right).find(|&x| middle.clone().any(|y| light(x, y))).unwrap();
            let last =
                (b.left..=ink_to).rev().find(|&x| middle.clone().any(|y| light(x, y))).unwrap();
            (self.logical(first - b.left), self.logical(b.right - 1 - last))
        }

        /// A fully round end is empty 3 px in from the corner. An 8 px corner is not.
        fn square_corner(&self, b: Box) -> bool {
            let inset = (3. * self.scale) as u32;
            !self.is_paper(b.left + inset, b.top + inset)
        }

        /// The centre of every word in ink below the heading, in reading order. On the library
        /// page those are the names with a page. Ink is anything darker than 80: the grey names
        /// and captions are lighter, and GitHub's 1x Mac leaves rows of a word with no pixel of
        /// the exact ink colour, which once split one word in two.
        fn ink_words(&self) -> Vec<gpui::Point<gpui::Pixels>> {
            let is_ink =
                |x: u32, y: u32| self.image.get_pixel(x, y).0.iter().take(3).all(|&c| c < 80);
            let gap = (8. * self.scale) as u32;
            let mut lines: Vec<(u32, u32)> = Vec::new();
            for y in (120. * self.scale) as u32..self.image.height() {
                let filled = (0..self.width).any(|x| is_ink(x, y));
                match lines.last_mut() {
                    Some(line) if filled && y - line.1 <= 2 => line.1 = y + 1,
                    _ if filled => lines.push((y, y + 1)),
                    _ => {}
                }
            }
            let mut words = Vec::new();
            for (top, bottom) in lines {
                let mut boxes: Vec<Box> = Vec::new();
                for x in 0..self.width {
                    let filled = (top..bottom).any(|y| is_ink(x, y));
                    match boxes.last_mut() {
                        Some(b) if filled && x - b.right <= gap => b.right = x + 1,
                        _ if filled => boxes.push(Box { left: x, right: x + 1, top, bottom }),
                        _ => {}
                    }
                }
                words.extend(boxes.into_iter().map(|b| self.centre(b)));
            }
            words
        }

        /// Whether a pixel is a given colour, within a shade.
        fn is_colour(&self, x: u32, y: u32, hex: u32) -> bool {
            let s = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
            let p = self.image.get_pixel(x, y).0;
            (0..3).all(|i| p[i].abs_diff(s[i]) <= 2)
        }

        /// Whether a pixel is ink: darker than 80 in every channel.
        fn is_ink(&self, x: u32, y: u32) -> bool {
            self.image.get_pixel(x, y).0[..3].iter().all(|&c| c < 80)
        }

        /// The runs of ink across one row between two columns, as (start, width) in logical
        /// pixels from `x0`.
        fn ink_runs_across(&self, x0: u32, x1: u32, y: u32) -> Vec<(f32, f32)> {
            let mut runs: Vec<(u32, u32)> = Vec::new();
            for x in x0..x1 {
                if !self.is_ink(x, y) {
                    continue;
                }
                match runs.last_mut() {
                    Some(last) if x - last.1 <= 1 => last.1 = x,
                    _ => runs.push((x, x)),
                }
            }
            runs.iter().map(|&(a, b)| (self.logical(a - x0), self.logical(b + 1 - a))).collect()
        }

        /// The box round the ink inside a rectangle, in logical pixels from its corner.
        fn ink_box(&self, x: u32, y: u32, w: u32, h: u32) -> (f32, f32, f32, f32) {
            let mut xs = (u32::MAX, 0);
            let mut ys = (u32::MAX, 0);
            for yy in y..y + h {
                for xx in x..x + w {
                    if self.is_ink(xx, yy) {
                        xs = (xs.0.min(xx), xs.1.max(xx));
                        ys = (ys.0.min(yy), ys.1.max(yy));
                    }
                }
            }
            (
                self.logical(xs.0 - x),
                self.logical(ys.0 - y),
                self.logical(xs.1 + 1 - xs.0),
                self.logical(ys.1 + 1 - ys.0),
            )
        }

        /// The box round a colour inside a rectangle, in logical pixels from its corner.
        fn colour_box(&self, hex: u32, x: u32, y: u32, w: u32, h: u32) -> (f32, f32, f32, f32) {
            let mut xs = (u32::MAX, 0);
            let mut ys = (u32::MAX, 0);
            for yy in y..y + h {
                for xx in x..x + w {
                    if self.is_colour(xx, yy, hex) {
                        xs = (xs.0.min(xx), xs.1.max(xx));
                        ys = (ys.0.min(yy), ys.1.max(yy));
                    }
                }
            }
            (
                self.logical(xs.0 - x),
                self.logical(ys.0 - y),
                self.logical(xs.1 + 1 - xs.0),
                self.logical(ys.1 + 1 - ys.0),
            )
        }

        /// The first column from `x0` with ink between two rows, in logical pixels from `x0`.
        fn first_ink_column(&self, x0: u32, x1: u32, y0: u32, y1: u32) -> f32 {
            let x = (x0..x1).find(|&x| (y0..y1).any(|y| self.is_ink(x, y))).unwrap();
            self.logical(x - x0)
        }

        /// The fill colour, sampled inside the left padding.
        fn fill(&self, b: Box) -> [u8; 4] {
            self.image.get_pixel(b.left + (6. * self.scale) as u32, (b.top + b.bottom) / 2).0
        }

        fn centre(&self, b: Box) -> gpui::Point<gpui::Pixels> {
            point(px(self.logical(b.left + b.right) / 2.), px(self.logical(b.top + b.bottom) / 2.))
        }
    }

    let mut cx = VisualTestAppContext::with_asset_source(
        gpui_platform::current_platform(false),
        std::sync::Arc::new(Assets),
    );
    // No Rustline panel here. GitHub's Mac clamps a hidden window to 1024 px wide, so the 480 px
    // panel would squeeze the gallery to 544 px and the buttons would overflow under it. The app
    // shows the panel; the one-button test covers the editor.
    let window: AnyWindowHandle = cx
        .open_offscreen_window(size(px(WIDTH), px(HEIGHT)), |_, cx| cx.new(Gallery::new))
        .unwrap()
        .into();
    cx.run_until_parked();

    let pictures = std::env::var_os("RUSTLINE_PICTURES").map(PathBuf::from);
    let picture = |cx: &mut VisualTestAppContext, name: &str| {
        // A hidden window has no screen to redraw for, so ask for each frame.
        for _ in 0..2 {
            cx.update_window(window, |_, window, cx| window.draw(cx).clear(cx)).unwrap();
            cx.run_until_parked();
        }
        let image: RgbaImage = cx.capture_screenshot(window).unwrap();
        if let Some(folder) = &pictures {
            image.save(folder.join(format!("{name}.png"))).unwrap();
        }
        let scale = image.height() as f32 / HEIGHT;
        Picture { width: (WIDTH * scale) as u32, image, scale }
    };
    let want = button_small::CONTAINER_HEIGHT;
    let padding_ok = |(left, right): (f32, f32)| {
        // Letters have a little space of their own on each side, so allow up to 3 px over.
        let ok = |got: f32, want: f32| got >= want - 0.5 && got <= want + 3.;
        ok(left, button_small::LEADING_SPACE) && ok(right, button_small::TRAILING_SPACE)
    };

    // The five fixed states.
    let shot = picture(&mut cx, "gallery");
    let bands = shot.bands(want);
    assert_eq!(
        bands.len(),
        2,
        "two rows of buttons about {want} px tall: {bands:?}; picture {}x{} at scale {}",
        shot.image.width(),
        shot.image.height(),
        shot.scale
    );
    let fixed = shot.boxes(bands[0]);
    assert_eq!(fixed.len(), 5, "five states, five buttons: {fixed:?}");
    let height = shot.logical(bands[0].1 - bands[0].0);
    assert!((height - want).abs() <= 0.5, "button height {height} px, want {want}");
    let widths: Vec<f32> = fixed.iter().map(|b| shot.logical(b.right - b.left)).collect();
    for w in &widths {
        assert!((w - widths[0]).abs() <= 1., "every state is the same width: {widths:?}");
    }
    let (left, right) = shot.padding(fixed[0]);
    assert!(padding_ok((left, right)), "padding {left} and {right} px, want 16");
    assert!(!shot.square_corner(fixed[0]), "the enabled button has fully round ends");
    assert!(shot.square_corner(fixed[3]), "the pressed button has 8 px corners");
    // Focused and pressed share Material's 10%, so only the shape tells them apart.
    let [enabled, hovered, focused, pressed, disabled] =
        [0, 1, 2, 3, 4].map(|i| shot.fill(fixed[i]));
    assert_ne!(enabled, hovered, "hover shows");
    assert_ne!(enabled, focused, "focus shows");
    assert_ne!(hovered, pressed, "press is stronger than hover");
    assert_ne!(enabled, disabled, "disabled shows");

    // The playground: hover, press, and type.
    let live = shot.boxes(bands[1]);
    assert_eq!(live.len(), 1, "one live button: {live:?}");
    let live = live[0];
    assert!(
        (shot.logical(live.right - live.left) - widths[0]).abs() <= 1.,
        "the live button starts the same width as the fixed ones"
    );
    let none = Modifiers::default();
    let at = shot.centre(live);
    let away = point(px(20.), px(20.));

    cx.simulate_mouse_move(window, at, None, none);
    let shot = picture(&mut cx, "live-hover");
    assert_eq!(shot.fill(live), hovered, "the live button hovers like the fixed one");

    cx.simulate_mouse_down(window, at, MouseButton::Left, none);
    let shot = picture(&mut cx, "live-pressed");
    assert!(shot.square_corner(live), "pressing squares the corners");
    assert_eq!(shot.fill(live), pressed, "the live button presses like the fixed one");
    cx.simulate_mouse_up(window, at, MouseButton::Left, none);
    cx.simulate_mouse_move(window, away, None, none);
    let shot = picture(&mut cx, "live-focused");
    assert!(!shot.square_corner(live), "letting go rounds the ends again");
    assert_eq!(shot.fill(live), focused, "a click leaves the button focused");

    cx.simulate_input(window, " and close");
    let shot = picture(&mut cx, "live-typed");
    let typed = shot.boxes(shot.bands(want)[1]);
    assert_eq!(typed.len(), 1);
    let typed = typed[0];
    let grown = shot.logical(typed.right - typed.left) - widths[0];
    assert!(grown > 20., "typing makes the button wider: {grown} px wider");
    assert_eq!(typed.bottom - typed.top, live.bottom - live.top, "and no taller");
    let (left, right) = shot.padding(typed);
    assert!(padding_ok((left, right)), "padding holds at {left} and {right} px as the label grows");

    cx.simulate_keystrokes(window, "backspace backspace backspace backspace backspace backspace backspace backspace backspace backspace");
    let shot = picture(&mut cx, "live-deleted");
    let back = shot.boxes(shot.bands(want)[1])[0];
    assert_eq!(back.right - back.left, live.right - live.left, "backspace brings the width back");

    // The library: the icon top right lists every component; names in ink open their pages.
    // The list is taller than the window and scrolls; Segmented control is past its first
    // screen, so the test rolls the list to its end before it looks for the name in ink.
    let library_icon = point(px(WIDTH - 48. - 24.), px(48. + 24.));
    cx.simulate_click(window, library_icon, none);
    let library = picture(&mut cx, "library");
    assert!(library.bands(want).is_empty(), "the states row is gone on the library page");
    let words = library.ink_words();
    assert_eq!(words.len(), 1, "on the first screen only Button is in ink: {words:?}");
    let scroll = |cx: &mut VisualTestAppContext, dy: f32| {
        cx.simulate_event(
            window,
            ScrollEvent {
                position: point(px(WIDTH / 2.), px(HEIGHT / 2.)),
                delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
                modifiers: Modifiers::default(),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
            },
        );
        cx.run_until_parked();
    };
    scroll(&mut cx, -2000.);
    let library = picture(&mut cx, "library-end");
    let words = library.ink_words();
    assert_eq!(words.len(), 1, "at the list's end only Segmented control is in ink: {words:?}");

    // Segmented control: one outlined pill 40 px tall at the margin, round at both ends, with
    // three segments and four 1 px lines across a row 6 px down, above the labels. The first
    // segment is filled 38 px tall inside the line, with the check's ink starting about 12 px
    // in and 18 px tall at most, and the label about 8 px after it.
    cx.simulate_click(window, words[0], none);
    let shot = picture(&mut cx, "segmented-control");
    let s = shot.scale;
    let at = |v: f32| (v * s) as u32;
    let outer = shot.ink_box(at(40.), at(140.), at(400.), at(70.));
    assert!(
        (outer.3 - segmented::CONTAINER_HEIGHT).abs() <= 1.,
        "the row is {} px tall, want 40",
        outer.3
    );
    assert_eq!(at(40.) + at(outer.0), at(48.), "the row starts at the margin");
    let left = at(40.) + at(outer.0);
    let top = at(140.) + at(outer.1);
    let width = outer.2;
    assert!(shot.is_paper(left + at(2.), top + at(2.)), "the ends are round");
    // The ends curve, so at 1x their outline is not solid ink 6 px down; they are measured on
    // the middle row, where it stands straight, and the lines between on a row clear of text.
    let mid = top + at(segmented::CONTAINER_HEIGHT / 2.);
    let first = shot.ink_runs_across(left, left + at(3.), mid);
    let last = shot.ink_runs_across(left + at(width - 3.), left + at(width + 1.), mid);
    assert!(
        first.len() == 1
            && last.len() == 1
            && first[0].0 == 0.
            && (0.5..=1.5).contains(&first[0].1)
            && (0.5..=1.5).contains(&last[0].1),
        "a 1 px line at each end: {first:?} {last:?}"
    );
    let between: Vec<(f32, f32)> = shot
        .ink_runs_across(left + at(8.), left + at(width - 8.), top + at(6.))
        .into_iter()
        .map(|(start, w)| (start + 8., w))
        .collect();
    assert_eq!(between.len(), 2, "two lines between the three segments: {between:?}");
    assert!(
        between.iter().all(|l| (l.1 - segmented::OUTLINE_WIDTH).abs() <= 0.5),
        "the lines between are 1 px: {between:?}"
    );
    let fill = shot.colour_box(
        SEGMENT_SELECTED,
        left,
        top,
        at(between[0].0 + 2.),
        at(segmented::CONTAINER_HEIGHT),
    );
    assert!(
        (fill.3 - 38.).abs() <= 1. && (fill.1 - 1.).abs() <= 0.5,
        "the first segment is filled inside its 1 px line: {fill:?}"
    );
    assert!(
        (fill.0 + fill.2 - between[0].0).abs() <= 1.5,
        "the fill reaches the line between: {fill:?} to {}",
        between[0].0
    );
    let check = shot.ink_box(left + at(8.), top + at(8.), at(24.), at(24.));
    assert!(
        (10. ..=18.).contains(&(check.0 + 8.)) && check.3 <= segmented::ICON_SIZE,
        "the check's ink starts near 12 px in and fits 18 px: {check:?}"
    );
    let icon_right = left + at(segmented::CONTENT_HORIZONTAL_PADDING + segmented::ICON_SIZE);
    let label =
        shot.first_ink_column(icon_right, left + at(between[0].0), top + at(10.), top + at(30.));
    assert!(
        (label - segmented::ICON_SPACING).abs() <= 3.,
        "the label's ink begins {label} px after the check, want about 8"
    );
    let label_right = left + at(between[0].0) - at(segmented::CONTENT_HORIZONTAL_PADDING);
    assert!(
        (top + at(10.)..top + at(30.)).all(|y| !shot.is_ink(label_right + at(1.), y)),
        "12 px of padding after the label"
    );

    // Back to the library, rolled to its top, then Button.
    cx.simulate_click(window, library_icon, none);
    scroll(&mut cx, 2000.);
    let library = picture(&mut cx, "library-again");
    let words = library.ink_words();
    assert_eq!(words.len(), 1, "Button again: {words:?}");
    cx.simulate_click(window, words[0], none);
    let back = picture(&mut cx, "library-back");
    assert_eq!(back.bands(want).len(), 2, "Button's page is back");

    println!(
        "PASS: 5 states, {height} px tall, {left} px left and {right} px right padding, round and pressed corners, 4 state colours; live button hovers, presses square, focuses, grows {grown:.0} px with typing; segmented row {width} px wide"
    );
}
