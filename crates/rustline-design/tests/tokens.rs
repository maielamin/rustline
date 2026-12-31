use rustline_design::component::{
    app_bar_small as app_bar, badge, button_group_connected, button_group_standard, button_small,
    button_text, card_elevated, card_filled, card_outlined, checkbox,
    circular_progress_indicator as circular, combobox_outlined as combobox, date_input_modal,
    date_picker_modal as picker, dialog, divider, icon, linear_progress_indicator as linear, list,
    loading_indicator as loading, menu, navigation_bar as bar, navigation_drawer as drawer,
    radio_button as radio, search_bar as search, segmented_button as segmented, slider, snackbar,
    switch, tabs, text_field as field, tooltip,
};
use rustline_design::reference::*;
use rustline_design::system::{Corner, elevation, target, typescale};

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

#[test]
fn the_snackbar_matches_googles_file_and_code() {
    assert_eq!(snackbar::CONTAINER_SHAPE, Corner::Radius(4.));
    assert_eq!(snackbar::CONTAINER_ELEVATION, 6., "level 3 is 6 px");
    assert_eq!(snackbar::CONTAINER_HEIGHT, 48.);
    assert_eq!(snackbar::LARGE_CONTAINER_HEIGHT, 68.);
    assert_eq!(snackbar::ICON_SIZE, 24.);
    assert_eq!(snackbar::SUPPORTING_TEXT_FONT, typescale::BODY_MEDIUM);
    assert_eq!(snackbar::ACTION_LABEL_TEXT_FONT, typescale::LABEL_LARGE);
    assert_eq!(snackbar::CONTAINER_MAX_WIDTH, 600.);
    assert_eq!(snackbar::HORIZONTAL_SPACING, 16.);
    assert_eq!(snackbar::HORIZONTAL_SPACING_BUTTON_SIDE, 8.);
    assert_eq!(snackbar::TEXT_END_EXTRA_SPACING, 8.);
    assert_eq!(snackbar::VERTICAL_PADDING, 14.);
    assert_eq!(snackbar::HEIGHT_TO_FIRST_LINE, 30.);
    assert_eq!(snackbar::LONG_BUTTON_VERTICAL_OFFSET, 12.);
    assert_eq!(snackbar::SEPARATE_BUTTON_EXTRA_Y, 2.);
    assert_eq!(snackbar::ACTION_BUTTON_BOTTOM_PADDING, 4.);
    assert_eq!(snackbar::MARGIN, 12.);
}

#[test]
fn one_line_of_text_with_14_px_above_and_below_is_the_48_px_bar() {
    let stacked = snackbar::VERTICAL_PADDING
        + snackbar::SUPPORTING_TEXT_FONT.line_height
        + snackbar::VERTICAL_PADDING;
    assert_eq!(stacked, snackbar::CONTAINER_HEIGHT);
    assert_eq!(snackbar::CONTAINER_HEIGHT, target::MINIMUM);
    assert_eq!(
        snackbar::LARGE_CONTAINER_HEIGHT - snackbar::CONTAINER_HEIGHT,
        20.,
        "a second line of Body Medium"
    );
}

#[test]
fn the_text_button_paddings_match_googles_code() {
    assert_eq!(button_text::HORIZONTAL_PADDING, 12.);
    assert_eq!(button_text::WITH_ICON_END_PADDING, 16.);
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

#[test]
fn the_tabs_match_googles_files_and_code() {
    assert_eq!(tabs::CONTAINER_SHAPE, Corner::Radius(0.));
    assert_eq!(tabs::CONTAINER_ELEVATION, 0.);
    assert_eq!(tabs::CONTAINER_HEIGHT, 48.);
    assert_eq!(tabs::LARGE_CONTAINER_HEIGHT, 64.);
    assert_eq!(tabs::ICON_SIZE, 24.);
    assert_eq!(tabs::LABEL_TEXT_FONT, typescale::TITLE_SMALL);
    assert_eq!(tabs::PRIMARY_ACTIVE_INDICATOR_HEIGHT, 3.);
    assert_eq!(tabs::PRIMARY_ACTIVE_INDICATOR_CORNER, 3.);
    assert_eq!(tabs::SECONDARY_ACTIVE_INDICATOR_HEIGHT, 2.);
    assert_eq!(tabs::LARGE_TAB_HEIGHT, 72.);
    assert_eq!(tabs::HORIZONTAL_TEXT_PADDING, 16.);
    assert_eq!(tabs::TEXT_DISTANCE_FROM_LEADING_ICON, 8.);
    assert_eq!(tabs::SINGLE_LINE_TEXT_BASELINE_WITH_ICON, 14.);
    assert_eq!(tabs::DOUBLE_LINE_TEXT_BASELINE_WITH_ICON, 6.);
    assert_eq!(tabs::SCROLLABLE_TAB_ROW_EDGE_START_PADDING, 52.);
}

#[test]
fn a_tab_is_the_minimum_target_and_the_code_draws_the_large_one_8_px_taller_than_the_token() {
    assert_eq!(tabs::CONTAINER_HEIGHT, target::MINIMUM);
    assert_eq!(tabs::LARGE_TAB_HEIGHT - tabs::LARGE_CONTAINER_HEIGHT, 8.);
    // The label's 20 px line sits 14 px from the top and the bottom of a 48 px tab.
    assert_eq!((tabs::CONTAINER_HEIGHT - tabs::LABEL_TEXT_FONT.line_height) / 2., 14.);
    assert_eq!(tabs::PRIMARY_ACTIVE_INDICATOR_HEIGHT - tabs::SECONDARY_ACTIVE_INDICATOR_HEIGHT, 1.);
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

#[test]
fn the_divider_matches_googles_file() {
    assert_eq!(divider::THICKNESS, 1.);
    assert_eq!(
        divider::hairline(1.),
        divider::THICKNESS,
        "on a 1x screen the hairline is the token"
    );
    assert_eq!(divider::hairline(2.), 0.5);
    assert_eq!(divider::hairline(3.), 1. / 3.);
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

#[test]
fn the_search_bar_matches_googles_file_and_code() {
    assert_eq!(search::CONTAINER_SHAPE, Corner::Full);
    assert_eq!(search::CONTAINER_HEIGHT, 56.);
    assert_eq!(search::CONTAINER_ELEVATION, 6., "level 3 is 6 px");
    assert_eq!(search::DEFAULT_SHADOW_ELEVATION, 0., "and the code draws level 0");
    assert_eq!(search::ICON_SIZE, 24.);
    assert_eq!(search::LEADING_SPACE, 16.);
    assert_eq!(search::TRAILING_SPACE, 16.);
    assert_eq!(search::LEADING_ICON_LABEL_SPACE, 16.);
    assert_eq!(search::LABEL_TRAILING_ICON_SPACE, 16.);
    assert_eq!(search::INPUT_TEXT_FONT, typescale::BODY_LARGE);
    assert_eq!(search::SUPPORTING_TEXT_FONT, typescale::BODY_LARGE);
    assert_eq!(search::AVATAR_SHAPE, Corner::Full);
    assert_eq!(search::AVATAR_SIZE, 30.);
    assert_eq!(search::CONTAINED_AVATAR_TARGET_SIZE, target::MINIMUM);
    assert_eq!(search::CONTAINED_LEADING_MARGIN, 24.);
    assert_eq!(search::CONTAINED_TRAILING_MARGIN, 24.);
    assert_eq!(search::CONTAINED_LEADING_SPACE, 4.);
    assert_eq!(search::CONTAINED_TRAILING_SPACE, 4.);
    assert_eq!(search::CONTAINED_NO_ACTIONS_LEADING_SPACE, 16.);
    assert_eq!(search::CONTAINED_NO_ACTIONS_TRAILING_SPACE, 16.);
    assert_eq!(search::CONTAINED_ICON_LABEL_GAP, 4.);
    assert_eq!(search::CONTAINED_TRAILING_ACTIONS_GAP, 0.);
    assert_eq!(search::CONTAINED_TRAILING_ACTIONS_LEADING_SPACE, 4.);
    assert_eq!(search::CONTAINED_ACTIONS_TRAILING_TRAILING_SPACE, 4.);
    assert_eq!(search::MIN_WIDTH, 360.);
    assert_eq!(search::MAX_WIDTH, 2. * search::MIN_WIDTH);
    assert_eq!(search::VERTICAL_PADDING, 8.);
    assert_eq!(search::AS_TOP_BAR_PADDING, 8.);
    assert_eq!(search::ICON_OFFSET_X, 4.);
    assert_eq!(search::DOCKED_EXPANDED_MIN_HEIGHT, 240.);
}

#[test]
fn the_text_starts_56_px_in_and_the_avatar_sits_13_px_from_top_and_bottom() {
    let text_start = search::LEADING_SPACE + search::ICON_SIZE + search::LEADING_ICON_LABEL_SPACE;
    assert_eq!(text_start, 56.);
    assert_eq!((search::CONTAINER_HEIGHT - search::AVATAR_SIZE) / 2., 13.);
    assert_eq!((search::CONTAINER_HEIGHT - search::ICON_SIZE) / 2., 16.);
    assert_eq!(search::CONTAINED_AVATAR_TARGET_SIZE - search::AVATAR_SIZE, 18.);
}

#[test]
fn the_radio_button_matches_googles_file_and_code() {
    assert_eq!(radio::ICON_SIZE, 20.);
    assert_eq!(radio::STATE_LAYER_SIZE, 40.);
    assert_eq!(radio::DISABLED_SELECTED_ICON_OPACITY, 0.38);
    assert_eq!(radio::DISABLED_UNSELECTED_ICON_OPACITY, 0.38);
    assert_eq!(radio::STROKE_WIDTH, 2.);
    assert_eq!(radio::DOT_SIZE, 12.);
    assert_eq!(radio::DRAWN_DOT_SIZE, 10.);
    assert_eq!(radio::PADDING, 2.);
}

#[test]
fn the_dot_leaves_3_px_clear_inside_the_ring() {
    let clear = (radio::ICON_SIZE - radio::DRAWN_DOT_SIZE) / 2. - radio::STROKE_WIDTH;
    assert_eq!(clear, 3.);
    // The state layer and its padding are 44 px; the code pads the target out to 48.
    assert_eq!(radio::STATE_LAYER_SIZE + 2. * radio::PADDING, 44.);
    assert_eq!(target::MINIMUM - 44., 4.);
    assert_eq!((radio::STATE_LAYER_SIZE - radio::ICON_SIZE) / 2., 10.);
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
    assert!((circular::gap_degrees(circular::SIZE) - 22.92).abs() < 0.01);
    assert!((circular::gap_degrees(circular::LARGE_SIZE) - 19.10).abs() < 0.01);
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
fn at_60_percent_the_active_part_is_144_px_and_the_track_92() {
    assert_eq!(linear::active_and_track(0.6), (144., 92.));
}

#[test]
fn at_0_percent_the_track_is_the_whole_width_and_at_100_it_has_none() {
    assert_eq!(linear::active_and_track(0.), (0., 240.));
    assert_eq!(linear::active_and_track(1.), (240., 0.));
    assert_eq!(linear::active_and_track(-1.), linear::active_and_track(0.), "progress is clamped");
    assert_eq!(linear::active_and_track(2.), linear::active_and_track(1.));
}

#[test]
fn the_stop_dot_sits_inside_the_tracks_end() {
    assert_eq!(linear::stop_inset(linear::HEIGHT), 0., "flush with the end of the 4 px bar");
    assert_eq!(linear::stop_inset(linear::LARGE_HEIGHT), 3., "3 px from every edge of the 10 px");
    assert_eq!(linear::stop_inset(40.), linear::STOP_MAX_INSET, "never more than 6 px");
}

#[test]
fn the_navigation_bar_matches_googles_files() {
    assert_eq!(bar::CONTAINER_SHAPE, Corner::Radius(0.));
    assert_eq!(bar::CONTAINER_ELEVATION, 3., "level 2 is 3 px");
    assert_eq!(bar::CONTAINER_HEIGHT, 64.);
    assert_eq!(bar::TALL_CONTAINER_HEIGHT, 80.);
    assert_eq!(bar::ITEM_ICON_SIZE, 24.);
    assert_eq!(bar::ITEM_BETWEEN_SPACE, 0.);
    assert_eq!(bar::ITEM_ACTIVE_INDICATOR_SHAPE, Corner::Full);
    assert_eq!(bar::ACTIVE_INDICATOR_WIDTH, 56.);
    assert_eq!(bar::ACTIVE_INDICATOR_HEIGHT, 32.);
    assert_eq!(bar::ITEM_ACTIVE_INDICATOR_ICON_LABEL_SPACE, 4.);
    assert_eq!(bar::LABEL_TEXT_FONT, typescale::LABEL_MEDIUM);
    assert_eq!(bar::CONTAINER_BETWEEN_SPACE, 6.);
    assert_eq!(bar::INDICATOR_VERTICAL_OFFSET, 12.);
}

#[test]
fn the_icon_sits_16_px_in_and_4_px_down_inside_its_indicator() {
    assert_eq!(bar::INDICATOR_HORIZONTAL_PADDING, 16.);
    assert_eq!(bar::INDICATOR_VERTICAL_PADDING, 4.);
    // Offset, indicator, space and label line leave 16 px at the foot of the tall bar.
    let used = bar::INDICATOR_VERTICAL_OFFSET
        + bar::ACTIVE_INDICATOR_HEIGHT
        + bar::ITEM_ACTIVE_INDICATOR_ICON_LABEL_SPACE
        + bar::LABEL_TEXT_FONT.line_height;
    assert_eq!(bar::TALL_CONTAINER_HEIGHT - used, 16.);
    // The indicator is 8 px wider than the target is tall, and the tall bar clears the target.
    assert_eq!(bar::ACTIVE_INDICATOR_WIDTH - target::MINIMUM, 8.);
    assert_eq!(bar::TALL_CONTAINER_HEIGHT - target::MINIMUM, 32.);
}

#[test]
fn the_dialog_matches_googles_file_and_code() {
    assert_eq!(dialog::CONTAINER_SHAPE, Corner::Radius(28.));
    assert_eq!(dialog::CONTAINER_ELEVATION, 6., "level 3 is 6 px");
    assert_eq!(dialog::HEADLINE_FONT, typescale::HEADLINE_SMALL);
    assert_eq!(dialog::SUPPORTING_TEXT_FONT, typescale::BODY_MEDIUM);
    assert_eq!(dialog::ACTION_LABEL_TEXT_FONT, typescale::LABEL_LARGE);
    assert_eq!(dialog::ICON_SIZE, 24.);
    assert_eq!(dialog::MIN_WIDTH, 280.);
    assert_eq!(
        dialog::MAX_WIDTH,
        2. * dialog::MIN_WIDTH,
        "the widest dialog is twice the narrowest"
    );
    assert_eq!(dialog::PADDING, 24.);
    assert_eq!(dialog::TITLE_BOTTOM_PADDING, 16.);
    assert_eq!(dialog::BUTTONS_MAIN_AXIS_SPACING, 8.);
}

#[test]
fn a_basic_dialog_is_180_px_tall() {
    // Padding, a headline line, 16, a supporting line, 24, a 40 px action row, padding.
    let height = dialog::PADDING
        + dialog::HEADLINE_FONT.line_height
        + dialog::TITLE_BOTTOM_PADDING
        + dialog::SUPPORTING_TEXT_FONT.line_height
        + dialog::TEXT_BOTTOM_PADDING
        + 40.
        + dialog::PADDING;
    assert_eq!(height, 180.);
}

#[test]
fn the_list_matches_googles_file() {
    assert_eq!(list::CONTAINER_SHAPE, Corner::Radius(16.));
    assert_eq!(list::ITEM_CONTAINER_SHAPE, Corner::Radius(0.));
    assert_eq!(list::ITEM_ONE_LINE_CONTAINER_HEIGHT, 56.);
    assert_eq!(list::ITEM_TWO_LINE_CONTAINER_HEIGHT, 72.);
    assert_eq!(list::ITEM_THREE_LINE_CONTAINER_HEIGHT, 88.);
    assert_eq!(list::ITEM_LEADING_SPACE, 16.);
    assert_eq!(list::ITEM_TRAILING_SPACE, 16.);
    assert_eq!(list::ITEM_BETWEEN_SPACE, 12.);
    assert_eq!(list::ITEM_TOP_SPACE, 10.);
    assert_eq!(list::ITEM_LABEL_TEXT_FONT, typescale::BODY_LARGE);
    assert_eq!(list::ITEM_SUPPORTING_TEXT_FONT, typescale::BODY_MEDIUM);
    assert_eq!(list::ITEM_OVERLINE_FONT, typescale::LABEL_SMALL);
    assert_eq!(list::ITEM_LEADING_ICON_SIZE, 24.);
    assert_eq!(list::ITEM_LEADING_AVATAR_SIZE, 40.);
    assert_eq!(list::ITEM_LEADING_AVATAR_SHAPE, Corner::Full);
    assert_eq!(list::ITEM_LEADING_IMAGE_WIDTH, 56.);
    assert_eq!(list::ITEM_DRAGGED_CONTAINER_ELEVATION, 8., "level 4 is 8 px");
    assert_eq!(list::ITEM_DISABLED_LABEL_TEXT_OPACITY, 0.38);
}

#[test]
fn each_line_adds_16_px_and_a_one_line_item_clears_the_target() {
    assert_eq!(list::ITEM_TWO_LINE_CONTAINER_HEIGHT - list::ITEM_ONE_LINE_CONTAINER_HEIGHT, 16.);
    assert_eq!(list::ITEM_THREE_LINE_CONTAINER_HEIGHT - list::ITEM_TWO_LINE_CONTAINER_HEIGHT, 16.);
    assert_eq!(list::ITEM_ONE_LINE_CONTAINER_HEIGHT - target::MINIMUM, 8.);
    // The avatar sits centred in a two-line item with 16 px above and below.
    assert_eq!(list::ITEM_TWO_LINE_CONTAINER_HEIGHT - list::ITEM_LEADING_AVATAR_SIZE, 32.);
}

#[test]
fn an_icon_is_24_px_in_the_symbols_font() {
    assert_eq!(icon::SIZE, 24.);
    assert_eq!(icon::FONT, "Material Symbols Outlined");
    // Half the 48 px target, so an icon button centres it with 12 px all round.
    assert_eq!(2. * icon::SIZE, target::MINIMUM);
}

#[test]
fn the_small_top_app_bar_matches_googles_files() {
    assert_eq!(app_bar::CONTAINER_HEIGHT, 64.);
    assert_eq!(app_bar::CONTAINER_SHAPE, Corner::Radius(0.));
    assert_eq!(app_bar::CONTAINER_ELEVATION, 0.);
    assert_eq!(app_bar::ON_SCROLL_CONTAINER_ELEVATION, 3., "level 2 is 3 px");
    assert_eq!(app_bar::ICON_SIZE, 24.);
    assert_eq!(app_bar::AVATAR_SIZE, 32.);
    assert_eq!(app_bar::LEADING_SPACE, 4.);
    assert_eq!(app_bar::TRAILING_SPACE, 4.);
    assert_eq!(app_bar::ICON_BUTTON_SPACE, 0.);
    assert_eq!(app_bar::TITLE_FONT, typescale::TITLE_LARGE);
    assert_eq!(app_bar::SUBTITLE_FONT, typescale::LABEL_MEDIUM);
    assert_eq!(app_bar::SEARCH_CONTAINER_HEIGHT, 56.);
    assert_eq!(app_bar::SEARCH_CONTAINER_SHAPE, Corner::Full);
}

#[test]
fn the_title_starts_16_px_in_without_an_icon_and_64_with_one() {
    assert_eq!(app_bar::HORIZONTAL_PADDING + app_bar::TITLE_INSET, 16.);
    // With a navigation icon, the title follows its 48 px target and the inset.
    assert_eq!(app_bar::HORIZONTAL_PADDING + target::MINIMUM + app_bar::TITLE_INSET, 64.);
    // The bar's height leaves 8 px above and below a 48 px icon button.
    assert_eq!(app_bar::CONTAINER_HEIGHT - target::MINIMUM, 16.);
}

#[test]
fn the_menu_matches_googles_file_and_code() {
    assert_eq!(menu::CONTAINER_SHAPE, Corner::Radius(4.));
    assert_eq!(menu::CONTAINER_ELEVATION, 3., "level 2 is 3 px");
    assert_eq!(menu::VERTICAL_PADDING, 8.);
    assert_eq!(menu::ITEM_CONTAINER_HEIGHT, target::MINIMUM, "an item is one target tall");
    assert_eq!(menu::ITEM_MIN_WIDTH, 112.);
    assert_eq!(menu::ITEM_MAX_WIDTH, 280.);
    assert_eq!(menu::ITEM_HORIZONTAL_PADDING, 12.);
    assert_eq!(menu::ITEM_LABEL_TEXT_FONT, typescale::LABEL_LARGE);
    assert_eq!(menu::ITEM_LEADING_ICON_SIZE, 24.);
    // Three items make a 160 px menu.
    assert_eq!(2. * menu::VERTICAL_PADDING + 3. * menu::ITEM_CONTAINER_HEIGHT, 160.);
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

#[test]
fn the_date_input_dialog_matches_googles_file() {
    assert_eq!(date_input_modal::CONTAINER_WIDTH, 328.);
    assert_eq!(date_input_modal::CONTAINER_HEIGHT, 512.);
    assert_eq!(date_input_modal::CONTAINER_SHAPE, Corner::Radius(28.));
    assert_eq!(date_input_modal::CONTAINER_ELEVATION, 6., "level 3 is 6 px");
    assert_eq!(date_input_modal::HEADER_CONTAINER_HEIGHT, 120.);
    assert_eq!(date_input_modal::HEADER_CONTAINER_WIDTH, date_input_modal::CONTAINER_WIDTH);
    assert_eq!(date_input_modal::HEADER_HEADLINE_FONT, typescale::HEADLINE_LARGE);
    assert_eq!(date_input_modal::HEADER_SUPPORTING_TEXT_FONT, typescale::LABEL_LARGE);
}

#[test]
fn the_date_input_header_paddings_match_googles_code() {
    assert_eq!(
        (date_input_modal::HEADER_PADDING_START, date_input_modal::HEADER_PADDING_END),
        (24., 12.)
    );
    assert_eq!(
        (date_input_modal::HEADER_PADDING_TOP, date_input_modal::HEADER_PADDING_BOTTOM),
        (16., 12.)
    );
}

#[test]
fn the_combobox_matches_googles_file() {
    assert_eq!(combobox::CONTAINER_SHAPE, Corner::Radius(4.));
    assert_eq!(combobox::MENU_CONTAINER_SHAPE, Corner::Radius(4.));
    assert_eq!(combobox::INPUT_TEXT_FONT, typescale::BODY_LARGE);
    assert_eq!(combobox::OUTLINE_WIDTH, 1.);
    assert_eq!(combobox::FOCUS_OUTLINE_WIDTH, 2.);
    assert_eq!(combobox::DISABLED_OUTLINE_OPACITY, 0.12);
    assert_eq!(combobox::TRAILING_ICON_SIZE, 24.);
    assert_eq!(combobox::MENU_CONTAINER_ELEVATION, 3., "level 2 is 3 px");
}

/// A menu of two items is its padding and two item heights tall, and the field is taller than
/// Material's minimum target.
#[test]
fn the_combobox_menu_and_field_are_the_sizes_in_googles_code() {
    assert_eq!(2. * combobox::MENU_VERTICAL_PADDING + 2. * combobox::MENU_ITEM_HEIGHT, 112.);
    assert_eq!(combobox::MIN_HEIGHT - target::MINIMUM, 8.);
}

#[test]
fn the_combobox_paddings_match_googles_code() {
    assert_eq!(combobox::FIELD_PADDING, 16.);
    assert_eq!(combobox::LABEL_CUT_PADDING, 4.);
    assert_eq!(combobox::ICON_PADDING, 12.);
}

#[test]
fn the_checkbox_matches_googles_file() {
    assert_eq!(checkbox::CONTAINER_SIZE, 18.);
    assert_eq!(checkbox::ICON_SIZE, 18.);
    assert_eq!(checkbox::CONTAINER_SHAPE, Corner::Radius(2.));
    assert_eq!(checkbox::STATE_LAYER_SIZE, 40.);
    assert_eq!(checkbox::STATE_LAYER_SHAPE, Corner::Full);
    assert_eq!(checkbox::UNSELECTED_OUTLINE_WIDTH, 2.);
    assert_eq!(checkbox::SELECTED_OUTLINE_WIDTH, 0.);
    assert_eq!(checkbox::SELECTED_DISABLED_CONTAINER_OPACITY, 0.38);
}

/// The state layer sits 4 px inside Material's minimum target on every side, and the box 11 px
/// inside the layer.
#[test]
fn the_checkbox_state_layer_sits_inside_the_press_target() {
    assert_eq!(target::MINIMUM - checkbox::STATE_LAYER_SIZE, 8.);
    assert_eq!(checkbox::STATE_LAYER_SIZE - checkbox::CONTAINER_SIZE, 22.);
}

#[test]
fn the_cards_match_googles_files() {
    for shape in [
        card_elevated::CONTAINER_SHAPE,
        card_filled::CONTAINER_SHAPE,
        card_outlined::CONTAINER_SHAPE,
    ] {
        assert_eq!(shape, Corner::Radius(12.), "CornerMedium");
    }
    assert_eq!(card_elevated::CONTAINER_ELEVATION, 1.);
    assert_eq!(card_elevated::HOVER_CONTAINER_ELEVATION, 3.);
    assert_eq!(card_elevated::DRAGGED_CONTAINER_ELEVATION, 8.);
    assert_eq!(card_filled::CONTAINER_ELEVATION, 0.);
    assert_eq!(card_filled::HOVER_CONTAINER_ELEVATION, 1.);
    assert_eq!(card_filled::DRAGGED_CONTAINER_ELEVATION, 6.);
    assert_eq!(card_outlined::OUTLINE_WIDTH, 1.);
    assert_eq!(card_outlined::DISABLED_OUTLINE_OPACITY, 0.12);
    assert_eq!(card_elevated::DISABLED_CONTAINER_OPACITY, card_filled::DISABLED_CONTAINER_OPACITY);
}

/// Material Web writes the shadows it expects at each level in its elevation file's comments.
/// Level 1 is `0 1px 2px` at 30% over `0 1px 3px 1px` at 15%; level 5 is `0 4px 4px` over
/// `0 8px 12px 6px`.
#[test]
fn the_shadows_match_material_webs_levels() {
    let shadow = |y, blur, spread, opacity| elevation::Shadow { y, blur, spread, opacity };
    assert_eq!(
        elevation::shadows(elevation::LEVEL_0),
        [shadow(0., 0., 0., 0.3), shadow(0., 0., 0., 0.15)]
    );
    assert_eq!(
        elevation::shadows(elevation::LEVEL_1),
        [shadow(1., 2., 0., 0.3), shadow(1., 3., 1., 0.15)]
    );
    assert_eq!(
        elevation::shadows(elevation::LEVEL_2),
        [shadow(1., 2., 0., 0.3), shadow(2., 6., 2., 0.15)]
    );
    assert_eq!(
        elevation::shadows(elevation::LEVEL_3),
        [shadow(1., 3., 0., 0.3), shadow(4., 8., 3., 0.15)]
    );
    assert_eq!(
        elevation::shadows(elevation::LEVEL_4),
        [shadow(2., 3., 0., 0.3), shadow(6., 10., 4., 0.15)]
    );
    assert_eq!(
        elevation::shadows(elevation::LEVEL_5),
        [shadow(4., 4., 0., 0.3), shadow(8., 12., 6., 0.15)]
    );
    assert_eq!(elevation::level(elevation::LEVEL_3), 3.);
}

#[test]
fn the_button_groups_match_googles_files() {
    assert_eq!(button_group_standard::CONTAINER_HEIGHT, button_small::CONTAINER_HEIGHT);
    assert_eq!(button_group_standard::BETWEEN_SPACE, 12.);
    assert_eq!(button_group_standard::PRESSED_ITEM_WIDTH_MULTIPLIER_PERCENT, 15.);
    assert_eq!(button_group_connected::CONTAINER_HEIGHT, button_small::CONTAINER_HEIGHT);
    assert_eq!(button_group_connected::CONTAINER_SHAPE, Corner::Full);
    assert_eq!(button_group_connected::BETWEEN_SPACE, 2.);
    assert_eq!(button_group_connected::INNER_CORNER_CORNER_SIZE, 8.);
    assert_eq!(button_group_connected::PRESSED_INNER_CORNER_CORNER_SIZE, 4.);
    assert_eq!(button_group_connected::SELECTED_INNER_CORNER_CORNER_SIZE_PERCENT, 50.);
}

/// Google's `ButtonGroup.kt` splits a middle button's growth between its two neighbours, so a
/// 96 px button pressed grows 14.4 px and each neighbour gives up 7.2 px.
#[test]
fn a_pressed_middle_button_takes_its_width_from_both_sides() {
    let width = 96.;
    let growth = width * button_group_standard::PRESSED_ITEM_WIDTH_MULTIPLIER_PERCENT / 100.;
    assert_eq!(growth, 14.4);
    assert_eq!(growth / 2., 7.2);
    assert!(growth / 2. < button_small::LEADING_SPACE, "within a neighbour's padding, the cap");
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
