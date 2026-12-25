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

/// The list and its items: one, two or three lines of text with something leading and something
/// trailing. Its colours are Material's roles, which Rustline does not have, so only the sizes,
/// shapes, elevations, type and opacities are here. Source: the `ListTokens` file in Google's
/// Jetpack Compose code, version 41.1.19. `ListItem.kt` adds no sizes of its own; its paddings
/// read these tokens.
pub mod list {
    use crate::reference::{SPACE_25, SPACE_125, SPACE_150, SPACE_200};
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`: the list as a whole.
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_LARGE;
    /// `ItemContainerShape`
    pub const ITEM_CONTAINER_SHAPE: Corner = shape::CORNER_NONE;
    /// `ItemSelectedContainerShape`
    pub const ITEM_SELECTED_CONTAINER_SHAPE: Corner = shape::CORNER_LARGE;
    /// `ItemContainerExpressiveShape`: the expressive list rounds every item.
    pub const ITEM_CONTAINER_EXPRESSIVE_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `ItemHoveredContainerExpressiveShape`
    pub const ITEM_HOVERED_CONTAINER_EXPRESSIVE_SHAPE: Corner = shape::CORNER_MEDIUM;
    /// `ItemFocusedContainerExpressiveShape`, and the same for pressed, dragged and selected.
    pub const ITEM_FOCUSED_CONTAINER_EXPRESSIVE_SHAPE: Corner = shape::CORNER_LARGE;
    /// `ItemContainerElevation`
    pub const ITEM_CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `ItemDraggedContainerElevation`
    pub const ITEM_DRAGGED_CONTAINER_ELEVATION: f32 = elevation::LEVEL_4;
    /// `ItemOneLineContainerHeight`
    pub const ITEM_ONE_LINE_CONTAINER_HEIGHT: f32 = 56.;
    /// `ItemTwoLineContainerHeight`
    pub const ITEM_TWO_LINE_CONTAINER_HEIGHT: f32 = 72.;
    /// `ItemThreeLineContainerHeight`
    pub const ITEM_THREE_LINE_CONTAINER_HEIGHT: f32 = 88.;
    /// `ItemLeadingSpace`
    pub const ITEM_LEADING_SPACE: f32 = SPACE_200;
    /// `ItemTrailingSpace`
    pub const ITEM_TRAILING_SPACE: f32 = SPACE_200;
    /// `ItemBetweenSpace`: between the leading thing, the text and the trailing thing.
    pub const ITEM_BETWEEN_SPACE: f32 = SPACE_150;
    /// `ItemTopSpace`
    pub const ITEM_TOP_SPACE: f32 = SPACE_125;
    /// `ItemBottomSpace`
    pub const ITEM_BOTTOM_SPACE: f32 = SPACE_125;
    /// `ItemLabelTextFont`
    pub const ITEM_LABEL_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `ItemSupportingTextFont`
    pub const ITEM_SUPPORTING_TEXT_FONT: TypeStyle = typescale::BODY_MEDIUM;
    /// `ItemOverlineFont`
    pub const ITEM_OVERLINE_FONT: TypeStyle = typescale::LABEL_SMALL;
    /// `ItemTrailingSupportingTextFont`
    pub const ITEM_TRAILING_SUPPORTING_TEXT_FONT: TypeStyle = typescale::LABEL_SMALL;
    /// `ItemLeadingIconSize`
    pub const ITEM_LEADING_ICON_SIZE: f32 = 24.;
    /// `ItemLeadingIconExpressiveSize`
    pub const ITEM_LEADING_ICON_EXPRESSIVE_SIZE: f32 = 20.;
    /// `ItemTrailingIconSize`
    pub const ITEM_TRAILING_ICON_SIZE: f32 = 24.;
    /// `ItemTrailingIconExpressiveSize`
    pub const ITEM_TRAILING_ICON_EXPRESSIVE_SIZE: f32 = 20.;
    /// `ItemLeadingAvatarSize`
    pub const ITEM_LEADING_AVATAR_SIZE: f32 = 40.;
    /// `ItemLeadingAvatarShape`
    pub const ITEM_LEADING_AVATAR_SHAPE: Corner = shape::CORNER_FULL;
    /// `ItemLeadingAvatarLabelFont`
    pub const ITEM_LEADING_AVATAR_LABEL_FONT: TypeStyle = typescale::TITLE_MEDIUM;
    /// `ItemLeadingImageWidth`
    pub const ITEM_LEADING_IMAGE_WIDTH: f32 = 56.;
    /// `ItemLeadingImageHeight`
    pub const ITEM_LEADING_IMAGE_HEIGHT: f32 = 56.;
    /// `ItemLeadingImageShape`
    pub const ITEM_LEADING_IMAGE_SHAPE: Corner = shape::CORNER_NONE;
    /// `ItemLeadingImageExpressiveShape`
    pub const ITEM_LEADING_IMAGE_EXPRESSIVE_SHAPE: Corner = shape::CORNER_SMALL;
    /// `ItemSmallLeadingVideoWidth`
    pub const ITEM_SMALL_LEADING_VIDEO_WIDTH: f32 = 100.;
    /// `ItemSmallLeadingVideoHeight`
    pub const ITEM_SMALL_LEADING_VIDEO_HEIGHT: f32 = 56.;
    /// `ItemLargeLeadingVideoWidth`
    pub const ITEM_LARGE_LEADING_VIDEO_WIDTH: f32 = 114.;
    /// `ItemLargeLeadingVideoHeight`
    pub const ITEM_LARGE_LEADING_VIDEO_HEIGHT: f32 = 64.;
    /// `ItemLeadingVideoShape`
    pub const ITEM_LEADING_VIDEO_SHAPE: Corner = shape::CORNER_SMALL;
    /// `DividerLeadingSpace`: a divider between items starts this far in.
    pub const DIVIDER_LEADING_SPACE: f32 = SPACE_200;
    /// `DividerTrailingSpace`
    pub const DIVIDER_TRAILING_SPACE: f32 = SPACE_200;
    /// `DividerTopSpace`
    pub const DIVIDER_TOP_SPACE: f32 = 0.;
    /// `DividerBottomSpace`
    pub const DIVIDER_BOTTOM_SPACE: f32 = 0.;
    /// `SegmentedGap`: between the items of a segmented list.
    pub const SEGMENTED_GAP: f32 = SPACE_25;
    /// `ItemDisabledLabelTextOpacity`, and the same for the overline, supporting text and icons.
    pub const ITEM_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `ItemDisabledStateLayerOpacity`
    pub const ITEM_DISABLED_STATE_LAYER_OPACITY: f32 = 0.1;
}
