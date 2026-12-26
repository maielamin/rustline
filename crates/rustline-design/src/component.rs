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
