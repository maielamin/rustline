//! Draws the gallery in a hidden window and measures each component from the picture.
//! Set RUSTLINE_PICTURES to a folder to keep the pictures.

#[cfg(not(all(target_os = "macos", debug_assertions)))]
fn main() {
    println!("SKIPPED: needs a Mac and a development build");
}

#[cfg(all(target_os = "macos", debug_assertions))]
fn main() {
    use std::path::PathBuf;

    use gallery::{Assets, Gallery, HEIGHT, PAPER, TAB_DIVIDER, TAB_ROW_WIDTH, WIDTH};
    use gpui::{
        AnyWindowHandle, Modifiers, MouseButton, ScrollDelta, ScrollEvent, ScrollSource,
        TouchPhase, VisualTestAppContext, point, prelude::*, px, size,
    };
    use image::RgbaImage;
    use rustline_design::component::{button_small, tabs};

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

        /// The runs across one row between two columns where a test holds, as (start, width)
        /// in logical pixels from `x0`.
        fn runs_across(
            &self,
            x0: u32,
            x1: u32,
            y: u32,
            holds: impl Fn(u32, u32) -> bool,
        ) -> Vec<(f32, f32)> {
            let mut runs: Vec<(u32, u32)> = Vec::new();
            for x in x0..x1 {
                if !holds(x, y) {
                    continue;
                }
                match runs.last_mut() {
                    Some(last) if x - last.1 <= 1 => last.1 = x,
                    _ => runs.push((x, x)),
                }
            }
            runs.iter().map(|&(a, b)| (self.logical(a - x0), self.logical(b + 1 - a))).collect()
        }

        /// The rows between two columns where a test holds, as (first, last) in device pixels.
        fn rows_where(
            &self,
            x0: u32,
            x1: u32,
            y0: u32,
            y1: u32,
            holds: impl Fn(u32, u32) -> bool,
        ) -> Vec<(u32, u32)> {
            let mut rows: Vec<(u32, u32)> = Vec::new();
            for y in y0..y1 {
                if !(x0..x1).any(|x| holds(x, y)) {
                    continue;
                }
                match rows.last_mut() {
                    Some(last) if y - last.1 <= 1 => last.1 = y,
                    _ => rows.push((y, y)),
                }
            }
            rows
        }

        /// The box round the ink inside a rectangle, in logical pixels from its corner, or all
        /// zeros when there is none.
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
            if xs.0 == u32::MAX {
                return (0., 0., 0., 0.);
            }
            (
                self.logical(xs.0 - x),
                self.logical(ys.0 - y),
                self.logical(xs.1 + 1 - xs.0),
                self.logical(ys.1 + 1 - ys.0),
            )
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
    // The list is taller than the window and scrolls; Tabs is past its first screen, so the
    // test rolls the list to its end before it looks for the name in ink.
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
    assert_eq!(words.len(), 1, "at the list's end only Tabs is in ink: {words:?}");

    // Tabs: two rows 360 px wide, each 48 px tall over a 1 px divider, side by side. The
    // first tab of each, 120 px wide, holds its label in ink with its line centred 14 px
    // down. Primary: a 3 px ink indicator over the divider as wide as the label, round at
    // its top corners. Secondary: a 2 px indicator as wide as the tab.
    cx.simulate_click(window, words[0], none);
    let shot = picture(&mut cx, "tabs");
    let s = shot.scale;
    let at = |v: f32| (v * s) as u32;
    let ink = |x, y| shot.is_ink(x, y);
    let grey = |x, y| shot.is_colour(x, y, TAB_DIVIDER);
    let tab = TAB_ROW_WIDTH / 3.;
    let mut heights = Vec::new();
    for (name, left, primary) in
        [("primary", at(48.), true), ("secondary", at(48. + TAB_ROW_WIDTH + 32.), false)]
    {
        let dividers =
            shot.rows_where(left + at(tab + 10.), left + at(tab + 20.), at(140.), at(230.), grey);
        assert_eq!(dividers.len(), 1, "{name}: one divider under the row: {dividers:?}");
        let (divider_top, divider_bottom) = dividers[0];
        assert!(
            (shot.logical(divider_bottom + 1 - divider_top) - 1.).abs() <= 0.5,
            "{name}: the divider is 1 px"
        );
        // The indicator covers part of the divider, so the grey comes in one or two runs: the
        // last ends at the row's end, and the first starts at its start, or after the first
        // tab when the secondary indicator covers it.
        let divider_run =
            shot.runs_across(left - at(4.), left + at(TAB_ROW_WIDTH + 4.), divider_top, grey);
        let first = divider_run[0];
        let last = divider_run[divider_run.len() - 1];
        assert!(
            (last.0 + last.1 - (4. + TAB_ROW_WIDTH)).abs() <= 1.,
            "{name}: the divider ends at the row's 360 px: {divider_run:?}"
        );
        let want_start = if primary { 4. } else { 4. + tab };
        assert!(
            (first.0 - want_start).abs() <= 1.,
            "{name}: the divider shows from {want_start} px: {divider_run:?}"
        );
        let row_top = divider_bottom + 1 - at(tabs::CONTAINER_HEIGHT);
        let row_end = shot.logical(divider_bottom + 1);
        assert!(
            (row_end - (152. + tabs::CONTAINER_HEIGHT)).abs() <= 2.,
            "{name}: the row is 48 px from the content's top: ends at {row_end}"
        );
        heights.push(row_end - 152.);
        let label = shot.ink_box(left, row_top, at(tab), at(tabs::CONTAINER_HEIGHT - 4.));
        let label_mid = label.1 + label.3 / 2.;
        assert!(
            (label_mid - tabs::CONTAINER_HEIGHT / 2.).abs() <= 3.,
            "{name}: the label is centred in the 48 px: {label:?}"
        );
        assert!(
            label.0 > tabs::HORIZONTAL_TEXT_PADDING
                && label.0 + label.2 < tab - tabs::HORIZONTAL_TEXT_PADDING,
            "{name}: the label keeps 16 px either side: {label:?}"
        );
        let unselected =
            shot.ink_box(left + at(tab), row_top, at(tab), at(tabs::CONTAINER_HEIGHT - 4.));
        assert_eq!(
            unselected.2, 0.,
            "{name}: the second tab's label is grey, not ink: {unselected:?}"
        );
        let indicator_rows = shot.rows_where(
            left,
            left + at(tab),
            divider_top.saturating_sub(at(6.)),
            divider_bottom + 1,
            ink,
        );
        assert_eq!(indicator_rows.len(), 1, "{name}: one indicator: {indicator_rows:?}");
        let indicator_height = shot.logical(indicator_rows[0].1 + 1 - indicator_rows[0].0);
        let want = if primary {
            tabs::PRIMARY_ACTIVE_INDICATOR_HEIGHT
        } else {
            tabs::SECONDARY_ACTIVE_INDICATOR_HEIGHT
        };
        assert!(
            (indicator_height - want).abs() <= 0.5,
            "{name}: the indicator is {indicator_height} px tall, want {want}"
        );
        assert_eq!(
            indicator_rows[0].1, divider_bottom,
            "{name}: the indicator sits on the row's foot, over the divider"
        );
        let run = shot.runs_across(left, left + at(tab), indicator_rows[0].1, ink);
        assert_eq!(run.len(), 1, "{name}: one indicator run: {run:?}");
        if primary {
            assert!(
                (run[0].0 - label.0).abs() <= 2. && (run[0].1 - label.2).abs() <= 3.,
                "primary: the indicator is as wide as the label: {run:?} under {label:?}"
            );
            assert!(
                !ink(left + at(run[0].0), indicator_rows[0].0),
                "primary: the top corners are round"
            );
        } else {
            assert!(
                run[0].0 <= 0.5 && (run[0].1 - tab).abs() <= 1.,
                "secondary: the indicator is as wide as the tab: {run:?}"
            );
        }
    }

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
        "PASS: 5 states, {height} px tall, {left} px left and {right} px right padding, round and pressed corners, 4 state colours; live button hovers, presses square, focuses, grows {grown:.0} px with typing; tab rows {heights:?} px"
    );
}
