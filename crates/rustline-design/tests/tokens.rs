use rustline_design::component::{button_small, switch};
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
fn the_switch_matches_googles_file_and_code() {
    assert_eq!(switch::TRACK_SHAPE, Corner::Full);
    assert_eq!(switch::HANDLE_SHAPE, Corner::Full);
    assert_eq!(switch::STATE_LAYER_SHAPE, Corner::Full);
    assert_eq!((switch::TRACK_WIDTH, switch::TRACK_HEIGHT), (52., 32.));
    assert_eq!(switch::TRACK_OUTLINE_WIDTH, 2.);
    assert_eq!(switch::HANDLE_SIZE, 24.);
    assert_eq!(switch::SELECTED_HANDLE_SIZE, 24.);
    assert_eq!(switch::UNSELECTED_HANDLE_SIZE, 16.);
    assert_eq!(switch::PRESSED_HANDLE_SIZE, 28.);
    assert_eq!(switch::SELECTED_ICON_SIZE, 16.);
    assert_eq!(switch::UNSELECTED_ICON_SIZE, 16.);
    assert_eq!(switch::STATE_LAYER_SIZE, 40.);
    assert_eq!(switch::DISABLED_SELECTED_HANDLE_OPACITY, 1.);
    assert_eq!(switch::DISABLED_UNSELECTED_HANDLE_OPACITY, 0.38);
    assert_eq!(switch::DISABLED_ICON_OPACITY, 0.38);
    assert_eq!(switch::DISABLED_TRACK_OPACITY, 0.12);
    assert_eq!(switch::THUMB_PADDING, 4.);
    assert_eq!(switch::UNSELECTED_THUMB_PADDING, 8.);
    assert_eq!(switch::THUMB_PATH_LENGTH, 20.);
}

#[test]
fn the_handle_centre_moves_from_16_px_to_36_px() {
    let off = switch::TRACK_HEIGHT / 2.;
    let on = switch::TRACK_WIDTH - switch::TRACK_HEIGHT / 2.;
    assert_eq!((off, on), (16., 36.));
    assert_eq!(on - off, switch::THUMB_PATH_LENGTH);
    // The pressed handle still clears the track's edge by 2 px, and the layer is 8 px short.
    assert_eq!((switch::TRACK_HEIGHT - switch::PRESSED_HANDLE_SIZE) / 2., 2.);
    assert_eq!(target::MINIMUM - switch::STATE_LAYER_SIZE, 8.);
}
