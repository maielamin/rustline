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
