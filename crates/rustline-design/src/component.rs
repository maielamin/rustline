//! Component tokens, named after each component's anatomy.

/// A small button: container, label text, optional icon, and a state layer.
/// Source: the `ButtonSmallTokens` file in Google's Jetpack Compose code.
pub mod button_small {
    use crate::reference::{SPACE_100, SPACE_200};
    use crate::system::{Corner, TypeStyle, shape, typescale};

    pub const CONTAINER_HEIGHT: f32 = 40.;
    pub const CONTAINER_SHAPE: Corner = shape::CORNER_FULL;
    pub const PRESSED_CONTAINER_SHAPE: Corner = shape::CORNER_SMALL;
    pub const LEADING_SPACE: f32 = SPACE_200;
    pub const TRAILING_SPACE: f32 = SPACE_200;
    pub const LABEL_TEXT: TypeStyle = typescale::LABEL_LARGE;
    pub const ICON_SIZE: f32 = 20.;
    pub const ICON_LABEL_SPACE: f32 = SPACE_100;
    pub const OUTLINE_WIDTH: f32 = 1.;
}
