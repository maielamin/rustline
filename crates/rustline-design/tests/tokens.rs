use rustline_design::component::{badge, button_small};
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
fn the_badge_matches_googles_file() {
    assert_eq!(badge::SIZE, 6.);
    assert_eq!(badge::LARGE_SIZE, 16.);
    assert_eq!(badge::SHAPE, Corner::Full);
    assert_eq!(badge::LARGE_SHAPE, Corner::Full);
    assert_eq!(badge::LARGE_LABEL_TEXT_FONT, typescale::LABEL_SMALL);
    assert_eq!(badge::WITH_CONTENT_HORIZONTAL_PADDING, 4.);
}

/// Google's `Badge.kt` places a badge at `icon width - horizontal offset` from the left and
/// `vertical offset - badge height` from the top. On a 24 px icon the dot sits inside the corner
/// and the large badge stands 2 px proud of it.
#[test]
fn a_small_badge_sits_inside_the_corner_and_a_large_one_stands_proud() {
    let icon = 24.;
    assert_eq!(badge::OFFSET - badge::SIZE, 0., "the dot's top is level with the icon's");
    assert_eq!(icon - badge::OFFSET + badge::SIZE, icon, "and its right edge with the icon's");
    assert_eq!(badge::WITH_CONTENT_VERTICAL_OFFSET - badge::LARGE_SIZE, -2.);
    assert_eq!(icon - badge::WITH_CONTENT_HORIZONTAL_OFFSET + badge::LARGE_SIZE, 28.);
}
