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
