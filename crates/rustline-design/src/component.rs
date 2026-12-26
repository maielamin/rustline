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
