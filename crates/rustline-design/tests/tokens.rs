use rustline_design::component::{button_small, linear_progress_indicator as linear};
use rustline_design::reference::*;
use rustline_design::system::{target, typescale};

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
fn the_linear_progress_indicator_matches_googles_file() {
    assert_eq!(linear::HEIGHT, 4.);
    assert_eq!(linear::LARGE_HEIGHT, 10.);
    assert_eq!(linear::ACTIVE_THICKNESS, linear::HEIGHT, "the active part fills the height");
    assert_eq!(linear::TRACK_THICKNESS, linear::HEIGHT, "so does the track");
    assert_eq!(linear::TRACK_ACTIVE_SPACE, 4.);
    assert_eq!(linear::STOP_SIZE, 4.);
    assert_eq!(linear::STOP_TRAILING_SPACE, 0.);
    assert_eq!(linear::ACTIVE_WAVE_AMPLITUDE, 3.);
    assert_eq!(linear::ACTIVE_WAVE_WAVELENGTH, 2. * linear::INDETERMINATE_ACTIVE_WAVE_WAVELENGTH);
    assert_eq!(linear::WIDTH, 240.);
}

#[test]
fn at_60_percent_the_active_part_is_144_px_and_the_track_88() {
    assert_eq!(linear::active_and_track(0.6), (144., 84.));
}

#[test]
fn at_0_percent_the_active_part_has_no_width_and_at_100_the_track_has_none() {
    assert_eq!(
        linear::active_and_track(0.),
        (0., 228.),
        "the track is 240 less two gaps and the dot"
    );
    assert_eq!(linear::active_and_track(1.), (240., 0.));
    assert_eq!(linear::active_and_track(-1.), linear::active_and_track(0.), "progress is clamped");
    assert_eq!(linear::active_and_track(2.), linear::active_and_track(1.));
}
