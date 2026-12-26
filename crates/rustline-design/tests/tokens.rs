use rustline_design::component::{button_small, segmented_button as segmented};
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
fn the_segmented_button_matches_googles_file_and_code() {
    assert_eq!(segmented::SHAPE, Corner::Full);
    assert_eq!(segmented::CONTAINER_HEIGHT, 40.);
    assert_eq!(segmented::OUTLINE_WIDTH, 1.);
    assert_eq!(segmented::ICON_SIZE, 18.);
    assert_eq!(segmented::LABEL_TEXT_FONT, typescale::LABEL_LARGE);
    assert_eq!(segmented::DISABLED_ICON_OPACITY, 0.38);
    assert_eq!(segmented::DISABLED_LABEL_TEXT_OPACITY, 0.38);
    assert_eq!(segmented::DISABLED_OUTLINE_OPACITY, 0.12);
    assert_eq!(segmented::CONTENT_HORIZONTAL_PADDING, 12.);
    assert_eq!(segmented::CONTENT_VERTICAL_PADDING, 8.);
    assert_eq!(segmented::ICON_SPACING, 8.);
}

#[test]
fn a_selected_segments_label_starts_38_px_in() {
    let before_label =
        segmented::CONTENT_HORIZONTAL_PADDING + segmented::ICON_SIZE + segmented::ICON_SPACING;
    assert_eq!(before_label, 38.);
    assert_eq!(segmented::CONTAINER_HEIGHT - 2. * segmented::OUTLINE_WIDTH, 38.);
    assert_eq!((segmented::CONTAINER_HEIGHT - segmented::ICON_SIZE) / 2., 11.);
    assert_eq!((segmented::CONTAINER_HEIGHT - segmented::LABEL_TEXT_FONT.line_height) / 2., 10.);
    assert_eq!(
        target::MINIMUM - segmented::CONTAINER_HEIGHT,
        8.,
        "the row is 8 px short of the target"
    );
}
