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

/// The navigation drawer: a panel of destinations down the side of the window, standard or
/// modal. Its colours are Material's roles, which Rustline does not have, so only the sizes,
/// shapes, elevations and type are here. Source: the `NavigationDrawerTokens` file in Google's
/// Jetpack Compose code, which carries an older version mark, v0_210, than the other files, then
/// the item's paddings, which the file leaves to `NavigationDrawer.kt`.
pub mod navigation_drawer {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerWidth`
    pub const CONTAINER_WIDTH: f32 = 360.;
    /// `ContainerHeightPercent`: the drawer is as tall as the window.
    pub const CONTAINER_HEIGHT_PERCENT: f32 = 100.;
    /// `ContainerShape` is `CornerLargeEnd`: this radius on the two end corners, and square
    /// corners at the start, against the window's edge. The shape module has no one-sided shapes.
    pub const CONTAINER_END_CORNER: Corner = shape::CORNER_LARGE;
    /// `BottomContainerShape` is `CornerLargeTop`: this radius on the two top corners of a drawer
    /// that rises from the foot of the window.
    pub const BOTTOM_CONTAINER_TOP_CORNER: Corner = shape::CORNER_LARGE;
    /// `StandardContainerElevation`
    pub const STANDARD_CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `ModalContainerElevation`
    pub const MODAL_CONTAINER_ELEVATION: f32 = elevation::LEVEL_1;
    /// `ActiveIndicatorWidth`
    pub const ACTIVE_INDICATOR_WIDTH: f32 = 336.;
    /// `ActiveIndicatorHeight`
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 56.;
    /// `ActiveIndicatorShape`
    pub const ACTIVE_INDICATOR_SHAPE: Corner = shape::CORNER_FULL;
    /// `IconSize`
    pub const ICON_SIZE: f32 = 24.;
    /// `LabelTextFont`
    pub const LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_LARGE;
    /// `HeadlineFont`: a section's title above its items.
    pub const HEADLINE_FONT: TypeStyle = typescale::TITLE_SMALL;
    /// `LargeBadgeLabelFont`: a count at the end of an item.
    pub const LARGE_BADGE_LABEL_FONT: TypeStyle = typescale::LABEL_LARGE;

    /// `ItemPadding` in `NavigationDrawer.kt`: either side of an item, so 336 sits in 360.
    pub const ITEM_PADDING: f32 = 12.;
    /// The item's row padding at its start, in `NavigationDrawer.kt`.
    pub const ITEM_START_PADDING: f32 = 16.;
    /// The item's row padding at its end, in `NavigationDrawer.kt`.
    pub const ITEM_END_PADDING: f32 = 24.;
    /// The space between the icon and the label, and before a badge, in `NavigationDrawer.kt`.
    pub const ITEM_ICON_LABEL_SPACE: f32 = 12.;
}
