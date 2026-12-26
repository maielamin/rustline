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

/// The search bar: a round field with a search icon, a hint, and room for an avatar or
/// actions at the end. Its colours are Material's roles, which Rustline does not have, so
/// only the sizes, shape, elevation and type are here. Source: the `SearchBarTokens` file in
/// Google's Jetpack Compose code, version 41.1.19, then the widths and paddings `SearchBar.kt`
/// keeps. The expanded view has its own file, `SearchViewTokens`, left for later.
pub mod search_bar {
    use crate::reference::{SPACE_0, SPACE_50, SPACE_200, SPACE_300};
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_FULL;
    /// `ContainerHeight`
    pub const CONTAINER_HEIGHT: f32 = 56.;
    /// `ContainerElevation`: what the token says. The code draws level 0 unless told otherwise.
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_3;
    /// `IconSize`
    pub const ICON_SIZE: f32 = 24.;
    /// `LeadingSpace`: from the bar's start to the icon.
    pub const LEADING_SPACE: f32 = SPACE_200;
    /// `TrailingSpace`: from the last thing to the bar's end.
    pub const TRAILING_SPACE: f32 = SPACE_200;
    /// `LeadingLeadingIconIconLabelSpace`: from the leading icon to the text.
    pub const LEADING_ICON_LABEL_SPACE: f32 = SPACE_200;
    /// `LabelTrailingTrailingIconIconSpace`: from the text to the trailing icon.
    pub const LABEL_TRAILING_ICON_SPACE: f32 = SPACE_200;
    /// `InputTextFont`
    pub const INPUT_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `SupportingTextFont`: the hint before anything is typed.
    pub const SUPPORTING_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `AvatarShape`
    pub const AVATAR_SHAPE: Corner = shape::CORNER_FULL;
    /// `AvatarSize`
    pub const AVATAR_SIZE: f32 = 30.;
    /// `ContainedAvatarTargetSize`: the target round the avatar in the contained form.
    pub const CONTAINED_AVATAR_TARGET_SIZE: f32 = 48.;
    /// `ContainedLeadingMargin`: the contained form's margin from the screen's edge.
    pub const CONTAINED_LEADING_MARGIN: f32 = SPACE_300;
    /// `ContainedTrailingMargin`
    pub const CONTAINED_TRAILING_MARGIN: f32 = SPACE_300;
    /// `ContainedLeadingSpace`: the contained form's space before a leading action.
    pub const CONTAINED_LEADING_SPACE: f32 = SPACE_50;
    /// `ContainedTrailingSpace`
    pub const CONTAINED_TRAILING_SPACE: f32 = SPACE_50;
    /// `ContainedNoActionsLeadingSpace`: when there is no action, the space before the text.
    pub const CONTAINED_NO_ACTIONS_LEADING_SPACE: f32 = SPACE_200;
    /// `ContainedNoActionsTrailingSpace`
    pub const CONTAINED_NO_ACTIONS_TRAILING_SPACE: f32 = SPACE_200;
    /// `ContainedIconLabelGap`
    pub const CONTAINED_ICON_LABEL_GAP: f32 = SPACE_50;
    /// `ContainedTrailingActionsGap`: between trailing actions.
    pub const CONTAINED_TRAILING_ACTIONS_GAP: f32 = SPACE_0;
    /// `ContainedTrailingActionsLeadingSpace`: before the first trailing action.
    pub const CONTAINED_TRAILING_ACTIONS_LEADING_SPACE: f32 = SPACE_50;
    /// `ContainedActionsTrailingTrailingSpace`: after the last trailing action.
    pub const CONTAINED_ACTIONS_TRAILING_TRAILING_SPACE: f32 = SPACE_50;

    /// `SearchBarMinWidth` in `SearchBar.kt`
    pub const MIN_WIDTH: f32 = 360.;
    /// `SearchBarMaxWidth` in `SearchBar.kt`
    pub const MAX_WIDTH: f32 = 720.;
    /// `SearchBarVerticalPadding` in `SearchBar.kt`: above and below the bar when it expands.
    pub const VERTICAL_PADDING: f32 = 8.;
    /// `SearchBarAsTopBarPadding` in `SearchBar.kt`: round the bar when it is the top app bar.
    pub const AS_TOP_BAR_PADDING: f32 = 8.;
    /// `SearchBarIconOffsetX` in `SearchBar.kt`: the icon's nudge as the bar expands.
    pub const ICON_OFFSET_X: f32 = 4.;
    /// `SearchBarDefaults.ShadowElevation` in `SearchBar.kt`: what the code draws by default.
    pub const DEFAULT_SHADOW_ELEVATION: f32 = elevation::LEVEL_0;
    /// `DockedExpandedTableMinHeight` in `SearchBar.kt`: the docked results, at least.
    pub const DOCKED_EXPANDED_MIN_HEIGHT: f32 = 240.;
}
