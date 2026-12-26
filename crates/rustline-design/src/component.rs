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
