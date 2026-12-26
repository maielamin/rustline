use rustline_design::component::{button_small, search_bar as search};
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
fn the_search_bar_matches_googles_file_and_code() {
    assert_eq!(search::CONTAINER_SHAPE, Corner::Full);
    assert_eq!(search::CONTAINER_HEIGHT, 56.);
    assert_eq!(search::CONTAINER_ELEVATION, 6., "level 3 is 6 px");
    assert_eq!(search::DEFAULT_SHADOW_ELEVATION, 0., "and the code draws level 0");
    assert_eq!(search::ICON_SIZE, 24.);
    assert_eq!(search::LEADING_SPACE, 16.);
    assert_eq!(search::TRAILING_SPACE, 16.);
    assert_eq!(search::LEADING_ICON_LABEL_SPACE, 16.);
    assert_eq!(search::LABEL_TRAILING_ICON_SPACE, 16.);
    assert_eq!(search::INPUT_TEXT_FONT, typescale::BODY_LARGE);
    assert_eq!(search::SUPPORTING_TEXT_FONT, typescale::BODY_LARGE);
    assert_eq!(search::AVATAR_SHAPE, Corner::Full);
    assert_eq!(search::AVATAR_SIZE, 30.);
    assert_eq!(search::CONTAINED_AVATAR_TARGET_SIZE, target::MINIMUM);
    assert_eq!(search::CONTAINED_LEADING_MARGIN, 24.);
    assert_eq!(search::CONTAINED_TRAILING_MARGIN, 24.);
    assert_eq!(search::CONTAINED_LEADING_SPACE, 4.);
    assert_eq!(search::CONTAINED_TRAILING_SPACE, 4.);
    assert_eq!(search::CONTAINED_NO_ACTIONS_LEADING_SPACE, 16.);
    assert_eq!(search::CONTAINED_NO_ACTIONS_TRAILING_SPACE, 16.);
    assert_eq!(search::CONTAINED_ICON_LABEL_GAP, 4.);
    assert_eq!(search::CONTAINED_TRAILING_ACTIONS_GAP, 0.);
    assert_eq!(search::CONTAINED_TRAILING_ACTIONS_LEADING_SPACE, 4.);
    assert_eq!(search::CONTAINED_ACTIONS_TRAILING_TRAILING_SPACE, 4.);
    assert_eq!(search::MIN_WIDTH, 360.);
    assert_eq!(search::MAX_WIDTH, 2. * search::MIN_WIDTH);
    assert_eq!(search::VERTICAL_PADDING, 8.);
    assert_eq!(search::AS_TOP_BAR_PADDING, 8.);
    assert_eq!(search::ICON_OFFSET_X, 4.);
    assert_eq!(search::DOCKED_EXPANDED_MIN_HEIGHT, 240.);
}

#[test]
fn the_text_starts_56_px_in_and_the_avatar_sits_13_px_from_top_and_bottom() {
    let text_start = search::LEADING_SPACE + search::ICON_SIZE + search::LEADING_ICON_LABEL_SPACE;
    assert_eq!(text_start, 56.);
    assert_eq!((search::CONTAINER_HEIGHT - search::AVATAR_SIZE) / 2., 13.);
    assert_eq!((search::CONTAINER_HEIGHT - search::ICON_SIZE) / 2., 16.);
    assert_eq!(search::CONTAINED_AVATAR_TARGET_SIZE - search::AVATAR_SIZE, 18.);
}
