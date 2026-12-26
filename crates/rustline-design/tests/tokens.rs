use rustline_design::component::{button_small, combobox_outlined as combobox};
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
fn the_combobox_matches_googles_file() {
    assert_eq!(combobox::CONTAINER_SHAPE, Corner::Radius(4.));
    assert_eq!(combobox::MENU_CONTAINER_SHAPE, Corner::Radius(4.));
    assert_eq!(combobox::INPUT_TEXT_FONT, typescale::BODY_LARGE);
    assert_eq!(combobox::OUTLINE_WIDTH, 1.);
    assert_eq!(combobox::FOCUS_OUTLINE_WIDTH, 2.);
    assert_eq!(combobox::DISABLED_OUTLINE_OPACITY, 0.12);
    assert_eq!(combobox::TRAILING_ICON_SIZE, 24.);
    assert_eq!(combobox::MENU_CONTAINER_ELEVATION, 3., "level 2 is 3 px");
}

/// A menu of two items is its padding and two item heights tall, and the field is taller than
/// Material's minimum target.
#[test]
fn the_combobox_menu_and_field_are_the_sizes_in_googles_code() {
    assert_eq!(2. * combobox::MENU_VERTICAL_PADDING + 2. * combobox::MENU_ITEM_HEIGHT, 112.);
    assert_eq!(combobox::MIN_HEIGHT - target::MINIMUM, 8.);
}

#[test]
fn the_combobox_paddings_match_googles_code() {
    assert_eq!(combobox::FIELD_PADDING, 16.);
    assert_eq!(combobox::LABEL_CUT_PADDING, 4.);
    assert_eq!(combobox::ICON_PADDING, 12.);
}
