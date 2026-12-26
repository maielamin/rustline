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

/// Tabs: a row of labels with a line under the one chosen. Material has a primary form, whose
/// indicator is 3 px, rounded and as wide as the label, and a secondary form, whose indicator
/// is 2 px and as wide as the tab. Their colours are Material's roles, which Rustline does not
/// have, so only the sizes, shapes and type are here. Source: `PrimaryNavigationTabTokens` and
/// `SecondaryNavigationTabTokens` in Google's Jetpack Compose code, version 41.1.19, then the
/// sizes `Tab.kt` and `TabRow.kt` keep.
pub mod tabs {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape` in both files
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_NONE;
    /// `ContainerElevation` in both files
    pub const CONTAINER_ELEVATION: f32 = elevation::LEVEL_0;
    /// `ContainerHeight` in both files: a tab with a label, or an icon.
    pub const CONTAINER_HEIGHT: f32 = 48.;
    /// `LargeContainerHeight` in the primary file: a tab with an icon over its label.
    pub const LARGE_CONTAINER_HEIGHT: f32 = 64.;
    /// `IconSize` in both files
    pub const ICON_SIZE: f32 = 24.;
    /// `LabelTextFont` in both files
    pub const LABEL_TEXT_FONT: TypeStyle = typescale::TITLE_SMALL;
    /// `ActiveIndicatorHeight` in the primary file
    pub const PRIMARY_ACTIVE_INDICATOR_HEIGHT: f32 = 3.;
    /// `ActiveIndicatorShape` in the primary file: rounded 3 px, which the code applies to the
    /// top corners. The file notes the value is outdated and kept so nothing moves.
    pub const PRIMARY_ACTIVE_INDICATOR_CORNER: f32 = 3.;
    /// `ActiveIndicatorHeight` in the secondary file
    pub const SECONDARY_ACTIVE_INDICATOR_HEIGHT: f32 = 2.;

    /// `LargeTabHeight` in `Tab.kt`: a tab with an icon over its label, as the code draws it.
    pub const LARGE_TAB_HEIGHT: f32 = 72.;
    /// `HorizontalTextPadding` in `Tab.kt`: either side of the label.
    pub const HORIZONTAL_TEXT_PADDING: f32 = 16.;
    /// `TextDistanceFromLeadingIcon` in `Tab.kt`: from an icon beside the label to the label.
    pub const TEXT_DISTANCE_FROM_LEADING_ICON: f32 = 8.;
    /// `SingleLineTextBaselineWithIcon` in `Tab.kt`: from the indicator's top to the baseline
    /// of one line of text under an icon.
    pub const SINGLE_LINE_TEXT_BASELINE_WITH_ICON: f32 = 14.;
    /// `DoubleLineTextBaselineWithIcon` in `Tab.kt`: the same for two lines.
    pub const DOUBLE_LINE_TEXT_BASELINE_WITH_ICON: f32 = 6.;
    /// `ScrollableTabRowEdgeStartPadding` in `TabRow.kt`: before the first tab of a row that
    /// scrolls.
    pub const SCROLLABLE_TAB_ROW_EDGE_START_PADDING: f32 = 52.;
}
