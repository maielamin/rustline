//! Draws the gallery in a hidden window and measures each component from the picture.
//! Set RUSTLINE_PICTURES to a folder to keep the pictures.

#[cfg(not(all(target_os = "macos", debug_assertions)))]
fn main() {
    println!("SKIPPED: needs a Mac and a development build");
}

#[cfg(all(target_os = "macos", debug_assertions))]
fn main() {
    use std::path::PathBuf;

    use gallery::{Assets, Gallery, HEIGHT, MENU_SURFACE, PAPER, WIDTH};
    use gpui::{
        AnyWindowHandle, Modifiers, MouseButton, VisualTestAppContext, point, prelude::*, px, size,
    };
    use image::RgbaImage;
    use rustline_design::component::{button_small, menu};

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

        /// Whether a pixel is the menu's white, within a shade.
        fn is_surface(&self, x: u32, y: u32) -> bool {
            let s = [(MENU_SURFACE >> 16) as u8, (MENU_SURFACE >> 8) as u8, MENU_SURFACE as u8];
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

        /// The rows of ink, as (top, bottom) in device pixels, between two columns and two rows.
        fn ink_rows(&self, x0: u32, x1: u32, y0: u32, y1: u32) -> Vec<(u32, u32)> {
            let mut rows = Vec::new();
            let mut open: Option<u32> = None;
            for y in y0..y1 {
                let inked =
                    (x0..x1).any(|x| self.image.get_pixel(x, y).0[..3].iter().all(|&c| c < 80));
                match (inked, open) {
                    (true, None) => open = Some(y),
                    (false, Some(top)) => {
                        rows.push((top, y));
                        open = None;
                    }
                    _ => {}
                }
            }
            rows
        }

        /// The first column of ink between two rows, from a left edge, in logical pixels.
        fn first_ink_column(&self, x0: u32, y0: u32, y1: u32) -> f32 {
            let x = (x0..self.width)
                .find(|&x| {
                    (y0..y1).any(|y| self.image.get_pixel(x, y).0[..3].iter().all(|&c| c < 80))
                })
                .unwrap();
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
    let library_icon = point(px(WIDTH - 48. - 24.), px(48. + 24.));
    cx.simulate_click(window, library_icon, none);
    let library = picture(&mut cx, "library");
    assert!(library.bands(want).is_empty(), "the states row is gone on the library page");
    let words = library.ink_words();
    assert_eq!(words.len(), 2, "two names in ink, Button then Dropdown menu: {words:?}");

    // Dropdown menu: two white menus on the paper. The text one is the 112 px minimum wide and
    // 160 px tall, with a 4 px corner, its three labels 48 px apart and 12 px in. The icon one
    // puts a 24 px icon at 12 px and the label 12 px after it.
    cx.simulate_click(window, words[1], none);
    let shot = picture(&mut cx, "dropdown-menu");
    let s = shot.scale;
    let at = |v: f32| (v * s) as u32;
    // The first menu's left edge is the page margin and its top is under the header and the
    // page's 48 px gap; probe 4 px in, inside the left padding, 200 px down.
    let probe = (at(48. + 4.), at(200.));
    let (top, height) = shot.surface_run_down(probe.0, probe.1);
    let menu_height = 2. * menu::VERTICAL_PADDING + 3. * menu::ITEM_CONTAINER_HEIGHT;
    assert!(
        (height - menu_height).abs() <= 1.,
        "the text menu is {height} px tall, want {menu_height}"
    );
    let (left, width) = shot.surface_run_across(probe.0, top + at(4.));
    assert!(
        (width - menu::ITEM_MIN_WIDTH).abs() <= 1.,
        "the text menu is {width} px wide, want 112"
    );
    assert!(!shot.is_surface(left, top), "a 4 px corner leaves the corner pixel off the surface");
    assert!(shot.is_surface(left + at(4.), top + at(4.)), "and surface 4 px in");
    let right = left + at(width);
    let bottom = top + at(height);
    let rows = shot.ink_rows(left, right, top, bottom);
    assert_eq!(rows.len(), 3, "three labels in ink: {rows:?}");
    let pitch = shot.logical(rows[1].0 - rows[0].0);
    assert!((pitch - menu::ITEM_CONTAINER_HEIGHT).abs() <= 1., "labels {pitch} px apart, want 48");
    let first_middle = shot.logical((rows[0].0 + rows[0].1) / 2 - top);
    assert!(
        (first_middle - (menu::VERTICAL_PADDING + menu::ITEM_CONTAINER_HEIGHT / 2.)).abs() <= 2.,
        "the first label is centred in its 48 px: {first_middle}"
    );
    let inset = shot.first_ink_column(left, rows[0].0, rows[0].1);
    assert!(
        (inset - menu::ITEM_HORIZONTAL_PADDING).abs() <= 2.,
        "the label starts {inset} px in, want about 12"
    );
    let below = bottom + at(3.);
    assert!(
        !shot.is_paper(left + at(56.), below) && !shot.is_surface(left + at(56.), below),
        "a shadow falls under the menu"
    );
    // The icon menu, 32 px further right: the icon's ink starts within its box at 12 px, and
    // the label's ink starts after 12 + 24 + 12.
    let (left2, width2) = shot.surface_run_across(right + at(32. + 4.), top + at(4.));
    // Icon, gap and the longest label fit inside the minimum too.
    assert!(
        (width2 - menu::ITEM_MIN_WIDTH).abs() <= 1.,
        "the icon menu is {width2} px wide, want 112"
    );
    let rows2 = shot.ink_rows(left2, left2 + at(width2), top, bottom);
    assert_eq!(rows2.len(), 3, "three icon rows in ink: {rows2:?}");
    let icon_start = shot.first_ink_column(left2, rows2[0].0, rows2[0].1);
    assert!(
        (12. ..16.).contains(&icon_start),
        "the icon's ink starts inside its box at 12 px: {icon_start}"
    );
    let label_start =
        shot.first_ink_column(left2 + at(12. + 24. + 4.), rows2[0].0, rows2[0].1) + 12. + 24. + 4.;
    assert!(
        (48. ..52.).contains(&label_start),
        "the label starts after icon and gap, at about 48 px: {label_start}"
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
        "PASS: 5 states, {height} px tall, {left} px left and {right} px right padding, round and pressed corners, 4 state colours; live button hovers, presses square, focuses, grows {grown:.0} px with typing; text menu {width} by {height} px"
    );
}
