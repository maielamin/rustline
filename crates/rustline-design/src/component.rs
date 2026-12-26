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

/// The text field: a box a person types in, with a label, in a filled form and an outlined
/// form. Their colours are Material's roles, which Rustline does not have, so only the sizes,
/// shapes and type are here. Source: `FilledTextFieldTokens` and `OutlinedTextFieldTokens` in
/// Google's Jetpack Compose code, version 41.1.19, then the sizes and paddings
/// `TextFieldDefaults.kt`, `TextField.kt` and `TextFieldImpl.kt` keep. Constants shared by the
/// two files are named once; the rest carry their form.
pub mod text_field {
    use crate::system::{Corner, TypeStyle, shape, typescale};

    /// `InputFont` in both files
    pub const INPUT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `LabelFont` in both files: the label at rest, before it floats.
    pub const LABEL_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `SupportingFont` in both files: the line under the field.
    pub const SUPPORTING_FONT: TypeStyle = typescale::BODY_SMALL;
    /// `LeadingIconSize` in both files
    pub const LEADING_ICON_SIZE: f32 = 24.;
    /// `TrailingIconSize` in both files
    pub const TRAILING_ICON_SIZE: f32 = 24.;
    /// `DisabledInputOpacity`, and the same for the label, icons and supporting text, in both.
    pub const DISABLED_OPACITY: f32 = 0.38;

    /// `ContainerShape` in the filled file is `CornerExtraSmallTop`: this radius on the top
    /// two corners, the bottom two square.
    pub const FILLED_CONTAINER_TOP_CORNER: Corner = shape::CORNER_EXTRA_SMALL;
    /// `ActiveIndicatorHeight` in the filled file: the line along the foot.
    pub const FILLED_ACTIVE_INDICATOR_HEIGHT: f32 = 1.;
    /// `FocusActiveIndicatorHeight` in the filled file
    pub const FILLED_FOCUS_ACTIVE_INDICATOR_HEIGHT: f32 = 2.;
    /// `HoverActiveIndicatorHeight` in the filled file
    pub const FILLED_HOVER_ACTIVE_INDICATOR_HEIGHT: f32 = 1.;
    /// `DisabledActiveIndicatorHeight` in the filled file
    pub const FILLED_DISABLED_ACTIVE_INDICATOR_HEIGHT: f32 = 1.;
    /// `DisabledActiveIndicatorOpacity` in the filled file
    pub const FILLED_DISABLED_ACTIVE_INDICATOR_OPACITY: f32 = 0.38;
    /// `DisabledContainerOpacity` in the filled file
    pub const FILLED_DISABLED_CONTAINER_OPACITY: f32 = 0.04;

    /// `ContainerShape` in the outlined file
    pub const OUTLINED_CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `OutlineWidth` in the outlined file
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.;
    /// `FocusOutlineWidth` in the outlined file: what the token says. The code draws 2 px.
    pub const OUTLINED_FOCUS_OUTLINE_WIDTH: f32 = 3.;
    /// `HoverOutlineWidth` in the outlined file
    pub const OUTLINED_HOVER_OUTLINE_WIDTH: f32 = 1.;
    /// `DisabledOutlineWidth` in the outlined file
    pub const OUTLINED_DISABLED_OUTLINE_WIDTH: f32 = 1.;
    /// `DisabledOutlineOpacity` in the outlined file
    pub const OUTLINED_DISABLED_OUTLINE_OPACITY: f32 = 0.12;

    /// `MinHeight` in `TextFieldDefaults.kt`, both forms.
    pub const MIN_HEIGHT: f32 = 56.;
    /// `MinWidth` in `TextFieldDefaults.kt`, both forms.
    pub const MIN_WIDTH: f32 = 280.;
    /// `FocusedIndicatorThickness` and `FocusedBorderThickness` in `TextFieldDefaults.kt`:
    /// what the code draws when focused, for both forms.
    pub const FOCUSED_THICKNESS_DRAWN: f32 = 2.;
    /// `TextFieldPadding` in `TextFieldImpl.kt`: round the content.
    pub const PADDING: f32 = 16.;
    /// `TextFieldWithLabelVerticalPadding` in `TextField.kt`: above and below when there is a
    /// label to float.
    pub const WITH_LABEL_VERTICAL_PADDING: f32 = 8.;
    /// `SupportingTopPadding` in `TextFieldImpl.kt`: from the field to the line under it.
    pub const SUPPORTING_TOP_PADDING: f32 = 4.;
    /// `AboveLabelHorizontalPadding` and `AboveLabelBottomPadding` in `TextFieldImpl.kt`: round
    /// a label placed above the field.
    pub const ABOVE_LABEL_PADDING: f32 = 4.;
    /// `PrefixSuffixTextPadding` in `TextFieldImpl.kt`
    pub const PREFIX_SUFFIX_TEXT_PADDING: f32 = 2.;
    /// `MinTextLineHeight` in `TextFieldImpl.kt`: the input's line, at least.
    pub const MIN_TEXT_LINE_HEIGHT: f32 = 24.;
    /// `MinFocusedLabelLineHeight` in `TextFieldImpl.kt`: the floated label's line, at least.
    pub const MIN_FOCUSED_LABEL_LINE_HEIGHT: f32 = 16.;
    /// `MinSupportingTextLineHeight` in `TextFieldImpl.kt`
    pub const MIN_SUPPORTING_TEXT_LINE_HEIGHT: f32 = 16.;
    /// `textFieldHorizontalIconPadding` in `TextFieldImpl.kt`: half of what the 48 px target
    /// is wider than a 24 px icon.
    pub const HORIZONTAL_ICON_PADDING: f32 = (48. - LEADING_ICON_SIZE) / 2.;
}
