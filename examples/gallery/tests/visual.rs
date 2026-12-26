//! Draws the gallery in a hidden window and measures each component from the picture.
//! Set RUSTLINE_PICTURES to a folder to keep the pictures.

#[cfg(not(all(target_os = "macos", debug_assertions)))]
fn main() {
    println!("SKIPPED: needs a Mac and a development build");
}

#[cfg(all(target_os = "macos", debug_assertions))]
fn main() {
    use std::path::PathBuf;

    use gallery::{
        Assets, Gallery, HEIGHT, INK as INK_HEX, LOADING_CONTAINER, PAPER, TRACK, WIDTH,
    };
    use gpui::{
        AnyWindowHandle, Modifiers, MouseButton, ScrollDelta, ScrollEvent, ScrollSource,
        TouchPhase, VisualTestAppContext, point, prelude::*, px, size,
    };
    use image::RgbaImage;
    use rustline_design::component::{
        button_small, circular_progress_indicator as circular, loading_indicator as loading,
    };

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

        /// The box round everything that is neither paper nor nearly paper inside a rectangle,
        /// in logical pixels from its corner.
        fn drawn_box(&self, x: u32, y: u32, w: u32, h: u32) -> (f32, f32, f32, f32) {
            let mut xs = (u32::MAX, 0);
            let mut ys = (u32::MAX, 0);
            for yy in y..y + h {
                for xx in x..x + w {
                    let p = self.image.get_pixel(xx, yy).0;
                    if p[..3].iter().any(|&c| c < 225) {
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

        /// The runs of drawn pixels across the rows between `y0` and `y1`, as (start in device
        /// pixels, width in logical pixels), breaks under 8 px ignored. Each item in a captioned
        /// row is centred over its caption, so this finds where each one landed.
        fn drawn_runs_across(&self, y0: u32, y1: u32) -> Vec<(u32, f32)> {
            let gap = (8. * self.scale) as u32;
            let mut runs: Vec<(u32, u32)> = Vec::new();
            for x in 0..self.width {
                let drawn =
                    (y0..y1).any(|y| self.image.get_pixel(x, y).0[..3].iter().any(|&c| c < 225));
                if !drawn {
                    continue;
                }
                match runs.last_mut() {
                    Some(last) if x - last.1 <= gap => last.1 = x,
                    _ => runs.push((x, x)),
                }
            }
            runs.iter().map(|&(a, b)| (a, self.logical(b + 1 - a))).collect()
        }

        /// How many degrees of a ring are ink, track grey, and neither, sampled every degree
        /// on the circle at `radius` logical pixels round a centre in device pixels.
        fn ring_degrees(&self, cx: f32, cy: f32, radius: f32) -> (u32, u32, u32) {
            let mut counts = (0, 0, 0);
            for degrees in 0..360 {
                let a = (degrees as f32).to_radians();
                let x = (cx + radius * self.scale * a.cos()).round() as u32;
                let y = (cy + radius * self.scale * a.sin()).round() as u32;
                let p = self.image.get_pixel(x, y).0;
                if p[..3].iter().all(|&c| c < 80) {
                    counts.0 += 1;
                } else if self.is_colour(x, y, TRACK) {
                    counts.1 += 1;
                } else {
                    counts.2 += 1;
                }
            }
            counts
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
    // The list is taller than the window and scrolls; Progress indicator is past its first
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
    assert_eq!(words.len(), 1, "at the list's end only Progress indicator is in ink: {words:?}");

    // Progress indicator: two rings, 40 and 48 px, bottoms level, each with 4 px arcs 2 px in
    // from the edge; the ink arc takes 216 degrees from the top, the track the rest less a
    // 4 px gap at each end. Then the loading indicator: a 48 px round container with a 38 px
    // ink disc 5 px in.
    cx.simulate_click(window, words[0], none);
    let shot = picture(&mut cx, "progress-indicator");
    let s = shot.scale;
    let at = |v: f32| (v * s) as u32;
    let runs = shot.drawn_runs_across(at(146.), at(210.));
    assert_eq!(runs.len(), 3, "two rings and the loading indicator's disc: {runs:?}");
    assert_eq!(runs[0].0, at(48.), "the first ring starts at the margin");
    let mut sizes = Vec::new();
    for (name, run, diameter) in
        [("40 px", runs[0], circular::SIZE), ("large", runs[1], circular::LARGE_SIZE)]
    {
        let region = (run.0 - at(4.), at(146.), at(diameter + 8.), at(64.));
        let ring = shot.drawn_box(region.0, region.1, region.2, region.3);
        assert!(
            (ring.2 - diameter).abs() <= 1. && (ring.3 - diameter).abs() <= 1.,
            "{name}: the ring is {} by {} px, want {diameter}",
            ring.2,
            ring.3
        );
        sizes.push(ring.2);
        let cx_dev = region.0 as f32 + (ring.0 + ring.2 / 2.) * s;
        let cy_dev = region.1 as f32 + (ring.1 + ring.3 / 2.) * s;
        let radius = diameter / 2. - circular::ACTIVE_THICKNESS / 2.;
        let (ink, track, other) = shot.ring_degrees(cx_dev, cy_dev, radius);
        let gap = (circular::TRACK_ACTIVE_SPACE / radius).to_degrees();
        let want_ink = 216.;
        let want_track = 144. - 2. * gap;
        // At 1x the arcs' anti-aliased ends shift a few degrees, so 10 degrees of play.
        assert!(
            (ink as f32 - want_ink).abs() <= 10.,
            "{name}: {ink} degrees of ink, want about {want_ink}"
        );
        assert!(
            (track as f32 - want_track).abs() <= 10.,
            "{name}: {track} degrees of track, want about {want_track:.0}"
        );
        assert!(
            (other as f32 - 2. * gap).abs() <= 8.,
            "{name}: {other} degrees of gap, want about {:.0}",
            2. * gap
        );
        // The ring's thickness: along the centre row, the ink on the right and the track on
        // the left are each 4 px wide, and the middle is paper.
        let row = cy_dev.round() as u32;
        let ring_left = region.0 + at(ring.0);
        let track_run = (ring_left..ring_left + at(diameter))
            .filter(|&x| shot.is_colour(x, row, TRACK))
            .count();
        let ink_run = (ring_left..ring_left + at(diameter))
            .filter(|&x| shot.image.get_pixel(x, row).0[..3].iter().all(|&c| c < 80))
            .count();
        assert!(
            (shot.logical(track_run as u32) - circular::TRACK_THICKNESS).abs() <= 1.,
            "{name}: the track is {} px thick",
            shot.logical(track_run as u32)
        );
        assert!(
            (shot.logical(ink_run as u32) - circular::ACTIVE_THICKNESS).abs() <= 1.,
            "{name}: the active arc is {} px thick",
            shot.logical(ink_run as u32)
        );
        assert!(shot.is_paper(cx_dev.round() as u32, row), "{name}: the ring is clear inside");
    }
    let loading_left = runs[2].0 - at(10.);
    let container = shot.colour_box(LOADING_CONTAINER, loading_left, at(146.), at(56.), at(64.));
    assert!(
        (container.2 - loading::CONTAINER_WIDTH).abs() <= 1.
            && (container.3 - loading::CONTAINER_HEIGHT).abs() <= 1.,
        "the loading indicator's container is 48 px: {container:?}"
    );
    let disc = shot.colour_box(INK_HEX, loading_left, at(146.), at(56.), at(64.));
    assert!(
        (disc.2 - loading::ACTIVE_SIZE).abs() <= 1. && (disc.3 - loading::ACTIVE_SIZE).abs() <= 1.,
        "the shape inside is 38 px: {disc:?}"
    );
    assert!(
        (disc.0 - container.0 - 5.).abs() <= 1. && (disc.1 - container.1 - 5.).abs() <= 1.,
        "the shape sits 5 px in: {disc:?} in {container:?}"
    );
    assert!(
        !shot.is_colour(
            loading_left + at(container.0 + 1.),
            at(146.) + at(container.1 + 1.),
            LOADING_CONTAINER
        ),
        "the container is round"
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
        "PASS: 5 states, {height} px tall, {left} px left and {right} px right padding, round and pressed corners, 4 state colours; live button hovers, presses square, focuses, grows {grown:.0} px with typing; rings {sizes:?} px"
    );
}
