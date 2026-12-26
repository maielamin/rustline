use rustline_design::component::{button_small, dialog};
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
fn the_dialog_matches_googles_file_and_code() {
    assert_eq!(dialog::CONTAINER_SHAPE, Corner::Radius(28.));
    assert_eq!(dialog::CONTAINER_ELEVATION, 6., "level 3 is 6 px");
    assert_eq!(dialog::HEADLINE_FONT, typescale::HEADLINE_SMALL);
    assert_eq!(dialog::SUPPORTING_TEXT_FONT, typescale::BODY_MEDIUM);
    assert_eq!(dialog::ACTION_LABEL_TEXT_FONT, typescale::LABEL_LARGE);
    assert_eq!(dialog::ICON_SIZE, 24.);
    assert_eq!(dialog::MIN_WIDTH, 280.);
    assert_eq!(
        dialog::MAX_WIDTH,
        2. * dialog::MIN_WIDTH,
        "the widest dialog is twice the narrowest"
    );
    assert_eq!(dialog::PADDING, 24.);
    assert_eq!(dialog::TITLE_BOTTOM_PADDING, 16.);
    assert_eq!(dialog::BUTTONS_MAIN_AXIS_SPACING, 8.);
}

#[test]
fn a_basic_dialog_is_180_px_tall() {
    // Padding, a headline line, 16, a supporting line, 24, a 40 px action row, padding.
    let height = dialog::PADDING
        + dialog::HEADLINE_FONT.line_height
        + dialog::TITLE_BOTTOM_PADDING
        + dialog::SUPPORTING_TEXT_FONT.line_height
        + dialog::TEXT_BOTTOM_PADDING
        + 40.
        + dialog::PADDING;
    assert_eq!(height, 180.);
}
