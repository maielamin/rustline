use rustline_design::component::{button_small, list};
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
fn the_list_matches_googles_file() {
    assert_eq!(list::CONTAINER_SHAPE, Corner::Radius(16.));
    assert_eq!(list::ITEM_CONTAINER_SHAPE, Corner::Radius(0.));
    assert_eq!(list::ITEM_ONE_LINE_CONTAINER_HEIGHT, 56.);
    assert_eq!(list::ITEM_TWO_LINE_CONTAINER_HEIGHT, 72.);
    assert_eq!(list::ITEM_THREE_LINE_CONTAINER_HEIGHT, 88.);
    assert_eq!(list::ITEM_LEADING_SPACE, 16.);
    assert_eq!(list::ITEM_TRAILING_SPACE, 16.);
    assert_eq!(list::ITEM_BETWEEN_SPACE, 12.);
    assert_eq!(list::ITEM_TOP_SPACE, 10.);
    assert_eq!(list::ITEM_LABEL_TEXT_FONT, typescale::BODY_LARGE);
    assert_eq!(list::ITEM_SUPPORTING_TEXT_FONT, typescale::BODY_MEDIUM);
    assert_eq!(list::ITEM_OVERLINE_FONT, typescale::LABEL_SMALL);
    assert_eq!(list::ITEM_LEADING_ICON_SIZE, 24.);
    assert_eq!(list::ITEM_LEADING_AVATAR_SIZE, 40.);
    assert_eq!(list::ITEM_LEADING_AVATAR_SHAPE, Corner::Full);
    assert_eq!(list::ITEM_LEADING_IMAGE_WIDTH, 56.);
    assert_eq!(list::ITEM_DRAGGED_CONTAINER_ELEVATION, 8., "level 4 is 8 px");
    assert_eq!(list::ITEM_DISABLED_LABEL_TEXT_OPACITY, 0.38);
}

#[test]
fn each_line_adds_16_px_and_a_one_line_item_clears_the_target() {
    assert_eq!(list::ITEM_TWO_LINE_CONTAINER_HEIGHT - list::ITEM_ONE_LINE_CONTAINER_HEIGHT, 16.);
    assert_eq!(list::ITEM_THREE_LINE_CONTAINER_HEIGHT - list::ITEM_TWO_LINE_CONTAINER_HEIGHT, 16.);
    assert_eq!(list::ITEM_ONE_LINE_CONTAINER_HEIGHT - target::MINIMUM, 8.);
    // The avatar sits centred in a two-line item with 16 px above and below.
    assert_eq!(list::ITEM_TWO_LINE_CONTAINER_HEIGHT - list::ITEM_LEADING_AVATAR_SIZE, 32.);
}
