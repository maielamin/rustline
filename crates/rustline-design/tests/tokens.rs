use rustline_design::component::{
    button_small, circular_progress_indicator as circular, loading_indicator as loading,
};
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
fn the_circular_progress_indicator_matches_googles_file() {
    assert_eq!(circular::SIZE, 40.);
    assert_eq!(circular::LARGE_SIZE, 48.);
    assert_eq!(circular::ACTIVE_THICKNESS, 4.);
    assert_eq!(circular::TRACK_THICKNESS, 4.);
    assert_eq!(circular::TRACK_ACTIVE_SPACE, 4.);
    assert_eq!(circular::ACTIVE_WAVE_AMPLITUDE, 1.6);
    assert_eq!(circular::ACTIVE_WAVE_WAVELENGTH, 15.);
    // The ring leaves 32 px clear inside, and the large one is the minimum target.
    assert_eq!(circular::SIZE - 2. * circular::ACTIVE_THICKNESS, 32.);
    assert_eq!(circular::LARGE_SIZE - target::MINIMUM, 0.);
}

#[test]
fn the_loading_indicator_matches_googles_file() {
    assert_eq!(loading::CONTAINER_SHAPE, Corner::Full);
    assert_eq!(loading::CONTAINER_WIDTH, 48.);
    assert_eq!(loading::CONTAINER_HEIGHT, 48.);
    assert_eq!(loading::ACTIVE_SIZE, 38.);
    // The shape sits 5 px in from the container on every side, and the container is the target.
    assert_eq!((loading::CONTAINER_WIDTH - loading::ACTIVE_SIZE) / 2., 5.);
    assert_eq!(loading::CONTAINER_HEIGHT - target::MINIMUM, 0.);
}
