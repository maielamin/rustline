use rustline_design::component::{button_small, navigation_drawer as drawer};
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
fn the_navigation_drawer_matches_googles_file() {
    assert_eq!(drawer::CONTAINER_WIDTH, 360.);
    assert_eq!(drawer::CONTAINER_HEIGHT_PERCENT, 100.);
    assert_eq!(drawer::CONTAINER_END_CORNER, Corner::Radius(16.));
    assert_eq!(drawer::BOTTOM_CONTAINER_TOP_CORNER, Corner::Radius(16.));
    assert_eq!(drawer::STANDARD_CONTAINER_ELEVATION, 0.);
    assert_eq!(drawer::MODAL_CONTAINER_ELEVATION, 1., "level 1 is 1 px");
    assert_eq!(drawer::ACTIVE_INDICATOR_WIDTH, 336.);
    assert_eq!(drawer::ACTIVE_INDICATOR_HEIGHT, 56.);
    assert_eq!(drawer::ACTIVE_INDICATOR_SHAPE, Corner::Full);
    assert_eq!(drawer::ICON_SIZE, 24.);
    assert_eq!(drawer::LABEL_TEXT_FONT, typescale::LABEL_LARGE);
    assert_eq!(drawer::HEADLINE_FONT, typescale::TITLE_SMALL);
}

#[test]
fn the_active_indicator_sits_12_px_inside_the_drawer() {
    assert_eq!(drawer::CONTAINER_WIDTH - drawer::ACTIVE_INDICATOR_WIDTH, 2. * drawer::ITEM_PADDING);
    // The item is 8 px taller than the 48 px target.
    assert_eq!(drawer::ACTIVE_INDICATOR_HEIGHT - target::MINIMUM, 8.);
}
