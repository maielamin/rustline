use rustline_design::component::{button_small, button_text, snackbar};
use rustline_design::reference::*;
use rustline_design::system::{Corner, target, typescale};

/// Material names each space by its size: `Space100` is 8 px.
fn check(name: u32, pixels: f32) {
    assert_eq!(pixels as u32 * 100, name * 8, "Space{name}");
}

#[test]
fn each_space_matches_its_name() {
    check(0, SPACE_0);
    check(25, SPACE_25);
    check(50, SPACE_50);
    check(75, SPACE_75);
    check(100, SPACE_100);
    check(125, SPACE_125);
    check(150, SPACE_150);
    check(175, SPACE_175);
    check(200, SPACE_200);
    check(250, SPACE_250);
    check(300, SPACE_300);
    check(400, SPACE_400);
    check(450, SPACE_450);
    check(500, SPACE_500);
    check(600, SPACE_600);
    check(700, SPACE_700);
    check(800, SPACE_800);
    check(900, SPACE_900);
}

#[test]
fn the_small_button_matches_the_one_button_example() {
    assert_eq!(button_small::CONTAINER_HEIGHT, 40.);
    assert_eq!(button_small::LEADING_SPACE, 16.);
    assert_eq!(button_small::TRAILING_SPACE, 16.);
    assert_eq!(button_small::LABEL_TEXT, typescale::LABEL_LARGE);
}

#[test]
fn the_area_you_can_press_adds_4_px_above_and_below() {
    assert_eq!(target::MINIMUM - button_small::CONTAINER_HEIGHT, 8.);
}

#[test]
fn the_snackbar_matches_googles_file_and_code() {
    assert_eq!(snackbar::CONTAINER_SHAPE, Corner::Radius(4.));
    assert_eq!(snackbar::CONTAINER_ELEVATION, 6., "level 3 is 6 px");
    assert_eq!(snackbar::CONTAINER_HEIGHT, 48.);
    assert_eq!(snackbar::LARGE_CONTAINER_HEIGHT, 68.);
    assert_eq!(snackbar::ICON_SIZE, 24.);
    assert_eq!(snackbar::SUPPORTING_TEXT_FONT, typescale::BODY_MEDIUM);
    assert_eq!(snackbar::ACTION_LABEL_TEXT_FONT, typescale::LABEL_LARGE);
    assert_eq!(snackbar::CONTAINER_MAX_WIDTH, 600.);
    assert_eq!(snackbar::HORIZONTAL_SPACING, 16.);
    assert_eq!(snackbar::HORIZONTAL_SPACING_BUTTON_SIDE, 8.);
    assert_eq!(snackbar::TEXT_END_EXTRA_SPACING, 8.);
    assert_eq!(snackbar::VERTICAL_PADDING, 14.);
    assert_eq!(snackbar::HEIGHT_TO_FIRST_LINE, 30.);
    assert_eq!(snackbar::LONG_BUTTON_VERTICAL_OFFSET, 12.);
    assert_eq!(snackbar::SEPARATE_BUTTON_EXTRA_Y, 2.);
    assert_eq!(snackbar::ACTION_BUTTON_BOTTOM_PADDING, 4.);
    assert_eq!(snackbar::MARGIN, 12.);
}

#[test]
fn one_line_of_text_with_14_px_above_and_below_is_the_48_px_bar() {
    let stacked = snackbar::VERTICAL_PADDING
        + snackbar::SUPPORTING_TEXT_FONT.line_height
        + snackbar::VERTICAL_PADDING;
    assert_eq!(stacked, snackbar::CONTAINER_HEIGHT);
    assert_eq!(snackbar::CONTAINER_HEIGHT, target::MINIMUM);
    assert_eq!(
        snackbar::LARGE_CONTAINER_HEIGHT - snackbar::CONTAINER_HEIGHT,
        20.,
        "a second line of Body Medium"
    );
}

#[test]
fn the_text_button_paddings_match_googles_code() {
    assert_eq!(button_text::HORIZONTAL_PADDING, 12.);
    assert_eq!(button_text::WITH_ICON_END_PADDING, 16.);
}
