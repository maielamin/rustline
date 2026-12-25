use rustline_design::component::{app_bar_small as app_bar, button_small};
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
fn the_small_top_app_bar_matches_googles_files() {
    assert_eq!(app_bar::CONTAINER_HEIGHT, 64.);
    assert_eq!(app_bar::CONTAINER_SHAPE, Corner::Radius(0.));
    assert_eq!(app_bar::CONTAINER_ELEVATION, 0.);
    assert_eq!(app_bar::ON_SCROLL_CONTAINER_ELEVATION, 3., "level 2 is 3 px");
    assert_eq!(app_bar::ICON_SIZE, 24.);
    assert_eq!(app_bar::AVATAR_SIZE, 32.);
    assert_eq!(app_bar::LEADING_SPACE, 4.);
    assert_eq!(app_bar::TRAILING_SPACE, 4.);
    assert_eq!(app_bar::ICON_BUTTON_SPACE, 0.);
    assert_eq!(app_bar::TITLE_FONT, typescale::TITLE_LARGE);
    assert_eq!(app_bar::SUBTITLE_FONT, typescale::LABEL_MEDIUM);
    assert_eq!(app_bar::SEARCH_CONTAINER_HEIGHT, 56.);
    assert_eq!(app_bar::SEARCH_CONTAINER_SHAPE, Corner::Full);
}

#[test]
fn the_title_starts_16_px_in_without_an_icon_and_64_with_one() {
    assert_eq!(app_bar::HORIZONTAL_PADDING + app_bar::TITLE_INSET, 16.);
    // With a navigation icon, the title follows its 48 px target and the inset.
    assert_eq!(app_bar::HORIZONTAL_PADDING + target::MINIMUM + app_bar::TITLE_INSET, 64.);
    // The bar's height leaves 8 px above and below a 48 px icon button.
    assert_eq!(app_bar::CONTAINER_HEIGHT - target::MINIMUM, 16.);
}
