use rustline_design::component::{button_small, navigation_bar as bar};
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
fn the_navigation_bar_matches_googles_files() {
    assert_eq!(bar::CONTAINER_SHAPE, Corner::Radius(0.));
    assert_eq!(bar::CONTAINER_ELEVATION, 3., "level 2 is 3 px");
    assert_eq!(bar::CONTAINER_HEIGHT, 64.);
    assert_eq!(bar::TALL_CONTAINER_HEIGHT, 80.);
    assert_eq!(bar::ITEM_ICON_SIZE, 24.);
    assert_eq!(bar::ITEM_BETWEEN_SPACE, 0.);
    assert_eq!(bar::ITEM_ACTIVE_INDICATOR_SHAPE, Corner::Full);
    assert_eq!(bar::ACTIVE_INDICATOR_WIDTH, 56.);
    assert_eq!(bar::ACTIVE_INDICATOR_HEIGHT, 32.);
    assert_eq!(bar::ITEM_ACTIVE_INDICATOR_ICON_LABEL_SPACE, 4.);
    assert_eq!(bar::LABEL_TEXT_FONT, typescale::LABEL_MEDIUM);
    assert_eq!(bar::CONTAINER_BETWEEN_SPACE, 6.);
    assert_eq!(bar::INDICATOR_VERTICAL_OFFSET, 12.);
}

#[test]
fn the_icon_sits_16_px_in_and_4_px_down_inside_its_indicator() {
    assert_eq!(bar::INDICATOR_HORIZONTAL_PADDING, 16.);
    assert_eq!(bar::INDICATOR_VERTICAL_PADDING, 4.);
    // Offset, indicator, space and label line leave 16 px at the foot of the tall bar.
    let used = bar::INDICATOR_VERTICAL_OFFSET
        + bar::ACTIVE_INDICATOR_HEIGHT
        + bar::ITEM_ACTIVE_INDICATOR_ICON_LABEL_SPACE
        + bar::LABEL_TEXT_FONT.line_height;
    assert_eq!(bar::TALL_CONTAINER_HEIGHT - used, 16.);
    // The indicator is 8 px wider than the target is tall, and the tall bar clears the target.
    assert_eq!(bar::ACTIVE_INDICATOR_WIDTH - target::MINIMUM, 8.);
    assert_eq!(bar::TALL_CONTAINER_HEIGHT - target::MINIMUM, 32.);
}
