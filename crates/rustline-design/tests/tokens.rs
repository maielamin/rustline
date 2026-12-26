use rustline_design::component::{button_small, slider};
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
fn the_slider_matches_googles_file_and_code() {
    for shape in [
        slider::HANDLE_SHAPE,
        slider::ACTIVE_HANDLE_SHAPE,
        slider::ACTIVE_TRACK_SHAPE,
        slider::INACTIVE_TRACK_SHAPE,
        slider::ACTIVE_TRACK_OUTER_CORNER,
        slider::STOP_INDICATOR_SHAPE,
    ] {
        assert_eq!(shape, Corner::Full);
    }
    assert_eq!(slider::VALUE_INDICATOR_LABEL_TEXT_FONT, typescale::LABEL_LARGE);
    assert_eq!((slider::HANDLE_WIDTH, slider::HANDLE_HEIGHT), (4., 44.));
    assert_eq!((slider::ACTIVE_HANDLE_WIDTH, slider::ACTIVE_HANDLE_HEIGHT), (4., 44.));
    assert_eq!(slider::ACTIVE_HANDLE_LEADING_SPACE, 6.);
    assert_eq!(slider::ACTIVE_HANDLE_TRAILING_SPACE, 6.);
    assert_eq!(slider::ACTIVE_HANDLE_PADDING, 6.);
    assert_eq!(slider::HOVER_HANDLE_WIDTH, 4.);
    assert_eq!(slider::FOCUS_HANDLE_WIDTH, 2.);
    assert_eq!(slider::PRESSED_HANDLE_WIDTH, 2.);
    assert_eq!(slider::DISABLED_HANDLE_WIDTH, 4.);
    assert_eq!(slider::ACTIVE_TRACK_HEIGHT, 16.);
    assert_eq!(slider::INACTIVE_TRACK_HEIGHT, 16.);
    assert_eq!(slider::STOP_INDICATOR_SIZE, 4.);
    assert_eq!(slider::STOP_INDICATOR_TRAILING_SPACE, 4.);
    assert_eq!(slider::VALUE_INDICATOR_ACTIVE_BOTTOM_SPACE, 12.);
    assert_eq!(slider::ACTIVE_STOP_INDICATOR_CONTAINER_OPACITY, 1.);
    assert_eq!(slider::INACTIVE_STOP_INDICATOR_CONTAINER_OPACITY, 1.);
    assert_eq!(slider::DISABLED_ACTIVE_TRACK_OPACITY, 0.38);
    assert_eq!(slider::DISABLED_INACTIVE_TRACK_OPACITY, 0.12);
    assert_eq!(slider::DISABLED_HANDLE_OPACITY, 0.38);
    assert_eq!(slider::TRACK_INSIDE_CORNER_SIZE, 2.);
    assert_eq!(slider::FOCUS_RING_INSET_PADDING, 4.);
}

#[test]
fn at_60_per_cent_of_240_px_the_handle_is_at_144_and_the_tracks_stop_8_px_either_side() {
    let at = 0.6 * 240.;
    assert_eq!(at, 144.);
    let active_end = at - slider::HANDLE_WIDTH / 2. - slider::ACTIVE_HANDLE_LEADING_SPACE;
    let inactive_start = at + slider::HANDLE_WIDTH / 2. + slider::ACTIVE_HANDLE_TRAILING_SPACE;
    assert_eq!((active_end, inactive_start), (136., 152.));
    // The handle stands 14 px above and below the track, and the row is 4 px short of the target.
    assert_eq!((slider::HANDLE_HEIGHT - slider::ACTIVE_TRACK_HEIGHT) / 2., 14.);
    assert_eq!(target::MINIMUM - slider::HANDLE_HEIGHT, 4.);
    // The stop dot sits 4 px from the end, inside the 16 px track with 6 px above and below.
    assert_eq!((slider::INACTIVE_TRACK_HEIGHT - slider::STOP_INDICATOR_SIZE) / 2., 6.);
}
