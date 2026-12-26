//! Draws the gallery in a hidden window and measures each component from the picture.
//! Set RUSTLINE_PICTURES to a folder to keep the pictures.

#[cfg(not(all(target_os = "macos", debug_assertions)))]
fn main() {
    println!("SKIPPED: needs a Mac and a development build");
}

#[cfg(all(target_os = "macos", debug_assertions))]
fn main() {
    use std::path::PathBuf;

    use gallery::{Assets, BAR_SURFACE, Gallery, HEIGHT, PAPER, WIDTH};
    use gpui::{
        AnyWindowHandle, Modifiers, MouseButton, VisualTestAppContext, point, prelude::*, px, size,
    };
    use image::RgbaImage;
    use rustline_design::component::{app_bar_small as app_bar, button_small};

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

        /// Whether a pixel is the bar's white, within a shade.
        fn is_surface(&self, x: u32, y: u32) -> bool {
            let s = [(BAR_SURFACE >> 16) as u8, (BAR_SURFACE >> 8) as u8, BAR_SURFACE as u8];
            let p = self.image.get_pixel(x, y).0;
            (0..3).all(|i| p[i].abs_diff(s[i]) <= 2)
        }

        /// The run of surface along one row through `x`, in logical pixels.
        fn surface_run_across(&self, x: u32, y: u32) -> (u32, f32) {
            let left = (0..=x).rev().take_while(|&x| self.is_surface(x, y)).count() as u32;
            let right = (x + 1..self.width).take_while(|&x| self.is_surface(x, y)).count() as u32;
            (x + 1 - left, self.logical(left + right))
        }

        /// The run of surface down one column through `y`, in logical pixels.
        fn surface_run_down(&self, x: u32, y: u32) -> (u32, f32) {
            let up = (0..=y).rev().take_while(|&y| self.is_surface(x, y)).count() as u32;
            let down =
                (y + 1..self.image.height()).take_while(|&y| self.is_surface(x, y)).count() as u32;
            (y + 1 - up, self.logical(up + down))
        }

        /// The columns of ink between two rows, as (first, last) in device pixels, merged
        /// across gaps up to 4 logical px, so a word or a glyph is one column.
        fn ink_columns(&self, x0: u32, x1: u32, y0: u32, y1: u32) -> Vec<(u32, u32)> {
            let gap = (4. * self.scale) as u32;
            let mut columns: Vec<(u32, u32)> = Vec::new();
            for x in x0..x1 {
                let inked =
                    (y0..y1).any(|y| self.image.get_pixel(x, y).0[..3].iter().all(|&c| c < 80));
                if !inked {
                    continue;
                }
                match columns.last_mut() {
                    Some(last) if x - last.1 <= gap => last.1 = x,
                    _ => columns.push((x, x)),
                }
            }
            columns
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
    let library_icon = point(px(WIDTH - 48. - 24.), px(48. + 24.));
    cx.simulate_click(window, library_icon, none);
    let library = picture(&mut cx, "library");
    assert!(library.bands(want).is_empty(), "the states row is gone on the library page");
    let words = library.ink_words();
    assert_eq!(words.len(), 2, "two names in ink, Button then Header: {words:?}");

    // Header: two white bars across the page, 64 px tall and square. In each, four runs of
    // ink: the menu glyph inside its target 4 px in, the title 64 px in, and the two actions at
    // the end with their targets touching. The second bar casts a shadow; the first does not.
    cx.simulate_click(window, words[1], none);
    let shot = picture(&mut cx, "header");
    let s = shot.scale;
    let at = |v: f32| (v * s) as u32;
    // The first bar's left edge is the page margin. Probe 300 px in, clear of the title.
    let (top, height) = shot.surface_run_down(at(48. + 300.), at(200.));
    assert!(
        (height - app_bar::CONTAINER_HEIGHT).abs() <= 1.,
        "the bar is {height} px tall, want 64"
    );
    let (left, width) = shot.surface_run_across(at(48. + 300.), top + at(4.));
    assert!((width - (WIDTH - 96.)).abs() <= 1., "the bar runs the page's width: {width}");
    assert!(shot.is_surface(left, top), "the corners are square");
    let right = left + at(width);
    let bottom = top + at(height);
    let columns = shot.ink_columns(left, right, top, bottom);
    assert_eq!(columns.len(), 4, "menu, title, search, more: {columns:?}");
    let from_left = |c: (u32, u32)| (shot.logical(c.0 - left), shot.logical(c.1 + 1 - left));
    let (menu_l, menu_r) = from_left(columns[0]);
    assert!(
        menu_l >= 4. + 2. && menu_r <= 4. + 48. - 2.,
        "the menu glyph sits inside a 48 px target 4 px in: {menu_l}..{menu_r}"
    );
    let (title_l, _) = from_left(columns[1]);
    assert!(
        (title_l - 64.).abs() <= 2.,
        "the title starts 64 px in, after padding, target and inset: {title_l}"
    );
    let (search_l, search_r) = from_left(columns[2]);
    let (more_l, more_r) = from_left(columns[3]);
    let end = width;
    assert!(
        more_r <= end - 4. - 2. && more_l >= end - 4. - 48. + 2.,
        "the last glyph sits inside a target 4 px from the end: {more_l}..{more_r}"
    );
    assert!(
        search_r <= end - 4. - 48. - 2. && search_l >= end - 4. - 96. + 2.,
        "the search glyph sits in the target before it, touching: {search_l}..{search_r}"
    );
    let under = |y: u32| shot.is_paper(left + at(300.), y);
    assert!(under(bottom + at(2.)), "no shadow under the bar at rest");
    // The second bar: 24 px gap, caption, 48 px gap below the first.
    let (top2, height2) = shot.surface_run_down(at(48. + 300.), bottom + at(24. + 20. + 48. + 8.));
    assert!(
        (height2 - app_bar::CONTAINER_HEIGHT).abs() <= 1.,
        "the scrolled bar is {height2} px tall"
    );
    let bottom2 = top2 + at(height2);
    assert!(
        !under(bottom2 + at(2.)) && !shot.is_surface(left + at(300.), bottom2 + at(2.)),
        "a shadow falls under the scrolled bar"
    );

    // Back to the library, then Button.
    cx.simulate_click(window, library_icon, none);
    let library = picture(&mut cx, "library-again");
    let words = library.ink_words();
    assert_eq!(words.len(), 2);
    cx.simulate_click(window, words[0], none);
    let back = picture(&mut cx, "library-back");
    assert_eq!(back.bands(want).len(), 2, "Button's page is back");

    println!(
        "PASS: 5 states, {height} px tall, {left} px left and {right} px right padding, round and pressed corners, 4 state colours; live button hovers, presses square, focuses, grows {grown:.0} px with typing; top app bar {width} by {height} px"
    );
}
