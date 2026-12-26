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
    /// `ActiveSize`: the shape inside the container.
    pub const ACTIVE_SIZE: f32 = 38.;
}
