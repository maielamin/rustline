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
