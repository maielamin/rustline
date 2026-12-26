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

    /// The active part's width and the track's for a progress from 0 to 1, across `WIDTH`:
    /// the track is what is left after the active part, the gap, the stop dot and its gap, and
    /// never less than nothing. At 0 the active part has no width; at 1 the track has none.
    pub fn active_and_track(progress: f32) -> (f32, f32) {
        let active = progress.clamp(0., 1.) * WIDTH;
        let track = WIDTH
            - active
            - TRACK_ACTIVE_SPACE
            - STOP_SIZE
            - TRACK_ACTIVE_SPACE
            - STOP_TRAILING_SPACE;
        (active, track.max(0.))
    }
}
