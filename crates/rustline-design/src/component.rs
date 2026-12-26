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

/// The navigation bar: the strip along the foot of a phone's screen with three to five
/// destinations, each an icon over a label. Its colours are Material's roles, which Rustline
/// does not have, so only the sizes, shapes, elevation and type are here. Source: Google's
/// `NavigationBarTokens` and `NavigationBarVerticalItemTokens`, version 41.1.19, then the
/// paddings `NavigationBar.kt` keeps. The rail and drawer have their own files and rows.
pub mod navigation_bar {
    use crate::reference::{SPACE_50, SPACE_75};
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape` in `NavigationBarTokens`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_NONE;
    /// `ContainerElevation` in `NavigationBarTokens`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_2;
    /// `ContainerHeight` in `NavigationBarTokens`: the short bar.
    pub const CONTAINER_HEIGHT: f32 = 64.;
    /// `TallContainerHeight` in `NavigationBarTokens`: the bar Compose draws.
    pub const TALL_CONTAINER_HEIGHT: f32 = 80.;
    /// `ItemIconSize` in `NavigationBarTokens`
    pub const ITEM_ICON_SIZE: f32 = 24.;
    /// `ItemBetweenSpace` in `NavigationBarTokens`: the items share the width with nothing between.
    pub const ITEM_BETWEEN_SPACE: f32 = 0.;
    /// `ItemActiveIndicatorShape` in `NavigationBarTokens`
    pub const ITEM_ACTIVE_INDICATOR_SHAPE: Corner = shape::CORNER_FULL;
    /// `ItemActiveIndicatorIconLabelSpace` in `NavigationBarTokens`, and the same in the item file.
    pub const ITEM_ACTIVE_INDICATOR_ICON_LABEL_SPACE: f32 = SPACE_50;
    /// `ActiveIndicatorWidth` in `NavigationBarVerticalItemTokens`
    pub const ACTIVE_INDICATOR_WIDTH: f32 = 56.;
    /// `ActiveIndicatorHeight` in `NavigationBarVerticalItemTokens`
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 32.;
    /// `LabelTextFont` in `NavigationBarVerticalItemTokens`
    pub const LABEL_TEXT_FONT: TypeStyle = typescale::LABEL_MEDIUM;
    /// `ContainerBetweenSpace` in `NavigationBarVerticalItemTokens`
    pub const CONTAINER_BETWEEN_SPACE: f32 = SPACE_75;

    /// `NavigationBarItemHorizontalPadding` in `NavigationBar.kt`
    pub const ITEM_HORIZONTAL_PADDING: f32 = 8.;
    /// `IndicatorVerticalOffset` in `NavigationBar.kt`: the indicator's top below the bar's.
    pub const INDICATOR_VERTICAL_OFFSET: f32 = 12.;
    /// `NavigationBarItemToIconMinimumPadding` in `NavigationBar.kt`
    pub const ITEM_TO_ICON_MINIMUM_PADDING: f32 = 44.;
    /// `IndicatorHorizontalPadding` in `NavigationBar.kt`: half of what the indicator is wider
    /// than the icon.
    pub const INDICATOR_HORIZONTAL_PADDING: f32 = (ACTIVE_INDICATOR_WIDTH - ITEM_ICON_SIZE) / 2.;
    /// `IndicatorVerticalPadding` in `NavigationBar.kt`: half of what it is taller.
    pub const INDICATOR_VERTICAL_PADDING: f32 = (ACTIVE_INDICATOR_HEIGHT - ITEM_ICON_SIZE) / 2.;
}
