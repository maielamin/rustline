use rustline_design::component::{button_small, date_picker_modal as picker};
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
fn the_date_picker_dialog_matches_googles_file() {
    assert_eq!(picker::CONTAINER_WIDTH, 360.);
    assert_eq!(picker::CONTAINER_HEIGHT, 568.);
    assert_eq!(picker::CONTAINER_SHAPE, Corner::Radius(28.));
    assert_eq!(picker::CONTAINER_ELEVATION, 6., "level 3 is 6 px");
    assert_eq!(picker::HEADER_CONTAINER_HEIGHT, 120.);
    assert_eq!(picker::DATE_CONTAINER_WIDTH, 40.);
    assert_eq!(picker::DATE_CONTAINER_HEIGHT, picker::DATE_CONTAINER_WIDTH, "a date is round");
    assert_eq!(picker::DATE_CONTAINER_SHAPE, Corner::Full);
    assert_eq!(picker::DATE_TODAY_CONTAINER_OUTLINE_WIDTH, 1.);
    assert_eq!(picker::YEAR_CONTAINER_WIDTH, 72.);
    assert_eq!(picker::YEAR_CONTAINER_HEIGHT, 36.);
    assert_eq!(picker::RANGE_SELECTION_HEADER_CONTAINER_HEIGHT, 128.);
    assert_eq!(picker::RANGE_SELECTION_CONTAINER_ELEVATION, 0.);
}

#[test]
fn the_date_grid_fills_the_dialogs_width_and_height() {
    // Seven 48 px cells and 12 px either side make the 360 px width.
    assert_eq!(
        7. * picker::RECOMMENDED_SIZE_FOR_ACCESSIBILITY + 2. * picker::HORIZONTAL_PADDING,
        picker::CONTAINER_WIDTH
    );
    // Header, month row, weekday row and six weeks leave 56 px for the actions.
    let above_actions = picker::HEADER_CONTAINER_HEIGHT
        + picker::MONTH_YEAR_HEIGHT
        + picker::RECOMMENDED_SIZE_FOR_ACCESSIBILITY * (picker::MAX_CALENDAR_ROWS as f32 + 1.);
    assert_eq!(picker::CONTAINER_HEIGHT - above_actions, 56.);
    // A date's 40 px circle sits 4 px inside its 48 px cell.
    assert_eq!(picker::RECOMMENDED_SIZE_FOR_ACCESSIBILITY - picker::DATE_CONTAINER_WIDTH, 8.);
    assert_eq!(picker::DATE_STATE_LAYER_WIDTH, picker::DATE_CONTAINER_WIDTH);
}

#[test]
fn the_date_picker_header_paddings_match_googles_code() {
    assert_eq!((picker::HEADER_PADDING_START, picker::HEADER_PADDING_END), (24., 12.));
    assert_eq!((picker::HEADER_PADDING_TOP, picker::HEADER_PADDING_BOTTOM), (16., 12.));
}
