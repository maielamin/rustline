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

/// A combobox, which Material calls an exposed dropdown menu or autocomplete: an outlined text
/// field with a drop-down arrow, and a menu that opens under it. Its colours are Material's
/// roles, which Rustline does not have, so only the sizes, shapes, type and strengths are here.
/// Source: the `OutlinedAutocompleteTokens` file in Google's Jetpack Compose code. The field's
/// height and width and the menu's item sizes are not tokens; Google keeps them as plain values
/// in `TextFieldDefaults.kt`, `Menu.kt` and `ExposedDropdownMenu.kt`, and they are copied under
/// those files' names.
pub mod combobox_outlined {
    use crate::system::{Corner, TypeStyle, elevation, shape, typescale};

    /// `ContainerShape`
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `InputTextFont`
    pub const INPUT_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `LabelTextFont`, the label at rest in an empty field
    pub const LABEL_TEXT_FONT: TypeStyle = typescale::BODY_LARGE;
    /// `SupportingTextFont`
    pub const SUPPORTING_TEXT_FONT: TypeStyle = typescale::BODY_SMALL;
    /// `OutlineWidth`
    pub const OUTLINE_WIDTH: f32 = 1.;
    /// `HoverOutlineWidth`
    pub const HOVER_OUTLINE_WIDTH: f32 = 1.;
    /// `FocusOutlineWidth`
    pub const FOCUS_OUTLINE_WIDTH: f32 = 2.;
    /// `DisabledOutlineWidth`
    pub const DISABLED_OUTLINE_WIDTH: f32 = 1.;
    /// `DisabledOutlineOpacity`
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    /// `DisabledInputTextOpacity`
    pub const DISABLED_INPUT_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledTrailingIconOpacity`
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `LeadingIconSize`
    pub const LEADING_ICON_SIZE: f32 = 24.;
    /// `TrailingIconSize`
    pub const TRAILING_ICON_SIZE: f32 = 24.;
    /// `MenuContainerShape`
    pub const MENU_CONTAINER_SHAPE: Corner = shape::CORNER_EXTRA_SMALL;
    /// `MenuContainerElevation`
    pub const MENU_CONTAINER_ELEVATION: f32 = elevation::LEVEL_2;
    /// `TextFieldDefaults.MinHeight`, from `TextFieldDefaults.kt`
    pub const MIN_HEIGHT: f32 = 56.;
    /// `TextFieldDefaults.MinWidth`, from `TextFieldDefaults.kt`
    pub const MIN_WIDTH: f32 = 280.;
    /// The label once it has floated to the outline is drawn in Body Small, from
    /// `TextFieldDefaults.kt`, which is not a token.
    pub const FLOATED_LABEL_FONT: TypeStyle = typescale::BODY_SMALL;
    /// `MenuListItemContainerHeight`, from `Menu.kt`
    pub const MENU_ITEM_HEIGHT: f32 = 48.;
    /// `DropdownMenuVerticalPadding`, from `Menu.kt`
    pub const MENU_VERTICAL_PADDING: f32 = 8.;
    /// `ExposedDropdownMenuItemHorizontalPadding`, from `ExposedDropdownMenu.kt`
    pub const MENU_ITEM_HORIZONTAL_PADDING: f32 = 16.;
    /// `TextFieldPadding`, from `TextFieldImpl.kt`: from the field's edge to its text.
    pub const FIELD_PADDING: f32 = 16.;
    /// `OutlinedTextFieldInnerPadding`, from `OutlinedTextField.kt`: the outline's cut either
    /// side of the floated label.
    pub const LABEL_CUT_PADDING: f32 = 4.;
    /// `textFieldHorizontalIconPadding`, from `TextFieldImpl.kt`: half of what the 48 px target
    /// is wider than the icon.
    pub const ICON_PADDING: f32 = (48. - TRAILING_ICON_SIZE) / 2.;
}
