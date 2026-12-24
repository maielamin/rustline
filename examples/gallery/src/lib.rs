//! Every component Rustline has tokens for, in every state Material defines, so a designer can
//! review each one on screen. Every size comes from `rustline_design`. The colours are our own.

use gpui::{Context, Div, FontWeight, Hsla, Window, div, prelude::*, px, rgb, rgba};
use rustline_design::component::{button_filled, button_small};
use rustline_design::reference::{SPACE_300, SPACE_400, SPACE_600};
use rustline_design::system::{Corner, TypeStyle, state, target, typescale};

/// The window, in pixels.
pub const WIDTH: f32 = 960.;
pub const HEIGHT: f32 = 480.;

/// Our colours: ink on paper, as in the one-button example.
pub const PAPER: u32 = 0xf5f5f7;
pub const INK: u32 = 0x1d1d1f;
pub const ON_INK: u32 = 0xffffff;

/// Material's interaction states, in the order its documentation shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Enabled,
    Hovered,
    Focused,
    Pressed,
    Disabled,
}

impl State {
    pub const ALL: [State; 5] =
        [State::Enabled, State::Hovered, State::Focused, State::Pressed, State::Disabled];

    pub fn name(self) -> &'static str {
        match self {
            State::Enabled => "Enabled",
            State::Hovered => "Hovered",
            State::Focused => "Focused",
            State::Pressed => "Pressed",
            State::Disabled => "Disabled",
        }
    }

    /// How strong the state layer is, from Material's state tokens. None for no layer.
    pub fn layer_opacity(self) -> Option<f32> {
        match self {
            State::Enabled | State::Disabled => None,
            State::Hovered => Some(state::HOVER_OPACITY),
            State::Focused => Some(state::FOCUS_OPACITY),
            State::Pressed => Some(state::PRESSED_OPACITY),
        }
    }
}

/// A colour at a Material opacity.
fn tint(hex: u32, opacity: f32) -> Hsla {
    rgba((hex << 8) | (opacity * 255.).round() as u32).into()
}

fn shaped(element: Div, corner: Corner) -> Div {
    match corner {
        Corner::Full => element.rounded_full(),
        Corner::Radius(radius) => element.rounded(px(radius)),
    }
}

fn typed(element: Div, style: TypeStyle) -> Div {
    element
        .text_size(px(style.size))
        .line_height(px(style.line_height))
        .font_weight(FontWeight(style.weight as f32))
}

/// A small filled button in one state, built only from its tokens.
pub fn small_button(label: &'static str, state: State) -> Div {
    let shape = match state {
        State::Pressed => button_small::PRESSED_CONTAINER_SHAPE,
        _ => button_small::CONTAINER_SHAPE_ROUND,
    };
    let (fill, text) = match state {
        State::Disabled => (
            tint(INK, button_filled::DISABLED_CONTAINER_OPACITY),
            tint(INK, button_filled::DISABLED_LABEL_TEXT_OPACITY),
        ),
        _ => (rgb(INK).into(), rgb(ON_INK).into()),
    };
    let mut container = shaped(div(), shape)
        .relative()
        .h(px(button_small::CONTAINER_HEIGHT))
        .pl(px(button_small::LEADING_SPACE))
        .pr(px(button_small::TRAILING_SPACE))
        .flex()
        .items_center()
        .justify_center()
        .bg(fill)
        .text_color(text)
        .child(label);
    container = typed(container, button_small::LABEL_TEXT);
    if let Some(opacity) = state.layer_opacity() {
        // Material draws the state as a layer of the label colour over the container.
        container =
            container.child(shaped(div(), shape).absolute().inset_0().bg(tint(ON_INK, opacity)));
    }
    // The area you can press is taller than the button you can see.
    div().h(px(target::MINIMUM)).flex().items_center().child(container)
}

/// One component in every state, each with its name underneath.
fn row(title: &'static str, make: impl Fn(State) -> Div) -> Div {
    let caption = |text: &'static str| {
        typed(div(), typescale::BODY_SMALL).text_color(tint(INK, 0.6)).child(text)
    };
    let states = State::ALL.map(|state| {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(SPACE_300))
            .child(make(state))
            .child(caption(state.name()))
    });
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_300))
        .child(typed(div(), typescale::TITLE_SMALL).text_color(rgb(INK)).child(title))
        .child(div().flex().gap(px(SPACE_400)).children(states))
}

pub struct Gallery;

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(SPACE_600))
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .bg(rgb(PAPER))
            .child(row("Button, small", |state| small_button("Save changes", state)))
    }
}
