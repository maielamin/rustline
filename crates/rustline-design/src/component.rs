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
    /// `RadioButtonDotSize` in `RadioButton.kt`: the dot when chosen.
    pub const DOT_SIZE: f32 = 12.;
    /// `RadioButtonPadding` in `RadioButton.kt`: round the state layer.
    pub const PADDING: f32 = 2.;
}
