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

/// A badge: a small dot, or a large container with a short label, set on the corner of an icon.
/// Source: the `BadgeTokens` file in Google's Jetpack Compose code. Its colours are Material's
/// error roles, which Rustline does not have, so only the sizes and shapes are here. The padding
/// and the offsets are not tokens; Google keeps them in `Badge.kt` beside the tokens, and they are
/// copied with that file's names.
pub mod badge {
    use crate::system::{Corner, TypeStyle, shape, typescale};

    /// `Size`
    pub const SIZE: f32 = 6.;
    /// `Shape`
    pub const SHAPE: Corner = shape::CORNER_FULL;
    /// `LargeSize`
    pub const LARGE_SIZE: f32 = 16.;
    /// `LargeShape`
    pub const LARGE_SHAPE: Corner = shape::CORNER_FULL;
    /// `LargeLabelTextFont`
    pub const LARGE_LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_SMALL;
    /// `BadgeWithContentHorizontalPadding`, from `Badge.kt`
    pub const WITH_CONTENT_HORIZONTAL_PADDING: f32 = 4.;
    /// `BadgeWithContentHorizontalOffset`, from `Badge.kt`: a large badge's left edge sits this far
    /// in from its icon's right edge.
    pub const WITH_CONTENT_HORIZONTAL_OFFSET: f32 = 12.;
    /// `BadgeWithContentVerticalOffset`, from `Badge.kt`: a large badge overlaps its icon's top by
    /// this much, so 2 px of it stand above the icon.
    pub const WITH_CONTENT_VERTICAL_OFFSET: f32 = 14.;
    /// `BadgeOffset`, from `Badge.kt`: a small badge sits this far in from its icon's right edge
    /// and overlaps its top by this much, which puts the whole dot inside the icon's corner.
    pub const OFFSET: f32 = 6.;
}
