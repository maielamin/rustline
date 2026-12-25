use rustline_design::component::{button_small, menu};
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
fn the_menu_matches_googles_file_and_code() {
    assert_eq!(menu::CONTAINER_SHAPE, Corner::Radius(4.));
    assert_eq!(menu::CONTAINER_ELEVATION, 3., "level 2 is 3 px");
    assert_eq!(menu::VERTICAL_PADDING, 8.);
    assert_eq!(menu::ITEM_CONTAINER_HEIGHT, target::MINIMUM, "an item is one target tall");
    assert_eq!(menu::ITEM_MIN_WIDTH, 112.);
    assert_eq!(menu::ITEM_MAX_WIDTH, 280.);
    assert_eq!(menu::ITEM_HORIZONTAL_PADDING, 12.);
    assert_eq!(menu::ITEM_LABEL_TEXT_FONT, typescale::LABEL_LARGE);
    assert_eq!(menu::ITEM_LEADING_ICON_SIZE, 24.);
    // Three items make a 160 px menu.
    assert_eq!(2. * menu::VERTICAL_PADDING + 3. * menu::ITEM_CONTAINER_HEIGHT, 160.);
}
