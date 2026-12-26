use rustline_design::component::{button_small, button_text, tooltip};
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
fn the_tooltips_match_googles_two_files_and_code() {
    assert_eq!(tooltip::PLAIN_CONTAINER_SHAPE, Corner::Radius(4.));
    assert_eq!(tooltip::PLAIN_SUPPORTING_TEXT_FONT, typescale::BODY_SMALL);
    assert_eq!(tooltip::PLAIN_GAP_TRIGGER, 4.);
    assert_eq!((tooltip::PLAIN_MIN_WIDTH, tooltip::PLAIN_MAX_WIDTH), (40., 320.));
    assert_eq!((tooltip::PLAIN_MIN_HEIGHT, tooltip::PLAIN_MAX_HEIGHT), (24., 56.));
    assert_eq!((tooltip::PLAIN_PADDING_HORIZONTAL, tooltip::PLAIN_PADDING_VERTICAL), (8., 4.));
    assert_eq!(tooltip::RICH_CONTAINER_SHAPE, Corner::Radius(12.));
    assert_eq!(tooltip::RICH_CONTAINER_ELEVATION, 3., "level 2 is 3 px");
    assert_eq!(tooltip::RICH_SUBHEAD_FONT, typescale::TITLE_SMALL);
    assert_eq!(tooltip::RICH_SUPPORTING_TEXT_FONT, typescale::BODY_MEDIUM);
    assert_eq!(tooltip::RICH_ACTION_LABEL_TEXT_FONT, typescale::LABEL_LARGE);
    assert_eq!(tooltip::SPACING_BETWEEN_TOOLTIP_AND_ANCHOR, 4.);
    assert_eq!(
        tooltip::PLAIN_MAX_WIDTH_DRAWN,
        200.,
        "the code caps the plain tooltip at 200, not the token's 320"
    );
    assert_eq!(tooltip::RICH_MAX_WIDTH, 320.);
    assert_eq!(tooltip::RICH_HORIZONTAL_PADDING, 16.);
    assert_eq!(tooltip::RICH_HEIGHT_TO_SUBHEAD_FIRST_LINE, 28.);
    assert_eq!(tooltip::RICH_HEIGHT_FROM_SUBHEAD_TO_TEXT_FIRST_LINE, 24.);
    assert_eq!(tooltip::RICH_TEXT_BOTTOM_PADDING, 16.);
    assert_eq!(tooltip::RICH_ACTION_LABEL_MIN_HEIGHT, 36.);
    assert_eq!(tooltip::RICH_ACTION_LABEL_BOTTOM_PADDING, 8.);
}

#[test]
fn one_line_of_body_small_with_4_px_above_and_below_is_the_24_px_tooltip() {
    let stacked = tooltip::PLAIN_PADDING_VERTICAL
        + tooltip::PLAIN_SUPPORTING_TEXT_FONT.line_height
        + tooltip::PLAIN_PADDING_VERTICAL;
    assert_eq!(stacked, tooltip::PLAIN_MIN_HEIGHT);
    assert_eq!(
        tooltip::PLAIN_MAX_HEIGHT - tooltip::PLAIN_MIN_HEIGHT,
        32.,
        "two more lines of Body Small"
    );
    assert_eq!(
        target::MINIMUM - tooltip::PLAIN_MIN_HEIGHT,
        24.,
        "the tooltip is not a target; it is half of one"
    );
}

#[test]
fn the_text_button_paddings_match_googles_code() {
    assert_eq!(button_text::HORIZONTAL_PADDING, 12.);
    assert_eq!(button_text::WITH_ICON_END_PADDING, 16.);
}
