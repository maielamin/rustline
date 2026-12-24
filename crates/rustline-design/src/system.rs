//! System tokens: what a value is for.

/// The corners of a shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Corner {
    /// A fixed radius, in pixels.
    Radius(f32),
    /// Fully round ends, whatever the height.
    Full,
}

/// A text style.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    /// The font size.
    pub size: f32,
    /// The height of one line.
    pub line_height: f32,
    /// The space added between letters.
    pub tracking: f32,
    /// 400 is regular and 500 is medium.
    pub weight: u16,
}

/// Corner shapes. Source: the `ShapeTokens` file in Google's Jetpack Compose code.
pub mod shape {
    use super::Corner;

    /// `CornerNone`
    pub const CORNER_NONE: Corner = Corner::Radius(0.);
    /// `CornerExtraSmall`
    pub const CORNER_EXTRA_SMALL: Corner = Corner::Radius(4.);
    /// `CornerSmall`
    pub const CORNER_SMALL: Corner = Corner::Radius(8.);
    /// `CornerMedium`
    pub const CORNER_MEDIUM: Corner = Corner::Radius(12.);
    /// `CornerLarge`
    pub const CORNER_LARGE: Corner = Corner::Radius(16.);
    /// `CornerLargeIncreased`
    pub const CORNER_LARGE_INCREASED: Corner = Corner::Radius(20.);
    /// `CornerExtraLarge`
    pub const CORNER_EXTRA_LARGE: Corner = Corner::Radius(28.);
    /// `CornerExtraLargeIncreased`
    pub const CORNER_EXTRA_LARGE_INCREASED: Corner = Corner::Radius(32.);
    /// `CornerExtraExtraLarge`
    pub const CORNER_EXTRA_EXTRA_LARGE: Corner = Corner::Radius(48.);
    /// `CornerFull`
    pub const CORNER_FULL: Corner = Corner::Full;
}

/// The type scale. Source: the `TypeScaleTokens` file in Google's Jetpack Compose code.
pub mod typescale {
    use super::TypeStyle;

    const fn style(size: f32, line_height: f32, tracking: f32, weight: u16) -> TypeStyle {
        TypeStyle { size, line_height, tracking, weight }
    }

    /// `DisplayLarge`
    pub const DISPLAY_LARGE: TypeStyle = style(57., 64., -0.25, 400);
    /// `DisplayMedium`
    pub const DISPLAY_MEDIUM: TypeStyle = style(45., 52., 0., 400);
    /// `DisplaySmall`
    pub const DISPLAY_SMALL: TypeStyle = style(36., 44., 0., 400);
    /// `HeadlineLarge`
    pub const HEADLINE_LARGE: TypeStyle = style(32., 40., 0., 400);
    /// `HeadlineMedium`
    pub const HEADLINE_MEDIUM: TypeStyle = style(28., 36., 0., 400);
    /// `HeadlineSmall`
    pub const HEADLINE_SMALL: TypeStyle = style(24., 32., 0., 400);
    /// `TitleLarge`
    pub const TITLE_LARGE: TypeStyle = style(22., 28., 0., 400);
    /// `TitleMedium`
    pub const TITLE_MEDIUM: TypeStyle = style(16., 24., 0.15, 500);
    /// `TitleSmall`
    pub const TITLE_SMALL: TypeStyle = style(14., 20., 0.1, 500);
    /// `BodyLarge`
    pub const BODY_LARGE: TypeStyle = style(16., 24., 0.5, 400);
    /// `BodyMedium`
    pub const BODY_MEDIUM: TypeStyle = style(14., 20., 0.25, 400);
    /// `BodySmall`
    pub const BODY_SMALL: TypeStyle = style(12., 16., 0.4, 400);
    /// `LabelLarge`
    pub const LABEL_LARGE: TypeStyle = style(14., 20., 0.1, 500);
    /// `LabelMedium`
    pub const LABEL_MEDIUM: TypeStyle = style(12., 16., 0.5, 500);
    /// `LabelSmall`
    pub const LABEL_SMALL: TypeStyle = style(11., 16., 0.5, 500);
}

/// How strongly each state shows. Source: the `StateLayerTokens` file in Google's Jetpack Compose code.
pub mod state {
    /// `HoverOpacity`
    pub const HOVER_OPACITY: f32 = 0.08;
    /// `FocusOpacity`
    pub const FOCUS_OPACITY: f32 = 0.1;
    /// `PressedOpacity`
    pub const PRESSED_OPACITY: f32 = 0.1;
    /// `DraggedOpacity`
    pub const DRAGGED_OPACITY: f32 = 0.16;
    /// `DisabledOpacity`
    pub const DISABLED_OPACITY: f32 = 0.38;
}

/// The area you can press. Source: Material's accessibility guidance, which asks for at least 48 by 48 dp.
pub mod target {
    /// The smallest touch target Material allows.
    pub const MINIMUM: f32 = 48.;
}
