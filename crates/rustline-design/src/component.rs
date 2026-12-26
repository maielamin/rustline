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

/// The top app bar, small: the strip along the top of a screen with its title and icons. Its
/// colours are Material's roles, which Rustline does not have, so only the sizes, shape,
/// elevations and type are here. Source: Google's `AppBarTokens` file, shared by every size of
/// bar, and `AppBarSmallTokens`, both version 41.1.19, then the code padding in `AppBar.kt`.
pub mod app_bar_small {
    use crate::reference::{SPACE_50, SPACE_100};
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape` in `AppBarTokens`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_NONE;
    /// `ContainerElevation` in `AppBarTokens`
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `OnScrollContainerElevation` in `AppBarTokens`: the bar lifts when content scrolls under it.
    pub const ON_SCROLL_CONTAINER_ELEVATION: f32 = elevation::LEVEL_2;
    /// `IconSize` in `AppBarTokens`
    pub const ICON_SIZE: f32 = 24.;
    /// `AvatarSize` in `AppBarTokens`: a trailing avatar in place of an icon.
    pub const AVATAR_SIZE: f32 = 32.;
    /// `LeadingSpace` in `AppBarTokens`: before the first icon button.
    pub const LEADING_SPACE: f32 = SPACE_50;
    /// `TrailingSpace` in `AppBarTokens`: after the last.
    pub const TRAILING_SPACE: f32 = SPACE_50;
    /// `IconButtonSpace` in `AppBarTokens`: between icon buttons. Their 48 px targets touch.
    pub const ICON_BUTTON_SPACE: f32 = 0.;
    /// `SearchLeadingSpace` in `AppBarTokens`
    pub const SEARCH_LEADING_SPACE: f32 = SPACE_100;
    /// `SearchTrailingSpace` in `AppBarTokens`
    pub const SEARCH_TRAILING_SPACE: f32 = SPACE_100;
    /// `ContainerHeight` in `AppBarSmallTokens`
    pub const CONTAINER_HEIGHT: f32 = 64.;
    /// `TitleFont` in `AppBarSmallTokens`
    pub const TITLE_FONT: TypeStyle = typescale::TITLE_LARGE;
    /// `SubtitleFont` in `AppBarSmallTokens`
    pub const SUBTITLE_FONT: TypeStyle = typescale::LABEL_MEDIUM;
    /// `SearchContainerHeight` in `AppBarSmallTokens`: a search field in place of the title.
    pub const SEARCH_CONTAINER_HEIGHT: f32 = 56.;
    /// `SearchContainerShape` in `AppBarSmallTokens`
    pub const SEARCH_CONTAINER_SHAPE: Corner = shape::CORNER_FULL;
    /// `SearchLabelTextFont` in `AppBarSmallTokens`
    pub const SEARCH_LABEL_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;

    /// `TopAppBarHorizontalPadding` in `AppBar.kt`: the bar's own padding at either end, under
    /// the leading and trailing space.
    pub const HORIZONTAL_PADDING: f32 = 4.;
    /// `TopAppBarTitleInset` in `AppBar.kt`: 16 less the padding, so the title starts 16 px in
    /// when there is no navigation icon.
    pub const TITLE_INSET: f32 = 16. - HORIZONTAL_PADDING;
}
