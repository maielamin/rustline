use rustline_design::component::{button_small, tabs};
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
fn the_tabs_match_googles_files_and_code() {
    assert_eq!(tabs::CONTAINER_SHAPE, Corner::Radius(0.));
    assert_eq!(tabs::CONTAINER_ELEVATION, 0.);
    assert_eq!(tabs::CONTAINER_HEIGHT, 48.);
    assert_eq!(tabs::LARGE_CONTAINER_HEIGHT, 64.);
    assert_eq!(tabs::ICON_SIZE, 24.);
    assert_eq!(tabs::LABEL_TEXT_FONT, typescale::TITLE_SMALL);
    assert_eq!(tabs::PRIMARY_ACTIVE_INDICATOR_HEIGHT, 3.);
    assert_eq!(tabs::PRIMARY_ACTIVE_INDICATOR_CORNER, 3.);
    assert_eq!(tabs::SECONDARY_ACTIVE_INDICATOR_HEIGHT, 2.);
    assert_eq!(tabs::LARGE_TAB_HEIGHT, 72.);
    assert_eq!(tabs::HORIZONTAL_TEXT_PADDING, 16.);
    assert_eq!(tabs::TEXT_DISTANCE_FROM_LEADING_ICON, 8.);
    assert_eq!(tabs::SINGLE_LINE_TEXT_BASELINE_WITH_ICON, 14.);
    assert_eq!(tabs::DOUBLE_LINE_TEXT_BASELINE_WITH_ICON, 6.);
    assert_eq!(tabs::SCROLLABLE_TAB_ROW_EDGE_START_PADDING, 52.);
}

#[test]
fn a_tab_is_the_minimum_target_and_the_code_draws_the_large_one_8_px_taller_than_the_token() {
    assert_eq!(tabs::CONTAINER_HEIGHT, target::MINIMUM);
    assert_eq!(tabs::LARGE_TAB_HEIGHT - tabs::LARGE_CONTAINER_HEIGHT, 8.);
    // The label's 20 px line sits 14 px from the top and the bottom of a 48 px tab.
    assert_eq!((tabs::CONTAINER_HEIGHT - tabs::LABEL_TEXT_FONT.line_height) / 2., 14.);
    assert_eq!(tabs::PRIMARY_ACTIVE_INDICATOR_HEIGHT - tabs::SECONDARY_ACTIVE_INDICATOR_HEIGHT, 1.);
}
