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

/// The dropdown menu: a list of actions that opens from a button or a field. Its colours are
/// Material's roles, which Rustline does not have, so only the shape and elevation are here,
/// then the sizes the file leaves to `Menu.kt`. Source: the `MenuTokens` file in Google's
/// Jetpack Compose code, version 41.1.19, and `Menu.kt`.
pub mod menu {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `ContainerElevation`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_2;

    /// `DropdownMenuVerticalPadding` in `Menu.kt`: above the first item and below the last.
    pub const VERTICAL_PADDING: f32 = 8.;
    /// `MenuListItemContainerHeight` in `Menu.kt`
    pub const ITEM_CONTAINER_HEIGHT: f32 = 48.;
    /// `DropdownMenuItemDefaultMinWidth` in `Menu.kt`
    pub const ITEM_MIN_WIDTH: f32 = 112.;
    /// `DropdownMenuItemDefaultMaxWidth` in `Menu.kt`
    pub const ITEM_MAX_WIDTH: f32 = 280.;
    /// `DropdownMenuItemHorizontalPadding` in `Menu.kt`: either side of an item's content.
    pub const ITEM_HORIZONTAL_PADDING: f32 = 12.;
    /// `DropdownMenuIconTextPadding` in `Menu.kt`, with a precise pointer. With touch it is 8 px.
    pub const ICON_TEXT_PADDING: f32 = 12.;
    /// `DropdownMenuGroupVerticalPadding` in `Menu.kt`: either side of a divider between groups.
    pub const GROUP_VERTICAL_PADDING: f32 = 2.;
    /// `MenuVerticalMargin` in `Menu.kt`: the menu keeps this far from the window's top and foot.
    pub const VERTICAL_MARGIN: f32 = 48.;
    /// `MenuHorizontalMargin` in `Menu.kt`: and this far from its sides.
    pub const HORIZONTAL_MARGIN: f32 = 8.;
    /// `Menu.kt` sets the item's text in `labelLarge`, and sizes its icons by `ListTokens`.
    pub const ITEM_LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_LARGE;
    /// `ListTokens.ItemLeadingIconSize`, which `Menu.kt` uses for an item's leading icon.
    pub const ITEM_LEADING_ICON_SIZE: f32 = 24.;
    /// `ListTokens.ItemTrailingIconSize`, which `Menu.kt` uses for an item's trailing icon.
    pub const ITEM_TRAILING_ICON_SIZE: f32 = 24.;
}
