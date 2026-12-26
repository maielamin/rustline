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
