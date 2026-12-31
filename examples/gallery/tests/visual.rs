//! Draws the gallery in a hidden window and measures each component from the picture.
//! Set RUSTLINE_PICTURES to a folder to keep the pictures.

#[cfg(not(all(target_os = "macos", debug_assertions)))]
fn main() {
    println!("SKIPPED: needs a Mac and a development build");
}

#[cfg(all(target_os = "macos", debug_assertions))]
fn main() {
    use gallery::{
        Assets, BAR_SURFACE, CARD_FILLED, CARD_HEIGHT, CARD_WIDTH, COMBOBOX_WIDTH, COMPONENTS,
        DIALOG_SURFACE, DIVIDER, DIVIDER_HEIGHT, DIVIDER_LENGTH, DRAWER_HEIGHT, DRAWER_SURFACE,
        FIELD_DIVIDER, FIELD_FILL, FIELD_HOVER_LINE, GROUP_BUTTON_WIDTH, Gallery, HEIGHT, ICON,
        INK as INK_HEX, LIST_IMAGE, LIST_SURFACE, LIST_WIDTH, MENU_SURFACE, PAPER, PICKER_SELECTED,
        PICKER_TODAY, RICH_TOOLTIP_SURFACE, RICH_TOOLTIP_WIDTH, SEARCH_AVATAR, SEARCH_SURFACE,
        SEGMENT_INSET, SEGMENT_RAISED, SEGMENT_SELECTED, SEGMENT_TRACK, SLIDER_KNOB,
        SLIDER_THICKNESS, SLIDER_TRACK, SLIDER_WIDTH, SNACKBAR_WIDTH, SWITCH_HANDLE, SWITCH_OFF,
        SWITCH_OFF_HOVER, TAB_DIVIDER, TAB_HOVER_LINE, TAB_ROW_WIDTH, TEXT_BUTTON_HEIGHT,
        TEXT_BUTTON_PADDING, TRACK, WIDTH, has_page, picker_cell,
    };
    use gpui::{
        AnyWindowHandle, Modifiers, MouseButton, ScrollDelta, ScrollEvent, ScrollSource,
        TouchPhase, VisualTestAppContext, point, prelude::*, px, size,
    };
    use image::RgbaImage;
    use rustline_design::component::{
        app_bar_small as app_bar, badge, button_group_connected as connected, button_small,
        button_text, card_outlined, checkbox, circular_progress_indicator as circular,
        combobox_outlined as combobox, date_input_modal as date_input, date_picker_modal as picker,
        dialog, divider, icon, linear_progress_indicator as linear, list,
        loading_indicator as loading, menu, navigation_bar as bar, navigation_drawer as drawer,
        radio_button as radio, search_bar as search, segmented_button as segmented, snackbar,
        switch, tabs, text_field as field, tooltip,
    };
    use std::path::PathBuf;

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

        /// A fully round end on a short thing is already paper 1 px in from the corner.
        fn round_corner(&self, b: Box) -> bool {
            let inset = self.scale as u32;
            self.is_paper(b.left + inset, b.top + inset)
        }

        /// Rows inside a box that hold anything, in logical pixels: a thing's own height.
        fn own_height(&self, b: Box) -> f32 {
            let rows = (b.top..b.bottom)
                .filter(|&y| (b.left..b.right).any(|x| !self.is_paper(x, y)))
                .count();
            self.logical(rows as u32)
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

        /// The runs of ink across one row between two columns, as (start, width) in logical
        /// pixels from `x0`. Ink is anything darker than 80.
        fn ink_runs_across(&self, x0: u32, x1: u32, y: u32) -> Vec<(f32, f32)> {
            let mut runs: Vec<(u32, u32)> = Vec::new();
            for x in x0..x1 {
                if !self.image.get_pixel(x, y).0[..3].iter().all(|&c| c < 80) {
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
        fn ink_box_segmented_control(
            &self,
            x: u32,
            y: u32,
            w: u32,
            h: u32,
        ) -> (f32, f32, f32, f32) {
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

        /// The box round the ink inside a rectangle, in logical pixels from its corner.
        fn ink_box_radio_button(&self, x: u32, y: u32, w: u32, h: u32) -> (f32, f32, f32, f32) {
            let mut xs = (u32::MAX, 0);
            let mut ys = (u32::MAX, 0);
            for yy in y..y + h {
                for xx in x..x + w {
                    if self.image.get_pixel(xx, yy).0[..3].iter().all(|&c| c < 80) {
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

        /// Whether a pixel is a given colour, within a shade.
        fn is_colour(&self, x: u32, y: u32, hex: u32) -> bool {
            let s = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
            let p = self.image.get_pixel(x, y).0;
            (0..3).all(|i| p[i].abs_diff(s[i]) <= 2)
        }

        /// The boxes round each separate patch of a colour inside a rectangle, in logical
        /// pixels from its corner, in reading order. Patches more than 8 px apart are separate.
        fn colour_boxes(
            &self,
            hex: u32,
            x: u32,
            y: u32,
            w: u32,
            h: u32,
        ) -> Vec<(f32, f32, f32, f32)> {
            let gap = (8. * self.scale) as u32;
            let mut columns: Vec<(u32, u32)> = Vec::new();
            for xx in x..x + w {
                if !(y..y + h).any(|yy| self.is_colour(xx, yy, hex)) {
                    continue;
                }
                match columns.last_mut() {
                    Some(last) if xx - last.1 <= gap => last.1 = xx,
                    _ => columns.push((xx, xx)),
                }
            }
            columns
                .iter()
                .map(|&(a, b)| {
                    let mut ys = (u32::MAX, 0);
                    for yy in y..y + h {
                        if (a..=b).any(|xx| self.is_colour(xx, yy, hex)) {
                            ys = (ys.0.min(yy), ys.1.max(yy));
                        }
                    }
                    (
                        self.logical(a - x),
                        self.logical(ys.0 - y),
                        self.logical(b + 1 - a),
                        self.logical(ys.1 + 1 - ys.0),
                    )
                })
                .collect()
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

        /// The box round the pixels where a test holds inside a rectangle, in logical pixels
        /// from its corner, or all zeros when there are none.
        fn box_where(
            &self,
            x: u32,
            y: u32,
            w: u32,
            h: u32,
            holds: impl Fn(u32, u32) -> bool,
        ) -> (f32, f32, f32, f32) {
            let mut xs = (u32::MAX, 0);
            let mut ys = (u32::MAX, 0);
            for yy in y..y + h {
                for xx in x..x + w {
                    if holds(xx, yy) {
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
        fn ink_box_tabs(&self, x: u32, y: u32, w: u32, h: u32) -> (f32, f32, f32, f32) {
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

        /// The runs of ink across one row between two columns, as (start, width) in logical
        /// pixels from `x0`.
        fn ink_runs_across_segmented_control(&self, x0: u32, x1: u32, y: u32) -> Vec<(f32, f32)> {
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

        /// Whether a pixel is the search bar's white, within a shade.
        fn is_surface_search_input(&self, x: u32, y: u32) -> bool {
            self.is_colour(x, y, SEARCH_SURFACE)
        }

        /// The runs of a colour along one row, as (start, width) in logical pixels from `x0`,
        /// ignoring breaks under 1 px.
        fn colour_runs_across(&self, hex: u32, x0: u32, x1: u32, y: u32) -> Vec<(f32, f32)> {
            let mut runs: Vec<(u32, u32)> = Vec::new();
            for x in x0..x1 {
                if !self.is_colour(x, y, hex) {
                    continue;
                }
                match runs.last_mut() {
                    Some(last) if x - last.1 <= 1 => last.1 = x,
                    _ => runs.push((x, x)),
                }
            }
            runs.iter().map(|&(a, b)| (self.logical(a - x0), self.logical(b + 1 - a))).collect()
        }

        /// The rows between two columns that hold a colour, as (first, last) in device pixels.
        fn colour_rows(&self, hex: u32, x0: u32, x1: u32, y0: u32, y1: u32) -> Vec<(u32, u32)> {
            let mut rows: Vec<(u32, u32)> = Vec::new();
            for y in y0..y1 {
                if !(x0..x1).any(|x| self.is_colour(x, y, hex)) {
                    continue;
                }
                match rows.last_mut() {
                    Some(last) if y - last.1 <= 1 => last.1 = y,
                    _ => rows.push((y, y)),
                }
            }
            rows
        }

        /// Whether a pixel is the bar's white, within a shade.
        fn is_surface_navigation(&self, x: u32, y: u32) -> bool {
            self.is_colour(x, y, BAR_SURFACE)
        }

        /// Whether a pixel is the list's white, within a shade.
        fn is_surface_list(&self, x: u32, y: u32) -> bool {
            self.is_colour(x, y, LIST_SURFACE)
        }

        /// The box round all ink between two rows and two columns, in logical pixels:
        /// (left, top, width, height) from the region's corner.
        fn ink_box(&self, x0: u32, x1: u32, y0: u32, y1: u32) -> (f32, f32, f32, f32) {
            let mut xs = (u32::MAX, 0);
            let mut ys = (u32::MAX, 0);
            for y in y0..y1 {
                for x in x0..x1 {
                    if self.image.get_pixel(x, y).0[..3].iter().all(|&c| c < 80) {
                        xs = (xs.0.min(x), xs.1.max(x));
                        ys = (ys.0.min(y), ys.1.max(y));
                    }
                }
            }
            (
                self.logical(xs.0 - x0),
                self.logical(ys.0 - y0),
                self.logical(xs.1 + 1 - xs.0),
                self.logical(ys.1 + 1 - ys.0),
            )
        }

        /// The box round everything that is not paper inside a rectangle, in logical pixels
        /// from its corner. A hover tint counts; paper's own shade does not.
        fn drawn_box_radio_button(&self, x: u32, y: u32, w: u32, h: u32) -> (f32, f32, f32, f32) {
            let mut xs = (u32::MAX, 0);
            let mut ys = (u32::MAX, 0);
            for yy in y..y + h {
                for xx in x..x + w {
                    if !self.is_paper(xx, yy) {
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

        /// The columns of ink between two rows, as (first, last) in device pixels, merged
        /// across gaps up to 6 logical px, so a word is one column.
        fn ink_columns_modal(&self, x0: u32, x1: u32, y0: u32, y1: u32) -> Vec<(u32, u32)> {
            let gap = (6. * self.scale) as u32;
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

        /// Whether a pixel is the bar's white, within a shade.
        fn is_surface_header(&self, x: u32, y: u32) -> bool {
            let s = [(BAR_SURFACE >> 16) as u8, (BAR_SURFACE >> 8) as u8, BAR_SURFACE as u8];
            let p = self.image.get_pixel(x, y).0;
            (0..3).all(|i| p[i].abs_diff(s[i]) <= 2)
        }

        /// Whether a pixel is the menu's white, within a shade.
        fn is_surface_dropdown_menu(&self, x: u32, y: u32) -> bool {
            let s = [(MENU_SURFACE >> 16) as u8, (MENU_SURFACE >> 8) as u8, MENU_SURFACE as u8];
            let p = self.image.get_pixel(x, y).0;
            (0..3).all(|i| p[i].abs_diff(s[i]) <= 2)
        }

        /// Whether a pixel is lighter than mid grey in every channel.
        fn is_light(&self, x: u32, y: u32) -> bool {
            self.image.get_pixel(x, y).0[..3].iter().all(|&c| c > 160)
        }

        /// Whether a pixel is the drawer's white, within a shade.
        fn is_surface_drawer(&self, x: u32, y: u32) -> bool {
            let s =
                [(DRAWER_SURFACE >> 16) as u8, (DRAWER_SURFACE >> 8) as u8, DRAWER_SURFACE as u8];
            let p = self.image.get_pixel(x, y).0;
            (0..3).all(|i| p[i].abs_diff(s[i]) <= 2)
        }

        /// Whether a pixel is the dialog's white, within a shade.
        fn is_surface(&self, x: u32, y: u32) -> bool {
            let s =
                [(DIALOG_SURFACE >> 16) as u8, (DIALOG_SURFACE >> 8) as u8, DIALOG_SURFACE as u8];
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

        /// The box round the ink inside a rectangle, in logical pixels from its corner.
        fn ink_box_search_input(&self, x: u32, y: u32, w: u32, h: u32) -> (f32, f32, f32, f32) {
            let mut xs = (u32::MAX, 0);
            let mut ys = (u32::MAX, 0);
            for yy in y..y + h {
                for xx in x..x + w {
                    if self.image.get_pixel(xx, yy).0[..3].iter().all(|&c| c < 80) {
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

        /// The box round all ink inside a rectangle, in logical pixels from its corner.
        fn ink_box_modal(&self, x: u32, y: u32, w: u32, h: u32) -> (f32, f32, f32, f32) {
            let mut xs = (u32::MAX, 0);
            let mut ys = (u32::MAX, 0);
            for yy in y..y + h {
                for xx in x..x + w {
                    if self.image.get_pixel(xx, yy).0[..3].iter().all(|&c| c < 80) {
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

        /// The rows down a column that are not surface, as logical offsets from `y0`.
        fn not_surface_rows(&self, x: u32, y0: u32, y1: u32) -> Vec<f32> {
            (y0..y1)
                .filter(|&y| !self.is_surface_list(x, y))
                .map(|y| self.logical(y - y0))
                .collect()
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

        /// The first column from `x0` with anything darker than the surface between two rows,
        /// in logical pixels from `x0`.
        fn first_dark_column(&self, x0: u32, x1: u32, y0: u32, y1: u32) -> f32 {
            let x = (x0..x1)
                .find(|&x| {
                    (y0..y1).any(|y| self.image.get_pixel(x, y).0[..3].iter().any(|&c| c < 200))
                })
                .unwrap();
            self.logical(x - x0)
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

        /// The first row of ink below a row, inside two columns, in logical pixels from `y0`.
        fn first_ink_row(&self, x0: u32, x1: u32, y0: u32) -> f32 {
            let y = (y0..self.image.height())
                .find(|&y| {
                    (x0..x1).any(|x| self.image.get_pixel(x, y).0[..3].iter().all(|&c| c < 80))
                })
                .unwrap();
            self.logical(y - y0)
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

        /// The box round everything that is not surface inside a rectangle, in logical pixels:
        /// (left, top, width, height) from the rectangle's corner.
        fn not_surface_box_drawer(&self, x: u32, y: u32, w: u32, h: u32) -> (f32, f32, f32, f32) {
            let mut xs = (u32::MAX, 0);
            let mut ys = (u32::MAX, 0);
            for yy in y..y + h {
                for xx in x..x + w {
                    if !self.is_surface_drawer(xx, yy) {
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

        /// The box round everything that is not surface inside a square, in logical pixels:
        /// (left, top, width, height) from the square's corner.
        fn not_surface_box(&self, x: u32, y: u32, size: u32) -> (f32, f32, f32, f32) {
            let mut xs = (u32::MAX, 0);
            let mut ys = (u32::MAX, 0);
            for yy in y..y + size {
                for xx in x..x + size {
                    if !self.is_surface(xx, yy) {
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

        /// Bands at least `height` px tall, for things whose shadows make them taller.
        fn tall_bands(&self, height: f32) -> Vec<(u32, u32)> {
            let mut bands: Vec<(u32, u32)> = Vec::new();
            for y in 0..self.image.height() {
                let filled = (0..self.width).any(|x| !self.is_paper(x, y));
                match bands.last_mut() {
                    Some(band) if filled && band.1 == y => band.1 = y + 1,
                    _ if filled => bands.push((y, y + 1)),
                    _ => {}
                }
            }
            bands.retain(|b| self.logical(b.1 - b.0) >= height);
            bands
        }

        /// A box's width plus whatever is not paper just outside its left and right edges along
        /// one row, in logical pixels: a card with its own shadow, and not a neighbour's.
        fn span(&self, b: Box, y: u32) -> f32 {
            let left = (0..b.left).rev().take_while(|&x| !self.is_paper(x, y)).count() as u32;
            let right = (b.right..self.width).take_while(|&x| !self.is_paper(x, y)).count() as u32;
            self.logical(b.right - b.left + left + right)
        }

        /// How many pixels in a row are not paper from the first one on: an outline's width.
        fn edge(&self, b: Box, y: u32) -> f32 {
            let first = (b.left..b.right).find(|&x| !self.is_paper(x, y)).unwrap();
            let run = (first..b.right).take_while(|&x| !self.is_paper(x, y)).count();
            self.logical(run as u32)
        }

        /// Whether any pixel in a box is light: a white check on an ink box.
        fn has_light(&self, b: Box) -> bool {
            (b.top..b.bottom).any(|y| {
                (b.left..b.right)
                    .any(|x| self.image.get_pixel(x, y).0.iter().take(3).all(|&c| c > 230))
            })
        }

        /// The paper between the first two buttons of a connected group, 1 px below the top:
        /// wider as the corners that meet there are rounder.
        fn top_gap(&self, b: Box) -> f32 {
            let y = b.top + self.scale as u32;
            let mut x = b.left;
            while x < b.right && self.is_paper(x, y) {
                x += 1;
            }
            while x < b.right && !self.is_paper(x, y) {
                x += 1;
            }
            let start = x;
            while x < b.right && self.is_paper(x, y) {
                x += 1;
            }
            self.logical(x - start)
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
    // The list is taller than the window, so a name is looked for on the first screen and then
    // at the list's end. Names are in ink in the list's order, which says which word is whose.
    let library_icon = point(px(WIDTH - 48. - 24.), px(48. + 24.));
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
    let paged: Vec<&str> = COMPONENTS.iter().copied().filter(|name| has_page(name)).collect();
    let open = |cx: &mut VisualTestAppContext, name: &str| {
        let index = paged.iter().position(|n| *n == name).expect("the component has a page");
        cx.simulate_click(window, library_icon, none);
        scroll(cx, 4000.);
        let library = picture(cx, "library");
        assert!(library.bands(want).is_empty(), "the states row is gone on the library page");
        let first = library.ink_words();
        // The last word on the first screen may be cut by the window's edge.
        if index + 1 < first.len() || first.len() == paged.len() {
            cx.simulate_click(window, first[index], none);
            return;
        }
        scroll(cx, -4000.);
        let last = picture(cx, "library-end").ink_words();
        let from_end = paged.len() - index;
        assert!(last.len() >= from_end, "{name} is on neither screen: {first:?} {last:?}");
        cx.simulate_click(window, last[last.len() - from_end], none);
    };

    // Badge: a 6 px dot and a 16 px pill that grows with its digits, then each on an icon.
    open(&mut cx, "Badge");
    {
        let shot = picture(&mut cx, "badge");
        let big = badge::LARGE_SIZE;
        let rows: Vec<(u32, u32)> =
            shot.bands(big).into_iter().filter(|&b| shot.boxes(b).len() == 4).collect();
        assert_eq!(rows.len(), 1, "one row of four badges about {big} px tall: {rows:?}");
        let badges = shot.boxes(rows[0]);
        let badge_height = shot.logical(rows[0].1 - rows[0].0);
        assert!(
            (badge_height - big).abs() <= 0.5,
            "large badge {badge_height} px tall, want {big}"
        );
        let widths: Vec<f32> = badges.iter().map(|b| shot.logical(b.right - b.left)).collect();
        assert!((widths[0] - badge::SIZE).abs() <= 1., "the dot is {} px wide, want 6", widths[0]);
        let dot_height = shot.own_height(badges[0]);
        assert!((dot_height - badge::SIZE).abs() <= 1., "the dot is {dot_height} px tall, want 6");
        assert!((widths[1] - big).abs() <= 1., "one digit: as wide as tall, got {} px", widths[1]);
        assert!(
            widths[2] > widths[1] + 4. && widths[3] > widths[2] + 4.,
            "more digits, wider: {widths:?}"
        );
        assert!(shot.round_corner(badges[3]), "the large badge has fully round ends");
        assert!(shot.round_corner(badges[0]), "and the dot is round");
        let proud = ICON + big - badge::WITH_CONTENT_VERTICAL_OFFSET;
        let icons: Vec<(u32, u32)> =
            shot.bands(proud).into_iter().filter(|&b| shot.boxes(b).len() == 2).collect();
        assert_eq!(
            icons.len(),
            1,
            "one row of two icons, {proud} px tall as the large badge stands proud"
        );
        let on = shot.boxes(icons[0]);
        let inside = shot.logical(on[0].right - on[0].left);
        assert!((inside - ICON).abs() <= 1., "the dot stays inside its icon: {inside} px wide");
        let out = shot.logical(on[1].right - on[1].left);
        let want_out = ICON - badge::WITH_CONTENT_HORIZONTAL_OFFSET + widths[1];
        assert!(
            (out - want_out).abs() <= 1.,
            "the large badge stands out to the right: {out} px, want {want_out}"
        );
    }

    // Button group: two rows of 40 px groups, standard then connected.
    open(&mut cx, "Button group");
    {
        let shot = picture(&mut cx, "button-group");
        let rows = shot.bands(want);
        assert_eq!(rows.len(), 2, "a standard row and a connected row: {rows:?}");
        let standard = shot.boxes(rows[0]);
        assert_eq!(standard.len(), 6, "two standard groups of three buttons: {standard:?}");
        let w: Vec<f32> = standard.iter().map(|b| shot.logical(b.right - b.left)).collect();
        let base = GROUP_BUTTON_WIDTH;
        for i in 0..3 {
            assert!((w[i] - base).abs() <= 1., "at rest each button is {base} px wide: {w:?}");
        }
        let growth = base * 0.15;
        assert!((w[4] - (base + growth)).abs() <= 1., "the pressed middle grows 15%: {w:?}");
        assert!(
            (w[3] - (base - growth / 2.)).abs() <= 1.,
            "its left neighbour gives up half: {w:?}"
        );
        assert!(
            (w[5] - (base - growth / 2.)).abs() <= 1.,
            "and so does its right neighbour: {w:?}"
        );
        let rest: f32 = w[0..3].iter().sum();
        let pressed: f32 = w[3..6].iter().sum();
        assert!((rest - pressed).abs() <= 1.5, "the group keeps its width: {rest} and {pressed}");
        let gap = shot.logical(standard[1].left - standard[0].right);
        assert!((gap - 12.).abs() <= 1., "12 px between standard buttons: {gap}");
        let connected_row = shot.boxes(rows[1]);
        assert_eq!(
            connected_row.len(),
            3,
            "three connected groups, each one box: {connected_row:?}"
        );
        let total = 3. * base + 2. * connected::BETWEEN_SPACE;
        for b in &connected_row {
            let got = shot.logical(b.right - b.left);
            assert!((got - total).abs() <= 1., "a connected group is {total} px wide: {got}");
            assert!(!shot.square_corner(*b), "and fully round at its outer ends");
        }
        let [at_rest, selected, pressed] = [0, 1, 2].map(|i| shot.top_gap(connected_row[i]));
        assert!(at_rest > 2. + 4., "small inner corners open the top of the 2 px gap: {at_rest}");
        assert!(
            selected > at_rest + 6.,
            "a selected button's inner corners are fully round: {selected}"
        );
        assert!(pressed < at_rest - 1., "a pressed button's inner corners are tighter: {pressed}");
    }

    // Card: six columns of three cards. Shadows make a column taller than its cards.
    open(&mut cx, "Card");
    {
        let shot = picture(&mut cx, "card");
        let stack = 3. * CARD_HEIGHT + 2. * 12.;
        let tall = shot.tall_bands(stack);
        assert_eq!(tall.len(), 1, "one band of stacked cards at least {stack} px tall: {tall:?}");
        // Shadows blur across the gaps, so the columns are found from the filled card's own colour
        // along the middle of its row, then spaced by a card and a gap.
        let scale = shot.scale;
        let middle = |row: usize| {
            tall[0].0 + ((row as f32 * (CARD_HEIGHT + 12.) + CARD_HEIGHT / 2.) * scale) as u32
        };
        let fill = [
            (CARD_FILLED >> 16) as u8,
            (CARD_FILLED >> 8 & 0xff) as u8,
            (CARD_FILLED & 0xff) as u8,
        ];
        let first = (0..shot.width)
            .find(|&x| {
                let p = shot.image.get_pixel(x, middle(1)).0;
                [p[0], p[1], p[2]] == fill
            })
            .expect("a filled card at rest");
        let pitch = ((CARD_WIDTH + 32.) * scale) as u32;
        let columns: Vec<Box> = (0..6)
            .map(|i| {
                let left = first + i * pitch;
                Box {
                    left,
                    right: left + (CARD_WIDTH * scale) as u32,
                    top: tall[0].0,
                    bottom: tall[0].1,
                }
            })
            .collect();
        let mut spans = [[0f32; 6]; 3];
        for (row, spans) in spans.iter_mut().enumerate() {
            for (i, column) in columns.iter().enumerate() {
                spans[i] = shot.span(*column, middle(row));
            }
        }
        let [elevated, filled, outlined] = spans;
        // At rest a flat card is its own width; an elevated one carries a 1 px shadow each side.
        assert!((filled[0] - CARD_WIDTH).abs() <= 1., "the filled card is {} px wide", filled[0]);
        assert!(
            (outlined[0] - CARD_WIDTH).abs() <= 1.,
            "the outlined card is {} px wide",
            outlined[0]
        );
        // GPUI blurs further than a browser: level 1 reaches about 5 px each side, not 1.
        assert!(
            elevated[0] > CARD_WIDTH && elevated[0] <= CARD_WIDTH + 2. * 8.,
            "the elevated card casts a shadow at rest: {} px",
            elevated[0]
        );
        // Hovered lifts every card, dragged lifts it more; focus and press change nothing.
        for (name, row) in [("elevated", elevated), ("filled", filled), ("outlined", outlined)] {
            assert!(row[1] > row[0], "{name}: hover lifts, {row:?}");
            assert!(row[4] > row[1], "{name}: dragging lifts more, {row:?}");
            assert_eq!(row[2], row[0], "{name}: focus keeps the height, {row:?}");
            assert_eq!(row[3], row[0], "{name}: press keeps the height, {row:?}");
        }
        let outline = shot.edge(columns[0], middle(2));
        assert!(
            (outline - card_outlined::OUTLINE_WIDTH).abs() < 0.5,
            "a {outline} px outline, want 1"
        );
        // The filled card at rest: its top edge found from its own colour, since the elevated card's
        // shadow fills the gap above it. A 12 px corner is paper 2 px in from the corner.
        let centre = (columns[0].left + columns[0].right) / 2;
        let is_fill = |x: u32, y: u32| {
            let p = shot.image.get_pixel(x, y).0;
            [p[0], p[1], p[2]] == fill
        };
        let top = (0..middle(1)).rev().take_while(|&y| is_fill(centre, y)).last().unwrap();
        let filled_box = Box {
            left: columns[0].left,
            right: columns[0].right,
            top,
            bottom: top + (CARD_HEIGHT * scale) as u32,
        };
        let inset = (2. * scale) as u32;
        assert!(
            shot.is_paper(filled_box.left + inset, top + inset),
            "a card's corners are rounded"
        );
        assert!(
            !shot.is_paper(filled_box.left + 6 * inset, top + inset),
            "and its top edge is there"
        );
        let disabled_box = Box { left: columns[5].left, right: columns[5].right, ..filled_box };
        assert_ne!(shot.fill(filled_box), shot.fill(disabled_box), "a disabled card fades");
    }

    // Checkbox: two rows, unselected and selected, each five states. The hovered, focused and
    // pressed ones show their 40 px round state layer; the others are the 18 px box alone.
    open(&mut cx, "Checkbox");
    {
        let shot = picture(&mut cx, "checkbox");
        let layer = checkbox::STATE_LAYER_SIZE;
        let rows = shot.bands(layer);
        assert_eq!(rows.len(), 2, "two rows as tall as the state layer: {rows:?}");
        let box_size = checkbox::CONTAINER_SIZE;
        let mut widths = Vec::new();
        for (row, selected) in rows.iter().zip([false, true]) {
            let boxes = shot.boxes(*row);
            assert_eq!(boxes.len(), 5, "five states, selected {selected}: {boxes:?}");
            let w: Vec<f32> = boxes.iter().map(|b| shot.logical(b.right - b.left)).collect();
            let h: Vec<f32> = boxes.iter().map(|b| shot.own_height(*b)).collect();
            for i in [0, 4] {
                assert!(
                    (w[i] - box_size).abs() <= 1. && (h[i] - box_size).abs() <= 1.,
                    "the box alone is {box_size} px: {w:?} by {h:?}"
                );
            }
            for i in [1, 2, 3] {
                assert!(
                    (w[i] - layer).abs() <= 1. && (h[i] - layer).abs() <= 1.,
                    "the state layer is {layer} px: {w:?} by {h:?}"
                );
            }
            let middle = (boxes[0].top + boxes[0].bottom) / 2;
            let centre = Box {
                left: boxes[0].left + 4 * shot.scale as u32,
                right: boxes[0].right - 4 * shot.scale as u32,
                top: boxes[0].top + 4 * shot.scale as u32,
                bottom: boxes[0].bottom - 4 * shot.scale as u32,
            };
            if selected {
                assert!(shot.has_light(centre), "a white check inside the selected box");
                let dark = |p: [u8; 4]| p[0] < 80;
                assert!(
                    dark(shot.image.get_pixel(boxes[0].left + 1, middle).0),
                    "the selected box is filled ink at its edge"
                );
                assert_ne!(shot.fill(boxes[0]), shot.fill(boxes[4]), "the disabled box fades");
            } else {
                let edge = shot.edge(boxes[0], middle);
                assert!(
                    (edge - checkbox::UNSELECTED_OUTLINE_WIDTH).abs() < 0.5,
                    "a {edge} px outline, want 2"
                );
                assert!(
                    shot.is_paper((centre.left + centre.right) / 2, middle),
                    "and paper inside"
                );
                assert_ne!(
                    shot.image.get_pixel(boxes[0].left + 1, middle),
                    shot.image.get_pixel(boxes[4].left + 1, middle),
                    "the disabled outline fades"
                );
            }
            widths.push(w);
        }
    }

    // Combobox: five fields in a row, the last with its menu open under it.
    open(&mut cx, "Combobox");
    {
        let shot = picture(&mut cx, "combobox");
        let field = combobox::MIN_HEIGHT;
        let rows = shot.tall_bands(field);
        assert_eq!(rows.len(), 1, "one row of fields at least {field} px tall: {rows:?}");
        let fields = shot.boxes(rows[0]);
        assert_eq!(fields.len(), 5, "five fields: {fields:?}");
        let widths: Vec<f32> = fields.iter().map(|b| shot.logical(b.right - b.left)).collect();
        for w in &widths[..4] {
            assert!(
                (w - COMBOBOX_WIDTH).abs() <= 1.,
                "a field is {COMBOBOX_WIDTH} px wide: {widths:?}"
            );
        }
        let top = rows[0].0;
        // The floated label sits on the outline, so the field's own top is half a label line down.
        let label_half = (combobox::FLOATED_LABEL_FONT.line_height / 2. * shot.scale) as u32;
        let middle = top + label_half + (field / 2. * shot.scale) as u32;
        let edges: Vec<f32> = fields.iter().map(|b| shot.edge(*b, middle)).collect();
        assert!(
            (edges[0] - combobox::OUTLINE_WIDTH).abs() < 0.5,
            "a 1 px outline at rest: {edges:?}"
        );
        assert!(
            (edges[1] - combobox::HOVER_OUTLINE_WIDTH).abs() < 0.5,
            "still 1 px hovered: {edges:?}"
        );
        assert!((edges[2] - combobox::FOCUS_OUTLINE_WIDTH).abs() < 0.5, "2 px focused: {edges:?}");
        assert!(
            (edges[3] - combobox::DISABLED_OUTLINE_WIDTH).abs() < 0.5,
            "1 px disabled: {edges:?}"
        );
        assert_ne!(
            shot.image.get_pixel(fields[0].left, middle),
            shot.image.get_pixel(fields[3].left, middle),
            "the disabled outline is fainter"
        );
        // A rounded corner: the outline arrives later down the left column than it does down a
        // column 8 px in, where the top edge is straight.
        let first_ink_down = |x: u32| (top..rows[0].1).find(|&y| !shot.is_paper(x, y)).unwrap();
        let at_corner = first_ink_down(fields[0].left);
        let along_top = first_ink_down(fields[0].left + (8. * shot.scale) as u32);
        // At 1x the arc puts the first ink one pixel lower; at 2x two or more. A square corner puts
        // it level.
        assert!(
            at_corner > along_top,
            "the outline's corner is rounded: {at_corner} vs {along_top}"
        );
        // The field's height, top outline to bottom outline, down the straight column; the band
        // also holds the label above and, through the open column, the captions below.
        let x8 = fields[0].left + (8. * shot.scale) as u32;
        let bottom_outline = (along_top + (40. * shot.scale) as u32..rows[0].1)
            .find(|&y| !shot.is_paper(x8, y))
            .unwrap();
        let closed = shot.logical(bottom_outline + shot.scale as u32 - along_top);
        assert!((closed - field).abs() <= 1.5, "a field is {closed} px tall, want {field}");
        let open = shot.own_height(fields[4]);
        let menu = 2. * combobox::MENU_VERTICAL_PADDING + 2. * combobox::MENU_ITEM_HEIGHT;
        assert!(open >= closed + menu, "the open one carries a {menu} px menu under it: {open} px");
    }

    // Date input: the dialog at its token size, white on the paper, with a 28 px corner, a header
    // 120 px tall closed by a rule, and its shadow under it.
    open(&mut cx, "Date input");
    {
        let shot = picture(&mut cx, "date-input");
        let s = shot.scale;
        // The page margin is 48 px; the dialog's left edge is there. Probe 48 px in and down, clear
        // of the corner and the text.
        let probe_x = ((48. + 48.) * s) as u32;
        let probe_y = ((48. + 48.) * s) as u32;
        let (left, width) = shot.surface_run_across(probe_x, probe_y);
        assert!(
            (width - date_input::CONTAINER_WIDTH).abs() <= 1.,
            "the dialog is {width} px wide, want 328"
        );
        // Down the column 28 px in from the right edge, which the corner does not touch and the
        // actions, inset 32 px, do not reach.
        let right_x = left + ((date_input::CONTAINER_WIDTH - 28.) * s) as u32;
        // The rule and the field cross the column, so the top comes from the run above them and
        // the bottom from the run near the foot.
        let (top, _) = shot.surface_run_down(right_x, probe_y);
        let near_foot = top + ((date_input::CONTAINER_HEIGHT - 8.) * s) as u32;
        let (foot_start, foot_run) = shot.surface_run_down(right_x, near_foot);
        let bottom = foot_start + (foot_run * s) as u32;
        let height = shot.logical(bottom - top);
        assert!(
            (height - date_input::CONTAINER_HEIGHT).abs() <= 1.5,
            "the dialog is {height} px tall, want 512"
        );
        let corner = (8. * s) as u32;
        // The shadow fills the corner's notch, so the notch is simply not surface.
        assert!(
            !shot.is_surface(left + corner, top + corner),
            "a 28 px corner leaves no surface 8 px in"
        );
        assert!(shot.is_surface(left + 4 * corner, top + 4 * corner), "and surface 32 px in");
        let header_bottom = top + (date_input::HEADER_CONTAINER_HEIGHT * s) as u32;
        let mid_x = left + ((date_input::CONTAINER_WIDTH / 2.) * s) as u32;
        assert!(!shot.is_surface(mid_x, header_bottom - 1), "a rule closes the header at 120 px");
        assert!(
            shot.is_surface(mid_x, header_bottom - (3. * s) as u32),
            "surface just above the rule"
        );
        assert!(shot.is_surface(mid_x, header_bottom + (3. * s) as u32), "and just below it");
        let below = top + ((date_input::CONTAINER_HEIGHT + 3.) * s) as u32;
        assert!(
            !shot.is_paper(mid_x, below) && !shot.is_surface(mid_x, below),
            "a shadow falls under the dialog"
        );
    }

    // Datepicker: the dialog at its token size, white on the paper, with a 28 px corner, a
    // header 120 px tall closed by a rule, the grid of 48 px cells under the month and weekday
    // rows, the selected day a filled 40 px circle and today a 1 px ring, and a shadow under it.
    open(&mut cx, "Datepicker");
    {
        let shot = picture(&mut cx, "datepicker");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        // The page margin is 48 px; the dialog's left edge is there. Probe 48 px in and down, clear
        // of the corner and between the header's two lines.
        let (left, width) = shot.surface_run_across(at(48. + 48.), at(48. + 48.));
        assert!(
            (width - picker::CONTAINER_WIDTH).abs() <= 1.,
            "the dialog is {width} px wide, want 360"
        );
        // The top from a column through the header's empty right side; the bottom from one through
        // the foot's empty left side, where the actions do not reach.
        let (top, _) =
            shot.surface_run_down(left + at(picker::CONTAINER_WIDTH - 40.), at(48. + 48.));
        let (foot_start, foot_run) =
            shot.surface_run_down(left + at(40.), top + at(picker::CONTAINER_HEIGHT - 8.));
        let height = shot.logical(foot_start + at(foot_run) - top);
        assert!(
            (height - picker::CONTAINER_HEIGHT).abs() <= 1.5,
            "the dialog is {height} px tall, want 568"
        );
        let corner = at(8.);
        assert!(
            !shot.is_surface(left + corner, top + corner),
            "a 28 px corner leaves no surface 8 px in"
        );
        assert!(shot.is_surface(left + 4 * corner, top + 4 * corner), "and surface 32 px in");
        let header_bottom = top + at(picker::HEADER_CONTAINER_HEIGHT);
        let mid_x = left + at(picker::CONTAINER_WIDTH / 2.);
        assert!(!shot.is_surface(mid_x, header_bottom - 1), "a rule closes the header at 120 px");
        assert!(shot.is_surface(mid_x, header_bottom - at(3.)), "surface just above the rule");
        assert!(shot.is_surface(mid_x, header_bottom + at(3.)), "and just below it");
        let cell = picker::RECOMMENDED_SIZE_FOR_ACCESSIBILITY;
        let grid_top = picker::HEADER_CONTAINER_HEIGHT + picker::MONTH_YEAR_HEIGHT + cell;
        let cell_origin = |day: usize| {
            let (row, column) = picker_cell(day);
            (
                left + at(picker::HORIZONTAL_PADDING + column as f32 * cell),
                top + at(grid_top + row as f32 * cell),
            )
        };
        let (x, y) = cell_origin(PICKER_SELECTED);
        let selected = shot.not_surface_box(x, y, at(cell));
        assert_eq!(
            selected,
            (4., 4., 40., 40.),
            "the selected day fills a 40 px circle 4 px into its cell"
        );
        // Its number is white on the fill: light pixels somewhere inside the circle's middle.
        let light_inside = (y + at(16.)..y + at(32.))
            .flat_map(|yy| (x + at(12.)..x + at(36.)).map(move |xx| (xx, yy)))
            .filter(|&(xx, yy)| shot.is_light(xx, yy))
            .count();
        assert!(light_inside > 0, "its number is light on the fill");
        let (x, y) = cell_origin(PICKER_TODAY);
        let today = shot.not_surface_box(x, y, at(cell));
        assert_eq!(today, (4., 4., 40., 40.), "today is ringed by a 40 px circle: {today:?}");
        let ring = (x + at(4.)..x + at(cell))
            .take_while(|&xx| !shot.is_surface(xx, y + at(cell / 2.)))
            .count();
        assert!(
            (shot.logical(ring as u32) - picker::DATE_TODAY_CONTAINER_OUTLINE_WIDTH).abs() <= 0.5,
            "a 1 px ring"
        );
        let (x, y) = cell_origin(PICKER_SELECTED + 1);
        let plain = shot.not_surface_box(x, y, at(cell));
        assert!(plain.2 < 20. && plain.3 < 20., "a plain day is only its number: {plain:?}");
        let below = top + at(picker::CONTAINER_HEIGHT + 3.);
        assert!(
            !shot.is_paper(mid_x, below) && !shot.is_surface(mid_x, below),
            "a shadow falls under the dialog"
        );
    }

    // Drawer: 360 px wide and the page's full height, white on the paper, square at the left
    // corners and 16 px round at the right, the active pill 336 by 56 px 12 px in, a shadow
    // off its right edge.
    open(&mut cx, "Drawer");
    {
        // The pointer is still where the library's name was; off the items, nothing is hovered.
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
        let shot = picture(&mut cx, "drawer");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        // The page margin is 48 px; the drawer's left edge is there. Width along the headline's
        // row, right of the word; height down a column 6 px in, where the left corners are square.
        let (left, width) = shot.surface_run_across(at(48. + 200.), at(48. + 24.));
        assert!(
            (width - drawer::CONTAINER_WIDTH).abs() <= 1.,
            "the drawer is {width} px wide, want 360"
        );
        let (top, height) = shot.surface_run_down(left + at(6.), at(48. + 24.));
        assert!(
            (height - DRAWER_HEIGHT).abs() <= 1.5,
            "the drawer is {height} px tall, want {DRAWER_HEIGHT}"
        );
        assert_eq!(shot.logical(top), 48., "it starts at the page's top");
        let right = left + at(drawer::CONTAINER_WIDTH);
        assert!(shot.is_surface_drawer(left + 1, top + 1), "the left corners are square");
        assert!(
            !shot.is_surface_drawer(right - at(3.), top + at(3.)),
            "the right corners are 16 px round"
        );
        assert!(shot.is_surface_drawer(right - at(20.), top + at(3.)), "and straight 20 px in");
        // The active pill: the first item, under the 12 px top padding and the 56 px headline.
        let row_top = top + at(12. + drawer::ACTIVE_INDICATOR_HEIGHT);
        let pill = shot.not_surface_box_drawer(
            left,
            row_top,
            at(drawer::CONTAINER_WIDTH),
            at(drawer::ACTIVE_INDICATOR_HEIGHT),
        );
        assert_eq!(
            pill,
            (12., 0., 336., 56.),
            "the active pill is 336 by 56 px, 12 px in: {pill:?}"
        );
        assert!(
            shot.is_surface_drawer(left + at(12. + 3.), row_top + at(3.)),
            "the pill's ends are round"
        );
        // Its icon and label are light on the fill: light pixels somewhere in the icon's 24 px box.
        let light_inside = (row_top + at(16.)..row_top + at(40.))
            .flat_map(|yy| (left + at(28.)..left + at(52.)).map(move |xx| (xx, yy)))
            .filter(|&(xx, yy)| shot.is_light(xx, yy))
            .count();
        assert!(light_inside > 0, "its icon is light on the fill");
        // The next item is only its icon and label, 16 px in from the pill's edge.
        let next = shot.not_surface_box_drawer(
            left,
            row_top + at(56.),
            at(drawer::CONTAINER_WIDTH),
            at(56.),
        );
        // The symbol's ink starts a few pixels inside its 24 px box, which starts 28 px in.
        assert!(
            (28. ..34.).contains(&next.0) && next.2 < 200.,
            "the inactive item has no pill: {next:?}"
        );
        let beside = right + at(2.);
        let mid_y = top + at(DRAWER_HEIGHT / 2.);
        assert!(
            !shot.is_paper(beside, mid_y) && !shot.is_surface_drawer(beside, mid_y),
            "a shadow falls off the right edge"
        );

        // The item's corners are the drawer's own: going down from the top edge of each, the
        // right end is cut back by the same amount.
        let cut = |edge: u32, y: u32, drawn: &dyn Fn(u32, u32) -> bool| {
            (0..at(40.)).find(|&i| drawn(edge - 1 - i, y)).map(|i| shot.logical(i))
        };
        let item_right = left + at(drawer::ITEM_PADDING + drawer::ACTIVE_INDICATOR_WIDTH);
        // Only solid pixels count on both, so soft edges are left out of each the same way.
        let solid = shot.image.get_pixel(left + at(180.), row_top + at(6.)).0;
        for y in 0..at(20.) {
            let container = cut(right, top + y, &|x, y| shot.is_surface_drawer(x, y));
            let item = cut(item_right, row_top + y, &|x, y| shot.image.get_pixel(x, y).0 == solid);
            let gap = container.zip(item).map(|(c, i)| (c - i).abs());
            assert!(
                gap.is_some_and(|g| g <= 1.5),
                "row {y}: the item's corner matches the drawer's: {item:?}, {container:?}"
            );
        }

        // Hovering an item tints the same shape the active one fills: same box, same corners.
        let over = |item: f32| {
            let y = row_top + at((item + 0.5) * drawer::ACTIVE_INDICATOR_HEIGHT);
            point(px(shot.logical(left + at(180.))), px(shot.logical(y)))
        };
        cx.simulate_mouse_move(window, over(1.), None, none);
        let hover = picture(&mut cx, "drawer-hover");
        let row = row_top + at(drawer::ACTIVE_INDICATOR_HEIGHT);
        let tinted = hover.not_surface_box_drawer(
            left,
            row,
            at(drawer::CONTAINER_WIDTH),
            at(drawer::ACTIVE_INDICATOR_HEIGHT),
        );
        assert_eq!(tinted, pill, "a hovered item's tint is the active pill's box");
        // Row by row, the tint starts where the active pill does, so the curves are the same.
        let start = |shot: &Picture, y: u32| {
            (left..right).find(|&x| !shot.is_surface_drawer(x, y)).map(|x| shot.logical(x - left))
        };
        for y in 0..at(drawer::ACTIVE_INDICATOR_HEIGHT) {
            let (active, hovered) = (start(&shot, row_top + y), start(&hover, row + y));
            let gap = active.zip(hovered).map(|(a, h)| (a - h).abs());
            assert!(
                gap.is_some_and(|g| g <= 1.5),
                "row {y}: the hovered end follows the active pill's: {hovered:?}, {active:?}"
            );
        }
        let fill = |shot: &Picture| shot.image.get_pixel(left + at(180.), row_top + at(6.)).0;
        cx.simulate_mouse_move(window, over(0.), None, none);
        let active_hover = picture(&mut cx, "drawer-hover-active");
        assert_ne!(fill(&active_hover), fill(&shot), "the active item answers a hover too");
        cx.simulate_mouse_move(window, off, None, none);
    }

    // Dropdown menu: two white menus on the paper. The text one is the 112 px minimum wide and
    // 160 px tall, with a 4 px corner, its three labels 48 px apart and 12 px in. The icon one
    // puts a 24 px icon at 12 px and the label 12 px after it.
    open(&mut cx, "Dropdown menu");
    {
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
        assert!(
            !shot.is_surface_dropdown_menu(left, top),
            "a 4 px corner leaves the corner pixel off the surface"
        );
        assert!(shot.is_surface_dropdown_menu(left + at(4.), top + at(4.)), "and surface 4 px in");
        let right = left + at(width);
        let bottom = top + at(height);
        let rows = shot.ink_rows(left, right, top, bottom);
        assert_eq!(rows.len(), 3, "three labels in ink: {rows:?}");
        let pitch = shot.logical(rows[1].0 - rows[0].0);
        assert!(
            (pitch - menu::ITEM_CONTAINER_HEIGHT).abs() <= 1.,
            "labels {pitch} px apart, want 48"
        );
        let first_middle = shot.logical((rows[0].0 + rows[0].1) / 2 - top);
        assert!(
            (first_middle - (menu::VERTICAL_PADDING + menu::ITEM_CONTAINER_HEIGHT / 2.)).abs()
                <= 2.,
            "the first label is centred in its 48 px: {first_middle}"
        );
        let inset = shot.first_ink_column(left, rows[0].0, rows[0].1);
        assert!(
            (inset - menu::ITEM_HORIZONTAL_PADDING).abs() <= 2.,
            "the label starts {inset} px in, want about 12"
        );
        let below = bottom + at(3.);
        assert!(
            !shot.is_paper(left + at(56.), below)
                && !shot.is_surface_dropdown_menu(left + at(56.), below),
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
        let label_start = shot.first_ink_column(left2 + at(12. + 24. + 4.), rows2[0].0, rows2[0].1)
            + 12.
            + 24.
            + 4.;
        assert!(
            (48. ..52.).contains(&label_start),
            "the label starts after icon and gap, at about 48 px: {label_start}"
        );
    }

    // Header: two white bars across the page, 64 px tall and square. In each, four runs of
    // ink: the menu glyph inside its target 4 px in, the title 64 px in, and the two actions at
    // the end with their targets touching. The second bar casts a shadow; the first does not.
    open(&mut cx, "Header");
    {
        // The pointer is still where the library's name was; off the icons, nothing is hovered.
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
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
        assert!(shot.is_surface_header(left, top), "the corners are square");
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
        let (top2, height2) =
            shot.surface_run_down(at(48. + 300.), bottom + at(24. + 20. + 48. + 8.));
        assert!(
            (height2 - app_bar::CONTAINER_HEIGHT).abs() <= 1.,
            "the scrolled bar is {height2} px tall"
        );
        let bottom2 = top2 + at(height2);
        assert!(
            !under(bottom2 + at(2.)) && !shot.is_surface_header(left + at(300.), bottom2 + at(2.)),
            "a shadow falls under the scrolled bar"
        );

        // Hovering an icon button, here at the corner of its 48 px target, tints a 40 px circle in
        // the middle of it. The other bar's button of the same name stays as it was.
        let corner = point(px(shot.logical(left) + 4. + 2.), px(shot.logical(top) + 8. + 2.));
        cx.simulate_mouse_move(window, corner, None, none);
        let hover = picture(&mut cx, "header-hover");
        let tint = |y: u32| {
            let mut drawn = (left..left + at(56.)).filter(|&x| !hover.is_surface_header(x, y));
            let first = drawn.next()?;
            let end = drawn.next_back().unwrap_or(first) + 1;
            Some((shot.logical(first - left), shot.logical(end - left)))
        };
        let middle = tint(top + at(32.)).expect("the hovered icon button is tinted");
        assert!(
            (middle.0 - 8.).abs() <= 1. && (middle.1 - 48.).abs() <= 1.,
            "the tint is 40 px across, 4 px inside the target: {middle:?}"
        );
        for (y, want) in [(11., None), (53., None), (14., Some(20.)), (50., Some(20.))] {
            // A 40 px circle is about 17 to 23 px wide 2 px in from its top or bottom edge.
            let width = tint(top + at(y)).map(|(start, end)| end - start);
            let same = match (width, want) {
                (None, None) => true,
                (Some(w), Some(want)) => (w - want).abs() <= 6.,
                _ => false,
            };
            assert!(same, "the tint is a circle, {y} px down: {width:?}");
        }
        let other = (left + at(12.), top2 + at(32.));
        assert!(
            hover.is_surface_header(other.0, other.1),
            "the second bar's menu button is not hovered"
        );
        cx.simulate_mouse_move(window, off, None, none);
    }

    // Icon: four symbols in a row, each drawn in a 24 px box. A symbol's ink stays inside its
    // box and fills most of it; the boxes sit at the column pitch the captions set.
    open(&mut cx, "Icon");
    {
        let shot = picture(&mut cx, "icon");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        // The captions are grey, so the ink words are the four symbols, the title Sizes, then the
        // same symbol at five sizes. Each is found at its middle, and its box is centred there.
        let words = shot.ink_words();
        assert_eq!(words.len(), 10, "four symbols, a title and five sizes in ink: {words:?}");
        let (items, sizes) = (&words[..4], &words[5..]);
        let mut last_right = 0.;
        for (i, item) in items.iter().enumerate() {
            // The symbol's box is centred over its caption; look 16 px either side of its middle.
            let centre = (f32::from(item.x) * s) as u32;
            let row_top = (f32::from(item.y) * s) as u32 - at(icon::SIZE / 2.);
            let (l, t, w, h) =
                shot.ink_box(centre - at(16.), centre + at(16.), row_top, row_top + at(icon::SIZE));
            assert!(w <= icon::SIZE && h <= icon::SIZE, "symbol {i} is inside 24 px: {w} by {h}");
            assert!(w >= 14. && h >= 14., "symbol {i} fills most of its box: {w} by {h}");
            assert!(
                t >= 0. && t + h <= icon::SIZE,
                "symbol {i} sits inside the box's rows: {t} + {h}"
            );
            let left = shot.logical(centre - at(16.)) + l;
            assert!(left > last_right, "symbols run left to right: {left} after {last_right}");
            last_right = left + w;
        }
        // Home at each size: how wide its ink is, and how thick its left wall is, from the
        // numbers in Google's files. The wall is what a stretched 24 px file would get wrong.
        for (item, (size, wide, wall)) in sizes.iter().zip([
            (18., 12., 1.5),
            (20., 12., 1.5),
            (24., 16., 2.),
            (40., 26.7, 2.8),
            (48., 32., 3.),
        ]) {
            // They stand on one line, so the middle of the row is the tallest one's middle only.
            let (x, row) = ((f32::from(item.x) * s) as u32, (f32::from(item.y) * s) as u32);
            let (l, t, w, h) = shot.ink_box(x - at(26.), x + at(26.), row - at(26.), row + at(26.));
            assert!((w - wide).abs() <= 1.5, "home at {size} px is {w} px wide, want {wide}");
            assert!(h <= size, "home at {size} px is inside its box: {h}");
            let start = x - at(26.) + at(l);
            // Halfway down the ink, under the roof.
            let y = row - at(26.) + at(t + h / 2.);
            let ink = |x: u32| shot.image.get_pixel(x, y).0.iter().take(3).all(|&c| c < 80);
            let from = (start..x).find(|&x| ink(x)).expect("a left wall");
            let thick = shot.logical((from..x).take_while(|&x| ink(x)).count() as u32);
            assert!(
                thick > wall - 1.1 && thick <= wall + 0.6,
                "home at {size} px has a {thick} px wall, want {wall}"
            );
        }
    }

    // List: one white list 360 px wide with a 16 px corner, three items of 56, 72 and 88 px
    // with a divider along the foot of the first two, inset 16 px; the leading icon 16 px in
    // and the label 52 px in; the avatar a 40 px circle 16 px in and 16 px down; the picture
    // 56 px square 16 px in.
    open(&mut cx, "List");
    {
        // The pointer is still where the library's name was; off the list, nothing is hovered.
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
        let shot = picture(&mut cx, "list");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        // The list's left edge is the page margin. Its top comes from a column 200 px in, clear of
        // the text, running up from inside the first item; its width from a row 52 px down, under
        // the first item's icon and clear of the corner; its foot from the same column inside the
        // last item.
        let total = list::ITEM_ONE_LINE_CONTAINER_HEIGHT
            + list::ITEM_TWO_LINE_CONTAINER_HEIGHT
            + list::ITEM_THREE_LINE_CONTAINER_HEIGHT;
        let (top, _) = shot.surface_run_down(at(48. + 200.), at(200.));
        let (left, width) = shot.surface_run_across(at(48. + 8.), top + at(52.));
        assert!((width - LIST_WIDTH).abs() <= 1., "the list is {width} px wide, want 360");
        let (foot_start, foot_run) = shot.surface_run_down(left + at(200.), top + at(total - 8.));
        let height = shot.logical(foot_start + at(foot_run) - top);
        assert!((height - total).abs() <= 1., "three items make {height} px, want {total}");
        assert!(
            !shot.is_surface_list(left + at(2.), top + at(2.)),
            "a 16 px corner leaves no surface 2 px in"
        );
        assert!(shot.is_surface_list(left + at(16.), top + at(16.)), "and surface 16 px in");
        // Dividers: down a column 250 px in, clear of the text, the only rows off the surface.
        let rows = shot.not_surface_rows(left + at(250.), top, top + at(total));
        let one = list::ITEM_ONE_LINE_CONTAINER_HEIGHT;
        let two = one + list::ITEM_TWO_LINE_CONTAINER_HEIGHT;
        assert!(
            rows.iter().all(|&r| (r - (one - 1.)).abs() < 1.5 || (r - (two - 1.)).abs() < 1.5),
            "dividers at 55 and 127 px only: {rows:?}"
        );
        assert!(
            rows.iter().any(|&r| (r - (one - 1.)).abs() < 1.5)
                && rows.iter().any(|&r| (r - (two - 1.)).abs() < 1.5),
            "both dividers drawn: {rows:?}"
        );
        let divider_y = top + at(one) - 1;
        let (d_left, d_width) = {
            let l = (left..left + at(LIST_WIDTH))
                .find(|&x| !shot.is_surface_list(x, divider_y))
                .unwrap();
            let r = (left..left + at(LIST_WIDTH))
                .rev()
                .find(|&x| !shot.is_surface_list(x, divider_y))
                .unwrap();
            (shot.logical(l - left), shot.logical(r + 1 - l))
        };
        assert!(
            (d_left - 16.).abs() <= 1. && (d_width - (LIST_WIDTH - 32.)).abs() <= 1.,
            "the divider runs 16 px in from each side: {d_left} + {d_width}"
        );
        // The one-line item: icon ink inside a 24 px box at 16, label at 52.
        let icon_start = shot.first_ink_column(left, top, top + at(one));
        assert!(
            (16. ..24.).contains(&icon_start),
            "the leading icon's ink starts inside its box at 16 px: {icon_start}"
        );
        let label_start = shot.first_ink_column(left + at(44.), top, top + at(one)) + 44.;
        assert!((52. ..56.).contains(&label_start), "the label starts 52 px in: {label_start}");
        // The two-line item: a 40 px ink circle 16 px in and 16 px down.
        let avatar = shot.colour_box(
            INK_HEX,
            left,
            top + at(one),
            at(60.),
            at(list::ITEM_TWO_LINE_CONTAINER_HEIGHT),
        );
        assert_eq!(avatar, (16., 16., 40., 40.), "the avatar: {avatar:?}");
        // The three-line item: a 56 px grey square 16 px in, centred.
        let image = shot.colour_box(
            LIST_IMAGE,
            left,
            top + at(two),
            at(76.),
            at(list::ITEM_THREE_LINE_CONTAINER_HEIGHT),
        );
        assert_eq!(image, (16., 16., 56., 56.), "the picture: {image:?}");

        // Hovering an item tints the whole of it and nothing outside the list: every pixel off the
        // list stays as it was, so the first and last items follow the round corners.
        let three = total - list::ITEM_THREE_LINE_CONTAINER_HEIGHT;
        for (name, from, to) in [
            ("list-hover-first", 0., one),
            ("list-hover-middle", one, two),
            ("list-hover-last", three, total),
        ] {
            let middle = shot.logical(top) + (from + to) / 2.;
            let over = point(px(shot.logical(left) + 250.), px(middle));
            cx.simulate_mouse_move(window, over, None, none);
            let hover = picture(&mut cx, name);
            let same = |x: u32, y: u32| hover.image.get_pixel(x, y) == shot.image.get_pixel(x, y);
            // Clear of the text and icons: near both sides halfway down, and near the top and foot.
            let half = (from + to) / 2.;
            for (x, y) in [(4., half), (LIST_WIDTH - 4., half), (250., from + 2.), (250., to - 3.)]
            {
                assert!(!same(left + at(x), top + at(y)), "{name}: not tinted at {x}, {y}");
            }
            for y in top..top + at(total) {
                for x in left - at(2.)..left + at(LIST_WIDTH + 2.) {
                    let inside = shot.logical(y - top) >= from && shot.logical(y - top) < to;
                    // Paper on every side: the curve's own soft edge, a pixel wide, is left out.
                    let paper =
                        (x - 1..=x + 1).all(|x| (y - 1..=y + 1).all(|y| shot.is_paper(x, y)));
                    assert!(same(x, y) || (inside && !paper), "{name}: drawn outside at {x}, {y}");
                }
            }
        }
        cx.simulate_mouse_move(window, off, None, none);
    }

    // Modal: one white dialog 280 px wide and 180 px tall with a 28 px corner; the headline's
    // ink inside the 24 px padding, the two actions at the end 8 px apart, and a shadow under
    // it.
    open(&mut cx, "Modal");
    {
        // The pointer is still where the library's name was; off the dialog, nothing is hovered.
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
        let shot = picture(&mut cx, "modal");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        // The dialog's left edge is the page margin and its top is under the header; its top from
        // a column 140 px in running up from inside the top padding, its width from the row 8 px
        // under the headline, its foot from a column 40 px in running down inside the bottom
        // padding, where the actions do not reach.
        let (top, _) = shot.surface_run_down(at(48. + 140.), at(165.));
        let headline_bottom = dialog::PADDING + dialog::HEADLINE_FONT.line_height;
        let (left, width) = shot.surface_run_across(at(48. + 140.), top + at(headline_bottom + 8.));
        assert!((width - dialog::MIN_WIDTH).abs() <= 1., "the dialog is {width} px wide, want 280");
        let (foot_start, foot_run) = shot.surface_run_down(left + at(40.), top + at(172.));
        let height = shot.logical(foot_start + at(foot_run) - top);
        assert!((height - 180.).abs() <= 1.5, "the dialog is {height} px tall, want 180");
        let corner = at(8.);
        assert!(
            !shot.is_surface(left + corner, top + corner),
            "a 28 px corner leaves no surface 8 px in"
        );
        // Past the corner's 28 px the top edge is straight: surface 32 px in, 8 px down, in the
        // padding above the headline.
        assert!(
            shot.is_surface(left + 4 * corner, top + corner),
            "and surface 32 px in along the top"
        );
        // The headline: its ink starts at the 24 px padding and within its 32 px line.
        let headline = shot.ink_box_modal(left, top, at(dialog::MIN_WIDTH), at(headline_bottom));
        assert!(
            (24. ..27.).contains(&headline.0),
            "the headline starts at the padding: {headline:?}"
        );
        assert!(
            headline.1 >= 24. && headline.1 + headline.3 <= headline_bottom,
            "and sits in its line: {headline:?}"
        );
        // The actions: two words in the last 40 px above the bottom padding, the second ending 12 px
        // inside the padding, and 32 px of space between them, 12 + 8 + 12, plus the letters'
        // side bearings.
        let row_top = top + at(180. - dialog::PADDING - 40.);
        let actions =
            shot.ink_columns_modal(left, left + at(dialog::MIN_WIDTH), row_top, row_top + at(40.));
        assert_eq!(actions.len(), 2, "two actions: {actions:?}");
        let end = shot.logical(actions[1].1 + 1 - left);
        assert!(
            (end - (dialog::MIN_WIDTH - dialog::PADDING - TEXT_BUTTON_PADDING)).abs() <= 2.,
            "the last action ends inside the padding: {end}"
        );
        let between = shot.logical(actions[1].0 - actions[0].1 - 1);
        assert!(
            (between - (2. * TEXT_BUTTON_PADDING + dialog::BUTTONS_MAIN_AXIS_SPACING)).abs() <= 4.,
            "the actions are 8 px apart, plus their padding: {between}"
        );
        let below = top + at(180. + 3.);
        assert!(
            !shot.is_paper(left + at(140.), below) && !shot.is_surface(left + at(140.), below),
            "a shadow falls under the dialog"
        );

        // Hovering an action tints a 40 px pill around its word, round at both ends, and leaves the
        // rest of the picture as it was.
        for (name, word) in [("modal-hover-first", actions[0]), ("modal-hover", actions[1])] {
            let middle = shot.logical(word.0 + (word.1 - word.0) / 2);
            let over = point(px(middle), px(shot.logical(row_top) + 20.));
            cx.simulate_mouse_move(window, over, None, none);
            let hover = picture(&mut cx, name);
            let run = |y: u32| {
                let changed = |x: &u32| hover.image.get_pixel(*x, y) != shot.image.get_pixel(*x, y);
                let mut xs = (left - at(4.)..left + at(dialog::MIN_WIDTH + 4.)).filter(changed);
                let first = xs.next()?;
                Some((first, xs.next_back().unwrap_or(first) + 1))
            };
            let rows: Vec<u32> = (top..top + at(180.)).filter(|&y| run(y).is_some()).collect();
            let tall = shot.logical(rows.len() as u32);
            assert!((tall - TEXT_BUTTON_HEIGHT).abs() <= 1., "{name}: {tall} px tall, want 40");
            let wide = |y: f32| run(row_top + at(y)).map_or(0., |(l, r)| shot.logical(r - l));
            let word_wide = shot.logical(word.1 + 1 - word.0);
            let want = word_wide + 2. * TEXT_BUTTON_PADDING;
            // A word's ink is up to 5 px narrower than the text box the padding goes round.
            let more = wide(20.) - want;
            assert!((-1. ..=5.).contains(&more), "{name}: {} px wide, want {want}", wide(20.));
            if word == actions[1] {
                let end = run(row_top + at(20.)).map(|(_, r)| shot.logical(r - left));
                let inside = dialog::MIN_WIDTH - dialog::PADDING;
                assert!(end.is_some_and(|e| (e - inside).abs() <= 1.), "{name}: ends at {end:?}");
            }
            // A 20 px corner takes about 11 px off each side 2 px in from the top or the foot.
            for y in [2., 37.] {
                let off = wide(20.) - wide(y);
                assert!(
                    (14. ..=30.).contains(&off),
                    "{name}: round ends, {off} px narrower at {y}"
                );
            }
        }
        cx.simulate_mouse_move(window, off, None, none);
    }

    // Navigation: one white bar across the page, 80 px tall and square, with a shadow under
    // it. Four destinations share its width. The first has a 56 by 32 px ink pill 12 px down,
    // centred in its quarter, with a light icon inside and its label 4 px under; the second has
    // only its icon and label.
    open(&mut cx, "Navigation");
    {
        // The pointer is still where the library's name was; off the items, nothing is hovered.
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
        let shot = picture(&mut cx, "navigation");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let quarter = (WIDTH - 96.) / 4.;
        // The bar's left edge is the page margin. Its height down the seam between the first two
        // destinations, its width along the row 4 px down, above every pill.
        let (top, height) = shot.surface_run_down(at(48. + quarter), at(200.));
        assert!(
            (height - bar::TALL_CONTAINER_HEIGHT).abs() <= 1.,
            "the bar is {height} px tall, want 80"
        );
        let (left, width) = shot.surface_run_across(at(48. + quarter), top + at(4.));
        assert!((width - (WIDTH - 96.)).abs() <= 1., "the bar runs the page's width: {width}");
        assert!(shot.is_surface_navigation(left, top), "the corners are square");
        let pill_rows = at(bar::INDICATOR_VERTICAL_OFFSET + bar::ACTIVE_INDICATOR_HEIGHT + 2.);
        let pill = shot.colour_box(INK_HEX, left, top, at(quarter), pill_rows);
        let pill_left = quarter / 2. - bar::ACTIVE_INDICATOR_WIDTH / 2.;
        assert!(
            (pill.0 - pill_left).abs() <= 1. && pill.1 == 12. && pill.2 == 56. && pill.3 == 32.,
            "the active pill, 56 by 32 px, 12 px down, centred: {pill:?}"
        );
        let px0 = left + at(pill.0);
        let py0 = top + at(12.);
        assert!(
            shot.is_surface_navigation(px0 + at(2.), py0 + at(2.)),
            "the pill's ends are round"
        );
        let light_inside = (py0 + at(6.)..py0 + at(26.))
            .flat_map(|yy| (px0 + at(18.)..px0 + at(38.)).map(move |xx| (xx, yy)))
            .filter(|&(xx, yy)| shot.is_light(xx, yy))
            .count();
        assert!(light_inside > 0, "the icon is light on the pill");
        let label_top =
            shot.first_ink_row(left, left + at(quarter), py0 + at(bar::ACTIVE_INDICATOR_HEIGHT));
        assert!(
            (2. ..10.).contains(&label_top),
            "the label's ink begins just under the 4 px gap: {label_top}"
        );
        let second = shot.colour_box(INK_HEX, left + at(quarter), top, at(quarter), pill_rows);
        assert!(
            second.2 <= bar::ITEM_ICON_SIZE && second.3 <= bar::ITEM_ICON_SIZE,
            "the second destination has only its icon: {second:?}"
        );
        let below = top + at(bar::TALL_CONTAINER_HEIGHT + 3.);
        assert!(
            !shot.is_paper(left + at(quarter), below)
                && !shot.is_surface_navigation(left + at(quarter), below),
            "a shadow falls under the bar"
        );

        // Hovering an item, here on its label, tints the same pill the active one fills: row by row
        // the two start and end at the same place in their quarters.
        let item = at(quarter);
        let over = |i: u32| {
            let y = py0 + at(bar::ACTIVE_INDICATOR_HEIGHT + 12.);
            point(px(shot.logical(left + i * item + item / 2)), px(shot.logical(y)))
        };
        cx.simulate_mouse_move(window, over(1), None, none);
        let hover = picture(&mut cx, "navigation-hover");
        let ends = |shot: &Picture, i: u32, y: u32| {
            let x0 = left + i * item;
            let mut drawn = (x0..x0 + item).filter(|&x| !shot.is_surface_navigation(x, y));
            let first = drawn.next()?;
            Some((shot.logical(first - x0), shot.logical(drawn.next_back().unwrap_or(first) - x0)))
        };
        for y in py0..py0 + at(bar::ACTIVE_INDICATOR_HEIGHT) {
            let (active, hovered) = (ends(&shot, 0, y), ends(&hover, 1, y));
            let same = active
                .zip(hovered)
                .is_some_and(|(a, h)| (a.0 - h.0).abs() <= 1.5 && (a.1 - h.1).abs() <= 1.5);
            assert!(same, "the hovered pill follows the active one: {hovered:?}, {active:?}");
        }
        let fill = |shot: &Picture| shot.image.get_pixel(px0 + at(10.), py0 + at(16.)).0;
        cx.simulate_mouse_move(window, over(0), None, none);
        let active_hover = picture(&mut cx, "navigation-hover-active");
        assert_ne!(fill(&active_hover), fill(&shot), "the active item answers a hover too");
    }

    // Progress bar: two indicators side by side, 4 px and 10 px tall. Across each: 144 px of
    // ink, a 4 px gap, and 92 px of track to the end, with a 4 px ink dot on top of the track.
    open(&mut cx, "Progress bar");
    {
        let shot = picture(&mut cx, "progress-bar");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let x0 = at(48.);
        let x1 = at(48. + linear::WIDTH + 32. + linear::WIDTH + 8.);
        // The two bars' rows: the track grey appears only in them, above the captions. The thin bar
        // sits on the large bar's bottom rows, so each is measured across its own middle.
        let rows = shot.colour_rows(TRACK, x0, x1, at(140.), at(178.));
        assert_eq!(rows.len(), 1, "both bars sit on the same rows, bottoms aligned: {rows:?}");
        let (row_top, row_bottom) = rows[0];
        for (name, left, want) in [
            ("4 px", x0, linear::HEIGHT),
            ("large", x0 + at(linear::WIDTH + 32.), linear::LARGE_HEIGHT),
        ] {
            let own = shot.colour_rows(INK_HEX, left, left + at(100.), row_top, row_bottom + 1);
            assert_eq!(own.len(), 1, "{name}: one bar: {own:?}");
            let height = shot.logical(own[0].1 + 1 - own[0].0);
            assert!(
                (height - want).abs() <= 1.,
                "{name}: the bar is {height} px tall, want {want}"
            );
            let mid = (own[0].0 + own[0].1) / 2;
            let right = left + at(linear::WIDTH + 2.);
            let ink = shot.colour_runs_across(INK_HEX, left, right, mid);
            let track = shot.colour_runs_across(TRACK, left, right, mid);
            assert_eq!(ink.len(), 2, "{name}: the active part and the stop dot: {ink:?}");
            // The dot lies on the track, so the grey starts before it; past it, only the large bar has
            // any left.
            let (start, width) = track[0];
            let dot = linear::WIDTH - linear::STOP_SIZE - linear::stop_inset(want);
            // At 1x the round ends lose a pixel each to anti-aliasing, so 2.5 px of play.
            assert!(
                (ink[0].1 - 144.).abs() <= 2.5,
                "{name}: the active part is {} px, want 144",
                ink[0].1
            );
            assert!(
                (start - 148.).abs() <= 2.5 && (start + width - dot).abs() <= 1.5,
                "{name}: the track starts 4 px after it and runs under the dot at {dot}: {track:?}"
            );
            assert!(
                (ink[1].0 - dot).abs() <= 1.5 && (2. ..=4.5).contains(&ink[1].1),
                "{name}: the stop dot is 4 px, on the track, at {dot}: {:?}",
                ink[1]
            );
        }
    }

    // Progress indicator: two rings, 40 and 48 px, bottoms level, each with 4 px arcs 2 px in
    // from the edge; the ink arc takes 216 degrees from the top and the track the rest less
    // a gap at each end, and every end is round, so it runs 2 px further along the ring. Then the loading
    // indicator: a 38 px ring in the same 4 px line, open inside, fading clockwise from ink at the
    // top to nothing.
    open(&mut cx, "Progress indicator");
    {
        let shot = picture(&mut cx, "progress-indicator");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let runs = shot.drawn_runs_across(at(146.), at(210.));
        assert_eq!(runs.len(), 3, "two rings and the loading indicator: {runs:?}");
        assert_eq!(runs[0].0, at(48.), "the first ring starts at the margin");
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
            let cx_dev = region.0 as f32 + (ring.0 + ring.2 / 2.) * s;
            let cy_dev = region.1 as f32 + (ring.1 + ring.3 / 2.) * s;
            let radius = diameter / 2. - circular::ACTIVE_THICKNESS / 2.;
            let (ink, track, other) = shot.ring_degrees(cx_dev, cy_dev, radius);
            let ends = (circular::ACTIVE_THICKNESS / radius).to_degrees();
            let gap = circular::gap_degrees(diameter) - ends;
            let want_ink = 216. + ends;
            let want_track = 144. - 2. * circular::gap_degrees(diameter) + ends;
            // Soft edges cost each end of an arc up to one and a half device pixels: about 8 degrees
            // in all at 1x and 4 at 2x. Square ends would lose more than 10.
            let play = (3. / (radius * s)).to_degrees();
            assert!(
                (ink as f32 - want_ink).abs() <= play,
                "{name}: {ink} degrees of ink, want about {want_ink}"
            );
            assert!(
                (track as f32 - want_track).abs() <= play,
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
        let (x0, y0) = (runs[2].0 - at(4.), at(146.));
        let shape = shot.drawn_box(x0, y0, at(46.), at(64.));
        assert!(
            (shape.2 - loading::ACTIVE_SIZE).abs() <= 1.
                && (shape.3 - loading::ACTIVE_SIZE).abs() <= 1.,
            "the loading indicator is 38 px: {shape:?}"
        );
        let centre = (
            x0 as f32 + (shape.0 + shape.2 / 2.) * s,
            y0 as f32 + (shape.1 + loading::ACTIVE_SIZE / 2.) * s,
        );
        // Along a ray from the centre: where the line starts, its thickness, and its darkest value.
        // The edge is half way between the line's own grey and the paper.
        let line = |degrees: f32| {
            let a = degrees.to_radians();
            let ray: Vec<u8> = (0..(22. * s) as u32)
                .map(|r| {
                    let x = (centre.0 + r as f32 * a.cos()).round() as u32;
                    let y = (centre.1 + r as f32 * a.sin()).round() as u32;
                    shot.image.get_pixel(x, y).0[0]
                })
                .collect();
            let (paper, darkest) = (ray[0], *ray.iter().min().unwrap());
            let edge = darkest.midpoint(paper).max(darkest);
            let first = ray.iter().position(|&c| c <= edge).unwrap();
            let thick = ray.iter().filter(|&&c| c <= edge).count();
            (first as f32 / s, thick as f32 / s, darkest)
        };
        let around: Vec<_> = (0..9).map(|i| line(-90. + 40. * i as f32)).collect();
        assert!(
            around.windows(2).all(|w| w[1].2 > w[0].2 + 10)
                && around[0].2 < 60
                && around[8].2 > 225,
            "the ring fades from ink to nothing, step by step: {around:?}"
        );
        // The palest steps are too faint to measure. The rest are averaged, since one reading can
        // be a whole pixel out at 1x.
        let clear: Vec<_> = around.iter().filter(|l| l.2 < 200).collect();
        assert!(clear.len() >= 6 && clear.iter().all(|l| l.0 > 10.), "open inside: {around:?}");
        let thick = clear.iter().map(|l| l.1).sum::<f32>() / clear.len() as f32;
        assert!((thick - circular::ACTIVE_THICKNESS).abs() <= 0.75, "a 4 px line: {thick}");
        // Every 10 degrees over the darker part, so a wave cannot hide between readings.
        let starts: Vec<f32> = (0..24).map(|i| line(-90. + 10. * i as f32).0).collect();
        let spread = starts.iter().copied().fold(0., f32::max)
            - starts.iter().copied().fold(f32::MAX, f32::min);
        // A true circle reads up to 2 px at 1x, where each reading is a whole pixel.
        assert!(spread <= 2.5, "a plain circle, not a wavy one: {spread} px");
    }

    // Radio button: two 20 px rings with 2 px lines, the first with a 10 px dot inside and
    // 3 px clear between dot and ring, the second clear inside. Each sits in a 40 px round
    // state layer that shows nothing at rest and tints under the pointer.
    open(&mut cx, "Radio button");
    {
        let shot = picture(&mut cx, "radio-button");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let runs = shot.drawn_runs_across(at(146.), at(210.));
        assert_eq!(runs.len(), 2, "two rings: {runs:?}");
        let mut widths = Vec::new();
        for (name, run, selected) in [("selected", runs[0], true), ("unselected", runs[1], false)] {
            let region = (run.0 - at(2.), at(146.), at(radio::ICON_SIZE + 4.), at(64.));
            let ring = shot.ink_box_radio_button(region.0, region.1, region.2, region.3);
            assert!(
                (ring.2 - radio::ICON_SIZE).abs() <= 1. && (ring.3 - radio::ICON_SIZE).abs() <= 1.,
                "{name}: the ring is {} by {} px, want 20",
                ring.2,
                ring.3
            );
            widths.push(ring.2);
            let row = region.1 + at(ring.1 + radio::ICON_SIZE / 2.);
            let left = region.0 + at(ring.0);
            let ink = shot.ink_runs_across(left, left + at(radio::ICON_SIZE), row);
            let want = if selected { 3 } else { 2 };
            assert_eq!(
                ink.len(),
                want,
                "{name}: ink across the middle, left line, dot, right line: {ink:?}"
            );
            assert!(
                (ink[0].1 - radio::STROKE_WIDTH).abs() <= 0.5,
                "{name}: the line is {} px, want 2",
                ink[0].1
            );
            assert!(
                (ink[want - 1].0 - 18.).abs() <= 0.5
                    && (ink[want - 1].1 - radio::STROKE_WIDTH).abs() <= 0.5,
                "{name}: the right line is 2 px at 18: {:?}",
                ink[want - 1]
            );
            if selected {
                assert!(
                    (ink[1].0 - 5.).abs() <= 0.5 && (ink[1].1 - radio::DRAWN_DOT_SIZE).abs() <= 0.5,
                    "the dot is 10 px from 5 px in, 3 px clear of the line: {:?}",
                    ink[1]
                );
            } else {
                assert!(shot.is_paper(left + at(10.), row), "unselected: clear inside");
            }
        }

        // The pointer over the first ring tints its 40 px state layer, round, 10 px out from the
        // ring on every side.
        let ring_x = shot.logical(runs[0].0) + radio::ICON_SIZE / 2.;
        let first = shot.ink_box_radio_button(
            runs[0].0 - at(2.),
            at(146.),
            at(radio::ICON_SIZE + 4.),
            at(64.),
        );
        let ring_y = 146. + first.1 + radio::ICON_SIZE / 2.;
        cx.simulate_mouse_move(window, point(px(ring_x), px(ring_y)), None, none);
        let hovered = picture(&mut cx, "radio-button-hovered");
        let region = (at(ring_x - 30.), at(ring_y - 30.), at(60.), at(60.));
        let layer = hovered.drawn_box_radio_button(region.0, region.1, region.2, region.3);
        assert!(
            (layer.2 - radio::STATE_LAYER_SIZE).abs() <= 1.
                && (layer.3 - radio::STATE_LAYER_SIZE).abs() <= 1.,
            "the state layer is {} by {} px, want 40",
            layer.2,
            layer.3
        );
        assert!(
            (layer.0 - 10.).abs() <= 1. && (layer.1 - 10.).abs() <= 1.,
            "the layer is centred on the ring: {layer:?}"
        );
        assert!(
            hovered.is_paper(region.0 + at(layer.0 + 1.), region.1 + at(layer.1 + 1.)),
            "the layer is round"
        );
        cx.simulate_mouse_move(window, point(px(WIDTH / 2.), px(HEIGHT - 20.)), None, none);
    }

    // Search input: one white bar, 360 by 56 px with round ends, at the margin. The search
    // icon's ink starts about 16 px in and is 24 px tall at most; the hint starts 56 px in;
    // the 30 px avatar ends 16 px before the bar's end, 13 px from top and bottom.
    open(&mut cx, "Search input");
    {
        let shot = picture(&mut cx, "search-input");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let (top, height) = shot.surface_run_down(at(48. + 200.), at(180.));
        assert!(
            (height - search::CONTAINER_HEIGHT).abs() <= 1.,
            "the bar is {height} px tall, want 56"
        );
        // Its width from the box round its white, since the hint and the avatar break any one
        // row across the middle.
        let bar = shot.colour_box(SEARCH_SURFACE, at(40.), top - at(4.), at(380.), at(64.));
        let width = bar.2;
        assert!((width - search::MIN_WIDTH).abs() <= 1., "the bar is {width} px wide, want 360");
        let left = at(40.) + at(bar.0);
        assert_eq!(left, at(48.), "the bar starts at the margin");
        assert!(!shot.is_surface_search_input(left + at(2.), top + at(2.)), "the ends are round");
        let icon = shot.ink_box_search_input(left, top, at(56.), at(search::CONTAINER_HEIGHT));
        assert!(
            (16. ..=20.).contains(&icon.0)
                && icon.2 <= search::ICON_SIZE
                && icon.3 <= search::ICON_SIZE,
            "the icon's ink starts near 16 px in and fits 24 px: {icon:?}"
        );
        let icon_right = left + at(search::LEADING_SPACE + search::ICON_SIZE);
        let hint =
            shot.first_dark_column(icon_right, left + at(200.), top + at(16.), top + at(40.));
        assert!(
            (hint - search::LEADING_ICON_LABEL_SPACE).abs() <= 4.,
            "the hint's ink begins {hint} px after the icon, want about 16"
        );
        let avatar = shot.colour_box(
            SEARCH_AVATAR,
            left + at(300.),
            top,
            at(60.),
            at(search::CONTAINER_HEIGHT),
        );
        assert!(
            (avatar.2 - search::AVATAR_SIZE).abs() <= 1.
                && (avatar.3 - search::AVATAR_SIZE).abs() <= 1.,
            "the avatar is 30 px: {avatar:?}"
        );
        assert!((avatar.1 - 13.).abs() <= 1., "the avatar is 13 px from the top: {avatar:?}");
        let avatar_end = 300. + avatar.0 + avatar.2;
        assert!(
            (search::MIN_WIDTH - avatar_end - search::TRAILING_SPACE).abs() <= 1.,
            "the avatar ends 16 px before the bar's end: {avatar_end}"
        );
        assert!(
            !shot.is_colour(
                left + at(300. + avatar.0 + 1.),
                top + at(avatar.1 + 1.),
                SEARCH_AVATAR
            ),
            "the avatar is round"
        );
        assert!(
            shot.is_paper(left + at(100.), top + at(search::CONTAINER_HEIGHT + 3.)),
            "no shadow under the bar: the code draws level 0"
        );
    }

    // Segmented control: one outlined pill 40 px tall at the margin, round at both ends, with three
    // segments and four 1 px lines, the first segment filled inside its line, no tick. Then
    // the soft one: a grey track, a white pill raised on it, and no line, which is Tabs.
    open(&mut cx, "Segmented control");
    {
        // The pointer is still where the library's name was; off the items, nothing is hovered.
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
        let shot = picture(&mut cx, "segmented-control");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let controls = shot.drawn_runs_across(at(140.), at(200.));
        let outer =
            shot.ink_box_segmented_control(at(40.), at(140.), at(controls[0].1 + 16.), at(60.));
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
        let first = shot.ink_runs_across_segmented_control(left, left + at(3.), mid);
        let last = shot.ink_runs_across_segmented_control(
            left + at(width - 3.),
            left + at(width + 1.),
            mid,
        );
        assert!(
            first.len() == 1
                && last.len() == 1
                && first[0].0 == 0.
                && (0.5..=1.5).contains(&first[0].1)
                && (0.5..=1.5).contains(&last[0].1),
            "a 1 px line at each end: {first:?} {last:?}"
        );
        let between: Vec<(f32, f32)> = shot
            .ink_runs_across_segmented_control(left + at(8.), left + at(width - 8.), top + at(6.))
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
        // Only the label is inside: 12 px of padding either side, and no gap as wide as the one
        // between a tick and a label.
        let columns: Vec<f32> = (left + at(6.)..left + at(between[0].0 - 2.))
            .filter(|&x| (top + at(10.)..top + at(30.)).any(|y| shot.is_ink(x, y)))
            .map(|x| shot.logical(x - left))
            .collect();
        let (start, end) = (columns[0], *columns.last().unwrap());
        let padding = segmented::OUTLINE_WIDTH + segmented::CONTENT_HORIZONTAL_PADDING;
        assert!(
            (start - padding).abs() <= 3. && (between[0].0 - end - padding).abs() <= 3.,
            "12 px of padding either side of the label: {start} to {end} of {}",
            between[0].0
        );
        assert!(
            columns.windows(2).all(|c| c[1] - c[0] < 5.),
            "no tick before the label: {columns:?}"
        );

        // The soft control, 32 px after the outlined one: a round grey track 40 px tall with a
        // round white pill 4 px inside it, and no ink but the labels, so no line and no outline.
        let soft = left + at(width + 32.);
        let mid = top + at(segmented::CONTAINER_HEIGHT / 2.);
        // From the far end back: a letter's soft edge on white can be the page's own colour.
        let end = (soft..at(WIDTH - 8.)).rev().find(|&x| !shot.is_paper(x, mid));
        let end = end.map_or(0, |x| x + 1 - soft);
        let soft_width = shot.logical(end);
        assert!(
            (soft_width - (width - 4. * segmented::OUTLINE_WIDTH + 2. * SEGMENT_INSET)).abs() <= 1.,
            "as wide as the outlined one, less its four lines, plus 4 px each end: {soft_width}, {width}"
        );
        let white = |x: f32, y: f32| shot.is_colour(soft + at(x), top + at(y), SEGMENT_RAISED);
        let track = |x: f32, y: f32| shot.is_colour(soft + at(x), top + at(y), SEGMENT_TRACK);
        let pill = SEGMENT_INSET + 22.;
        assert!(track(pill, 1.) && white(pill, 6.) && white(pill, 34.), "a white pill, 4 px in");
        assert!(!white(pill, 2.) && !white(pill, 38.), "and no taller");
        assert!(track(soft_width - 10., 20.), "the last segment is plain track");
        assert!(!white(5., 5.), "the white pill is round");
        assert!(shot.is_paper(soft + at(pill), top + at(41.)), "its shadow stays on the track");
        for x in [1., soft_width - 2.] {
            assert!(shot.is_paper(soft + at(x), top + at(1.)), "the track is round");
        }
        for y in [1., 6., 34., 38., 42.] {
            let inked = (soft..soft + end).filter(|&x| shot.is_ink(x, top + at(y))).count();
            assert_eq!(inked, 0, "no line or outline {y} px down");
        }
        let over = point(px(shot.logical(soft) + soft_width - 10.), px(shot.logical(mid)));
        cx.simulate_mouse_move(window, over, None, none);
        let hover = picture(&mut cx, "segmented-soft-hover");
        let still = |x: f32, y: f32| hover.is_colour(soft + at(x), top + at(y), SEGMENT_TRACK);
        assert!(!still(soft_width - 10., 20.), "the soft segment answers a hover");
        assert!(still(soft_width - 2.5, 20.), "the tint stays 4 px inside the track");
        assert!(still(soft_width - 7., 7.), "and is round");
        cx.simulate_mouse_move(window, off, None, none);

        // Hovering an end segment tints it inside its round corners: row by row, the ink outline is
        // still the outermost thing drawn, where it was before.
        let height = at(segmented::CONTAINER_HEIGHT);
        let right = left + at(width);
        let ends = |shot: &Picture, y: u32| {
            let mut drawn = (left - at(2.)..right + at(2.)).filter(|&x| !shot.is_paper(x, y));
            let first = drawn.next()?;
            Some((shot.logical(first), shot.logical(drawn.next_back().unwrap_or(first))))
        };
        for (name, x) in
            [("segmented-hover-first", left + at(6.)), ("segmented-hover", right - at(6.))]
        {
            let over = point(px(shot.logical(x)), px(shot.logical(top + height / 2)));
            cx.simulate_mouse_move(window, over, None, none);
            let hover = picture(&mut cx, name);
            let fill = |shot: &Picture| shot.image.get_pixel(x, top + height / 2).0;
            assert_ne!(fill(&hover), fill(&shot), "{name}: the segment answers a hover");
            for y in top..top + height {
                let (still, hovered) = (ends(&shot, y), ends(&hover, y));
                let same = still
                    .zip(hovered)
                    .is_some_and(|(a, h)| (a.0 - h.0).abs() <= 1.5 && (a.1 - h.1).abs() <= 1.5);
                assert!(same, "{name}: the tint stays in the round end: {hovered:?}, {still:?}");
            }
        }

        cx.simulate_mouse_move(window, off, None, none);
    }

    // Separator: two grey lines with their bottoms level. The horizontal one is 360 px across
    // and 1 px tall, starting at the margin; the vertical one is 1 px across and 56 px tall.
    open(&mut cx, "Separator");
    {
        let shot = picture(&mut cx, "separator");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let lines = shot.colour_boxes(DIVIDER, at(40.), at(140.), at(WIDTH - 80.), at(80.));
        assert_eq!(lines.len(), 2, "two lines: {lines:?}");
        let (across, down) = (lines[0], lines[1]);
        assert!(
            (across.2 - DIVIDER_LENGTH).abs() <= 0.5
                && (across.3 - divider::THICKNESS).abs() <= 0.5,
            "the horizontal divider is {} by {} px, want 360 by 1",
            across.2,
            across.3
        );
        assert_eq!(at(40.) + at(across.0), at(48.), "it starts at the margin");
        assert!(
            (down.2 - divider::THICKNESS).abs() <= 0.5 && (down.3 - DIVIDER_HEIGHT).abs() <= 0.5,
            "the vertical divider is {} by {} px, want 1 by 56",
            down.2,
            down.3
        );
        assert!(
            ((across.1 + across.3) - (down.1 + down.3)).abs() <= 0.5,
            "their bottoms are level: {across:?} {down:?}"
        );
        assert!(
            shot.is_paper(at(40.) + at(across.0 + 10.), at(140.) + at(across.1 - 2.))
                && shot.is_paper(at(40.) + at(across.0 + 10.), at(140.) + at(across.1 + 2.)),
            "paper above and below the line"
        );
    }

    // Slider: 240 px at the margin. A 4 px track with a 20 px round knob on it, its centre at
    // 142 px: ink up to the knob, grey from the knob to the end, and nothing taller than the knob.
    open(&mut cx, "Slider");
    {
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
        let shot = picture(&mut cx, "slider");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let left = at(48.);
        let right = left + at(SLIDER_WIDTH + 4.);
        let ink = |x, y| shot.is_ink(x, y);
        let grey = |x, y| shot.is_colour(x, y, SLIDER_TRACK);
        let drawn = |x, y| !shot.is_paper(x, y);
        let tallest = shot.rows_where(left, right, at(140.), at(220.), drawn);
        assert_eq!(tallest.len(), 1, "one slider: {tallest:?}");
        let (top, bottom) = tallest[0];
        let height = shot.logical(bottom + 1 - top);
        assert!((height - SLIDER_KNOB).abs() <= 1., "nothing is taller than the knob: {height} px");
        let mid = (top + bottom) / 2;
        let inks = shot.runs_across(left, right, mid, ink);
        let greys = shot.runs_across(left, right, mid, grey);
        assert!(
            inks.len() == 1 && inks[0].0 <= 0.5 && (inks[0].1 - 152.).abs() <= 1.,
            "ink from the start through the knob, unbroken: {inks:?}"
        );
        assert!(
            greys.len() == 1
                && (greys[0].0 - 152.).abs() <= 1.5
                && (greys[0].0 + greys[0].1 - SLIDER_WIDTH).abs() <= 1.,
            "grey from the knob to the end, unbroken: {greys:?}"
        );
        for x in [60., 200.] {
            let track = shot.rows_where(left + at(x), left + at(x + 1.), top, bottom + 1, drawn);
            let thick = track.iter().map(|r| shot.logical(r.1 + 1 - r.0)).sum::<f32>();
            assert!((thick - SLIDER_THICKNESS).abs() <= 0.5, "a 4 px track at {x}: {thick}");
        }
        let knob = shot.runs_across(left, right, top + at(1.), drawn);
        assert!(
            knob.len() == 1 && knob[0].1 < 13. && (knob[0].0 + knob[0].1 / 2. - 142.).abs() <= 1.,
            "the knob is round, centred at 142 px: {knob:?}"
        );

        // The pointer on the knob draws the 40 px round state layer under the track.
        let over = point(px(48. + 142.), px(shot.logical(mid)));
        cx.simulate_mouse_move(window, over, None, none);
        let hover = picture(&mut cx, "slider-hover");
        let tinted = |x, y| !hover.is_paper(x, y);
        let layer = hover.rows_where(left + at(140.), left + at(144.), at(130.), at(230.), tinted);
        let layer_height = hover.logical(layer[0].1 + 1 - layer[0].0);
        assert!(
            layer.len() == 1 && (layer_height - radio::STATE_LAYER_SIZE).abs() <= 1.,
            "a 40 px state layer: {layer:?}"
        );
        assert!(hover.is_paper(left + at(124.), layer[0].0 + at(2.)), "the layer is round");
        assert!(
            hover.is_colour(left + at(157.), mid, SLIDER_TRACK),
            "the track shows through the layer"
        );
        cx.simulate_mouse_move(window, off, None, none);
    }

    // Tabs: two rows 360 px wide, each 48 px tall over a 1 px divider, side by side. The
    // first tab of each, 120 px wide, holds its label in ink with its line centred 14 px
    // down. Primary: a 3 px ink indicator over the divider as wide as the label, round at
    // its top corners. Secondary: a 2 px indicator as wide as the tab.
    open(&mut cx, "Tabs");
    {
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
        let shot = picture(&mut cx, "tabs");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let ink = |x, y| shot.is_ink(x, y);
        let grey = |x, y| shot.is_colour(x, y, TAB_DIVIDER);
        let tab = TAB_ROW_WIDTH / 3.;
        for (name, left, primary) in
            [("primary", at(48.), true), ("secondary", at(48. + TAB_ROW_WIDTH + 32.), false)]
        {
            let dividers = shot.rows_where(
                left + at(tab + 10.),
                left + at(tab + 20.),
                at(140.),
                at(230.),
                grey,
            );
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
            let label = shot.ink_box_tabs(left, row_top, at(tab), at(tabs::CONTAINER_HEIGHT - 4.));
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
            let unselected = shot.ink_box_tabs(
                left + at(tab),
                row_top,
                at(tab),
                at(tabs::CONTAINER_HEIGHT - 4.),
            );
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

        // The pointer on the second tab: its label turns ink, the indicator it would have when
        // selected appears in grey, and nothing is drawn behind the label.
        for (name, left, primary) in
            [("tabs-hover", 48., true), ("tabs-hover-secondary", 48. + TAB_ROW_WIDTH + 32., false)]
        {
            let over = point(px(left + tab * 1.5), px(160.));
            cx.simulate_mouse_move(window, over, None, none);
            let hover = picture(&mut cx, name);
            let (x0, x1) = (at(left), at(left + TAB_ROW_WIDTH));
            let label = hover.ink_box_tabs(
                at(left + tab),
                at(152.),
                at(tab),
                at(tabs::CONTAINER_HEIGHT - 4.),
            );
            assert!(label.2 > 20., "{name}: the label turns ink: {label:?}");
            let line = hover.colour_runs_across(TAB_HOVER_LINE, x0, x1, at(199.));
            let (start, width) = if primary { (tab + label.0, label.2) } else { (tab, tab) };
            assert!(
                line.len() == 1
                    && (line[0].0 - start).abs() <= 2.
                    && (line[0].1 - width).abs() <= 3.,
                "{name}: one grey line where the selected one would be: {line:?}, want {start} {width}"
            );
            let want = if primary {
                tabs::PRIMARY_ACTIVE_INDICATOR_HEIGHT
            } else {
                tabs::SECONDARY_ACTIVE_INDICATOR_HEIGHT
            };
            let mid = at(left + tab * 1.5);
            let rows = hover.rows_where(mid, mid + 2, at(190.), at(204.), |x, y| {
                hover.is_colour(x, y, TAB_HOVER_LINE)
            });
            assert!(
                rows.len() == 1 && (hover.logical(rows[0].1 + 1 - rows[0].0) - want).abs() <= 0.5,
                "{name}: as thick as the selected one, {want} px: {rows:?}"
            );
            for x in [tab + 4., tab * 2. - 4.] {
                assert!(hover.is_paper(at(left + x), at(176.)), "{name}: no box behind the label");
            }
        }
        cx.simulate_mouse_move(window, off, None, none);
    }

    // Text input: six fields 280 by 56 px, each under its label. At rest a round fill with no
    // line; a grey line under the pointer; an ink one when selected. A star or "(optional)" after
    // the label, and a password as dots or as letters with an eye at the end.
    open(&mut cx, "Text input");
    {
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
        let shot = picture(&mut cx, "text-input");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let (left, right) = (48., 48. + field::MIN_WIDTH + 32.);
        let (first, second, third) = (176., 280., 384.);
        let resting = [(left, first), (right, first), (left, second), (right, second)];
        for (x, y) in resting {
            let fill = |a, b| shot.is_colour(a, b, FIELD_FILL);
            let found = shot.box_where(at(x - 8.), at(y - 2.), at(296.), at(60.), fill);
            let near = |a: f32, b: f32| (a - b).abs() <= 1.;
            assert!(
                near(found.0, 8.)
                    && near(found.1, 2.)
                    && near(found.2, field::MIN_WIDTH)
                    && near(found.3, field::MIN_HEIGHT),
                "a 280 by 56 px fill at {x}, {y}: {found:?}"
            );
            assert!(shot.is_paper(at(x + 1.), at(y + 1.)), "round at the top");
            assert!(shot.is_paper(at(x + 1.), at(y + 54.)), "and at the foot, with no line there");
            for (a, b) in [(140., 0.5), (140., 55.), (0.5, 28.), (279., 28.)] {
                assert!(fill(at(x + a), at(y + b)), "no line at rest, {a}, {b} into {x}, {y}");
            }
        }

        // The labels: ink, then a star close by, or grey words that are not ink.
        let dark = |a, b| shot.image.get_pixel(a, b).0[..3].iter().any(|&c| c < 200);
        let ink_width =
            |x: f32| shot.box_where(at(x), at(152.), at(200.), at(20.), |a, b| shot.is_ink(a, b)).2;
        let label_width = |x: f32| shot.box_where(at(x), at(152.), at(200.), at(20.), dark).2;
        assert!(label_width(left) - ink_width(left) <= 2., "Email and its star are one colour");
        assert!(label_width(right) - ink_width(right) > 50., "(optional) is grey");
        let star = shot.box_where(at(left + 36.), at(152.), at(20.), at(20.), dark);
        assert!(star.2 > 3. && star.3 > 3. && star.3 < 8., "a star after Email: {star:?}");

        // The passwords: ten dots apart from each other, or letters; an eye 12 px from the end.
        let words = |x: f32| {
            let columns = (at(x + 14.)..at(x + 200.))
                .map(|a| (at(second + 8.)..at(second + 48.)).any(|b| dark(a, b)));
            let columns = columns.collect::<Vec<bool>>();
            columns.windows(2).filter(|c| !c[0] && c[1]).count()
        };
        assert_eq!(words(left), 10, "one dot for each letter");
        let height =
            |x: f32| shot.box_where(at(x + 14.), at(second + 8.), at(180.), at(40.), dark).3;
        assert!(
            height(left) < 8. && height(right) > 10.,
            "dots, then letters: {} {}",
            height(left),
            height(right)
        );
        let mut eyes = Vec::new();
        for x in [left, right] {
            let eye = shot.box_where(at(x + 236.), at(second + 8.), at(40.), at(40.), dark);
            let centre = (eye.0 + eye.2 / 2., eye.1 + eye.3 / 2.);
            assert!(
                (centre.0 - 20.).abs() <= 1.5 && (centre.1 - 20.).abs() <= 1.5 && eye.2 > 18.,
                "an eye centred 24 px from the end: {eye:?}"
            );
            eyes.push(eye.3);
        }
        assert!(eyes[1] > eyes[0] + 2., "the second eye is crossed out: {eyes:?}");

        // Selected: a 2 px ink line all round, and a caret after the value.
        let ink = |a, b| shot.is_ink(a, b);
        let line = shot.box_where(at(left - 8.), at(third - 2.), at(296.), at(60.), ink);
        assert!(
            (line.2 - field::MIN_WIDTH).abs() <= 1. && (line.3 - field::MIN_HEIGHT).abs() <= 1.
        );
        let across = shot.runs_across(at(left), at(left + 281.), at(third + 17.), ink);
        let (start, end) = (across[0], across[across.len() - 1]);
        for run in [start, end] {
            assert!((run.1 - field::FOCUSED_THICKNESS_DRAWN).abs() <= 0.5, "2 px: {across:?}");
        }
        let caret =
            shot.rows_where(at(left + 60.), at(left + 100.), at(third + 4.), at(third + 52.), ink);
        assert!(
            caret.len() == 1 && shot.logical(caret[0].1 + 1 - caret[0].0) >= 23.,
            "a caret as tall as the line: {caret:?}"
        );

        // The phone fields: a country code 16 px in, an arrow, a short line, then the number. Open,
        // the arrow turns, and three countries are listed below with the chosen one filled.
        let part = |y: f32, x: f32, w: f32, test: &dyn Fn(u32, u32) -> bool| {
            shot.box_where(at(right + x), at(y + 8.), at(w), at(40.), test)
        };
        let code = part(first, 8., 60., &ink);
        assert!((code.0 - 8.).abs() <= 2. && code.2 > 40., "GB +44, 16 px in: {code:?}");
        // Looked for above the digits, whose soft edges can be the line's own colour.
        let grey = |a, b| shot.is_colour(a, b, FIELD_DIVIDER);
        let short = shot.runs_across(at(right + 80.), at(right + 140.), at(first + 18.), grey);
        assert!(short.len() == 1 && (short[0].1 - 1.).abs() <= 0.5, "one short line: {short:?}");
        let short = short[0];
        let x = at(right + 80. + short.0);
        let tall = shot.rows_where(x, x + 1, at(first + 8.), at(first + 48.), grey);
        let tall = shot.logical(tall[0].1 + 1 - tall[0].0);
        assert!((tall - 24.).abs() <= 1., "24 px tall: {tall}");
        let number = part(first, 80. + short.0 + 4., 120., &dark);
        assert!((number.0 - 9.).abs() <= 3. && number.2 > 80., "then the number: {number:?}");
        // The arrow is a triangle: more of its ink is in the top half when it points down, and in
        // the bottom half when it points up.
        let arrow = |y: f32| {
            let x = 80. + short.0 - 32.;
            let found = part(y, x, 28., &ink);
            let (top, tall) = (at(y + 8.) + at(found.1), at(found.3));
            let count = |from: u32, to: u32| {
                let inked = |b: u32| {
                    (at(right + x)..at(right + x + 28.)).filter(|&a| ink(a, b)).count() as f32
                };
                (from..to).map(inked).sum::<f32>()
            };
            let half = tall / 2;
            count(top, top + half) / count(top + tall - half, top + tall).max(1.)
        };
        let (closed, opened) = (arrow(first), arrow(third));
        assert!(closed > 1.3, "the arrow points down: {closed}");
        assert!(opened < 0.77, "open, it points up: {opened}");
        let open_line = shot.box_where(at(right - 8.), at(third - 2.), at(296.), at(58.), ink);
        assert!((open_line.2 - field::MIN_WIDTH).abs() <= 1., "the open field has its ink line");
        let list = third + field::MIN_HEIGHT + 4.;
        let item = |i: f32| list + combobox::MENU_VERTICAL_PADDING + combobox::MENU_ITEM_HEIGHT * i;
        let on = |hex: u32, y: f32| shot.is_colour(at(right + 180.), at(y), hex);
        assert!(on(0xffffff, list + 3.) && on(FIELD_FILL, item(0.5)), "the first is chosen");
        assert!(on(0xffffff, item(1.5)) && on(0xffffff, item(2.5)), "the others are not");
        assert!(shot.is_colour(at(right + 4.), at(item(0.5)), 0xffffff), "its fill is inset 8 px");
        for i in [0., 1., 2.] {
            let name = shot.box_where(at(right + 8.), at(item(i) + 8.), at(140.), at(32.), ink);
            assert!((name.0 - 8.).abs() <= 2. && name.2 > 30., "a country, 16 px in: {name:?}");
        }

        // The pointer brings the same line in grey, and nothing inside the field moves.
        let over = point(px(left + 220.), px(first + 28.));
        cx.simulate_mouse_move(window, over, None, none);
        let hover = picture(&mut cx, "text-input-hover");
        for (a, b) in [(140., 0.5), (140., 55.), (0.5, 28.), (279., 28.)] {
            let grey = hover.is_colour(at(left + a), at(first + b), FIELD_HOVER_LINE);
            assert!(grey, "a grey line under the pointer, {a}, {b}");
        }
        assert!(hover.is_colour(at(left + 220.), at(first + 28.), FIELD_FILL), "the fill stays");
        let text = |shot: &Picture| {
            shot.box_where(at(left + 8.), at(first + 8.), at(200.), at(40.), |a, b| {
                shot.image.get_pixel(a, b).0[..3].iter().any(|&c| c < 200)
            })
        };
        assert_eq!(text(&shot), text(&hover), "the placeholder does not move");

        // The pointer on an eye draws a round tint behind it, inside the field's own line.
        let over = point(px(left + 256.), px(second + 28.));
        cx.simulate_mouse_move(window, over, None, none);
        let eye = picture(&mut cx, "text-input-eye-hover");
        let plain = |a: f32, b: f32| eye.is_colour(at(left + a), at(second + b), FIELD_FILL);
        assert!(!plain(256., 11.) && plain(256., 5.) && plain(239., 11.), "a 40 px round tint");

        // The pointer on the country code tints it alone, 4 px inside the field.
        let over = point(px(right + 30.), px(first + 28.));
        cx.simulate_mouse_move(window, over, None, none);
        let code = picture(&mut cx, "text-input-code-hover");
        let plain = |a: f32| code.is_colour(at(right + a), at(first + 12.), FIELD_FILL);
        assert!(!plain(30.) && plain(3.) && plain(160.), "the code answers, not the number");
        cx.simulate_mouse_move(window, off, None, none);
    }

    // Toast: one ink bar 360 by 48 px at the margin with 12 px corners and a shadow under it.
    // The message's light text begins 16 px in and sits on the centre line; the action's
    // light text ends 20 px before the end, the button's 12 px and the bar's 8.
    open(&mut cx, "Toast");
    {
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
        let shot = picture(&mut cx, "toast");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let ink = |x, y| shot.is_ink(x, y);
        let light = |x, y| shot.is_light(x, y);
        let bar = shot.box_where(at(40.), at(140.), at(380.), at(72.), ink);
        assert!(
            (bar.2 - SNACKBAR_WIDTH).abs() <= 1.
                && (bar.3 - snackbar::CONTAINER_HEIGHT).abs() <= 1.,
            "the bar is 360 by 48 px: {bar:?}"
        );
        assert_eq!(at(40.) + at(bar.0), at(48.), "the bar starts at the margin");
        let bx = at(40.) + at(bar.0);
        let by = at(140.) + at(bar.1);
        assert!(!ink(bx + at(2.), by + at(2.)), "the corners are round, more than 4 px");
        assert!(ink(bx + at(13.), by + 1), "and no more than 12 px");
        // The text is looked for in the middle rows, clear of the page showing past the corners.
        let message = shot.box_where(
            bx + at(2.),
            by + at(10.),
            at(160.),
            at(snackbar::CONTAINER_HEIGHT - 20.),
            light,
        );
        assert!(
            (message.0 + 2. - snackbar::HORIZONTAL_SPACING).abs() <= 3.,
            "the message begins about 16 px in: {message:?}"
        );
        assert!(
            (message.1 + 10. + message.3 / 2. - snackbar::CONTAINER_HEIGHT / 2.).abs() <= 3.,
            "the message sits on the centre line: {message:?}"
        );
        let action = shot.box_where(
            bx + at(260.),
            by + at(10.),
            at(SNACKBAR_WIDTH - 262.),
            at(snackbar::CONTAINER_HEIGHT - 20.),
            light,
        );
        let action_end = 260. + action.0 + action.2;
        let want_end = SNACKBAR_WIDTH
            - snackbar::HORIZONTAL_SPACING_BUTTON_SIDE
            - button_text::HORIZONTAL_PADDING;
        assert!(
            (action_end - want_end).abs() <= 3.,
            "the action's text ends about 20 px before the end: {action_end}"
        );
        let below = by + at(snackbar::CONTAINER_HEIGHT + 3.);
        assert!(
            !shot.is_paper(bx + at(180.), below) && !ink(bx + at(180.), below),
            "a shadow falls under the bar"
        );

        // The pointer on the action draws a round pill behind it, 8 px inside the bar.
        let middle = SNACKBAR_WIDTH - 8. - button_text::HORIZONTAL_PADDING - action.2 / 2.;
        let start = middle - action.2 / 2. - button_text::HORIZONTAL_PADDING;
        let over = point(px(48. + middle), px(shot.logical(by) + 24.));
        cx.simulate_mouse_move(window, over, None, none);
        let hover = picture(&mut cx, "toast-hover");
        let bar_ink = |p: &Picture, x: f32, y: f32| p.is_colour(bx + at(x), by + at(y), INK_HEX);
        for (x, y) in [(SNACKBAR_WIDTH - 12., 24.), (middle, 10.), (middle, 38.)] {
            assert!(bar_ink(&shot, x, y), "nothing behind the action at rest, {x}, {y}");
            assert!(!bar_ink(&hover, x, y), "a pill behind it under the pointer, {x}, {y}");
        }
        for (x, y) in [(SNACKBAR_WIDTH - 4., 24.), (middle, 5.), (middle, 43.), (start - 4., 24.)] {
            assert!(bar_ink(&hover, x, y), "the pill stays inside the bar, {x}, {y}");
        }
        assert!(bar_ink(&hover, start + 2., 10.), "the pill is round");
        cx.simulate_mouse_move(window, off, None, none);
    }

    // Toggle: two 52 by 32 px pill tracks with a 24 px white handle. On: ink, the handle 4 px from
    // the end. Off: grey with no outline, the handle 4 px from the start.
    open(&mut cx, "Toggle");
    {
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
        let shot = picture(&mut cx, "toggle");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let top = 152.;
        let second = 48. + switch::TRACK_WIDTH + 32.;
        let near = |a: f32, b: f32| (a - b).abs() <= 1.;
        // The handle's soft edge is not white, so it reads up to a pixel short on each side.
        let wide = |v: f32| (v - switch::SELECTED_HANDLE_SIZE).abs() <= 0.5 + 2. / s;
        let from_end = switch::TRACK_WIDTH - switch::THUMB_PADDING - switch::SELECTED_HANDLE_SIZE;
        for (name, left, colour, handle_at) in
            [("on", 48., INK_HEX, from_end), ("off", second, SWITCH_OFF, switch::THUMB_PADDING)]
        {
            let track = |x, y| shot.is_colour(x, y, colour);
            let found = shot.box_where(at(left - 8.), at(top - 8.), at(68.), at(48.), track);
            assert!(
                near(found.0, 8.)
                    && near(found.1, 8.)
                    && near(found.2, switch::TRACK_WIDTH)
                    && near(found.3, switch::TRACK_HEIGHT),
                "{name}: a 52 by 32 px track: {found:?}"
            );
            assert!(shot.is_paper(at(left + 2.), at(top + 2.)), "{name}: round ends");
            for (x, y) in [(26., 1.), (26., 30.), (1., 16.), (50., 16.)] {
                assert!(
                    track(at(left + x), at(top + y)),
                    "{name}: one colour to its edge, {x}, {y}"
                );
            }
            let white = |x, y| shot.is_colour(x, y, SWITCH_HANDLE);
            let handle = shot.box_where(at(left), at(top), at(52.), at(32.), white);
            assert!(
                near(handle.0, handle_at)
                    && near(handle.1, switch::THUMB_PADDING)
                    && wide(handle.2)
                    && wide(handle.3),
                "{name}: a 24 px handle at {handle_at}: {handle:?}"
            );
        }

        // Under the pointer off darkens, on lightens, and neither handle moves.
        for (name, left, clear) in
            [("toggle-on-hover", 48., 14.), ("toggle-off-hover", second, 40.)]
        {
            let over = point(px(left + 26.), px(top + 16.));
            cx.simulate_mouse_move(window, over, None, none);
            let hover = picture(&mut cx, name);
            let grey = |p: &Picture| p.image.get_pixel(at(left + clear), at(top + 16.)).0[0];
            let (rest, now) = (grey(&shot), grey(&hover));
            if left == second {
                assert!(hover.is_colour(at(left + clear), at(top + 16.), SWITCH_OFF_HOVER));
                assert!(now < rest, "off darkens towards on: {rest} to {now}");
            } else {
                assert!(now > rest, "on lightens: {rest} to {now}");
            }
            let handle = |p: &Picture| {
                p.box_where(at(left), at(top), at(52.), at(32.), |x, y| {
                    p.is_colour(x, y, SWITCH_HANDLE)
                })
            };
            assert_eq!(handle(&shot), handle(&hover), "{name}: the handle stays put");
        }
        cx.simulate_mouse_move(window, off, None, none);
    }

    // Tooltip. Plain: a small ink box 24 px tall at the margin with 8 px corners, at least 40 px
    // wide, its light word 8 px in and on the centre line, 4 px above the icon it names. Rich: a
    // 240 px white surface with 12 px corners and a shadow under it, its ink text 16 px in, the
    // subhead's top about 8 px down, and its foot level with the icon's.
    open(&mut cx, "Tooltip");
    {
        let off = point(px(WIDTH - 4.), px(HEIGHT - 4.));
        cx.simulate_mouse_move(window, off, None, none);
        let shot = picture(&mut cx, "tooltip");
        let s = shot.scale;
        let at = |v: f32| (v * s) as u32;
        let ink = |x, y| shot.is_ink(x, y);
        let light = |x, y| shot.is_light(x, y);
        // The shadow fades through near greys, so the surface is matched exactly.
        let surface_rgb = [
            (RICH_TOOLTIP_SURFACE >> 16) as u8,
            (RICH_TOOLTIP_SURFACE >> 8) as u8,
            RICH_TOOLTIP_SURFACE as u8,
        ];
        let surface = |x, y| shot.image.get_pixel(x, y).0[..3] == surface_rgb;
        let region_h = at(140.);
        let plain = shot.box_where(at(40.), at(140.), at(80.), at(74.), ink);
        assert!(
            (plain.3 - tooltip::PLAIN_MIN_HEIGHT).abs() <= 1.,
            "the plain tooltip is 24 px tall: {plain:?}"
        );
        assert!(
            plain.2 >= tooltip::PLAIN_MIN_WIDTH - 1. && plain.2 <= 80.,
            "and at least 40 px wide: {plain:?}"
        );
        assert_eq!(at(40.) + at(plain.0), at(48.), "it starts at the margin");
        let (px_, py) = (at(40.) + at(plain.0), at(140.) + at(plain.1));
        assert!(!ink(px_ + at(2.), py + at(2.)), "its corners are rounder than 4 px");
        assert!(ink(px_ + at(9.), py), "and no more than 8 px");
        let word =
            shot.box_where(px_ + at(3.), py + at(3.), at(plain.2 - 6.), at(plain.3 - 6.), light);
        assert!(
            (word.0 + 3. - tooltip::PLAIN_PADDING_HORIZONTAL).abs() <= 2.,
            "the word begins about 8 px in: {word:?}"
        );
        assert!(
            (plain.2 - 3. - word.0 - word.2 - tooltip::PLAIN_PADDING_HORIZONTAL).abs() <= 2.,
            "and ends about 8 px before the end: {word:?}"
        );
        assert!(
            (word.1 + 3. + word.3 / 2. - tooltip::PLAIN_MIN_HEIGHT / 2.).abs() <= 2.5,
            "and sits on the centre line: {word:?}"
        );
        let rich_left = px_ + at(plain.2 + 16.);
        let rich = shot.box_where(rich_left, at(140.), at(280.), region_h, surface);
        assert!(
            (rich.2 - RICH_TOOLTIP_WIDTH).abs() <= 1.,
            "the rich tooltip is 240 px wide: {rich:?}"
        );
        let (rx, ry) = (rich_left + at(rich.0), at(140.) + at(rich.1));
        assert!(
            !surface(rx, ry) && !surface(rx + at(3.), ry) && surface(rx + at(12.), ry),
            "its corners are 12 px round"
        );
        // Down the middle of the plain tooltip: 4 px of page, then the icon's 40 px round tint.
        let middle = px_ + at(plain.2 / 2.);
        let foot = py + at(plain.3);
        let below =
            shot.rows_where(middle, middle + 1, foot, foot + at(60.), |x, y| !shot.is_paper(x, y));
        assert!(
            below.len() == 1
                && (shot.logical(below[0].0 - foot) - 4.).abs() <= 1.
                && (shot.logical(below[0].1 + 1 - below[0].0) - 40.).abs() <= 1.,
            "the icon it names is 4 px below: {below:?} from {foot}"
        );
        assert!(
            (shot.logical(ry + at(rich.3)) - shot.logical(below[0].1 + 1)).abs() <= 1.,
            "the icon and the rich tooltip end level"
        );
        let text = shot.box_where(
            rx + at(2.),
            ry + at(2.),
            at(RICH_TOOLTIP_WIDTH - 4.),
            at(rich.3 - 4.),
            ink,
        );
        assert!(
            (text.0 + 2. - tooltip::RICH_HORIZONTAL_PADDING).abs() <= 2.,
            "the text begins about 16 px in: {text:?}"
        );
        assert!(
            text.1 + 2. >= 8. && text.1 + 2. <= 16.,
            "the subhead's ink starts 8 to 16 px down: {text:?}"
        );
        let below = ry + at(rich.3 + 3.);
        assert!(
            !shot.is_paper(rx + at(120.), below) && !surface(rx + at(120.), below),
            "a shadow falls under the rich tooltip"
        );

        // The pointer on the action draws a round pill behind it and nothing else.
        let action = shot.logical(ry) + rich.3 - 8. - 18.;
        let left = shot.logical(rx);
        cx.simulate_mouse_move(window, point(px(left + 40.), px(action)), None, none);
        let hover = picture(&mut cx, "tooltip-hover");
        let white = |p: &Picture, x: f32, y: f32| {
            p.is_colour(at(left + x), at(action + y), RICH_TOOLTIP_SURFACE)
        };
        assert!(white(&shot, 40., -14.) && !white(&hover, 40., -14.), "a pill on hover");
        assert!(white(&hover, 6., -15.) && !white(&hover, 6., 0.), "with round ends");
        assert!(white(&hover, 200., 0.), "only as wide as its words");
        cx.simulate_mouse_move(window, off, None, none);
    }

    // Button again, last, through the library.
    open(&mut cx, "Button");
    let back = picture(&mut cx, "library-back");
    assert_eq!(back.bands(want).len(), 2, "Button's page is back");

    println!(
        "PASS: 5 states, {height} px tall, {left} px left and {right} px right padding, round and pressed corners, 4 state colours; live button hovers, presses square, focuses, grows {grown:.0} px with typing"
    );
}
