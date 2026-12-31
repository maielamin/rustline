//! Component tokens, named after each component's anatomy.

/// A small button: container, label text, optional icon, outline, and a state layer.
/// Source: the `ButtonSmallTokens` file in Google's Jetpack Compose code.
pub mod button_small {
    use crate::reference::{SPACE_100, SPACE_200};
    use crate::system::{Corner, TypeStyle, shape, typescale};

    /// `ContainerHeight`
    pub const CONTAINER_HEIGHT: f32 = 40.;
    /// `ContainerShapeRound`
    pub const CONTAINER_SHAPE_ROUND: Corner = shape::CORNER_FULL;
    /// `ContainerShapeSquare`
    pub const CONTAINER_SHAPE_SQUARE: Corner = shape::CORNER_MEDIUM;
    /// `PressedContainerShape`
    pub const PRESSED_CONTAINER_SHAPE: Corner = shape::CORNER_SMALL;
    /// `LeadingSpace`
    pub const LEADING_SPACE: f32 = SPACE_200;
    /// `TrailingSpace`
    pub const TRAILING_SPACE: f32 = SPACE_200;
    /// `LabelText`
    pub const LABEL_TEXT: TypeStyle = typescale::LABEL_LARGE;
    /// `IconSize`
    pub const ICON_SIZE: f32 = 20.;
    /// `IconLabelSpace`
    pub const ICON_LABEL_SPACE: f32 = SPACE_100;
    /// `OutlinedOutlineWidth`
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.;
}

/// A filled button's disabled strengths. Its colours are roles from a Material theme, which
/// Rustline does not have, so only the opacities are here.
/// Source: the `FilledButtonTokens` file in Google's Jetpack Compose code.
pub mod button_filled {
    /// `DisabledContainerOpacity`
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    /// `DisabledLabelTextOpacity`
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
}

/// The switch: a pill track with a round handle that slides to one end when on. The handle
/// grows from 16 px when off to 24 px when on and 28 px while pressed. Its colours are
/// Material's roles, which Rustline does not have, so only the sizes and shapes are here.
/// Source: the `SwitchTokens` file in Google's Jetpack Compose code, version 41.1.19, then the
/// sizes `Switch.kt` derives from it.
pub mod switch {
    use crate::system::{Corner, shape};

    /// `TrackShape`
    pub const TRACK_SHAPE: Corner = shape::CORNER_FULL;
    /// `HandleShape`
    pub const HANDLE_SHAPE: Corner = shape::CORNER_FULL;
    /// `StateLayerShape`. The file notes the value is outdated and kept so nothing moves.
    pub const STATE_LAYER_SHAPE: Corner = shape::CORNER_FULL;
    /// `TrackWidth`
    pub const TRACK_WIDTH: f32 = 52.;
    /// `TrackHeight`
    pub const TRACK_HEIGHT: f32 = 32.;
    /// `TrackOutlineWidth`: the line round the track when off.
    pub const TRACK_OUTLINE_WIDTH: f32 = 2.;
    /// `HandleWidth` and `HandleHeight`
    pub const HANDLE_SIZE: f32 = 24.;
    /// `SelectedHandleWidth` and `SelectedHandleHeight`: the handle when on.
    pub const SELECTED_HANDLE_SIZE: f32 = 24.;
    /// `UnselectedHandleWidth` and `UnselectedHandleHeight`: the handle when off.
    pub const UNSELECTED_HANDLE_SIZE: f32 = 16.;
    /// `PressedHandleWidth` and `PressedHandleHeight`
    pub const PRESSED_HANDLE_SIZE: f32 = 28.;
    /// `SelectedIconSize`: an icon inside the handle when on.
    pub const SELECTED_ICON_SIZE: f32 = 16.;
    /// `UnselectedIconSize`
    pub const UNSELECTED_ICON_SIZE: f32 = 16.;
    /// `StateLayerSize`
    pub const STATE_LAYER_SIZE: f32 = 40.;
    /// `DisabledSelectedHandleOpacity`
    pub const DISABLED_SELECTED_HANDLE_OPACITY: f32 = 1.;
    /// `DisabledUnselectedHandleOpacity`
    pub const DISABLED_UNSELECTED_HANDLE_OPACITY: f32 = 0.38;
    /// `DisabledSelectedIconOpacity` and `DisabledUnselectedIconOpacity`
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledTrackOpacity`
    pub const DISABLED_TRACK_OPACITY: f32 = 0.12;

    /// `ThumbPadding` in `Switch.kt`: from the track's edge to the handle when on, half of
    /// what the track is taller than the handle.
    pub const THUMB_PADDING: f32 = (TRACK_HEIGHT - SELECTED_HANDLE_SIZE) / 2.;
    /// The same for the handle when off.
    pub const UNSELECTED_THUMB_PADDING: f32 = (TRACK_HEIGHT - UNSELECTED_HANDLE_SIZE) / 2.;
    /// `ThumbPathLength` in `Switch.kt`: how far the handle's centre travels, the track's width
    /// less its height.
    pub const THUMB_PATH_LENGTH: f32 = TRACK_WIDTH - TRACK_HEIGHT;
}

/// The text button: a label with no container, the kind that sits in a snackbar or a tooltip.
/// Its sizes are in `Button.kt`, not in a token file, beside the other buttons' paddings.
/// Button's row owns the rest of it; this is here so the paddings that quote it do not drift.
pub mod button_text {
    /// `TextButtonHorizontalPadding` in `Button.kt`: either side of the label.
    pub const HORIZONTAL_PADDING: f32 = 12.;
    /// `TextButtonWithIconHorizontalEndPadding` in `Button.kt`: after the label when an icon
    /// leads it.
    pub const WITH_ICON_END_PADDING: f32 = 16.;
}

/// The tooltip: a few words that appear by a thing when the pointer rests on it. Material has
/// two, the plain tooltip, one line in a small box, and the rich tooltip, a subhead, a
/// paragraph and an action in a larger one. Their colours are Material's roles, which
/// Rustline does not have, so only the sizes, shapes, elevation and type are here. Source:
/// `PlainTooltipTokens` and `RichTooltipTokens` in Google's Jetpack Compose code, version
/// 41.1.19, then the paddings and widths `Tooltip.kt` keeps.
pub mod tooltip {
    use crate::reference::{SPACE_50, SPACE_100};
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape` in the plain file
    pub const PLAIN_CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `SupportingTextType` in the plain file
    pub const PLAIN_SUPPORTING_TEXT_FONT: TypeStyle = typescale::BODY_SMALL;
    /// `GapTrigger` in the plain file: from the thing to the tooltip.
    pub const PLAIN_GAP_TRIGGER: f32 = SPACE_50;
    /// `MinWidth` in the plain file
    pub const PLAIN_MIN_WIDTH: f32 = 40.;
    /// `MaxWidth` in the plain file: what the token says. The code caps at 200 px.
    pub const PLAIN_MAX_WIDTH: f32 = 320.;
    /// `MinHeight` in the plain file
    pub const PLAIN_MIN_HEIGHT: f32 = 24.;
    /// `MaxHeight` in the plain file
    pub const PLAIN_MAX_HEIGHT: f32 = 56.;
    /// `PaddingHorizontal` in the plain file
    pub const PLAIN_PADDING_HORIZONTAL: f32 = SPACE_100;
    /// `PaddingVertical` in the plain file
    pub const PLAIN_PADDING_VERTICAL: f32 = SPACE_50;

    /// `ContainerShape` in the rich file
    pub const RICH_CONTAINER_SHAPE: Corner = shape::CORNER_MEDIUM;
    /// `ContainerElevation` in the rich file
    pub const RICH_CONTAINER_ELEVATION: f32 = elevation::LEVEL_2;
    /// `SubheadFont` in the rich file
    pub const RICH_SUBHEAD_FONT: TypeStyle = typescale::TITLE_SMALL;
    /// `SupportingTextFont` in the rich file
    pub const RICH_SUPPORTING_TEXT_FONT: TypeStyle = typescale::BODY_MEDIUM;
    /// `ActionLabelTextFont` in the rich file
    pub const RICH_ACTION_LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_LARGE;

    /// `SpacingBetweenTooltipAndAnchor` in `Tooltip.kt`: the same 4 px, for both.
    pub const SPACING_BETWEEN_TOOLTIP_AND_ANCHOR: f32 = 4.;
    /// `plainTooltipMaxWidth` in `Tooltip.kt`: what the code draws, where the token says 320.
    pub const PLAIN_MAX_WIDTH_DRAWN: f32 = 200.;
    /// `richTooltipMaxWidth` in `Tooltip.kt`
    pub const RICH_MAX_WIDTH: f32 = 320.;
    /// `RichTooltipHorizontalPadding` in `Tooltip.kt`
    pub const RICH_HORIZONTAL_PADDING: f32 = 16.;
    /// `HeightToSubheadFirstLine` in `Tooltip.kt`: from the top to the subhead's baseline.
    pub const RICH_HEIGHT_TO_SUBHEAD_FIRST_LINE: f32 = 28.;
    /// `HeightFromSubheadToTextFirstLine` in `Tooltip.kt`: baseline to baseline.
    pub const RICH_HEIGHT_FROM_SUBHEAD_TO_TEXT_FIRST_LINE: f32 = 24.;
    /// `TextBottomPadding` in `Tooltip.kt`: under the paragraph when there is no action.
    pub const RICH_TEXT_BOTTOM_PADDING: f32 = 16.;
    /// `ActionLabelMinHeight` in `Tooltip.kt`
    pub const RICH_ACTION_LABEL_MIN_HEIGHT: f32 = 36.;
    /// `ActionLabelBottomPadding` in `Tooltip.kt`
    pub const RICH_ACTION_LABEL_BOTTOM_PADDING: f32 = 8.;
}

/// The snackbar: a short message along the foot of the screen, with an action at its end.
/// Its colours are Material's inverse roles, which Rustline does not have, so only the sizes,
/// shape, elevation and type are here. Source: the `SnackbarTokens` file in Google's Jetpack
/// Compose code, version 41.1.19, then the widths and paddings `Snackbar.kt` keeps.
pub mod snackbar {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `ContainerElevation`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_3;
    /// `ContainerHeight`: one line of text.
    pub const CONTAINER_HEIGHT: f32 = 48.;
    /// `LargeContainerHeight`: two lines, or the action on its own line.
    pub const LARGE_CONTAINER_HEIGHT: f32 = 68.;
    /// `IconSize`: the dismiss icon.
    pub const ICON_SIZE: f32 = 24.;
    /// `SupportingTextFont`: the message.
    pub const SUPPORTING_TEXT_FONT: TypeStyle = typescale::BODY_MEDIUM;
    /// `ActionLabelTextFont`
    pub const ACTION_LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_LARGE;

    /// `ContainerMaxWidth` in `Snackbar.kt`
    pub const CONTAINER_MAX_WIDTH: f32 = 600.;
    /// `HorizontalSpacing` in `Snackbar.kt`: from the start to the text.
    pub const HORIZONTAL_SPACING: f32 = 16.;
    /// `HorizontalSpacingButtonSide` in `Snackbar.kt`: from the action to the end.
    pub const HORIZONTAL_SPACING_BUTTON_SIDE: f32 = 8.;
    /// `TextEndExtraSpacing` in `Snackbar.kt`: after the text, before the action.
    pub const TEXT_END_EXTRA_SPACING: f32 = 8.;
    /// `SnackbarVerticalPadding` in `Snackbar.kt`: above and below the text.
    pub const VERTICAL_PADDING: f32 = 14.;
    /// `HeightToFirstLine` in `Snackbar.kt`: from the top to the first baseline.
    pub const HEIGHT_TO_FIRST_LINE: f32 = 30.;
    /// `LongButtonVerticalOffset` in `Snackbar.kt`: the action on its own line, below the text.
    pub const LONG_BUTTON_VERTICAL_OFFSET: f32 = 12.;
    /// `SeparateButtonExtraY` in `Snackbar.kt`
    pub const SEPARATE_BUTTON_EXTRA_Y: f32 = 2.;
    /// `ActionButtonBottomPadding` in `Snackbar.kt`
    pub const ACTION_BUTTON_BOTTOM_PADDING: f32 = 4.;
    /// The `padding(12.dp)` round the snackbar in `Snackbar.kt`: its margin from the edges.
    pub const MARGIN: f32 = 12.;
}

/// The text field: a box a person types in, with a label, in a filled form and an outlined
/// form. Their colours are Material's roles, which Rustline does not have, so only the sizes,
/// shapes and type are here. Source: `FilledTextFieldTokens` and `OutlinedTextFieldTokens` in
/// Google's Jetpack Compose code, version 41.1.19, then the sizes and paddings
/// `TextFieldDefaults.kt`, `TextField.kt` and `TextFieldImpl.kt` keep. Constants shared by the
/// two files are named once; the rest carry their form.
pub mod text_field {
    use crate::system::{Corner, TypeStyle, shape, typescale};

    /// `InputFont` in both files
    pub const INPUT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `LabelFont` in both files: the label at rest, before it floats.
    pub const LABEL_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `SupportingFont` in both files: the line under the field.
    pub const SUPPORTING_FONT: TypeStyle = typescale::BODY_SMALL;
    /// `LeadingIconSize` in both files
    pub const LEADING_ICON_SIZE: f32 = 24.;
    /// `TrailingIconSize` in both files
    pub const TRAILING_ICON_SIZE: f32 = 24.;
    /// `DisabledInputOpacity`, and the same for the label, icons and supporting text, in both.
    pub const DISABLED_OPACITY: f32 = 0.38;

    /// `ContainerShape` in the filled file is `CornerExtraSmallTop`: this radius on the top
    /// two corners, the bottom two square.
    pub const FILLED_CONTAINER_TOP_CORNER: Corner = shape::CORNER_EXTRA_SMALL;
    /// `ActiveIndicatorHeight` in the filled file: the line along the foot.
    pub const FILLED_ACTIVE_INDICATOR_HEIGHT: f32 = 1.;
    /// `FocusActiveIndicatorHeight` in the filled file
    pub const FILLED_FOCUS_ACTIVE_INDICATOR_HEIGHT: f32 = 2.;
    /// `HoverActiveIndicatorHeight` in the filled file
    pub const FILLED_HOVER_ACTIVE_INDICATOR_HEIGHT: f32 = 1.;
    /// `DisabledActiveIndicatorHeight` in the filled file
    pub const FILLED_DISABLED_ACTIVE_INDICATOR_HEIGHT: f32 = 1.;
    /// `DisabledActiveIndicatorOpacity` in the filled file
    pub const FILLED_DISABLED_ACTIVE_INDICATOR_OPACITY: f32 = 0.38;
    /// `DisabledContainerOpacity` in the filled file
    pub const FILLED_DISABLED_CONTAINER_OPACITY: f32 = 0.04;

    /// `ContainerShape` in the outlined file
    pub const OUTLINED_CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `OutlineWidth` in the outlined file
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.;
    /// `FocusOutlineWidth` in the outlined file: what the token says. The code draws 2 px.
    pub const OUTLINED_FOCUS_OUTLINE_WIDTH: f32 = 3.;
    /// `HoverOutlineWidth` in the outlined file
    pub const OUTLINED_HOVER_OUTLINE_WIDTH: f32 = 1.;
    /// `DisabledOutlineWidth` in the outlined file
    pub const OUTLINED_DISABLED_OUTLINE_WIDTH: f32 = 1.;
    /// `DisabledOutlineOpacity` in the outlined file
    pub const OUTLINED_DISABLED_OUTLINE_OPACITY: f32 = 0.12;

    /// `MinHeight` in `TextFieldDefaults.kt`, both forms.
    pub const MIN_HEIGHT: f32 = 56.;
    /// `MinWidth` in `TextFieldDefaults.kt`, both forms.
    pub const MIN_WIDTH: f32 = 280.;
    /// `FocusedIndicatorThickness` and `FocusedBorderThickness` in `TextFieldDefaults.kt`:
    /// what the code draws when focused, for both forms.
    pub const FOCUSED_THICKNESS_DRAWN: f32 = 2.;
    /// `TextFieldPadding` in `TextFieldImpl.kt`: round the content.
    pub const PADDING: f32 = 16.;
    /// `TextFieldWithLabelVerticalPadding` in `TextField.kt`: above and below when there is a
    /// label to float.
    pub const WITH_LABEL_VERTICAL_PADDING: f32 = 8.;
    /// `SupportingTopPadding` in `TextFieldImpl.kt`: from the field to the line under it.
    pub const SUPPORTING_TOP_PADDING: f32 = 4.;
    /// `AboveLabelHorizontalPadding` and `AboveLabelBottomPadding` in `TextFieldImpl.kt`: round
    /// a label placed above the field.
    pub const ABOVE_LABEL_PADDING: f32 = 4.;
    /// `PrefixSuffixTextPadding` in `TextFieldImpl.kt`
    pub const PREFIX_SUFFIX_TEXT_PADDING: f32 = 2.;
    /// `MinTextLineHeight` in `TextFieldImpl.kt`: the input's line, at least.
    pub const MIN_TEXT_LINE_HEIGHT: f32 = 24.;
    /// `MinFocusedLabelLineHeight` in `TextFieldImpl.kt`: the floated label's line, at least.
    pub const MIN_FOCUSED_LABEL_LINE_HEIGHT: f32 = 16.;
    /// `MinSupportingTextLineHeight` in `TextFieldImpl.kt`
    pub const MIN_SUPPORTING_TEXT_LINE_HEIGHT: f32 = 16.;
    /// `textFieldHorizontalIconPadding` in `TextFieldImpl.kt`: half of what the 48 px target
    /// is wider than a 24 px icon.
    pub const HORIZONTAL_ICON_PADDING: f32 = (48. - LEADING_ICON_SIZE) / 2.;
}

/// Tabs: a row of labels with a line under the one chosen. Material has a primary form, whose
/// indicator is 3 px, rounded and as wide as the label, and a secondary form, whose indicator
/// is 2 px and as wide as the tab. Their colours are Material's roles, which Rustline does not
/// have, so only the sizes, shapes and type are here. Source: `PrimaryNavigationTabTokens` and
/// `SecondaryNavigationTabTokens` in Google's Jetpack Compose code, version 41.1.19, then the
/// sizes `Tab.kt` and `TabRow.kt` keep.
pub mod tabs {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape` in both files
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_NONE;
    /// `ContainerElevation` in both files
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `ContainerHeight` in both files: a tab with a label, or an icon.
    pub const CONTAINER_HEIGHT: f32 = 48.;
    /// `LargeContainerHeight` in the primary file: a tab with an icon over its label.
    pub const LARGE_CONTAINER_HEIGHT: f32 = 64.;
    /// `IconSize` in both files
    pub const ICON_SIZE: f32 = 24.;
    /// `LabelTextFont` in both files
    pub const LABEL_TEXT_FONT: TypeStyle = typescale::TITLE_SMALL;
    /// `ActiveIndicatorHeight` in the primary file
    pub const PRIMARY_ACTIVE_INDICATOR_HEIGHT: f32 = 3.;
    /// `ActiveIndicatorShape` in the primary file: rounded 3 px, which the code applies to the
    /// top corners. The file notes the value is outdated and kept so nothing moves.
    pub const PRIMARY_ACTIVE_INDICATOR_CORNER: f32 = 3.;
    /// `ActiveIndicatorHeight` in the secondary file
    pub const SECONDARY_ACTIVE_INDICATOR_HEIGHT: f32 = 2.;

    /// `LargeTabHeight` in `Tab.kt`: a tab with an icon over its label, as the code draws it.
    pub const LARGE_TAB_HEIGHT: f32 = 72.;
    /// `HorizontalTextPadding` in `Tab.kt`: either side of the label.
    pub const HORIZONTAL_TEXT_PADDING: f32 = 16.;
    /// `TextDistanceFromLeadingIcon` in `Tab.kt`: from an icon beside the label to the label.
    pub const TEXT_DISTANCE_FROM_LEADING_ICON: f32 = 8.;
    /// `SingleLineTextBaselineWithIcon` in `Tab.kt`: from the indicator's top to the baseline
    /// of one line of text under an icon.
    pub const SINGLE_LINE_TEXT_BASELINE_WITH_ICON: f32 = 14.;
    /// `DoubleLineTextBaselineWithIcon` in `Tab.kt`: the same for two lines.
    pub const DOUBLE_LINE_TEXT_BASELINE_WITH_ICON: f32 = 6.;
    /// `ScrollableTabRowEdgeStartPadding` in `TabRow.kt`: before the first tab of a row that
    /// scrolls.
    pub const SCROLLABLE_TAB_ROW_EDGE_START_PADDING: f32 = 52.;
}

/// The slider: a thick track in two parts with a thin handle between them, and a stop dot at
/// the inactive end. Its colours are Material's roles, which Rustline does not have, so only
/// the sizes, shapes and type are here. Source: the `SliderTokens` file in Google's Jetpack
/// Compose code, version 41.1.19, then the two sizes `Slider.kt` keeps.
pub mod slider {
    use crate::reference::{SPACE_50, SPACE_75, SPACE_150};
    use crate::system::{Corner, TypeStyle, shape, typescale};

    /// `HandleShape`
    pub const HANDLE_SHAPE: Corner = shape::CORNER_FULL;
    /// `ActiveHandleShape`: the handle while it is held.
    pub const ACTIVE_HANDLE_SHAPE: Corner = shape::CORNER_FULL;
    /// `ActiveTrackShape`
    pub const ACTIVE_TRACK_SHAPE: Corner = shape::CORNER_FULL;
    /// `InactiveTrackShape`
    pub const INACTIVE_TRACK_SHAPE: Corner = shape::CORNER_FULL;
    /// `ActiveTrackOuterCornerCornerSize`: the active track's far end.
    pub const ACTIVE_TRACK_OUTER_CORNER: Corner = shape::CORNER_FULL;
    /// `StopIndicatorShape`
    pub const STOP_INDICATOR_SHAPE: Corner = shape::CORNER_FULL;
    /// `ValueIndicatorLabelLabelTextFont`: the value shown above the handle while held.
    pub const VALUE_INDICATOR_LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_LARGE;
    /// `HandleWidth`
    pub const HANDLE_WIDTH: f32 = 4.;
    /// `HandleHeight`
    pub const HANDLE_HEIGHT: f32 = 44.;
    /// `ActiveHandleWidth`: while held.
    pub const ACTIVE_HANDLE_WIDTH: f32 = 4.;
    /// `ActiveHandleHeight`
    pub const ACTIVE_HANDLE_HEIGHT: f32 = 44.;
    /// `ActiveHandleLeadingSpace`: from the active track to the handle.
    pub const ACTIVE_HANDLE_LEADING_SPACE: f32 = SPACE_75;
    /// `ActiveHandleTrailingSpace`: from the handle to the inactive track.
    pub const ACTIVE_HANDLE_TRAILING_SPACE: f32 = SPACE_75;
    /// `ActiveHandlePadding`
    pub const ACTIVE_HANDLE_PADDING: f32 = SPACE_75;
    /// `HoverHandleWidth`
    pub const HOVER_HANDLE_WIDTH: f32 = 4.;
    /// `FocusHandleWidth`
    pub const FOCUS_HANDLE_WIDTH: f32 = 2.;
    /// `PressedHandleWidth`
    pub const PRESSED_HANDLE_WIDTH: f32 = 2.;
    /// `DisabledHandleWidth`
    pub const DISABLED_HANDLE_WIDTH: f32 = 4.;
    /// `ActiveTrackHeight`
    pub const ACTIVE_TRACK_HEIGHT: f32 = 16.;
    /// `InactiveTrackHeight`
    pub const INACTIVE_TRACK_HEIGHT: f32 = 16.;
    /// `StopIndicatorSize`: the dot at the inactive end, and each tick on a stepped slider.
    pub const STOP_INDICATOR_SIZE: f32 = 4.;
    /// `StopIndicatorTrailingSpace`: from the dot to the track's end.
    pub const STOP_INDICATOR_TRAILING_SPACE: f32 = SPACE_50;
    /// `ValueIndicatorActiveBottomSpace`: from the value label to the handle.
    pub const VALUE_INDICATOR_ACTIVE_BOTTOM_SPACE: f32 = SPACE_150;
    /// `ActiveStopIndicatorContainerOpacity`
    pub const ACTIVE_STOP_INDICATOR_CONTAINER_OPACITY: f32 = 1.;
    /// `InactiveStopIndicatorContainerOpacity`
    pub const INACTIVE_STOP_INDICATOR_CONTAINER_OPACITY: f32 = 1.;
    /// `DisabledActiveTrackOpacity`
    pub const DISABLED_ACTIVE_TRACK_OPACITY: f32 = 0.38;
    /// `DisabledInactiveTrackOpacity`
    pub const DISABLED_INACTIVE_TRACK_OPACITY: f32 = 0.12;
    /// `DisabledHandleOpacity`
    pub const DISABLED_HANDLE_OPACITY: f32 = 0.38;

    /// `TrackInsideCornerSize` in `Slider.kt`: the track's corners beside the handle.
    pub const TRACK_INSIDE_CORNER_SIZE: f32 = 2.;
    /// `insetFocusRingPadding` in `Slider.kt`: the focus ring's inset round the handle.
    pub const FOCUS_RING_INSET_PADDING: f32 = 4.;
}

/// The divider: a thin line between things, across or down. Its colour is Material's outline
/// variant role, which Rustline does not have, so only the thickness is here. Source: the
/// `DividerTokens` file in Google's Jetpack Compose code, version 41.1.19, and the hairline
/// `Divider.kt` offers beside it.
pub mod divider {
    /// `Thickness`
    pub const THICKNESS: f32 = 1.;

    /// `HorizontalDivider` and `VerticalDivider` in `Divider.kt` take a thickness of
    /// `Dp.Hairline`, one device pixel, as the one value below the token. What that is in
    /// logical pixels depends on the screen: 1 px at 1x, 0.5 px at 2x, a third at 3x.
    pub fn hairline(scale: f32) -> f32 {
        1. / scale
    }
}

/// The segmented button: two to five segments in one outlined pill, one or more selected and
/// marked with a check. Its colours are Material's roles, which Rustline does not have, so
/// only the sizes, shape and type are here. Source: the `OutlinedSegmentedButtonTokens` file
/// in Google's Jetpack Compose code, version 41.1.19, then the paddings `SegmentedButton.kt`
/// keeps.
pub mod segmented_button {
    use crate::system::{Corner, TypeStyle, shape, typescale};

    /// `Shape`: the pill round the whole row.
    pub const SHAPE: Corner = shape::CORNER_FULL;
    /// `ContainerHeight`
    pub const CONTAINER_HEIGHT: f32 = 40.;
    /// `OutlineWidth`: the line round the row and between segments.
    pub const OUTLINE_WIDTH: f32 = 1.;
    /// `IconSize`: the check, or a segment's own icon.
    pub const ICON_SIZE: f32 = 18.;
    /// `LabelTextFont`
    pub const LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_LARGE;
    /// `DisabledIconOpacity`
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledOutlineOpacity`
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;

    /// `SegmentedButtonDefaults.ContentPadding` in `SegmentedButton.kt`, start and end.
    pub const CONTENT_HORIZONTAL_PADDING: f32 = 12.;
    /// The same padding's top and bottom, which it takes from the button's 8 px.
    pub const CONTENT_VERTICAL_PADDING: f32 = 8.;
    /// `IconSpacing` in `SegmentedButton.kt`: from the check or icon to the label.
    pub const ICON_SPACING: f32 = 8.;
}

/// The search bar: a round field with a search icon, a hint, and room for an avatar or
/// actions at the end. Its colours are Material's roles, which Rustline does not have, so
/// only the sizes, shape, elevation and type are here. Source: the `SearchBarTokens` file in
/// Google's Jetpack Compose code, version 41.1.19, then the widths and paddings `SearchBar.kt`
/// keeps. The expanded view has its own file, `SearchViewTokens`, left for later.
pub mod search_bar {
    use crate::reference::{SPACE_0, SPACE_50, SPACE_200, SPACE_300};
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_FULL;
    /// `ContainerHeight`
    pub const CONTAINER_HEIGHT: f32 = 56.;
    /// `ContainerElevation`: what the token says. The code draws level 0 unless told otherwise.
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_3;
    /// `IconSize`
    pub const ICON_SIZE: f32 = 24.;
    /// `LeadingSpace`: from the bar's start to the icon.
    pub const LEADING_SPACE: f32 = SPACE_200;
    /// `TrailingSpace`: from the last thing to the bar's end.
    pub const TRAILING_SPACE: f32 = SPACE_200;
    /// `LeadingLeadingIconIconLabelSpace`: from the leading icon to the text.
    pub const LEADING_ICON_LABEL_SPACE: f32 = SPACE_200;
    /// `LabelTrailingTrailingIconIconSpace`: from the text to the trailing icon.
    pub const LABEL_TRAILING_ICON_SPACE: f32 = SPACE_200;
    /// `InputTextFont`
    pub const INPUT_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `SupportingTextFont`: the hint before anything is typed.
    pub const SUPPORTING_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `AvatarShape`
    pub const AVATAR_SHAPE: Corner = shape::CORNER_FULL;
    /// `AvatarSize`
    pub const AVATAR_SIZE: f32 = 30.;
    /// `ContainedAvatarTargetSize`: the target round the avatar in the contained form.
    pub const CONTAINED_AVATAR_TARGET_SIZE: f32 = 48.;
    /// `ContainedLeadingMargin`: the contained form's margin from the screen's edge.
    pub const CONTAINED_LEADING_MARGIN: f32 = SPACE_300;
    /// `ContainedTrailingMargin`
    pub const CONTAINED_TRAILING_MARGIN: f32 = SPACE_300;
    /// `ContainedLeadingSpace`: the contained form's space before a leading action.
    pub const CONTAINED_LEADING_SPACE: f32 = SPACE_50;
    /// `ContainedTrailingSpace`
    pub const CONTAINED_TRAILING_SPACE: f32 = SPACE_50;
    /// `ContainedNoActionsLeadingSpace`: when there is no action, the space before the text.
    pub const CONTAINED_NO_ACTIONS_LEADING_SPACE: f32 = SPACE_200;
    /// `ContainedNoActionsTrailingSpace`
    pub const CONTAINED_NO_ACTIONS_TRAILING_SPACE: f32 = SPACE_200;
    /// `ContainedIconLabelGap`
    pub const CONTAINED_ICON_LABEL_GAP: f32 = SPACE_50;
    /// `ContainedTrailingActionsGap`: between trailing actions.
    pub const CONTAINED_TRAILING_ACTIONS_GAP: f32 = SPACE_0;
    /// `ContainedTrailingActionsLeadingSpace`: before the first trailing action.
    pub const CONTAINED_TRAILING_ACTIONS_LEADING_SPACE: f32 = SPACE_50;
    /// `ContainedActionsTrailingTrailingSpace`: after the last trailing action.
    pub const CONTAINED_ACTIONS_TRAILING_TRAILING_SPACE: f32 = SPACE_50;

    /// `SearchBarMinWidth` in `SearchBar.kt`
    pub const MIN_WIDTH: f32 = 360.;
    /// `SearchBarMaxWidth` in `SearchBar.kt`
    pub const MAX_WIDTH: f32 = 720.;
    /// `SearchBarVerticalPadding` in `SearchBar.kt`: above and below the bar when it expands.
    pub const VERTICAL_PADDING: f32 = 8.;
    /// `SearchBarAsTopBarPadding` in `SearchBar.kt`: round the bar when it is the top app bar.
    pub const AS_TOP_BAR_PADDING: f32 = 8.;
    /// `SearchBarIconOffsetX` in `SearchBar.kt`: the icon's nudge, which puts it 16 px in from
    /// the middle of its 48 px target.
    pub const ICON_OFFSET_X: f32 = 4.;
    /// `SearchBarDefaults.ShadowElevation` in `SearchBar.kt`: what the code draws by default.
    pub const DEFAULT_SHADOW_ELEVATION: f32 = elevation::LEVEL_0;
    /// `DockedExpandedTableMinHeight` in `SearchBar.kt`: the docked results, at least.
    pub const DOCKED_EXPANDED_MIN_HEIGHT: f32 = 240.;
}

/// The radio button: a ring, with a dot inside when it is the one chosen. Its colours are
/// Material's roles, which Rustline does not have, so only the sizes are here. Source: the
/// `RadioButtonTokens` file in Google's Jetpack Compose code, version 41.1.19, then the three
/// sizes `RadioButton.kt` keeps for itself.
pub mod radio_button {
    /// `IconSize`: the ring, edge to edge.
    pub const ICON_SIZE: f32 = 20.;
    /// `StateLayerSize`: the round layer that shows hover, focus and press round the ring.
    pub const STATE_LAYER_SIZE: f32 = 40.;
    /// `DisabledSelectedIconOpacity`
    pub const DISABLED_SELECTED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledUnselectedIconOpacity`
    pub const DISABLED_UNSELECTED_ICON_OPACITY: f32 = 0.38;

    /// `RadioStrokeWidth` in `RadioButton.kt`: the ring's line.
    pub const STROKE_WIDTH: f32 = 2.;
    /// `RadioButtonDotSize` in `RadioButton.kt`: the dot when chosen, before it is drawn.
    pub const DOT_SIZE: f32 = 12.;
    /// The dot as `RadioButton.kt` draws it: half a line's width comes off its radius.
    pub const DRAWN_DOT_SIZE: f32 = DOT_SIZE - STROKE_WIDTH;
    /// `RadioButtonPadding` in `RadioButton.kt`: round the state layer.
    pub const PADDING: f32 = 2.;
}

/// The circular progress indicator: a ring whose active arc grows round a track, with a gap
/// between them. Its colours are Material's roles, which Rustline does not have, so only the
/// sizes are here. Source: the `CircularProgressIndicatorTokens` file in Google's Jetpack
/// Compose code, version 41.1.19. `ProgressIndicator.kt` draws it at `Size` when nothing else
/// sets one.
pub mod circular_progress_indicator {
    use crate::reference::SPACE_50;

    /// `Size`
    pub const SIZE: f32 = 40.;
    /// `LargeSize`
    pub const LARGE_SIZE: f32 = 48.;
    /// `ActiveThickness`
    pub const ACTIVE_THICKNESS: f32 = 4.;
    /// `TrackThickness`
    pub const TRACK_THICKNESS: f32 = 4.;
    /// `TrackActiveSpace`: the gap between the active arc and the track, along the ring.
    pub const TRACK_ACTIVE_SPACE: f32 = SPACE_50;
    /// `ActiveWaveAmplitude`: how far the wavy form rises and falls.
    pub const ACTIVE_WAVE_AMPLITUDE: f32 = 1.6;
    /// `ActiveWaveWavelength`
    pub const ACTIVE_WAVE_WAVELENGTH: f32 = 15.;

    /// The degrees between the end of one arc and the start of the next, before their round ends
    /// are drawn, as `CircularProgressIndicator` works it out: the gap plus one thickness, since
    /// each round end takes half of one, along the outside of the ring.
    pub fn gap_degrees(diameter: f32) -> f32 {
        (TRACK_ACTIVE_SPACE + ACTIVE_THICKNESS) / (std::f32::consts::PI * diameter) * 360.
    }
}

/// The loading indicator: Material's newer shape that morphs while something loads, on its own
/// or in a round container. Source: the `LoadingIndicatorTokens` file in Google's Jetpack
/// Compose code, version 41.1.19. `LoadingIndicator.kt` draws the shape at `ActiveSize`.
pub mod loading_indicator {
    use crate::system::{Corner, shape};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_FULL;
    /// `ContainerWidth`
    pub const CONTAINER_WIDTH: f32 = 48.;
    /// `ContainerHeight`
    pub const CONTAINER_HEIGHT: f32 = 48.;
    /// `ActiveSize`: the shape, inside the container or on its own.
    pub const ACTIVE_SIZE: f32 = 38.;
}

/// The linear progress indicator: a track with an active part that grows, a gap between them,
/// and a stop dot at the end. Its colours are Material's roles, which Rustline does not have,
/// so only the sizes are here. Source: the `LinearProgressIndicatorTokens` file in Google's
/// Jetpack Compose code, version 41.1.19, then the width `ProgressIndicator.kt` keeps.
pub mod linear_progress_indicator {
    use crate::reference::SPACE_50;

    /// `Height`
    pub const HEIGHT: f32 = 4.;
    /// `LargeHeight`: the thick form.
    pub const LARGE_HEIGHT: f32 = 10.;
    /// `ActiveThickness`
    pub const ACTIVE_THICKNESS: f32 = 4.;
    /// `TrackThickness`
    pub const TRACK_THICKNESS: f32 = 4.;
    /// `TrackActiveSpace`: the gap between the active part and the track.
    pub const TRACK_ACTIVE_SPACE: f32 = SPACE_50;
    /// `StopSize`: the dot at the end of the track.
    pub const STOP_SIZE: f32 = 4.;
    /// `StopTrailingSpace`
    pub const STOP_TRAILING_SPACE: f32 = 0.;
    /// `ActiveWaveAmplitude`: how far the wavy form rises and falls.
    pub const ACTIVE_WAVE_AMPLITUDE: f32 = 3.;
    /// `ActiveWaveWavelength`
    pub const ACTIVE_WAVE_WAVELENGTH: f32 = 40.;
    /// `IndeterminateActiveWaveWavelength`
    pub const INDETERMINATE_ACTIVE_WAVE_WAVELENGTH: f32 = 20.;

    /// `LinearIndicatorWidth` in `ProgressIndicator.kt`: the width when nothing else sets one.
    pub const WIDTH: f32 = 240.;

    /// `StopIndicatorTrailingSpace` in `ProgressIndicator.kt`: the most the dot is set in.
    pub const STOP_MAX_INSET: f32 = 6.;

    /// The active part's width and the track's for a progress from 0 to 1, across `WIDTH`. The
    /// track runs from the gap to the very end, under the stop dot. At 0 there is no gap and the
    /// track is the whole width; at 1 the track has none.
    pub fn active_and_track(progress: f32) -> (f32, f32) {
        let active = progress.clamp(0., 1.) * WIDTH;
        let track = WIDTH - active - TRACK_ACTIVE_SPACE.min(active);
        (active, track.max(0.))
    }

    /// How far the stop dot sits in from the track's end, as `drawStopIndicator` places it: as far
    /// as it is from the top and bottom, up to `STOP_MAX_INSET`.
    pub fn stop_inset(height: f32) -> f32 {
        ((height - STOP_SIZE) / 2.).clamp(0., STOP_MAX_INSET)
    }
}

/// The navigation bar: the strip along the foot of a phone's screen with three to five
/// destinations, each an icon over a label. Its colours are Material's roles, which Rustline
/// does not have, so only the sizes, shapes, elevation and type are here. Source: Google's
/// `NavigationBarTokens` and `NavigationBarVerticalItemTokens`, version 41.1.19, then the
/// paddings `NavigationBar.kt` keeps. The rail and drawer have their own files and rows.
pub mod navigation_bar {
    use crate::reference::{SPACE_50, SPACE_75};
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape` in `NavigationBarTokens`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_NONE;
    /// `ContainerElevation` in `NavigationBarTokens`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_2;
    /// `ContainerHeight` in `NavigationBarTokens`: the short bar.
    pub const CONTAINER_HEIGHT: f32 = 64.;
    /// `TallContainerHeight` in `NavigationBarTokens`: the bar Compose draws.
    pub const TALL_CONTAINER_HEIGHT: f32 = 80.;
    /// `ItemIconSize` in `NavigationBarTokens`
    pub const ITEM_ICON_SIZE: f32 = 24.;
    /// `ItemBetweenSpace` in `NavigationBarTokens`: the items share the width with nothing between.
    pub const ITEM_BETWEEN_SPACE: f32 = 0.;
    /// `ItemActiveIndicatorShape` in `NavigationBarTokens`
    pub const ITEM_ACTIVE_INDICATOR_SHAPE: Corner = shape::CORNER_FULL;
    /// `ItemActiveIndicatorIconLabelSpace` in `NavigationBarTokens`, and the same in the item file.
    pub const ITEM_ACTIVE_INDICATOR_ICON_LABEL_SPACE: f32 = SPACE_50;
    /// `ActiveIndicatorWidth` in `NavigationBarVerticalItemTokens`
    pub const ACTIVE_INDICATOR_WIDTH: f32 = 56.;
    /// `ActiveIndicatorHeight` in `NavigationBarVerticalItemTokens`
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 32.;
    /// `LabelTextFont` in `NavigationBarVerticalItemTokens`
    pub const LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_MEDIUM;
    /// `ContainerBetweenSpace` in `NavigationBarVerticalItemTokens`
    pub const CONTAINER_BETWEEN_SPACE: f32 = SPACE_75;

    /// `NavigationBarItemHorizontalPadding` in `NavigationBar.kt`
    pub const ITEM_HORIZONTAL_PADDING: f32 = 8.;
    /// `IndicatorVerticalOffset` in `NavigationBar.kt`: the indicator's top below the bar's.
    pub const INDICATOR_VERTICAL_OFFSET: f32 = 12.;
    /// `NavigationBarItemToIconMinimumPadding` in `NavigationBar.kt`
    pub const ITEM_TO_ICON_MINIMUM_PADDING: f32 = 44.;
    /// `IndicatorHorizontalPadding` in `NavigationBar.kt`: half of what the indicator is wider
    /// than the icon.
    pub const INDICATOR_HORIZONTAL_PADDING: f32 = (ACTIVE_INDICATOR_WIDTH - ITEM_ICON_SIZE) / 2.;
    /// `IndicatorVerticalPadding` in `NavigationBar.kt`: half of what it is taller.
    pub const INDICATOR_VERTICAL_PADDING: f32 = (ACTIVE_INDICATOR_HEIGHT - ITEM_ICON_SIZE) / 2.;
}

/// The dialog: a modal card with a headline, supporting text and actions, and sometimes an icon
/// above the headline. Its colours are Material's roles, which Rustline does not have, so only
/// the shape, elevation, type and icon size are here, then the sizes the file leaves to
/// `AlertDialog.kt`. Source: the `DialogTokens` file in Google's Jetpack Compose code, version
/// 41.1.19, and `AlertDialog.kt`.
pub mod dialog {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_LARGE;
    /// `ContainerElevation`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_3;
    /// `HeadlineFont`
    pub const HEADLINE_FONT: TypeStyle = typescale::HEADLINE_SMALL;
    /// `SupportingTextFont`
    pub const SUPPORTING_TEXT_FONT: TypeStyle = typescale::BODY_MEDIUM;
    /// `ActionLabelTextFont`
    pub const ACTION_LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_LARGE;
    /// `IconSize`
    pub const ICON_SIZE: f32 = 24.;

    /// `DialogMinWidth` in `AlertDialog.kt`
    pub const MIN_WIDTH: f32 = 280.;
    /// `DialogMaxWidth` in `AlertDialog.kt`
    pub const MAX_WIDTH: f32 = 560.;
    /// `dialogPaddingValue` in `AlertDialog.kt`, all round, with touch. With a precise pointer
    /// it is 20 px.
    pub const PADDING: f32 = 24.;
    /// `textPaddingValue` in `AlertDialog.kt`: under the supporting text, before the actions,
    /// with touch. With a precise pointer it is 16 px.
    pub const TEXT_BOTTOM_PADDING: f32 = 24.;
    /// `IconPadding` in `AlertDialog.kt`: under the icon.
    pub const ICON_BOTTOM_PADDING: f32 = 16.;
    /// `TitlePadding` in `AlertDialog.kt`: under the headline.
    pub const TITLE_BOTTOM_PADDING: f32 = 16.;
    /// `ButtonsMainAxisSpacing` in `AlertDialog.kt`: between the actions.
    pub const BUTTONS_MAIN_AXIS_SPACING: f32 = 8.;
    /// `ButtonsCrossAxisSpacing` in `AlertDialog.kt`: between rows of actions when they wrap.
    pub const BUTTONS_CROSS_AXIS_SPACING: f32 = 8.;
}

/// The list and its items: one, two or three lines of text with something leading and something
/// trailing. Its colours are Material's roles, which Rustline does not have, so only the sizes,
/// shapes, elevations, type and opacities are here. Source: the `ListTokens` file in Google's
/// Jetpack Compose code, version 41.1.19. `ListItem.kt` adds no sizes of its own; its paddings
/// read these tokens.
pub mod list {
    use crate::reference::{SPACE_25, SPACE_125, SPACE_150, SPACE_200};
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`: the list as a whole.
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_LARGE;
    /// `ItemContainerShape`
    pub const ITEM_CONTAINER_SHAPE: Corner = shape::CORNER_NONE;
    /// `ItemSelectedContainerShape`
    pub const ITEM_SELECTED_CONTAINER_SHAPE: Corner = shape::CORNER_LARGE;
    /// `ItemContainerExpressiveShape`: the expressive list rounds every item.
    pub const ITEM_CONTAINER_EXPRESSIVE_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `ItemHoveredContainerExpressiveShape`
    pub const ITEM_HOVERED_CONTAINER_EXPRESSIVE_SHAPE: Corner = shape::CORNER_MEDIUM;
    /// `ItemFocusedContainerExpressiveShape`, and the same for pressed, dragged and selected.
    pub const ITEM_FOCUSED_CONTAINER_EXPRESSIVE_SHAPE: Corner = shape::CORNER_LARGE;
    /// `ItemContainerElevation`
    pub const ITEM_CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `ItemDraggedContainerElevation`
    pub const ITEM_DRAGGED_CONTAINER_ELEVATION: f32 = elevation::LEVEL_4;
    /// `ItemOneLineContainerHeight`
    pub const ITEM_ONE_LINE_CONTAINER_HEIGHT: f32 = 56.;
    /// `ItemTwoLineContainerHeight`
    pub const ITEM_TWO_LINE_CONTAINER_HEIGHT: f32 = 72.;
    /// `ItemThreeLineContainerHeight`
    pub const ITEM_THREE_LINE_CONTAINER_HEIGHT: f32 = 88.;
    /// `ItemLeadingSpace`
    pub const ITEM_LEADING_SPACE: f32 = SPACE_200;
    /// `ItemTrailingSpace`
    pub const ITEM_TRAILING_SPACE: f32 = SPACE_200;
    /// `ItemBetweenSpace`: between the leading thing, the text and the trailing thing.
    pub const ITEM_BETWEEN_SPACE: f32 = SPACE_150;
    /// `ItemTopSpace`
    pub const ITEM_TOP_SPACE: f32 = SPACE_125;
    /// `ItemBottomSpace`
    pub const ITEM_BOTTOM_SPACE: f32 = SPACE_125;
    /// `ItemLabelTextFont`
    pub const ITEM_LABEL_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `ItemSupportingTextFont`
    pub const ITEM_SUPPORTING_TEXT_FONT: TypeStyle = typescale::BODY_MEDIUM;
    /// `ItemOverlineFont`
    pub const ITEM_OVERLINE_FONT: TypeStyle = typescale::LABEL_SMALL;
    /// `ItemTrailingSupportingTextFont`
    pub const ITEM_TRAILING_SUPPORTING_TEXT_FONT: TypeStyle = typescale::LABEL_SMALL;
    /// `ItemLeadingIconSize`
    pub const ITEM_LEADING_ICON_SIZE: f32 = 24.;
    /// `ItemLeadingIconExpressiveSize`
    pub const ITEM_LEADING_ICON_EXPRESSIVE_SIZE: f32 = 20.;
    /// `ItemTrailingIconSize`
    pub const ITEM_TRAILING_ICON_SIZE: f32 = 24.;
    /// `ItemTrailingIconExpressiveSize`
    pub const ITEM_TRAILING_ICON_EXPRESSIVE_SIZE: f32 = 20.;
    /// `ItemLeadingAvatarSize`
    pub const ITEM_LEADING_AVATAR_SIZE: f32 = 40.;
    /// `ItemLeadingAvatarShape`
    pub const ITEM_LEADING_AVATAR_SHAPE: Corner = shape::CORNER_FULL;
    /// `ItemLeadingAvatarLabelFont`
    pub const ITEM_LEADING_AVATAR_LABEL_FONT: TypeStyle = typescale::TITLE_MEDIUM;
    /// `ItemLeadingImageWidth`
    pub const ITEM_LEADING_IMAGE_WIDTH: f32 = 56.;
    /// `ItemLeadingImageHeight`
    pub const ITEM_LEADING_IMAGE_HEIGHT: f32 = 56.;
    /// `ItemLeadingImageShape`
    pub const ITEM_LEADING_IMAGE_SHAPE: Corner = shape::CORNER_NONE;
    /// `ItemLeadingImageExpressiveShape`
    pub const ITEM_LEADING_IMAGE_EXPRESSIVE_SHAPE: Corner = shape::CORNER_SMALL;
    /// `ItemSmallLeadingVideoWidth`
    pub const ITEM_SMALL_LEADING_VIDEO_WIDTH: f32 = 100.;
    /// `ItemSmallLeadingVideoHeight`
    pub const ITEM_SMALL_LEADING_VIDEO_HEIGHT: f32 = 56.;
    /// `ItemLargeLeadingVideoWidth`
    pub const ITEM_LARGE_LEADING_VIDEO_WIDTH: f32 = 114.;
    /// `ItemLargeLeadingVideoHeight`
    pub const ITEM_LARGE_LEADING_VIDEO_HEIGHT: f32 = 64.;
    /// `ItemLeadingVideoShape`
    pub const ITEM_LEADING_VIDEO_SHAPE: Corner = shape::CORNER_SMALL;
    /// `DividerLeadingSpace`: a divider between items starts this far in.
    pub const DIVIDER_LEADING_SPACE: f32 = SPACE_200;
    /// `DividerTrailingSpace`
    pub const DIVIDER_TRAILING_SPACE: f32 = SPACE_200;
    /// `DividerTopSpace`
    pub const DIVIDER_TOP_SPACE: f32 = 0.;
    /// `DividerBottomSpace`
    pub const DIVIDER_BOTTOM_SPACE: f32 = 0.;
    /// `SegmentedGap`: between the items of a segmented list.
    pub const SEGMENTED_GAP: f32 = SPACE_25;
    /// `ItemDisabledLabelTextOpacity`, and the same for the overline, supporting text and icons.
    pub const ITEM_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `ItemDisabledStateLayerOpacity`
    pub const ITEM_DISABLED_STATE_LAYER_OPACITY: f32 = 0.1;
}

/// An icon: one Material Symbol on its own. Google's Jetpack Compose token set has no file for
/// it; its `Icon` takes its default size from the small icon button's `IconSize`. Material Web
/// does have one, `_md-comp-icon.scss`, with two tokens, and they are here. Source: that file,
/// and `Icon.kt` in Compose.
pub mod icon {
    /// `size` in Material Web's icon tokens, and `IconButtonSmallTokens.IconSize`, which
    /// Compose's `Icon` uses when nothing else sizes it.
    pub const SIZE: f32 = 24.;
    /// `font` in Material Web's icon tokens: the symbols are a font on the web. Rustline draws
    /// the same symbols from their SVG files.
    pub const FONT: &str = "Material Symbols Outlined";
}

/// The top app bar, small: the strip along the top of a screen with its title and icons. Its
/// colours are Material's roles, which Rustline does not have, so only the sizes, shape,
/// elevations and type are here. Source: Google's `AppBarTokens` file, shared by every size of
/// bar, and `AppBarSmallTokens`, both version 41.1.19, then the code padding in `AppBar.kt`.
pub mod app_bar_small {
    use crate::reference::{SPACE_50, SPACE_100};
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape` in `AppBarTokens`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_NONE;
    /// `ContainerElevation` in `AppBarTokens`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `OnScrollContainerElevation` in `AppBarTokens`: the bar lifts when content scrolls under it.
    pub const ON_SCROLL_CONTAINER_ELEVATION: f32 = elevation::LEVEL_2;
    /// `IconSize` in `AppBarTokens`
    pub const ICON_SIZE: f32 = 24.;
    /// `AvatarSize` in `AppBarTokens`: a trailing avatar in place of an icon.
    pub const AVATAR_SIZE: f32 = 32.;
    /// `LeadingSpace` in `AppBarTokens`: before the first icon button.
    pub const LEADING_SPACE: f32 = SPACE_50;
    /// `TrailingSpace` in `AppBarTokens`: after the last.
    pub const TRAILING_SPACE: f32 = SPACE_50;
    /// `IconButtonSpace` in `AppBarTokens`: between icon buttons. Their 48 px targets touch.
    pub const ICON_BUTTON_SPACE: f32 = 0.;
    /// `SearchLeadingSpace` in `AppBarTokens`
    pub const SEARCH_LEADING_SPACE: f32 = SPACE_100;
    /// `SearchTrailingSpace` in `AppBarTokens`
    pub const SEARCH_TRAILING_SPACE: f32 = SPACE_100;
    /// `ContainerHeight` in `AppBarSmallTokens`
    pub const CONTAINER_HEIGHT: f32 = 64.;
    /// `TitleFont` in `AppBarSmallTokens`
    pub const TITLE_FONT: TypeStyle = typescale::TITLE_LARGE;
    /// `SubtitleFont` in `AppBarSmallTokens`
    pub const SUBTITLE_FONT: TypeStyle = typescale::LABEL_MEDIUM;
    /// `SearchContainerHeight` in `AppBarSmallTokens`: a search field in place of the title.
    pub const SEARCH_CONTAINER_HEIGHT: f32 = 56.;
    /// `SearchContainerShape` in `AppBarSmallTokens`
    pub const SEARCH_CONTAINER_SHAPE: Corner = shape::CORNER_FULL;
    /// `SearchLabelTextFont` in `AppBarSmallTokens`
    pub const SEARCH_LABEL_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;

    /// `TopAppBarHorizontalPadding` in `AppBar.kt`: the bar's own padding at either end, under
    /// the leading and trailing space.
    pub const HORIZONTAL_PADDING: f32 = 4.;
    /// `TopAppBarTitleInset` in `AppBar.kt`: 16 less the padding, so the title starts 16 px in
    /// when there is no navigation icon.
    pub const TITLE_INSET: f32 = 16. - HORIZONTAL_PADDING;
}

/// The dropdown menu: a list of actions that opens from a button or a field. Its colours are
/// Material's roles, which Rustline does not have, so only the shape and elevation are here,
/// then the sizes the file leaves to `Menu.kt`. Source: the `MenuTokens` file in Google's
/// Jetpack Compose code, version 41.1.19, and `Menu.kt`.
pub mod menu {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `ContainerElevation`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_2;

    /// `DropdownMenuVerticalPadding` in `Menu.kt`: above the first item and below the last.
    pub const VERTICAL_PADDING: f32 = 8.;
    /// `MenuListItemContainerHeight` in `Menu.kt`
    pub const ITEM_CONTAINER_HEIGHT: f32 = 48.;
    /// `DropdownMenuItemDefaultMinWidth` in `Menu.kt`
    pub const ITEM_MIN_WIDTH: f32 = 112.;
    /// `DropdownMenuItemDefaultMaxWidth` in `Menu.kt`
    pub const ITEM_MAX_WIDTH: f32 = 280.;
    /// `DropdownMenuItemHorizontalPadding` in `Menu.kt`: either side of an item's content.
    pub const ITEM_HORIZONTAL_PADDING: f32 = 12.;
    /// `DropdownMenuIconTextPadding` in `Menu.kt`, with a precise pointer. With touch it is 8 px.
    pub const ICON_TEXT_PADDING: f32 = 12.;
    /// `DropdownMenuGroupVerticalPadding` in `Menu.kt`: either side of a divider between groups.
    pub const GROUP_VERTICAL_PADDING: f32 = 2.;
    /// `MenuVerticalMargin` in `Menu.kt`: the menu keeps this far from the window's top and foot.
    pub const VERTICAL_MARGIN: f32 = 48.;
    /// `MenuHorizontalMargin` in `Menu.kt`: and this far from its sides.
    pub const HORIZONTAL_MARGIN: f32 = 8.;
    /// `Menu.kt` sets the item's text in `labelLarge`, and sizes its icons by `ListTokens`.
    pub const ITEM_LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_LARGE;
    /// `ListTokens.ItemLeadingIconSize`, which `Menu.kt` uses for an item's leading icon.
    pub const ITEM_LEADING_ICON_SIZE: f32 = 24.;
    /// `ListTokens.ItemTrailingIconSize`, which `Menu.kt` uses for an item's trailing icon.
    pub const ITEM_TRAILING_ICON_SIZE: f32 = 24.;
}

/// The navigation drawer: a panel of destinations down the side of the window, standard or
/// modal. Its colours are Material's roles, which Rustline does not have, so only the sizes,
/// shapes, elevations and type are here. Source: the `NavigationDrawerTokens` file in Google's
/// Jetpack Compose code, which carries an older version mark, v0_210, than the other files, then
/// the item's paddings, which the file leaves to `NavigationDrawer.kt`.
pub mod navigation_drawer {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerWidth`
    pub const CONTAINER_WIDTH: f32 = 360.;
    /// `ContainerHeightPercent`: the drawer is as tall as the window.
    pub const CONTAINER_HEIGHT_PERCENT: f32 = 100.;
    /// `ContainerShape` is `CornerLargeEnd`: this radius on the two end corners, and square
    /// corners at the start, against the window's edge. The shape module has no one-sided shapes.
    pub const CONTAINER_END_CORNER: Corner = shape::CORNER_LARGE;
    /// `BottomContainerShape` is `CornerLargeTop`: this radius on the two top corners of a drawer
    /// that rises from the foot of the window.
    pub const BOTTOM_CONTAINER_TOP_CORNER: Corner = shape::CORNER_LARGE;
    /// `StandardContainerElevation`
    pub const STANDARD_CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `ModalContainerElevation`
    pub const MODAL_CONTAINER_ELEVATION: f32 = elevation::LEVEL_1;
    /// `ActiveIndicatorWidth`
    pub const ACTIVE_INDICATOR_WIDTH: f32 = 336.;
    /// `ActiveIndicatorHeight`
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 56.;
    /// `ActiveIndicatorShape`
    pub const ACTIVE_INDICATOR_SHAPE: Corner = shape::CORNER_FULL;
    /// `IconSize`
    pub const ICON_SIZE: f32 = 24.;
    /// `LabelTextFont`
    pub const LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_LARGE;
    /// `HeadlineFont`: a section's title above its items.
    pub const HEADLINE_FONT: TypeStyle = typescale::TITLE_SMALL;
    /// `LargeBadgeLabelFont`: a count at the end of an item.
    pub const LARGE_BADGE_LABEL_FONT: TypeStyle = typescale::LABEL_LARGE;

    /// `ItemPadding` in `NavigationDrawer.kt`: either side of an item, so 336 sits in 360.
    pub const ITEM_PADDING: f32 = 12.;
    /// The item's row padding at its start, in `NavigationDrawer.kt`.
    pub const ITEM_START_PADDING: f32 = 16.;
    /// The item's row padding at its end, in `NavigationDrawer.kt`.
    pub const ITEM_END_PADDING: f32 = 24.;
    /// The space between the icon and the label, and before a badge, in `NavigationDrawer.kt`.
    pub const ITEM_ICON_LABEL_SPACE: f32 = 12.;
}

/// The date picker dialog: a modal with a header, a month of dates in a grid, and a list of
/// years. Its colours are Material's roles, which Rustline does not have, so only the sizes,
/// shapes, elevations and type are here. Source: the `DatePickerModalTokens` file in Google's
/// Jetpack Compose code, version 41.1.19, then four sizes the file leaves to `DatePicker.kt`.
pub mod date_picker_modal {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_LARGE;
    /// `ContainerElevation`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_3;
    /// `ContainerWidth`
    pub const CONTAINER_WIDTH: f32 = 360.;
    /// `ContainerHeight`. Google's file marks this value as outdated but kept, since changing it
    /// would change every app's picker.
    pub const CONTAINER_HEIGHT: f32 = 568.;
    /// `HeaderContainerWidth`
    pub const HEADER_CONTAINER_WIDTH: f32 = 360.;
    /// `HeaderContainerHeight`
    pub const HEADER_CONTAINER_HEIGHT: f32 = 120.;
    /// `HeaderHeadlineFont`
    pub const HEADER_HEADLINE_FONT: TypeStyle = typescale::HEADLINE_LARGE;
    /// `HeaderSupportingTextFont`
    pub const HEADER_SUPPORTING_TEXT_FONT: TypeStyle = typescale::LABEL_LARGE;
    /// `WeekdaysLabelTextFont`
    pub const WEEKDAYS_LABEL_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `DateContainerShape`
    pub const DATE_CONTAINER_SHAPE: Corner = shape::CORNER_FULL;
    /// `DateContainerWidth`
    pub const DATE_CONTAINER_WIDTH: f32 = 40.;
    /// `DateContainerHeight`
    pub const DATE_CONTAINER_HEIGHT: f32 = 40.;
    /// `DateLabelTextFont`
    pub const DATE_LABEL_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `DateStateLayerShape`
    pub const DATE_STATE_LAYER_SHAPE: Corner = shape::CORNER_FULL;
    /// `DateStateLayerWidth`
    pub const DATE_STATE_LAYER_WIDTH: f32 = 40.;
    /// `DateStateLayerHeight`
    pub const DATE_STATE_LAYER_HEIGHT: f32 = 40.;
    /// `DateTodayContainerOutlineWidth`
    pub const DATE_TODAY_CONTAINER_OUTLINE_WIDTH: f32 = 1.;
    /// `YearContainerWidth`
    pub const YEAR_CONTAINER_WIDTH: f32 = 72.;
    /// `YearContainerHeight`
    pub const YEAR_CONTAINER_HEIGHT: f32 = 36.;
    /// `YearLabelTextFont`
    pub const YEAR_LABEL_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `YearStateLayerShape`
    pub const YEAR_STATE_LAYER_SHAPE: Corner = shape::CORNER_FULL;
    /// `YearStateLayerWidth`
    pub const YEAR_STATE_LAYER_WIDTH: f32 = 72.;
    /// `YearStateLayerHeight`
    pub const YEAR_STATE_LAYER_HEIGHT: f32 = 36.;
    /// `RangeSelectionContainerShape`
    pub const RANGE_SELECTION_CONTAINER_SHAPE: Corner = shape::CORNER_NONE;
    /// `RangeSelectionContainerElevation`
    pub const RANGE_SELECTION_CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `RangeSelectionHeaderContainerHeight`
    pub const RANGE_SELECTION_HEADER_CONTAINER_HEIGHT: f32 = 128.;
    /// `RangeSelectionHeaderHeadlineFont`
    pub const RANGE_SELECTION_HEADER_HEADLINE_FONT: TypeStyle = typescale::TITLE_LARGE;
    /// `RangeSelectionMonthSubheadFont`
    pub const RANGE_SELECTION_MONTH_SUBHEAD_FONT: TypeStyle = typescale::TITLE_SMALL;
    /// `RangeSelectionActiveIndicatorContainerShape`
    pub const RANGE_SELECTION_ACTIVE_INDICATOR_CONTAINER_SHAPE: Corner = shape::CORNER_FULL;
    /// `RangeSelectionActiveIndicatorContainerHeight`
    pub const RANGE_SELECTION_ACTIVE_INDICATOR_CONTAINER_HEIGHT: f32 = 40.;

    /// `RecommendedSizeForAccessibility` in `DatePicker.kt`: each day's cell, and the weekday row.
    pub const RECOMMENDED_SIZE_FOR_ACCESSIBILITY: f32 = 48.;
    /// `MonthYearHeight` in `DatePicker.kt`: the row with the month, the year and the arrows.
    pub const MONTH_YEAR_HEIGHT: f32 = 56.;
    /// `DatePickerHorizontalPadding` in `DatePicker.kt`: beside the grid.
    pub const HORIZONTAL_PADDING: f32 = 12.;
    /// `MaxCalendarRows` in `DatePicker.kt`: a month is laid out on six weeks, whatever its length.
    pub const MAX_CALENDAR_ROWS: usize = 6;
    /// The start of `DatePickerTitlePadding` and `DatePickerHeadlinePadding`, from
    /// `DatePicker.kt`: from the dialog's edge to the header's text.
    pub const HEADER_PADDING_START: f32 = 24.;
    /// The end of the same two.
    pub const HEADER_PADDING_END: f32 = 12.;
    /// The top of `DatePickerTitlePadding`, from `DatePicker.kt`.
    pub const HEADER_PADDING_TOP: f32 = 16.;
    /// The bottom of `DatePickerHeadlinePadding`, from `DatePicker.kt`.
    pub const HEADER_PADDING_BOTTOM: f32 = 12.;
}

/// The date input dialog: a modal with a header and a text field for typing a date. Its colours
/// are Material's roles, which Rustline does not have, so only the sizes, shape, elevation and
/// type are here. Source: the `DateInputModalTokens` file in Google's Jetpack Compose code,
/// which carries an older version mark, v0_161, than the other files.
pub mod date_input_modal {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_LARGE;
    /// `ContainerElevation`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_3;
    /// `ContainerWidth`
    pub const CONTAINER_WIDTH: f32 = 328.;
    /// `ContainerHeight`
    pub const CONTAINER_HEIGHT: f32 = 512.;
    /// `HeaderContainerWidth`
    pub const HEADER_CONTAINER_WIDTH: f32 = 328.;
    /// `HeaderContainerHeight`
    pub const HEADER_CONTAINER_HEIGHT: f32 = 120.;
    /// `HeaderHeadlineFont`
    pub const HEADER_HEADLINE_FONT: TypeStyle = typescale::HEADLINE_LARGE;
    /// `HeaderSupportingTextFont`
    pub const HEADER_SUPPORTING_TEXT_FONT: TypeStyle = typescale::LABEL_LARGE;
    /// The start of `DatePickerTitlePadding` and `DatePickerHeadlinePadding`, from
    /// `DatePicker.kt`: from the dialog's edge to the header's text.
    pub const HEADER_PADDING_START: f32 = 24.;
    /// The end of the same two.
    pub const HEADER_PADDING_END: f32 = 12.;
    /// The top of `DatePickerTitlePadding`, from `DatePicker.kt`.
    pub const HEADER_PADDING_TOP: f32 = 16.;
    /// The bottom of `DatePickerHeadlinePadding`, from `DatePicker.kt`.
    pub const HEADER_PADDING_BOTTOM: f32 = 12.;
}

/// A combobox, which Material calls an exposed dropdown menu or autocomplete: an outlined text
/// field with a drop-down arrow, and a menu that opens under it. Its colours are Material's
/// roles, which Rustline does not have, so only the sizes, shapes, type and strengths are here.
/// Source: the `OutlinedAutocompleteTokens` file in Google's Jetpack Compose code. The field's
/// height and width and the menu's item sizes are not tokens; Google keeps them as plain values
/// in `TextFieldDefaults.kt`, `Menu.kt` and `ExposedDropdownMenu.kt`, and they are copied under
/// those files' names.
pub mod combobox_outlined {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `InputTextFont`
    pub const INPUT_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `LabelTextFont`, the label at rest in an empty field
    pub const LABEL_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `SupportingTextFont`
    pub const SUPPORTING_TEXT_FONT: TypeStyle = typescale::BODY_SMALL;
    /// `OutlineWidth`
    pub const OUTLINE_WIDTH: f32 = 1.;
    /// `HoverOutlineWidth`
    pub const HOVER_OUTLINE_WIDTH: f32 = 1.;
    /// `FocusOutlineWidth`
    pub const FOCUS_OUTLINE_WIDTH: f32 = 2.;
    /// `DisabledOutlineWidth`
    pub const DISABLED_OUTLINE_WIDTH: f32 = 1.;
    /// `DisabledOutlineOpacity`
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    /// `DisabledInputTextOpacity`
    pub const DISABLED_INPUT_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledTrailingIconOpacity`
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `LeadingIconSize`
    pub const LEADING_ICON_SIZE: f32 = 24.;
    /// `TrailingIconSize`
    pub const TRAILING_ICON_SIZE: f32 = 24.;
    /// `MenuContainerShape`
    pub const MENU_CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `MenuContainerElevation`
    pub const MENU_CONTAINER_ELEVATION: f32 = elevation::LEVEL_2;
    /// `TextFieldDefaults.MinHeight`, from `TextFieldDefaults.kt`
    pub const MIN_HEIGHT: f32 = 56.;
    /// `TextFieldDefaults.MinWidth`, from `TextFieldDefaults.kt`
    pub const MIN_WIDTH: f32 = 280.;
    /// The label once it has floated to the outline is drawn in Body Small, from
    /// `TextFieldDefaults.kt`, which is not a token.
    pub const FLOATED_LABEL_FONT: TypeStyle = typescale::BODY_SMALL;
    /// `MenuListItemContainerHeight`, from `Menu.kt`
    pub const MENU_ITEM_HEIGHT: f32 = 48.;
    /// `DropdownMenuVerticalPadding`, from `Menu.kt`
    pub const MENU_VERTICAL_PADDING: f32 = 8.;
    /// `ExposedDropdownMenuItemHorizontalPadding`, from `ExposedDropdownMenu.kt`
    pub const MENU_ITEM_HORIZONTAL_PADDING: f32 = 16.;
    /// `TextFieldPadding`, from `TextFieldImpl.kt`: from the field's edge to its text.
    pub const FIELD_PADDING: f32 = 16.;
    /// `OutlinedTextFieldInnerPadding`, from `OutlinedTextField.kt`: the outline's cut either
    /// side of the floated label.
    pub const LABEL_CUT_PADDING: f32 = 4.;
    /// `textFieldHorizontalIconPadding`, from `TextFieldImpl.kt`: half of what the 48 px target
    /// is wider than the icon.
    pub const ICON_PADDING: f32 = (48. - TRAILING_ICON_SIZE) / 2.;
}

/// A checkbox: an 18 px container with a check icon when selected and a 2 px outline when not,
/// inside a 40 px round state layer. Its colours are Material's roles, which Rustline does not
/// have, so only the sizes, shapes and strengths are here.
/// Source: the `CheckboxTokens` file in Google's Jetpack Compose code.
pub mod checkbox {
    use crate::system::{Corner, shape};

    /// `ContainerShape`, `RoundedCornerShape(2.0.dp)`
    pub const CONTAINER_SHAPE: Corner = Corner::Radius(2.);
    /// `ContainerSize`
    pub const CONTAINER_SIZE: f32 = 18.;
    /// `IconSize`
    pub const ICON_SIZE: f32 = 18.;
    /// `StateLayerShape`
    pub const STATE_LAYER_SHAPE: Corner = shape::CORNER_FULL;
    /// `StateLayerSize`
    pub const STATE_LAYER_SIZE: f32 = 40.;
    /// `UnselectedOutlineWidth`
    pub const UNSELECTED_OUTLINE_WIDTH: f32 = 2.;
    /// `UnselectedHoverOutlineWidth`
    pub const UNSELECTED_HOVER_OUTLINE_WIDTH: f32 = 2.;
    /// `UnselectedFocusOutlineWidth`
    pub const UNSELECTED_FOCUS_OUTLINE_WIDTH: f32 = 2.;
    /// `UnselectedPressedOutlineWidth`
    pub const UNSELECTED_PRESSED_OUTLINE_WIDTH: f32 = 2.;
    /// `UnselectedDisabledOutlineWidth`
    pub const UNSELECTED_DISABLED_OUTLINE_WIDTH: f32 = 2.;
    /// `UnselectedDisabledContainerOpacity`
    pub const UNSELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    /// `SelectedOutlineWidth`
    pub const SELECTED_OUTLINE_WIDTH: f32 = 0.;
    /// `SelectedHoverOutlineWidth`
    pub const SELECTED_HOVER_OUTLINE_WIDTH: f32 = 0.;
    /// `SelectedFocusOutlineWidth`
    pub const SELECTED_FOCUS_OUTLINE_WIDTH: f32 = 0.;
    /// `SelectedPressedOutlineWidth`
    pub const SELECTED_PRESSED_OUTLINE_WIDTH: f32 = 0.;
    /// `SelectedDisabledContainerOutlineWidth`
    pub const SELECTED_DISABLED_CONTAINER_OUTLINE_WIDTH: f32 = 0.;
    /// `SelectedDisabledContainerOpacity`
    pub const SELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.38;
}

/// An elevated card: a container that stands a little above the page and rises when hovered or
/// dragged. Its colours are Material's surface roles, which Rustline does not have, so only the
/// shape, the elevations and the strengths are here.
/// Source: the `ElevatedCardTokens` file in Google's Jetpack Compose code.
pub mod card_elevated {
    use crate::system::{Corner, elevation, shape};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_MEDIUM;
    /// `ContainerElevation`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_1;
    /// `HoverContainerElevation`
    pub const HOVER_CONTAINER_ELEVATION: f32 = elevation::LEVEL_2;
    /// `FocusContainerElevation`
    pub const FOCUS_CONTAINER_ELEVATION: f32 = elevation::LEVEL_1;
    /// `PressedContainerElevation`
    pub const PRESSED_CONTAINER_ELEVATION: f32 = elevation::LEVEL_1;
    /// `DraggedContainerElevation`
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = elevation::LEVEL_4;
    /// `DisabledContainerElevation`
    pub const DISABLED_CONTAINER_ELEVATION: f32 = elevation::LEVEL_1;
    /// `DisabledContainerOpacity`
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    /// `IconSize`
    pub const ICON_SIZE: f32 = 24.;
}

/// A filled card: a container flat on the page in a stronger surface colour, which rises only
/// when hovered or dragged. Source: the `FilledCardTokens` file in Google's Jetpack Compose code.
pub mod card_filled {
    use crate::system::{Corner, elevation, shape};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_MEDIUM;
    /// `ContainerElevation`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `HoverContainerElevation`
    pub const HOVER_CONTAINER_ELEVATION: f32 = elevation::LEVEL_1;
    /// `FocusContainerElevation`
    pub const FOCUS_CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `PressedContainerElevation`
    pub const PRESSED_CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `DraggedContainerElevation`
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = elevation::LEVEL_3;
    /// `DisabledContainerElevation`
    pub const DISABLED_CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `DisabledContainerOpacity`
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    /// `IconSize`
    pub const ICON_SIZE: f32 = 24.;
}

/// An outlined card: a container on the page's own surface with a 1 px outline, which rises only
/// when hovered or dragged. Source: the `OutlinedCardTokens` file in Google's Jetpack Compose code.
pub mod card_outlined {
    use crate::system::{Corner, elevation, shape};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_MEDIUM;
    /// `OutlineWidth`
    pub const OUTLINE_WIDTH: f32 = 1.;
    /// `ContainerElevation`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `HoverContainerElevation`
    pub const HOVER_CONTAINER_ELEVATION: f32 = elevation::LEVEL_1;
    /// `FocusContainerElevation`
    pub const FOCUS_CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `PressedContainerElevation`
    pub const PRESSED_CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `DraggedContainerElevation`
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = elevation::LEVEL_3;
    /// `DisabledContainerElevation`
    pub const DISABLED_CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `DisabledOutlineOpacity`
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    /// `IconSize`
    pub const ICON_SIZE: f32 = 24.;
}

/// A standard button group: small buttons in a row with space between them. Pressing one widens
/// it and narrows its neighbours. Source: the `StandardButtonGroupSmallTokens` file in Google's
/// Jetpack Compose code.
pub mod button_group_standard {
    use crate::reference::SPACE_150;

    /// `ContainerHeight`
    pub const CONTAINER_HEIGHT: f32 = 40.;
    /// `BetweenSpace`
    pub const BETWEEN_SPACE: f32 = SPACE_150;
    /// `PressedItemWidthMultiplierPercent`: the pressed button grows by this share of its width,
    /// and its neighbours give that width up between them.
    pub const PRESSED_ITEM_WIDTH_MULTIPLIER_PERCENT: f32 = 15.;
}

/// A connected button group: small buttons almost touching, round at the two outer ends, with
/// the corners between them only slightly rounded. A selected button rounds them fully, a pressed
/// one less. Source: the `ConnectedButtonGroupSmallTokens` file in Google's Jetpack Compose code.
pub mod button_group_connected {
    use crate::reference::SPACE_25;
    use crate::system::{Corner, shape};

    /// `ContainerHeight`
    pub const CONTAINER_HEIGHT: f32 = 40.;
    /// `ContainerShape`: the outer ends of the group
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_FULL;
    /// `BetweenSpace`
    pub const BETWEEN_SPACE: f32 = SPACE_25;
    /// `InnerCornerCornerSize`, `CornerValueSmall`
    pub const INNER_CORNER_CORNER_SIZE: f32 = 8.;
    /// `PressedInnerCornerCornerSize`, `CornerValueExtraSmall`
    pub const PRESSED_INNER_CORNER_CORNER_SIZE: f32 = 4.;
    /// `SelectedInnerCornerCornerSizePercent`: half the height, so fully round
    pub const SELECTED_INNER_CORNER_CORNER_SIZE_PERCENT: f32 = 50.;
}

/// A badge: a small dot, or a large container with a short label, set on the corner of an icon.
/// Source: the `BadgeTokens` file in Google's Jetpack Compose code. Its colours are Material's
/// error roles, which Rustline does not have, so only the sizes and shapes are here. The padding
/// and the offsets are not tokens; Google keeps them in `Badge.kt` beside the tokens, and they are
/// copied with that file's names.
pub mod badge {
    use crate::system::{Corner, TypeStyle, shape, typescale};

    /// `Size`
    pub const SIZE: f32 = 6.;
    /// `Shape`
    pub const SHAPE: Corner = shape::CORNER_FULL;
    /// `LargeSize`
    pub const LARGE_SIZE: f32 = 16.;
    /// `LargeShape`
    pub const LARGE_SHAPE: Corner = shape::CORNER_FULL;
    /// `LargeLabelTextFont`
    pub const LARGE_LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_SMALL;
    /// `BadgeWithContentHorizontalPadding`, from `Badge.kt`
    pub const WITH_CONTENT_HORIZONTAL_PADDING: f32 = 4.;
    /// `BadgeWithContentHorizontalOffset`, from `Badge.kt`: a large badge's left edge sits this far
    /// in from its icon's right edge.
    pub const WITH_CONTENT_HORIZONTAL_OFFSET: f32 = 12.;
    /// `BadgeWithContentVerticalOffset`, from `Badge.kt`: a large badge overlaps its icon's top by
    /// this much, so 2 px of it stand above the icon.
    pub const WITH_CONTENT_VERTICAL_OFFSET: f32 = 14.;
    /// `BadgeOffset`, from `Badge.kt`: a small badge sits this far in from its icon's right edge
    /// and overlaps its top by this much, which puts the whole dot inside the icon's corner.
    pub const OFFSET: f32 = 6.;
}
