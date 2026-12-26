use rustline_design::component::{button_small, date_input_modal};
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
fn the_date_input_dialog_matches_googles_file() {
    assert_eq!(date_input_modal::CONTAINER_WIDTH, 328.);
    assert_eq!(date_input_modal::CONTAINER_HEIGHT, 512.);
    assert_eq!(date_input_modal::CONTAINER_SHAPE, Corner::Radius(28.));
    assert_eq!(date_input_modal::CONTAINER_ELEVATION, 6., "level 3 is 6 px");
    assert_eq!(date_input_modal::HEADER_CONTAINER_HEIGHT, 120.);
    assert_eq!(date_input_modal::HEADER_CONTAINER_WIDTH, date_input_modal::CONTAINER_WIDTH);
    assert_eq!(date_input_modal::HEADER_HEADLINE_FONT, typescale::HEADLINE_LARGE);
    assert_eq!(date_input_modal::HEADER_SUPPORTING_TEXT_FONT, typescale::LABEL_LARGE);
}

#[test]
fn the_date_input_header_paddings_match_googles_code() {
    assert_eq!(
        (date_input_modal::HEADER_PADDING_START, date_input_modal::HEADER_PADDING_END),
        (24., 12.)
    );
    assert_eq!(
        (date_input_modal::HEADER_PADDING_TOP, date_input_modal::HEADER_PADDING_BOTTOM),
        (16., 12.)
    );
}
