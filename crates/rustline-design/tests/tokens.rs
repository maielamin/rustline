use rustline_design::component::{button_small, text_field as field};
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
fn the_text_field_matches_googles_two_files_and_code() {
    assert_eq!(field::INPUT_FONT, typescale::BODY_LARGE);
    assert_eq!(field::LABEL_FONT, typescale::BODY_LARGE);
    assert_eq!(field::SUPPORTING_FONT, typescale::BODY_SMALL);
    assert_eq!((field::LEADING_ICON_SIZE, field::TRAILING_ICON_SIZE), (24., 24.));
    assert_eq!(field::DISABLED_OPACITY, 0.38);
    assert_eq!(field::FILLED_CONTAINER_TOP_CORNER, Corner::Radius(4.));
    assert_eq!(field::FILLED_ACTIVE_INDICATOR_HEIGHT, 1.);
    assert_eq!(field::FILLED_FOCUS_ACTIVE_INDICATOR_HEIGHT, 2.);
    assert_eq!(field::FILLED_HOVER_ACTIVE_INDICATOR_HEIGHT, 1.);
    assert_eq!(field::FILLED_DISABLED_ACTIVE_INDICATOR_HEIGHT, 1.);
    assert_eq!(field::FILLED_DISABLED_ACTIVE_INDICATOR_OPACITY, 0.38);
    assert_eq!(field::FILLED_DISABLED_CONTAINER_OPACITY, 0.04);
    assert_eq!(field::OUTLINED_CONTAINER_SHAPE, Corner::Radius(4.));
    assert_eq!(field::OUTLINED_OUTLINE_WIDTH, 1.);
    assert_eq!(field::OUTLINED_FOCUS_OUTLINE_WIDTH, 3.);
    assert_eq!(field::OUTLINED_HOVER_OUTLINE_WIDTH, 1.);
    assert_eq!(field::OUTLINED_DISABLED_OUTLINE_WIDTH, 1.);
    assert_eq!(field::OUTLINED_DISABLED_OUTLINE_OPACITY, 0.12);
    assert_eq!((field::MIN_WIDTH, field::MIN_HEIGHT), (280., 56.));
    assert_eq!(
        field::FOCUSED_THICKNESS_DRAWN,
        2.,
        "the code draws 2 px focused, not the outlined token's 3"
    );
    assert_eq!(field::PADDING, 16.);
    assert_eq!(field::WITH_LABEL_VERTICAL_PADDING, 8.);
    assert_eq!(field::SUPPORTING_TOP_PADDING, 4.);
    assert_eq!(field::ABOVE_LABEL_PADDING, 4.);
    assert_eq!(field::PREFIX_SUFFIX_TEXT_PADDING, 2.);
    assert_eq!(field::MIN_TEXT_LINE_HEIGHT, 24.);
    assert_eq!(field::MIN_FOCUSED_LABEL_LINE_HEIGHT, 16.);
    assert_eq!(field::MIN_SUPPORTING_TEXT_LINE_HEIGHT, 16.);
    assert_eq!(field::HORIZONTAL_ICON_PADDING, 12.);
}

#[test]
fn a_field_with_a_floated_label_fills_its_56_px_exactly() {
    // 8 above, the 16 px label line, the 24 px input line, 8 below.
    let stacked = field::WITH_LABEL_VERTICAL_PADDING
        + field::MIN_FOCUSED_LABEL_LINE_HEIGHT
        + field::MIN_TEXT_LINE_HEIGHT
        + field::WITH_LABEL_VERTICAL_PADDING;
    assert_eq!(stacked, field::MIN_HEIGHT);
    // At rest the label's 24 px line sits 16 px from the top and the bottom.
    assert_eq!((field::MIN_HEIGHT - field::LABEL_FONT.line_height) / 2., 16.);
    assert_eq!(field::MIN_HEIGHT - target::MINIMUM, 8.);
}
