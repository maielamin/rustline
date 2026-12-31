//! Every component Rustline has tokens for, in every state Material defines, so a designer can
//! review each one on screen. Every size comes from `rustline_design`. The colours are our own.

use std::borrow::Cow;

use gpui::{
    AssetSource, BoxShadow, Context, Div, FocusHandle, FontWeight, Hsla, KeyDownEvent, LineCap,
    PathBuilder, PathStyle, Rgba, SharedString, StrokeOptions, Window, canvas, div, hsla, point,
    prelude::*, px, rgb, svg,
};
use rustline_design::component::{
    app_bar_small as app_bar, badge, button_filled, button_group_connected as connected,
    button_group_standard as standard, button_small, button_text, card_elevated, card_filled,
    card_outlined, checkbox, circular_progress_indicator as circular,
    combobox_outlined as combobox, date_input_modal as date_input, date_picker_modal as picker,
    dialog, divider, icon, linear_progress_indicator as linear, list, loading_indicator as loading,
    menu, navigation_bar as bar, navigation_drawer as drawer, radio_button as radio,
    search_bar as search, segmented_button as segmented, snackbar, switch, tabs,
    text_field as field, tooltip,
};
use rustline_design::reference::{SPACE_50, SPACE_100, SPACE_150, SPACE_300, SPACE_400, SPACE_600};
use rustline_design::system::{Corner, TypeStyle, elevation, state, target, typescale};

/// The gallery, in pixels. The Rustline panel sits beside it, as in the one-button app.
pub const WIDTH: f32 = 960.;
pub const HEIGHT: f32 = 672.;
/// GPUI's inspector pane, which holds the Rustline panel, is 30 rem wide.
pub const PANEL: f32 = 480.;

/// Our colours: ink on paper, as in the one-button example.
pub const PAPER: u32 = 0xf5f5f7;
pub const INK: u32 = 0x1d1d1f;
pub const ON_INK: u32 = 0xffffff;

/// The label the live button starts with.
pub const FIRST_LABEL: &str = "Save changes";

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

fn channels(hex: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((hex >> shift) & 0xff) as f32 / 255.)
}

/// A colour at a Material opacity over the paper.
fn tint(hex: u32, opacity: f32) -> Hsla {
    layered(PAPER, hex, opacity)
}

/// Material draws a state as a layer of one colour over another. This is the colour you see.
fn layered(base: u32, layer: u32, opacity: f32) -> Hsla {
    let [r, g, b] = channels(base)
        .iter()
        .zip(channels(layer))
        .map(|(under, over)| under * (1. - opacity) + over * opacity)
        .collect::<Vec<f32>>()
        .try_into()
        .unwrap();
    Rgba { r, g, b, a: 1. }.into()
}

fn shaped<T: Styled>(element: T, corner: Corner) -> T {
    match corner {
        Corner::Full => element.rounded_full(),
        Corner::Radius(radius) => element.rounded(px(radius)),
    }
}

fn typed<T: Styled>(element: T, style: TypeStyle) -> T {
    element
        .text_size(px(style.size))
        .line_height(px(style.line_height))
        .font_weight(FontWeight(style.weight as f32))
}

/// The small filled button's container, before any state is applied.
fn small_container<T: Styled>(element: T) -> T {
    let container = element
        .h(px(button_small::CONTAINER_HEIGHT))
        .pl(px(button_small::LEADING_SPACE))
        .pr(px(button_small::TRAILING_SPACE))
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(INK))
        .text_color(rgb(ON_INK));
    typed(shaped(container, button_small::CONTAINER_SHAPE_ROUND), button_small::LABEL_TEXT)
}

/// The area you can press is taller than the button you can see.
fn target(container: impl IntoElement) -> Div {
    div().h(px(target::MINIMUM)).flex().items_center().child(container)
}

/// A small filled button's container in one state, built only from its tokens.
fn small_in_state(label: &'static str, state: State) -> Div {
    let mut container = small_container(div()).relative().child(label);
    if state == State::Pressed {
        container = shaped(container, button_small::PRESSED_CONTAINER_SHAPE);
    }
    if state == State::Disabled {
        container = container
            .bg(tint(INK, button_filled::DISABLED_CONTAINER_OPACITY))
            .text_color(tint(INK, button_filled::DISABLED_LABEL_TEXT_OPACITY));
    }
    if let Some(opacity) = state.layer_opacity() {
        container = container.bg(layered(INK, ON_INK, opacity));
    }
    container
}

/// A small filled button fixed in one state, in the area you can press.
pub fn small_button(label: &'static str, state: State) -> Div {
    target(small_in_state(label, state))
}

/// The buttons in a group, and the width each gets so the group fits the page.
pub const GROUP_LABELS: [&str; 3] = ["Day", "Week", "Month"];

pub const GROUP_BUTTON_WIDTH: f32 = 80.;

/// A standard button group: three small buttons with Material's space between. When one is
/// pressed it grows by the token's share of its width, and its neighbours give that up between
/// them, as Google's `ButtonGroup.kt` does for a middle button.
pub fn standard_group(pressed: Option<usize>) -> Div {
    let width = GROUP_BUTTON_WIDTH;
    let growth = width * standard::PRESSED_ITEM_WIDTH_MULTIPLIER_PERCENT / 100.;
    let buttons = GROUP_LABELS.iter().enumerate().map(|(i, label)| {
        let (state, w) = match pressed {
            Some(p) if p == i => (State::Pressed, width + growth),
            Some(p) if p.abs_diff(i) == 1 => (State::Enabled, width - growth / 2.),
            _ => (State::Enabled, width),
        };
        small_in_state(label, state).w(px(w)).h(px(standard::CONTAINER_HEIGHT))
    });
    target(div().flex().gap(px(standard::BETWEEN_SPACE)).children(buttons))
}

/// What a button in a connected group is doing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Connected {
    Unselected,
    Selected,
    Pressed,
}

/// A connected button group: three buttons almost touching. The outer ends are fully round and
/// the corners between buttons are small, unless a button is selected, which rounds its inner
/// corners fully, or pressed, which rounds them less. Unselected buttons are tonal, our ink at
/// 12%, so the selected one reads as filled.
pub fn connected_group(doing: [Connected; 3]) -> Div {
    let height = connected::CONTAINER_HEIGHT;
    let outer = match connected::CONTAINER_SHAPE {
        Corner::Full => height / 2.,
        Corner::Radius(r) => r,
    };
    let buttons = GROUP_LABELS.iter().enumerate().map(|(i, label)| {
        let inner = match doing[i] {
            Connected::Unselected => connected::INNER_CORNER_CORNER_SIZE,
            Connected::Selected => {
                height * connected::SELECTED_INNER_CORNER_CORNER_SIZE_PERCENT / 100.
            }
            Connected::Pressed => connected::PRESSED_INNER_CORNER_CORNER_SIZE,
        };
        let (left, right) =
            (if i == 0 { outer } else { inner }, if i == 2 { outer } else { inner });
        let mut button = small_in_state(label, State::Enabled)
            .w(px(GROUP_BUTTON_WIDTH))
            .h(px(height))
            .rounded_l(px(left))
            .rounded_r(px(right));
        button = match doing[i] {
            Connected::Selected => button,
            Connected::Pressed => button.bg(layered(INK, ON_INK, state::PRESSED_OPACITY)),
            Connected::Unselected => button.bg(tint(INK, 0.12)).text_color(rgb(INK)),
        };
        button
    });
    target(div().flex().gap(px(connected::BETWEEN_SPACE)).children(buttons))
}

/// A component in every state, each with its name underneath.
fn states(make: impl Fn(State) -> Div) -> Div {
    captioned(State::ALL.map(|state| (make(state), state.name())))
}

/// A row of things, each with a caption underneath.
fn captioned(items: impl IntoIterator<Item = (Div, &'static str)>) -> Div {
    let items = items.into_iter().map(|(item, text)| {
        div().flex().flex_col().items_center().gap(px(SPACE_300)).child(item).child(caption(text))
    });
    // Bottoms level, so a badge standing proud of its icon does not push the others down.
    div().flex().items_end().gap(px(SPACE_400)).children(items)
}

/// The handle's white, which is not the page's paper so the test can tell them apart.
pub const SWITCH_HANDLE: u32 = 0xffffff;

/// The off track's grey, which stands 3 to 1 against the page and against the handle, and the
/// darker one under the pointer. The gallery's own: Material outlines the off track.
pub const SWITCH_OFF: u32 = 0x8a8a8f;
pub const SWITCH_OFF_HOVER: u32 = 0x6e6e73;

/// A switch: a 52 by 32 px pill track with a 24 px white handle, 4 px from the end when on and
/// from the start when off. On is ink and off is grey, with no outline. Under the pointer off
/// darkens towards on, and on lightens a little.
pub fn switch_(on: bool) -> Div {
    let track = shaped(div(), switch::TRACK_SHAPE)
        .w(px(switch::TRACK_WIDTH))
        .h(px(switch::TRACK_HEIGHT))
        .px(px(switch::THUMB_PADDING))
        .flex()
        .items_center();
    let track = if on {
        track
            .justify_end()
            .bg(rgb(INK))
            .hover(|style| style.bg(layered(INK, PAPER, state::HOVER_OPACITY)))
    } else {
        track.bg(rgb(SWITCH_OFF)).hover(|style| style.bg(rgb(SWITCH_OFF_HOVER)))
    };
    track.child(
        shaped(div(), switch::HANDLE_SHAPE)
            .size(px(switch::SELECTED_HANDLE_SIZE))
            .bg(rgb(SWITCH_HANDLE)),
    )
}

/// The text field's fill, its placeholder's grey, which stays readable on the fill, its corner and
/// its line under the pointer. The gallery's own: Material's fields start with a line.
pub const FIELD_FILL: u32 = 0xe5e5ea;
pub const FIELD_PLACEHOLDER: u32 = 0x5c5c61;
pub const FIELD_CORNER: f32 = 12.;
pub const FIELD_HOVER_LINE: u32 = 0x8e8e93;

/// Whether a form can be sent without the field. The label says which.
#[derive(Clone, Copy, PartialEq)]
pub enum Need {
    Required,
    Optional,
}

/// What is in the field.
#[derive(Clone, Copy, PartialEq)]
pub enum Entry {
    /// Nothing yet: an example, in grey.
    Placeholder(&'static str),
    /// A value being typed, with the caret after it and the line in ink.
    Selected(&'static str),
    /// A password as dots, with an eye that would show it.
    Hidden(&'static str),
    /// The same password readable, with a crossed-out eye that would hide it.
    Shown(&'static str),
}

/// The label above a field, with a star or "(optional)" after it.
fn field_label(label: &'static str, need: Need) -> Div {
    typed(div(), typescale::LABEL_LARGE)
        .flex()
        .gap(px(SPACE_50))
        .text_color(rgb(INK))
        .child(label)
        .child(match need {
            Need::Required => div().child("*"),
            Need::Optional => div().text_color(rgb(TAB_UNSELECTED)).child("(optional)"),
        })
}

/// The field itself: the fill, and the line that is unseen at rest, grey under the pointer and
/// ink when selected.
fn field_box(selected: bool) -> Div {
    typed(div(), field::INPUT_FONT)
        .w(px(field::MIN_WIDTH))
        .h(px(field::MIN_HEIGHT))
        .rounded(px(FIELD_CORNER))
        .bg(rgb(FIELD_FILL))
        .border(px(field::FOCUSED_THICKNESS_DRAWN))
        .border_color(rgb(if selected { INK } else { FIELD_FILL }))
        .when(!selected, |field| field.hover(|style| style.border_color(rgb(FIELD_HOVER_LINE))))
        .flex()
        .items_center()
}

/// A text field 280 by 56 px under its label. At rest it is a soft fill with no line. The pointer
/// brings a grey line round it and selecting it turns that line ink, so each state leads into the
/// next. The line's 2 px are always there, in the fill's colour at rest, so nothing moves.
pub fn text_field(label: &'static str, need: Need, entry: Entry) -> Div {
    let selected = matches!(entry, Entry::Selected(_));
    let (text, colour) = match entry {
        Entry::Placeholder(text) => (text.to_string(), FIELD_PLACEHOLDER),
        Entry::Selected(text) | Entry::Shown(text) => (text.to_string(), INK),
        Entry::Hidden(text) => ("\u{2022}".repeat(text.chars().count()), INK),
    };
    let eye = match entry {
        Entry::Hidden(_) => Some("icons/visibility.svg"),
        Entry::Shown(_) => Some("icons/visibility_off.svg"),
        _ => None,
    };
    let line = field::FOCUSED_THICKNESS_DRAWN;
    let field = field_box(selected)
        .pl(px(field::PADDING - line))
        .text_color(rgb(colour))
        .child(text)
        .when(selected, |field| {
            field.child(div().w(px(2.)).h(px(field::INPUT_FONT.line_height)).bg(rgb(INK)))
        })
        .children(eye.map(|path| {
            // A 40 px round state layer; the 24 px eye sits 12 px from the field's end.
            div()
                .ml_auto()
                .mr(px(SPACE_50 - line))
                .size(px(radio::STATE_LAYER_SIZE))
                .rounded_full()
                .hover(|style| style.bg(layered(FIELD_FILL, INK, state::HOVER_OPACITY)))
                .flex()
                .items_center()
                .justify_center()
                .child(svg().path(path).size(px(field::TRAILING_ICON_SIZE)).text_color(rgb(INK)))
        }));
    div()
        .flex()
        .flex_col()
        .gap(px(field::ABOVE_LABEL_PADDING))
        .child(field_label(label, need))
        .child(field)
}

/// The countries in the phone field's list, the first one chosen.
pub const COUNTRIES: [(&str, &str, &str); 3] =
    [("GB", "United Kingdom", "+44"), ("US", "United States", "+1"), ("IN", "India", "+91")];

/// The line between the country code and the number.
pub const FIELD_DIVIDER: u32 = 0xb8b8bd;

/// A phone field: a country code selector, a short line, then the number. Open, the field has its
/// ink line, the arrow points up and the countries are listed below, the chosen one filled.
pub fn phone_field(open: bool) -> Div {
    let line = field::FOCUSED_THICKNESS_DRAWN;
    let (country, _, code) = COUNTRIES[0];
    // 4 px inside the field, so its corners are 4 px tighter, and its text is 16 px in like the
    // other fields'.
    let selector = div()
        .ml(px(SPACE_50 - line))
        .h(px(radio::STATE_LAYER_SIZE))
        .pl(px(field::PADDING - SPACE_50))
        .pr(px(SPACE_50))
        .rounded(px(FIELD_CORNER - SPACE_50))
        .hover(|style| style.bg(layered(FIELD_FILL, INK, state::HOVER_OPACITY)))
        .flex()
        .items_center()
        .text_color(rgb(INK))
        .child(format!("{country} {code}"))
        .child(
            svg()
                .path(if open { "icons/arrow_drop_up.svg" } else { "icons/arrow_drop_down.svg" })
                .size(px(field::TRAILING_ICON_SIZE))
                .text_color(rgb(INK)),
        );
    let field = field_box(open)
        .child(selector)
        .child(div().ml(px(SPACE_50)).w(px(1.)).h(px(24.)).bg(rgb(FIELD_DIVIDER)))
        .child(div().ml(px(12.)).text_color(rgb(FIELD_PLACEHOLDER)).child("20 7946 0000"));
    // The rows stand 8 px inside the list all round, so their tints clear its round corners.
    let items = COUNTRIES.iter().enumerate().map(|(i, (_, name, code))| {
        let under = if i == 0 { FIELD_FILL } else { 0xffffff };
        typed(div(), field::INPUT_FONT)
            .h(px(combobox::MENU_ITEM_HEIGHT))
            .px(px(combobox::MENU_ITEM_HORIZONTAL_PADDING - combobox::MENU_VERTICAL_PADDING))
            .rounded(px(FIELD_CORNER - SPACE_50))
            .bg(rgb(under))
            .hover(move |style| style.bg(layered(under, INK, state::HOVER_OPACITY)))
            .flex()
            .items_center()
            .justify_between()
            .text_color(rgb(INK))
            .child(*name)
            .child(div().text_color(rgb(FIELD_PLACEHOLDER)).child(*code))
    });
    let menu = div()
        .absolute()
        .top(px(field::MIN_HEIGHT + SPACE_50))
        .left_0()
        .w(px(field::MIN_WIDTH))
        .p(px(combobox::MENU_VERTICAL_PADDING))
        .rounded(px(FIELD_CORNER))
        .bg(rgb(0xffffff))
        .shadow(shadows(combobox::MENU_CONTAINER_ELEVATION))
        .flex()
        .flex_col()
        .children(items);
    div()
        .flex()
        .flex_col()
        .gap(px(field::ABOVE_LABEL_PADDING))
        .child(field_label("Phone", Need::Optional))
        .child(div().relative().child(field).when(open, |field| field.child(menu)))
}

/// The tabs, the row's width in the gallery, the unselected label's grey and the divider's.
pub const TABS: [&str; 3] = ["Flights", "Hotels", "Cars"];

pub const TAB_ROW_WIDTH: f32 = 360.;

pub const TAB_UNSELECTED: u32 = 0x6e6e73;

pub const TAB_DIVIDER: u32 = 0xc7c7cc;

/// The line under a tab the pointer is on: between the divider's grey and the selected ink.
pub const TAB_HOVER_LINE: u32 = 0x8e8e93;

/// A tab row 360 px wide with three tabs sharing it and the first selected, over a 1 px
/// divider. Primary: a 3 px indicator as wide as the label, its top corners rounded 3 px.
/// Secondary: a 2 px indicator as wide as the tab. The pointer on another tab shows a step towards
/// selected: its label turns ink and the same indicator appears in grey.
pub fn tab_row(primary: bool) -> Div {
    let tabs_ = TABS.iter().enumerate().map(|(i, label)| {
        let selected = i == 0;
        let group = format!("tab-{primary}-{i}");
        let line = div().absolute().bottom_0().left_0().right_0();
        let line = if primary {
            line.h(px(tabs::PRIMARY_ACTIVE_INDICATOR_HEIGHT))
                .rounded_t(px(tabs::PRIMARY_ACTIVE_INDICATOR_CORNER))
        } else {
            line.h(px(tabs::SECONDARY_ACTIVE_INDICATOR_HEIGHT))
        };
        let line = if selected {
            line.bg(rgb(INK))
        } else {
            line.group_hover(group.clone(), |style| style.bg(rgb(TAB_HOVER_LINE)))
        };
        // GPUI settles a text's colour before it knows where the pointer is, so a hover cannot
        // change it. It can change what shows: an ink label lies over the grey one, unseen until
        // then.
        let typed_label =
            |colour| typed(div(), tabs::LABEL_TEXT_FONT).text_color(rgb(colour)).child(*label);
        let (text, ink_text) = if selected {
            (typed_label(INK), None)
        } else {
            let ink = div().absolute().inset_0().flex().items_center().child(typed_label(INK));
            (
                typed_label(TAB_UNSELECTED).group_hover(group.clone(), |style| style.opacity(0.)),
                Some(ink.opacity(0.).group_hover(group.clone(), |style| style.opacity(1.))),
            )
        };
        // Primary's indicator is as wide as the label, secondary's as wide as the tab.
        let (under_label, under_tab) =
            if primary { (Some(line), None) } else { (None, Some(line)) };
        div()
            .group(group)
            .relative()
            .flex_1()
            .h(px(tabs::CONTAINER_HEIGHT))
            .px(px(tabs::HORIZONTAL_TEXT_PADDING))
            .flex()
            .justify_center()
            .child(
                div()
                    .relative()
                    .h_full()
                    .flex()
                    .items_center()
                    .child(text)
                    .children(ink_text)
                    .children(under_label),
            )
            .children(under_tab)
    });
    shaped(div(), tabs::CONTAINER_SHAPE)
        .relative()
        .w(px(TAB_ROW_WIDTH))
        .h(px(tabs::CONTAINER_HEIGHT))
        .child(div().absolute().bottom_0().left_0().right_0().h(px(1.)).bg(rgb(TAB_DIVIDER)))
        .child(div().flex().h_full().children(tabs_))
}

/// The slider's value, its width in the gallery, and the inactive track's grey.
pub const SLIDER_VALUE: f32 = 0.6;

pub const SLIDER_WIDTH: f32 = 240.;

pub const SLIDER_TRACK: u32 = 0xc7c7cc;

/// The slider's round knob and its thin track: the gallery's own, not Material's.
pub const SLIDER_KNOB: f32 = 20.;
pub const SLIDER_THICKNESS: f32 = 4.;

/// A continuous slider at 60 per cent: a thin track, ink up to a round knob and grey after it. The
/// knob stays inside the track's ends, so at 0 and at 100 per cent it lines up with them. Under
/// the pointer it gains the 40 px round state layer that Radio button has.
pub fn continuous_slider() -> Div {
    let layer = radio::STATE_LAYER_SIZE;
    let centre = SLIDER_KNOB / 2. + SLIDER_VALUE * (SLIDER_WIDTH - SLIDER_KNOB);
    let part = || {
        div()
            .absolute()
            .top(px((layer - SLIDER_THICKNESS) / 2.))
            .h(px(SLIDER_THICKNESS))
            .rounded(px(SLIDER_THICKNESS / 2.))
    };
    div()
        .relative()
        .w(px(SLIDER_WIDTH))
        .h(px(layer))
        // The state layer lies under the track, so the track still shows through it.
        .child(
            div()
                .absolute()
                .left(px(centre - layer / 2.))
                .size(px(layer))
                .rounded_full()
                .hover(|style| style.bg(tint(INK, state::HOVER_OPACITY))),
        )
        .child(part().left(px(centre)).right_0().bg(rgb(SLIDER_TRACK)))
        .child(part().left_0().w(px(centre)).bg(rgb(INK)))
        .child(
            div()
                .absolute()
                .left(px(centre - SLIDER_KNOB / 2.))
                .top(px((layer - SLIDER_KNOB) / 2.))
                .size(px(SLIDER_KNOB))
                .rounded_full()
                .bg(rgb(INK)),
        )
}

/// The divider's grey, the horizontal one's length and the vertical one's height.
pub const DIVIDER: u32 = 0xc7c7cc;

pub const DIVIDER_LENGTH: f32 = 360.;

pub const DIVIDER_HEIGHT: f32 = 56.;

/// A horizontal divider: 1 px tall, 360 px across.
pub fn horizontal_divider() -> Div {
    div().w(px(DIVIDER_LENGTH)).h(px(divider::THICKNESS)).bg(rgb(DIVIDER))
}

/// A vertical divider: 1 px wide, 56 px down, the height of a list item.
pub fn vertical_divider() -> Div {
    div().w(px(divider::THICKNESS)).h(px(DIVIDER_HEIGHT)).bg(rgb(DIVIDER))
}

/// The segments, and the selected one's fill.
pub const SEGMENTS: [&str; 3] = ["Day", "Week", "Month"];

pub const SEGMENT_SELECTED: u32 = 0xe5e5ea;

/// The labels of the segments not selected.
pub const SEGMENT_LABEL: u32 = 0x6e6e73;

/// The soft form's track, its raised segment, its darker grey label, which stays readable on the
/// track, and the space round the raised segment. All ours, not Material's.
pub const SEGMENT_TRACK: u32 = 0xe5e5ea;
pub const SEGMENT_RAISED: u32 = 0xffffff;
pub const SEGMENT_TRACK_LABEL: u32 = 0x5c5c61;
pub const SEGMENT_INSET: f32 = 4.;

/// A segment's label in Label Large: ink when selected, grey when not.
fn segment_label(label: &'static str, selected: bool) -> Div {
    typed(div(), segmented::LABEL_TEXT_FONT)
        .text_color(rgb(if selected { INK } else { SEGMENT_LABEL }))
        .child(label)
}

/// One outlined segment: 40 px tall with a 1 px outline, 12 px of padding either side, and when
/// selected a light fill. Segments after the first pull back 1 px so neighbours share one line,
/// as Compose does.
fn segment(label: &'static str, selected: bool, first: bool, last: bool) -> Div {
    let radius = segmented::CONTAINER_HEIGHT / 2.;
    let mut cell = div()
        .h(px(segmented::CONTAINER_HEIGHT))
        .px(px(segmented::CONTENT_HORIZONTAL_PADDING))
        .border(px(segmented::OUTLINE_WIDTH))
        .border_color(rgb(INK))
        .flex()
        .items_center();
    if first {
        cell = cell.rounded_l(px(radius));
    } else {
        cell = cell.ml(px(-segmented::OUTLINE_WIDTH));
    }
    if last {
        cell = cell.rounded_r(px(radius));
    }
    // The state layer is the segment's own fill, so at the ends it keeps the round corners.
    let under = if selected { SEGMENT_SELECTED } else { PAPER };
    cell.bg(rgb(under))
        .hover(move |style| style.bg(layered(under, INK, state::HOVER_OPACITY)))
        .child(segment_label(label, selected))
}

/// The segmented button: three segments in one pill, the first selected.
pub fn segmented_button() -> Div {
    let last = SEGMENTS.len() - 1;
    div().flex().children(
        SEGMENTS.iter().enumerate().map(|(i, label)| segment(label, i == 0, i == 0, i == last)),
    )
}

/// The raised segment's shadow. Material's level 1 is heavier and spills past the 4 px of track.
fn soft_shadow() -> BoxShadow {
    BoxShadow {
        color: hsla(0., 0., 0., 0.12),
        offset: point(px(0.), px(1.)),
        blur_radius: px(2.),
        spread_radius: px(0.),
        inset: false,
    }
}

/// The soft segmented control: the same height, padding and labels on a grey track with no
/// outline, the selected segment a white pill raised on it. Under the pointer a segment gains the
/// 8 per cent state layer in that same pill shape.
pub fn segmented_soft() -> Div {
    let height = segmented::CONTAINER_HEIGHT - 2. * SEGMENT_INSET;
    div()
        .h(px(segmented::CONTAINER_HEIGHT))
        .p(px(SEGMENT_INSET))
        .rounded(px(segmented::CONTAINER_HEIGHT / 2.))
        .bg(rgb(SEGMENT_TRACK))
        .flex()
        .children(SEGMENTS.iter().enumerate().map(|(i, label)| {
            let selected = i == 0;
            let under = if selected { SEGMENT_RAISED } else { SEGMENT_TRACK };
            typed(div(), segmented::LABEL_TEXT_FONT)
                .h(px(height))
                .px(px(segmented::CONTENT_HORIZONTAL_PADDING))
                .rounded(px(height / 2.))
                .flex()
                .items_center()
                .text_color(rgb(if selected { INK } else { SEGMENT_TRACK_LABEL }))
                // Only the raised segment has a fill at rest, so its shadow is not cut off beside it.
                .when(selected, |pill| pill.bg(rgb(under)).shadow(vec![soft_shadow()]))
                .hover(move |style| style.bg(layered(under, INK, state::HOVER_OPACITY)))
                .child(*label)
        }))
}

/// The search bar's surface, its hint, and the avatar's grey.
pub const SEARCH_SURFACE: u32 = 0xffffff;

pub const SEARCH_HINT: &str = "Search";

pub const SEARCH_HINT_INK: u32 = 0x6e6e73;

pub const SEARCH_AVATAR: u32 = 0xc7c7cc;

/// The search bar at rest, at its minimum width: a round 360 by 56 px field with the search
/// icon 16 px in, the hint 16 px after it, and a 30 px avatar 16 px from the end. The code
/// draws it at level 0 by default, so there is no shadow.
pub fn search_bar() -> Div {
    shaped(div(), search::CONTAINER_SHAPE)
        .w(px(search::MIN_WIDTH))
        .h(px(search::CONTAINER_HEIGHT))
        .bg(rgb(SEARCH_SURFACE))
        .flex()
        .items_center()
        .pl(px(search::LEADING_SPACE))
        .pr(px(search::TRAILING_SPACE))
        .child(svg().path("icons/search.svg").size(px(search::ICON_SIZE)).text_color(rgb(INK)))
        .child(
            typed(div(), search::SUPPORTING_TEXT_FONT)
                .flex_1()
                .ml(px(search::LEADING_ICON_LABEL_SPACE))
                .mr(px(search::LABEL_TRAILING_ICON_SPACE))
                .text_color(rgb(SEARCH_HINT_INK))
                .child(SEARCH_HINT),
        )
        .child(
            shaped(div(), search::AVATAR_SHAPE)
                .size(px(search::AVATAR_SIZE))
                .bg(rgb(SEARCH_AVATAR)),
        )
}

/// A radio button in its 40 px state layer: a 20 px ring with a 2 px line, and a 10 px dot
/// inside when it is the one chosen. The layer is clear at rest and tints on hover.
pub fn radio_button(selected: bool) -> Div {
    let mut ring = div()
        .size(px(radio::ICON_SIZE))
        .rounded_full()
        .border(px(radio::STROKE_WIDTH))
        .border_color(rgb(INK))
        .flex()
        .items_center()
        .justify_center();
    if selected {
        ring = ring.child(div().size(px(radio::DRAWN_DOT_SIZE)).rounded_full().bg(rgb(INK)));
    }
    div()
        .size(px(radio::STATE_LAYER_SIZE))
        .rounded_full()
        .hover(|style| style.bg(tint(INK, state::HOVER_OPACITY)))
        .flex()
        .items_center()
        .justify_center()
        .child(ring)
}

/// The progress shown, and the track's grey.
pub const PROGRESS: f32 = 0.6;

pub const TRACK: u32 = 0xc7c7cc;

/// A circular progress indicator of the given diameter: the active arc in ink from the top,
/// clockwise, a gap, the track in grey, and a gap back to the top. Both arcs are 4 px thick with
/// round ends, and run along the circle 2 px inside the edge.
pub fn circular_indicator(diameter: f32) -> Div {
    let radius = diameter / 2. - circular::ACTIVE_THICKNESS / 2.;
    div().size(px(diameter)).child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let centre = bounds.center();
                let on_ring = |degrees: f32| {
                    let a = degrees.to_radians();
                    point(centre.x + px(radius * a.cos()), centre.y + px(radius * a.sin()))
                };
                let gap = circular::gap_degrees(diameter);
                let active = 360. * PROGRESS;
                let arcs = [
                    (-90., -90. + active, circular::ACTIVE_THICKNESS, INK),
                    (-90. + active + gap, 270. - gap, circular::TRACK_THICKNESS, TRACK),
                ];
                for (from, to, thickness, colour) in arcs {
                    let mut path = round_stroke(thickness);
                    path.move_to(on_ring(from));
                    path.arc_to(
                        point(px(radius), px(radius)),
                        px(0.),
                        to - from > 180.,
                        true,
                        on_ring(to),
                    );
                    if let Ok(path) = path.build() {
                        window.paint_path(path, rgb(colour));
                    }
                }
            },
        )
        .size_full(),
    )
}

/// The loading indicator: a 38 px ring as thick as the others. It has no value to show, so its
/// line fades clockwise from ink at the top to nothing.
pub fn loading_indicator() -> Div {
    const STEPS: usize = 120;
    let radius = (loading::ACTIVE_SIZE - circular::ACTIVE_THICKNESS) / 2.;
    let turn = 360. - circular::gap_degrees(loading::ACTIVE_SIZE);
    div().size(px(loading::ACTIVE_SIZE)).child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let centre = bounds.center();
                let on_ring = |step: usize| {
                    let a = (turn * step as f32 / STEPS as f32 - 90.).to_radians();
                    point(centre.x + px(radius * a.cos()), centre.y + px(radius * a.sin()))
                };
                // Palest first, so each darker step lies over the end of the one after it.
                for step in (0..STEPS).rev() {
                    let mut path = round_stroke(circular::ACTIVE_THICKNESS);
                    path.move_to(on_ring(step));
                    path.line_to(on_ring(step + 1));
                    if let Ok(path) = path.build() {
                        let part = step as f32 / (STEPS - 1) as f32;
                        window.paint_path(path, rgb(between(INK, PAPER, part)));
                    }
                }
            },
        )
        .size_full(),
    )
}

/// A line with round ends.
fn round_stroke(thickness: f32) -> PathBuilder {
    PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: thickness,
        line_cap: LineCap::Round,
        ..Default::default()
    }))
}

/// The colour part of the way from one to another: 0 is the first, 1 the second.
fn between(from: u32, to: u32, part: f32) -> u32 {
    [16, 8, 0].iter().fold(0, |colour, shift| {
        let (a, b) = ((from >> shift & 0xff) as f32, (to >> shift & 0xff) as f32);
        colour | ((a + (b - a) * part).round() as u32) << shift
    })
}

/// A linear progress indicator at the given height: the active part in ink, a 4 px gap, and the
/// track in grey to the end, with the 4 px stop dot on top of it, all with round ends.
pub fn linear_indicator(height: f32) -> Div {
    let (active, track) = linear::active_and_track(PROGRESS);
    div()
        .relative()
        .w(px(linear::WIDTH))
        .h(px(height))
        .flex()
        .justify_between()
        .child(div().rounded_full().w(px(active)).h(px(height)).bg(rgb(INK)))
        .child(div().rounded_full().w(px(track)).h(px(height)).bg(rgb(TRACK)))
        .child(
            div()
                .absolute()
                .right(px(linear::stop_inset(height)))
                .top(px((height - linear::STOP_SIZE) / 2.))
                .rounded_full()
                .size(px(linear::STOP_SIZE))
                .bg(rgb(INK)),
        )
}

/// The list's surface, its width on the page, and the grey of a picture that is not there.
pub const LIST_SURFACE: u32 = 0xffffff;

pub const LIST_WIDTH: f32 = 360.;

pub const LIST_IMAGE: u32 = 0xc7c7cc;

/// A list item's text column: an overline, the label, and supporting text, whichever are given.
fn list_text(
    overline: Option<&'static str>,
    label: &'static str,
    supporting: Option<&'static str>,
) -> Div {
    let mut column = div().flex_1().flex().flex_col();
    if let Some(overline) = overline {
        column = column.child(
            typed(div(), list::ITEM_OVERLINE_FONT).text_color(tint(INK, 0.6)).child(overline),
        );
    }
    column =
        column.child(typed(div(), list::ITEM_LABEL_TEXT_FONT).text_color(rgb(INK)).child(label));
    if let Some(supporting) = supporting {
        column = column.child(
            typed(div(), list::ITEM_SUPPORTING_TEXT_FONT)
                .text_color(tint(INK, 0.6))
                .child(supporting),
        );
    }
    column
}

/// Where an item stands in its list.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    First,
    Middle,
    Last,
}

/// One item: its height for its lines, 16 px at either end, 12 px between the parts, and a
/// divider along its foot, 16 px in from each side, drawn as its own bottom edge.
fn list_item(height: f32, leading: Div, text: Div, trailing: Div, place: Place) -> Div {
    let Corner::Radius(corner) = list::CONTAINER_SHAPE else { unreachable!() };
    let mut row = div()
        .h(px(height))
        .flex()
        .items_center()
        .pl(px(list::ITEM_LEADING_SPACE))
        .pr(px(list::ITEM_TRAILING_SPACE))
        .gap(px(list::ITEM_BETWEEN_SPACE))
        .child(leading)
        .child(text)
        .child(trailing)
        .hover(|style| style.bg(layered(LIST_SURFACE, INK, state::HOVER_OPACITY)));
    // An item is square; at the ends of the list its hover follows the list's own corners.
    if place == Place::First {
        row = row.rounded_t(px(corner));
    }
    if place == Place::Last {
        return row.rounded_b(px(corner));
    }
    let divider = div()
        .absolute()
        .bottom(px(0.))
        .left(px(list::DIVIDER_LEADING_SPACE))
        .right(px(list::DIVIDER_TRAILING_SPACE))
        .h(px(1.))
        .bg(tint(INK, 0.12));
    div().relative().child(row).child(divider)
}

/// A list of three items, one for each height: an icon and a label; an avatar, a label and
/// supporting text; a picture, an overline, a label and supporting text.
pub fn list_of_three() -> Div {
    let icon = |path: &'static str, size: f32| {
        div().child(svg().path(path).size(px(size)).text_color(rgb(INK)))
    };
    let avatar = shaped(div(), list::ITEM_LEADING_AVATAR_SHAPE)
        .size(px(list::ITEM_LEADING_AVATAR_SIZE))
        .bg(rgb(INK))
        .flex()
        .items_center()
        .justify_center()
        .child(
            typed(div(), list::ITEM_LEADING_AVATAR_LABEL_FONT)
                .text_color(rgb(LIST_SURFACE))
                .child("A"),
        );
    let image = shaped(div(), list::ITEM_LEADING_IMAGE_SHAPE)
        .w(px(list::ITEM_LEADING_IMAGE_WIDTH))
        .h(px(list::ITEM_LEADING_IMAGE_HEIGHT))
        .bg(rgb(LIST_IMAGE));
    let time = typed(div(), list::ITEM_TRAILING_SUPPORTING_TEXT_FONT)
        .text_color(tint(INK, 0.6))
        .child("10:42");
    shaped(div(), list::CONTAINER_SHAPE)
        .w(px(LIST_WIDTH))
        .bg(rgb(LIST_SURFACE))
        .flex()
        .flex_col()
        .child(list_item(
            list::ITEM_ONE_LINE_CONTAINER_HEIGHT,
            icon("icons/inbox.svg", list::ITEM_LEADING_ICON_SIZE),
            list_text(None, "Inbox", None),
            icon("icons/chevron_right.svg", list::ITEM_TRAILING_ICON_SIZE),
            Place::First,
        ))
        .child(list_item(
            list::ITEM_TWO_LINE_CONTAINER_HEIGHT,
            avatar,
            list_text(None, "Ana", Some("Sent you the plans")),
            time,
            Place::Middle,
        ))
        .child(list_item(
            list::ITEM_THREE_LINE_CONTAINER_HEIGHT,
            image,
            list_text(Some("Album"), "Harbour at dusk", Some("Twelve photos")),
            icon("icons/chevron_right.svg", list::ITEM_TRAILING_ICON_SIZE),
            Place::Last,
        ))
}

/// The symbols the Icon page shows, each at the token size.
pub const ICON_SYMBOLS: [(&str, &str); 4] = [
    ("Home", "icons/home.svg"),
    ("Settings", "icons/settings.svg"),
    ("Favourite", "icons/favorite.svg"),
    ("Notifications", "icons/notifications.svg"),
];

/// The checkbox's 18 px, then the sizes Google draws each symbol at. Google has no 18 px file, so
/// that one is the 24 px file scaled down, as in the checkbox. The others each have their own file,
/// because the lines are drawn thinner for their size as the symbol grows; stretching the 24 px one
/// would make them heavy.
pub const ICON_SIZES: [(f32, &str, &str); 5] = [
    (checkbox::ICON_SIZE, "18 px, in checkbox", "icons/home.svg"),
    (20., "20 px", "icons/home_20.svg"),
    (icon::SIZE, "24 px, default", "icons/home.svg"),
    (40., "40 px", "icons/home_40.svg"),
    (48., "48 px", "icons/home_48.svg"),
];

/// One symbol in ink, at the size its file is drawn for.
pub fn symbol(path: &'static str, size: f32) -> Div {
    div().child(svg().path(path).size(px(size)).text_color(rgb(INK)))
}

/// A checkbox fixed in one state, built only from its tokens: the 18 px box inside its 40 px
/// round state layer, which shows only when the state has a layer.
pub fn checkbox(selected: bool, state: State) -> Div {
    let disabled = state == State::Disabled;
    let mut layer =
        div().size(px(checkbox::STATE_LAYER_SIZE)).flex().items_center().justify_center();
    layer = shaped(layer, checkbox::STATE_LAYER_SHAPE);
    if let Some(opacity) = state.layer_opacity() {
        layer = layer.bg(tint(INK, opacity));
    }
    let container = shaped(div().size(px(checkbox::CONTAINER_SIZE)), checkbox::CONTAINER_SHAPE);
    let container = if selected {
        let fill = if disabled {
            tint(INK, checkbox::SELECTED_DISABLED_CONTAINER_OPACITY)
        } else {
            rgb(INK).into()
        };
        container.bg(fill).flex().items_center().justify_center().child(
            svg().path("icons/check.svg").size(px(checkbox::ICON_SIZE)).text_color(rgb(ON_INK)),
        )
    } else {
        let width = if disabled {
            checkbox::UNSELECTED_DISABLED_OUTLINE_WIDTH
        } else {
            checkbox::UNSELECTED_OUTLINE_WIDTH
        };
        let outline = if disabled {
            tint(INK, checkbox::UNSELECTED_DISABLED_CONTAINER_OPACITY)
        } else {
            rgb(INK).into()
        };
        container.border(px(width)).border_color(outline)
    };
    layer.child(container)
}

/// A card's size in the gallery. Material has no size token for a card; it takes its content's.
pub const CARD_WIDTH: f32 = 96.;

pub const CARD_HEIGHT: f32 = 56.;

/// Our surfaces: white stands a little above the paper, a stronger grey sits in it, and an
/// outline the colour of a rule marks the third.
pub const CARD_ELEVATED: u32 = 0xffffff;

pub const CARD_FILLED: u32 = 0xe3e3e8;

pub const CARD_OUTLINE: u32 = 0xc7c7cc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    Elevated,
    Filled,
    Outlined,
}

impl Card {
    pub const ALL: [Card; 3] = [Card::Elevated, Card::Filled, Card::Outlined];

    pub fn name(self) -> &'static str {
        match self {
            Card::Elevated => "Elevated",
            Card::Filled => "Filled",
            Card::Outlined => "Outlined",
        }
    }
}

/// A card's states, in the order Material's documentation shows them. Cards add dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardState {
    Enabled,
    Hovered,
    Focused,
    Pressed,
    Dragged,
    Disabled,
}

impl CardState {
    pub const ALL: [CardState; 6] = [
        CardState::Enabled,
        CardState::Hovered,
        CardState::Focused,
        CardState::Pressed,
        CardState::Dragged,
        CardState::Disabled,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CardState::Enabled => "Enabled",
            CardState::Hovered => "Hovered",
            CardState::Focused => "Focused",
            CardState::Pressed => "Pressed",
            CardState::Dragged => "Dragged",
            CardState::Disabled => "Disabled",
        }
    }
}

/// How high a card stands in a state, from its tokens.
pub fn card_elevation(card: Card, state: CardState) -> f32 {
    use CardState::*;
    match card {
        Card::Elevated => match state {
            Enabled => card_elevated::CONTAINER_ELEVATION,
            Hovered => card_elevated::HOVER_CONTAINER_ELEVATION,
            Focused => card_elevated::FOCUS_CONTAINER_ELEVATION,
            Pressed => card_elevated::PRESSED_CONTAINER_ELEVATION,
            Dragged => card_elevated::DRAGGED_CONTAINER_ELEVATION,
            Disabled => card_elevated::DISABLED_CONTAINER_ELEVATION,
        },
        Card::Filled => match state {
            Enabled => card_filled::CONTAINER_ELEVATION,
            Hovered => card_filled::HOVER_CONTAINER_ELEVATION,
            Focused => card_filled::FOCUS_CONTAINER_ELEVATION,
            Pressed => card_filled::PRESSED_CONTAINER_ELEVATION,
            Dragged => card_filled::DRAGGED_CONTAINER_ELEVATION,
            Disabled => card_filled::DISABLED_CONTAINER_ELEVATION,
        },
        Card::Outlined => match state {
            Enabled => card_outlined::CONTAINER_ELEVATION,
            Hovered => card_outlined::HOVER_CONTAINER_ELEVATION,
            Focused => card_outlined::FOCUS_CONTAINER_ELEVATION,
            Pressed => card_outlined::PRESSED_CONTAINER_ELEVATION,
            Dragged => card_outlined::DRAGGED_CONTAINER_ELEVATION,
            Disabled => card_outlined::DISABLED_CONTAINER_ELEVATION,
        },
    }
}

/// Material's two shadows for an elevation, as GPUI draws them. Level 0 casts none.
fn shadows(height: f32) -> Vec<BoxShadow> {
    elevation::shadows(height)
        .into_iter()
        .filter(|s| s.y > 0. || s.blur > 0. || s.spread > 0.)
        .map(|s| BoxShadow {
            color: hsla(0., 0., 0., s.opacity),
            offset: point(px(0.), px(s.y)),
            blur_radius: px(s.blur),
            spread_radius: px(s.spread),
            inset: false,
        })
        .collect()
}

/// The plain tooltip's words, and the rich tooltip's subhead, paragraph, action, width and
/// surface.
pub const PLAIN_TOOLTIP_TEXT: &str = "Settings";

pub const RICH_TOOLTIP_SUBHEAD: &str = "Autosave";

pub const RICH_TOOLTIP_TEXT: &str = "Drafts are saved as you type.";

pub const RICH_TOOLTIP_ACTION: &str = "Learn more";

pub const RICH_TOOLTIP_WIDTH: f32 = 240.;

pub const RICH_TOOLTIP_SURFACE: u32 = 0xffffff;

/// The plain tooltip's corners: the gallery's own, rounder than Material's 4 px.
pub const PLAIN_TOOLTIP_CORNER: f32 = 8.;

/// A plain tooltip: one word of Body Small in paper on ink, 8 px either side and 4 px above
/// and below, so 24 px tall with 8 px corners. It stands
/// 4 px above the icon it names, which is drawn as it looks under the pointer.
pub fn plain_tooltip() -> Div {
    let words = div()
        .rounded(px(PLAIN_TOOLTIP_CORNER))
        .min_w(px(tooltip::PLAIN_MIN_WIDTH))
        .h(px(tooltip::PLAIN_MIN_HEIGHT))
        .bg(rgb(INK))
        .px(px(tooltip::PLAIN_PADDING_HORIZONTAL))
        .flex()
        .items_center()
        .justify_center()
        .child(
            typed(div(), tooltip::PLAIN_SUPPORTING_TEXT_FONT)
                .text_color(rgb(PAPER))
                .child(PLAIN_TOOLTIP_TEXT),
        );
    let icon = div()
        .size(px(radio::STATE_LAYER_SIZE))
        .rounded_full()
        .bg(tint(INK, state::HOVER_OPACITY))
        .flex()
        .items_center()
        .justify_center()
        .child(svg().path("icons/settings.svg").size(px(24.)).text_color(rgb(INK)));
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(tooltip::PLAIN_GAP_TRIGGER))
        .child(words)
        .child(icon)
}

/// A rich tooltip: a subhead, a paragraph and an action on a white surface, 240 px wide with
/// 12 px corners at level 2, 16 px in at the sides. The code places the lines by baseline;
/// here the subhead's line starts 8 px down so its baseline falls about 28 px from the top.
pub fn rich_tooltip() -> Div {
    shaped(div(), tooltip::RICH_CONTAINER_SHAPE)
        .w(px(RICH_TOOLTIP_WIDTH))
        .bg(rgb(RICH_TOOLTIP_SURFACE))
        .shadow(shadows(tooltip::RICH_CONTAINER_ELEVATION))
        .flex()
        .flex_col()
        .px(px(tooltip::RICH_HORIZONTAL_PADDING))
        .pt(px(SPACE_100))
        .pb(px(tooltip::RICH_ACTION_LABEL_BOTTOM_PADDING))
        .child(
            typed(div(), tooltip::RICH_SUBHEAD_FONT)
                .text_color(rgb(INK))
                .child(RICH_TOOLTIP_SUBHEAD),
        )
        .child(
            typed(div(), tooltip::RICH_SUPPORTING_TEXT_FONT)
                .mt(px(SPACE_50))
                .text_color(rgb(TAB_UNSELECTED))
                .child(RICH_TOOLTIP_TEXT),
        )
        .child(
            div()
                .mt(px(SPACE_100))
                .ml(px(-button_text::HORIZONTAL_PADDING))
                .h(px(tooltip::RICH_ACTION_LABEL_MIN_HEIGHT))
                .px(px(button_text::HORIZONTAL_PADDING))
                .self_start()
                .rounded_full()
                .hover(|style| style.bg(layered(RICH_TOOLTIP_SURFACE, INK, state::HOVER_OPACITY)))
                .flex()
                .items_center()
                .child(
                    typed(div(), tooltip::RICH_ACTION_LABEL_TEXT_FONT)
                        .text_color(rgb(INK))
                        .child(RICH_TOOLTIP_ACTION),
                ),
        )
}

/// The snackbar's message and action, and its width in the gallery.
pub const SNACKBAR_MESSAGE: &str = "Draft saved";

pub const SNACKBAR_ACTION: &str = "Undo";

pub const SNACKBAR_WIDTH: f32 = 360.;

/// The snackbar's corners, the same as the text field's, and the height of its action's pill: the
/// bar less 8 px above and below, as it has at the end. Both the gallery's own.
pub const SNACKBAR_CORNER: f32 = FIELD_CORNER;
pub const SNACKBAR_ACTION_HEIGHT: f32 =
    snackbar::CONTAINER_HEIGHT - 2. * snackbar::HORIZONTAL_SPACING_BUTTON_SIDE;

/// A snackbar with one line and an action: 360 by 48 px in ink at level 3 with round corners,
/// the message in paper 16 px in, and the action's label 8 px of text button padding from the
/// end on top of the button's own 12. Under the pointer the action gains a light pill.
pub fn snackbar_with_action() -> Div {
    div()
        .rounded(px(SNACKBAR_CORNER))
        .w(px(SNACKBAR_WIDTH))
        .h(px(snackbar::CONTAINER_HEIGHT))
        .bg(rgb(INK))
        .shadow(shadows(snackbar::CONTAINER_ELEVATION))
        .flex()
        .items_center()
        .pl(px(snackbar::HORIZONTAL_SPACING))
        .pr(px(snackbar::HORIZONTAL_SPACING_BUTTON_SIDE))
        .child(
            typed(div(), snackbar::SUPPORTING_TEXT_FONT)
                .flex_1()
                .mr(px(snackbar::TEXT_END_EXTRA_SPACING))
                .text_color(rgb(PAPER))
                .child(SNACKBAR_MESSAGE),
        )
        .child(
            typed(div(), snackbar::ACTION_LABEL_TEXT_FONT)
                .px(px(button_text::HORIZONTAL_PADDING))
                .h(px(SNACKBAR_ACTION_HEIGHT))
                .rounded_full()
                .flex()
                .items_center()
                .hover(|style| style.bg(layered(INK, PAPER, state::HOVER_OPACITY)))
                .text_color(rgb(PAPER))
                .child(SNACKBAR_ACTION),
        )
}

/// The bar's surface and its title.
pub const BAR_SURFACE: u32 = 0xffffff;

pub const BAR_ITEMS: [(&str, &str); 4] = [
    ("Home", "icons/home.svg"),
    ("Search", "icons/search.svg"),
    ("Favourites", "icons/favorite.svg"),
    ("Settings", "icons/settings.svg"),
];

/// One destination: a 56 by 32 px pill with the icon inside it, 12 px down from the bar's top,
/// and the label 4 px under the pill. The pill is filled when the destination is active.
fn bar_item((label, icon): (&'static str, &'static str), active: bool) -> Div {
    let mut pill = shaped(div(), bar::ITEM_ACTIVE_INDICATOR_SHAPE)
        .w(px(bar::ACTIVE_INDICATOR_WIDTH))
        .h(px(bar::ACTIVE_INDICATOR_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .child(svg().path(icon).size(px(bar::ITEM_ICON_SIZE)).text_color(rgb(if active {
            BAR_SURFACE
        } else {
            INK
        })));
    // Material puts the state layer on the pill, wherever in the item the pointer is.
    let (under, layer) = if active { (INK, BAR_SURFACE) } else { (BAR_SURFACE, INK) };
    if active {
        pill = pill.bg(rgb(INK));
    }
    pill =
        pill.group_hover(label, move |style| style.bg(layered(under, layer, state::HOVER_OPACITY)));
    div()
        .group(label)
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .pt(px(bar::INDICATOR_VERTICAL_OFFSET))
        .px(px(bar::ITEM_HORIZONTAL_PADDING))
        .gap(px(bar::ITEM_ACTIVE_INDICATOR_ICON_LABEL_SPACE))
        .child(pill)
        .child(
            typed(div(), bar::LABEL_TEXT_FONT)
                .text_color(if active { rgb(INK).into() } else { tint(INK, 0.6) })
                .child(label),
        )
}

/// The navigation bar across the page: 80 px tall, square, at level 2, its four destinations
/// sharing the width.
pub fn navigation_bar() -> Div {
    shaped(div(), bar::CONTAINER_SHAPE)
        .w_full()
        .h(px(bar::TALL_CONTAINER_HEIGHT))
        .bg(rgb(BAR_SURFACE))
        .shadow(shadows(bar::CONTAINER_ELEVATION))
        .flex()
        .gap(px(bar::ITEM_BETWEEN_SPACE))
        .children(BAR_ITEMS.iter().enumerate().map(|(i, item)| bar_item(*item, i == 0)))
}

pub const BAR_TITLE: &str = "Inbox";

/// The round part of a small icon button, from Google's `IconButtonSmallTokens`. Its own module
/// comes with Button's icon buttons.
const ICON_BUTTON_CONTAINER: f32 = 40.;

/// An icon in its 48 px target, as the icon buttons on a bar are. A hover tints the 40 px circle
/// Material clips the button to, from anywhere in the target. Their own file is read under Button.
fn icon_target(path: &'static str) -> Div {
    let circle = shaped(div(), Corner::Full)
        .size(px(ICON_BUTTON_CONTAINER))
        .flex()
        .items_center()
        .justify_center()
        .group_hover(path, |style| style.bg(layered(BAR_SURFACE, INK, state::HOVER_OPACITY)))
        .child(svg().path(path).size(px(app_bar::ICON_SIZE)).text_color(rgb(INK)));
    div().group(path).size(px(target::MINIMUM)).flex().items_center().justify_center().child(circle)
}

/// The small top app bar across the page: 64 px tall, 4 px of padding at either end, a
/// navigation icon, the title 12 px after it, and two actions touching at the end. Scrolled, it
/// lifts to level 2.
pub fn top_app_bar(scrolled: bool) -> Div {
    let height = if scrolled {
        app_bar::ON_SCROLL_CONTAINER_ELEVATION
    } else {
        app_bar::CONTAINER_ELEVATION
    };
    shaped(div(), app_bar::CONTAINER_SHAPE)
        .w_full()
        .h(px(app_bar::CONTAINER_HEIGHT))
        .px(px(app_bar::HORIZONTAL_PADDING))
        .bg(rgb(BAR_SURFACE))
        .shadow(shadows(height))
        .flex()
        .items_center()
        .child(icon_target("icons/menu.svg"))
        .child(
            typed(div(), app_bar::TITLE_FONT)
                .flex_1()
                .pl(px(app_bar::TITLE_INSET))
                .text_color(rgb(INK))
                .child(BAR_TITLE),
        )
        .child(
            div()
                .flex()
                .gap(px(app_bar::ICON_BUTTON_SPACE))
                .child(icon_target("icons/search.svg"))
                .child(icon_target("icons/more_vert.svg")),
        )
}

/// A menu's surface and its three items.
pub const MENU_SURFACE: u32 = 0xffffff;

pub const MENU_ITEMS: [(&str, &str); 3] = [
    ("Cut", "icons/content_cut.svg"),
    ("Copy", "icons/content_copy.svg"),
    ("Paste", "icons/content_paste.svg"),
];

/// A dropdown menu of the three items: 8 px above and below, each item 48 px tall with 12 px
/// either side of its content, at least 112 px wide. With icons, the icon's 24 px box comes
/// first and the label 12 px after it.
pub fn dropdown_menu(with_icons: bool) -> Div {
    let items = MENU_ITEMS.map(|(label, icon)| {
        let mut item = div()
            .h(px(menu::ITEM_CONTAINER_HEIGHT))
            .min_w(px(menu::ITEM_MIN_WIDTH))
            .flex()
            .items_center()
            .px(px(menu::ITEM_HORIZONTAL_PADDING))
            .gap(px(menu::ICON_TEXT_PADDING));
        if with_icons {
            item = item.child(
                svg().path(icon).size(px(menu::ITEM_LEADING_ICON_SIZE)).text_color(rgb(INK)),
            );
        }
        item.child(typed(div(), menu::ITEM_LABEL_TEXT_FONT).text_color(rgb(INK)).child(label))
    });
    shaped(div(), menu::CONTAINER_SHAPE)
        .py(px(menu::VERTICAL_PADDING))
        .bg(rgb(MENU_SURFACE))
        .shadow(shadows(menu::CONTAINER_ELEVATION))
        .flex()
        .flex_col()
        .items_start()
        .children(items)
}

/// A drawer's surface, its height on this page, which is all of the page, and its items. The
/// first item is the active one.
pub const DRAWER_SURFACE: u32 = 0xffffff;

pub const DRAWER_HEIGHT: f32 = HEIGHT - 2. * 48.;

pub const DRAWER_ITEMS: [(&str, &str); 4] = [
    ("Inbox", "icons/inbox.svg"),
    ("Outbox", "icons/send.svg"),
    ("Favourites", "icons/favorite.svg"),
    ("Bin", "icons/delete.svg"),
];

/// One destination: a 336 by 56 px pill 12 px in from either side, with the icon and label 16 px
/// in and 12 px apart. The active one is filled.
fn drawer_item((label, icon): (&'static str, &'static str), active: bool) -> Div {
    let colour = if active { DRAWER_SURFACE } else { INK };
    // Material's indicator is fully round. The designer asked for the drawer's own corner here.
    let mut pill = shaped(div(), drawer::CONTAINER_END_CORNER)
        .w(px(drawer::ACTIVE_INDICATOR_WIDTH))
        .h(px(drawer::ACTIVE_INDICATOR_HEIGHT))
        .flex()
        .items_center()
        .pl(px(drawer::ITEM_START_PADDING))
        .pr(px(drawer::ITEM_END_PADDING))
        .gap(px(drawer::ITEM_ICON_LABEL_SPACE))
        .child(svg().path(icon).size(px(drawer::ICON_SIZE)).text_color(rgb(colour)))
        .child(typed(div(), drawer::LABEL_TEXT_FONT).text_color(rgb(colour)).child(label));
    // The state layer goes on the item itself, so a hover has the same corners.
    let (under, layer) = if active { (INK, DRAWER_SURFACE) } else { (DRAWER_SURFACE, INK) };
    if active {
        pill = pill.bg(rgb(INK));
    }
    pill = pill.hover(move |style| style.bg(layered(under, layer, state::HOVER_OPACITY)));
    div().px(px(drawer::ITEM_PADDING)).child(pill)
}

/// The modal navigation drawer at its token size: 360 px wide, the page's full height, round
/// at its two end corners and square against the edge, at elevation level 1, with a section
/// headline and four destinations.
pub fn navigation_drawer() -> Div {
    let Corner::Radius(end) = drawer::CONTAINER_END_CORNER else { unreachable!() };
    let headline = div()
        .h(px(drawer::ACTIVE_INDICATOR_HEIGHT))
        .flex()
        .items_center()
        .pl(px(drawer::ITEM_PADDING + drawer::ITEM_START_PADDING))
        .child(typed(div(), drawer::HEADLINE_FONT).text_color(tint(INK, 0.6)).child("Mail"));
    div()
        .w(px(drawer::CONTAINER_WIDTH))
        .h(px(DRAWER_HEIGHT))
        .rounded_r(px(end))
        .bg(rgb(DRAWER_SURFACE))
        .shadow(shadows(drawer::MODAL_CONTAINER_ELEVATION))
        .flex()
        .flex_col()
        .pt(px(SPACE_150))
        .child(headline)
        .children(DRAWER_ITEMS.iter().enumerate().map(|(i, item)| drawer_item(*item, i == 0)))
}

/// A dialog's surface and the words in this one.
pub const DIALOG_SURFACE: u32 = 0xffffff;

pub const DIALOG_HEADLINE: &str = "Discard draft?";

pub const DIALOG_SUPPORTING: &str = "Your changes will be lost.";

pub const DIALOG_ACTIONS: [&str; 2] = ["Cancel", "Discard"];

pub const TEXT_BUTTON_HEIGHT: f32 = 40.;

pub const TEXT_BUTTON_PADDING: f32 = 12.;

/// A basic dialog at its narrowest: 24 px of padding all round, the headline, 16 px, the
/// supporting text, 24 px, and the two actions at the end 8 px apart.
pub fn basic_dialog() -> Div {
    // A text button shows no container until it is hovered; then its fully round shape appears.
    let actions = DIALOG_ACTIONS.map(|word| {
        shaped(div(), Corner::Full)
            .h(px(TEXT_BUTTON_HEIGHT))
            .px(px(TEXT_BUTTON_PADDING))
            .flex()
            .items_center()
            .hover(|style| style.bg(layered(DIALOG_SURFACE, INK, state::HOVER_OPACITY)))
            .child(typed(div(), dialog::ACTION_LABEL_TEXT_FONT).text_color(rgb(INK)).child(word))
    });
    shaped(div(), dialog::CONTAINER_SHAPE)
        .w(px(dialog::MIN_WIDTH))
        .p(px(dialog::PADDING))
        .bg(rgb(DIALOG_SURFACE))
        .shadow(shadows(dialog::CONTAINER_ELEVATION))
        .flex()
        .flex_col()
        .child(
            typed(div(), dialog::HEADLINE_FONT)
                .pb(px(dialog::TITLE_BOTTOM_PADDING))
                .text_color(rgb(INK))
                .child(DIALOG_HEADLINE),
        )
        .child(
            typed(div(), dialog::SUPPORTING_TEXT_FONT)
                .pb(px(dialog::TEXT_BOTTOM_PADDING))
                .text_color(tint(INK, 0.6))
                .child(DIALOG_SUPPORTING),
        )
        .child(
            div().flex().justify_end().gap(px(dialog::BUTTONS_MAIN_AXIS_SPACING)).children(actions),
        )
}

/// The stand-in field's sizes, the Combobox row's values until Text input's file is read.
const DATE_FIELD_HEIGHT: f32 = 56.;

const DATE_FIELD_CORNER: f32 = 4.;

const DATE_FIELD_PADDING: f32 = 16.;

const DATE_FIELD_LABEL_CUT: f32 = 4.;

/// The gallery's own spaces round the field and after the actions, not Material's.
const DIALOG_PADDING: f32 = 24.;

const DIALOG_ACTIONS_END: f32 = 32.;

pub const PICKER_FIRST_WEEKDAY: usize = 6;

pub const PICKER_DAYS: usize = 31;

pub const PICKER_SELECTED: usize = 17;

pub const PICKER_TODAY: usize = 20;

/// Which row and column of the grid a day of this month falls on.
pub fn picker_cell(day: usize) -> (usize, usize) {
    let index = PICKER_FIRST_WEEKDAY + day - 1;
    (index / 7, index % 7)
}

/// One day's cell: 48 px square, with the 40 px round container inside it. The selected day's
/// container is filled; today's is a 1 px ring.
fn picker_day(day: usize) -> Div {
    let label = typed(div(), picker::DATE_LABEL_TEXT_FONT).child(day.to_string());
    let mut container = shaped(div(), picker::DATE_CONTAINER_SHAPE)
        .size(px(picker::DATE_CONTAINER_WIDTH))
        .flex()
        .items_center()
        .justify_center();
    container = if day == PICKER_SELECTED {
        container.bg(rgb(INK)).child(label.text_color(rgb(DIALOG_SURFACE)))
    } else if day == PICKER_TODAY {
        container
            .border(px(picker::DATE_TODAY_CONTAINER_OUTLINE_WIDTH))
            .border_color(rgb(INK))
            .child(label.text_color(rgb(INK)))
    } else {
        container.child(label.text_color(rgb(INK)))
    };
    div()
        .size(px(picker::RECOMMENDED_SIZE_FOR_ACCESSIBILITY))
        .flex()
        .items_center()
        .justify_center()
        .child(container)
}

/// The date picker dialog at its token size: the header, the month row, the weekday row, six
/// weeks of days, and the two actions at the foot. The actions borrow Button's label style;
/// their own file is read under Button.
pub fn date_picker_dialog() -> Div {
    let header = div()
        .h(px(picker::HEADER_CONTAINER_HEIGHT))
        .w(px(picker::HEADER_CONTAINER_WIDTH))
        .flex()
        .flex_col()
        .justify_between()
        .pt(px(picker::HEADER_PADDING_TOP))
        .pb(px(picker::HEADER_PADDING_BOTTOM))
        .pl(px(picker::HEADER_PADDING_START))
        .pr(px(picker::HEADER_PADDING_END))
        // The rule under the header is its bottom edge, inside the 120 px.
        .border_b(px(1.))
        .border_color(tint(INK, 0.12))
        .child(
            typed(div(), picker::HEADER_SUPPORTING_TEXT_FONT)
                .text_color(tint(INK, 0.6))
                .child("Select date"),
        )
        .child(
            typed(div(), picker::HEADER_HEADLINE_FONT).text_color(rgb(INK)).child("Mon, Aug 17"),
        );
    let icon = |path: &'static str| svg().path(path).size(px(24.)).text_color(rgb(INK));
    let month_year = div()
        .h(px(picker::MONTH_YEAR_HEIGHT))
        .flex()
        .items_center()
        .justify_between()
        .pl(px(SPACE_400))
        .pr(px(SPACE_150))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_150))
                .child(
                    typed(div(), typescale::LABEL_LARGE).text_color(rgb(INK)).child("August 2026"),
                )
                .child(icon("icons/arrow_drop_down.svg")),
        )
        .child(
            div()
                .flex()
                .gap(px(SPACE_600))
                .child(icon("icons/chevron_left.svg"))
                .child(icon("icons/chevron_right.svg")),
        );
    let weekdays = div().flex().children(["S", "M", "T", "W", "T", "F", "S"].map(|day| {
        div()
            .size(px(picker::RECOMMENDED_SIZE_FOR_ACCESSIBILITY))
            .flex()
            .items_center()
            .justify_center()
            .child(typed(div(), picker::WEEKDAYS_LABEL_TEXT_FONT).text_color(rgb(INK)).child(day))
    }));
    let weeks = (0..picker::MAX_CALENDAR_ROWS).map(|row| {
        div().flex().children((0..7).map(move |column| {
            let index = row * 7 + column;
            if (PICKER_FIRST_WEEKDAY..PICKER_FIRST_WEEKDAY + PICKER_DAYS).contains(&index) {
                picker_day(index + 1 - PICKER_FIRST_WEEKDAY)
            } else {
                div().size(px(picker::RECOMMENDED_SIZE_FOR_ACCESSIBILITY))
            }
        }))
    });
    let actions = div()
        .flex_1()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(SPACE_400))
        .pr(px(DIALOG_ACTIONS_END))
        .children(
            ["Cancel", "OK"]
                .map(|word| typed(div(), typescale::LABEL_LARGE).text_color(rgb(INK)).child(word)),
        );
    shaped(div(), picker::CONTAINER_SHAPE)
        .w(px(picker::CONTAINER_WIDTH))
        .h(px(picker::CONTAINER_HEIGHT))
        .bg(rgb(DIALOG_SURFACE))
        .shadow(shadows(picker::CONTAINER_ELEVATION))
        .flex()
        .flex_col()
        .child(header)
        .child(
            div()
                .px(px(picker::HORIZONTAL_PADDING))
                .flex()
                .flex_col()
                .child(month_year)
                .child(weekdays)
                .children(weeks),
        )
        .child(actions)
}

pub const DATE_INPUT_SUPPORTING: &str = "Select date";

pub const DATE_INPUT_HEADLINE: &str = "Enter date";

pub const DATE_INPUT_VALUE: &str = "17/08/2026";

/// The date input dialog at its token size: a header 120 px tall with supporting text and a
/// headline, a rule under it, an outlined field for the date, and the two actions at the foot.
/// The field and the actions borrow from the Combobox and Button rows; their own files are read
/// under Text input and Button.
pub fn date_input_dialog() -> Div {
    let header = div()
        .h(px(date_input::HEADER_CONTAINER_HEIGHT))
        .w(px(date_input::HEADER_CONTAINER_WIDTH))
        .flex()
        .flex_col()
        .justify_between()
        .pt(px(date_input::HEADER_PADDING_TOP))
        .pb(px(date_input::HEADER_PADDING_BOTTOM))
        .pl(px(date_input::HEADER_PADDING_START))
        .pr(px(date_input::HEADER_PADDING_END))
        // The rule under the header is its bottom edge, inside the 120 px.
        .border_b(px(1.))
        .border_color(tint(INK, 0.12))
        .child(
            typed(div(), date_input::HEADER_SUPPORTING_TEXT_FONT)
                .text_color(tint(INK, 0.6))
                .child(DATE_INPUT_SUPPORTING),
        )
        .child(
            typed(div(), date_input::HEADER_HEADLINE_FONT)
                .text_color(rgb(INK))
                .child(DATE_INPUT_HEADLINE),
        );
    let label = typed(div(), typescale::BODY_SMALL)
        .absolute()
        .top(px(-typescale::BODY_SMALL.line_height / 2.))
        .left(px(DATE_FIELD_PADDING - DATE_FIELD_LABEL_CUT))
        .px(px(DATE_FIELD_LABEL_CUT))
        .bg(rgb(DIALOG_SURFACE))
        .text_color(tint(INK, 0.6))
        .child("Date");
    let field = div()
        .relative()
        .child(
            div()
                .h(px(DATE_FIELD_HEIGHT))
                .w_full()
                .rounded(px(DATE_FIELD_CORNER))
                .border(px(1.))
                .border_color(tint(INK, 0.6))
                .flex()
                .items_center()
                .pl(px(DATE_FIELD_PADDING))
                .child(
                    typed(div(), typescale::BODY_LARGE)
                        .text_color(rgb(INK))
                        .child(DATE_INPUT_VALUE),
                ),
        )
        .child(label);
    let actions = div()
        .flex()
        .justify_end()
        .gap(px(SPACE_400))
        .pr(px(DIALOG_ACTIONS_END))
        .pb(px(DIALOG_PADDING))
        .children(
            ["Cancel", "OK"]
                .map(|word| typed(div(), typescale::LABEL_LARGE).text_color(rgb(INK)).child(word)),
        );
    shaped(div(), date_input::CONTAINER_SHAPE)
        .w(px(date_input::CONTAINER_WIDTH))
        .h(px(date_input::CONTAINER_HEIGHT))
        .bg(rgb(DIALOG_SURFACE))
        .shadow(shadows(date_input::CONTAINER_ELEVATION))
        .flex()
        .flex_col()
        .child(header)
        .child(div().flex_1().px(px(DIALOG_PADDING)).pt(px(DIALOG_PADDING)).child(field))
        .child(actions)
}

/// A combobox in the gallery is narrower than Compose's 280 px minimum, so five fit in a row.
pub const COMBOBOX_WIDTH: f32 = 144.;

pub const COMBOBOX_LABEL: &str = "Country";

pub const COMBOBOX_VALUE: &str = "Spain";

pub const COMBOBOX_OPTIONS: [&str; 2] = ["Spain", "Sweden"];

/// A combobox's states: Material's, less pressed, plus open.
pub const COMBOBOX_STATES: [(State, bool); 5] = [
    (State::Enabled, false),
    (State::Hovered, false),
    (State::Focused, false),
    (State::Disabled, false),
    (State::Focused, true),
];

/// An outlined combobox with a value, so its label has floated up into the outline, and a
/// drop-down arrow. Focus thickens the outline; open turns the arrow and shows the menu below.
pub fn combobox_field(state: State, open: bool) -> Div {
    let disabled = state == State::Disabled;
    let width = match state {
        State::Focused => combobox::FOCUS_OUTLINE_WIDTH,
        State::Hovered => combobox::HOVER_OUTLINE_WIDTH,
        State::Disabled => combobox::DISABLED_OUTLINE_WIDTH,
        _ => combobox::OUTLINE_WIDTH,
    };
    let ink = |opacity: f32| if disabled { tint(INK, opacity) } else { rgb(INK).into() };
    let outline = if state == State::Disabled {
        tint(INK, combobox::DISABLED_OUTLINE_OPACITY)
    } else if state == State::Focused {
        rgb(INK).into()
    } else {
        tint(INK, 0.6)
    };
    let label = typed(div(), combobox::FLOATED_LABEL_FONT)
        .absolute()
        .top(px(-combobox::FLOATED_LABEL_FONT.line_height / 2.))
        .left(px(combobox::FIELD_PADDING - combobox::LABEL_CUT_PADDING))
        .px(px(combobox::LABEL_CUT_PADDING))
        .bg(rgb(PAPER))
        .text_color(ink(combobox::DISABLED_LABEL_TEXT_OPACITY))
        .child(COMBOBOX_LABEL);
    let value = typed(div(), combobox::INPUT_TEXT_FONT)
        .flex_1()
        .text_color(ink(combobox::DISABLED_INPUT_TEXT_OPACITY))
        .child(COMBOBOX_VALUE);
    // Compose turns the same arrow 180 degrees when the menu is open; GPUI's svg element has no
    // rotation, so the open field shows Google's arrow_drop_up symbol, which is that shape.
    let arrow = svg()
        .path(if open { "icons/arrow_drop_up.svg" } else { "icons/arrow_drop_down.svg" })
        .size(px(combobox::TRAILING_ICON_SIZE))
        .text_color(ink(combobox::DISABLED_TRAILING_ICON_OPACITY));
    let field = shaped(div(), combobox::CONTAINER_SHAPE)
        .w(px(COMBOBOX_WIDTH))
        .h(px(combobox::MIN_HEIGHT))
        .border(px(width))
        .border_color(outline)
        .flex()
        .items_center()
        .pl(px(combobox::FIELD_PADDING))
        .pr(px(combobox::ICON_PADDING))
        .child(value)
        .child(arrow);
    // The label is drawn after the field so its paper cuts the outline, as Material's does.
    let field = div().relative().child(field).child(label);
    if !open {
        return field;
    }
    let items = COMBOBOX_OPTIONS.map(|option| {
        typed(div(), combobox::INPUT_TEXT_FONT)
            .h(px(combobox::MENU_ITEM_HEIGHT))
            .px(px(combobox::MENU_ITEM_HORIZONTAL_PADDING))
            .flex()
            .items_center()
            .text_color(rgb(INK))
            .child(option)
    });
    let menu = shaped(div(), combobox::MENU_CONTAINER_SHAPE)
        .absolute()
        .top(px(combobox::MIN_HEIGHT))
        .left(px(0.))
        .w(px(COMBOBOX_WIDTH))
        .py(px(combobox::MENU_VERTICAL_PADDING))
        .bg(rgb(0xffffff))
        .shadow(shadows(combobox::MENU_CONTAINER_ELEVATION))
        .flex()
        .flex_col()
        .children(items);
    field.child(menu)
}

/// How tall the open combobox's menu is: its padding and one item per option.
pub fn combobox_menu_height() -> f32 {
    2. * combobox::MENU_VERTICAL_PADDING
        + COMBOBOX_OPTIONS.len() as f32 * combobox::MENU_ITEM_HEIGHT
}

/// A card fixed in one state, built only from its tokens.
pub fn card(card: Card, state: CardState) -> Div {
    let disabled = state == CardState::Disabled;
    let container = div().w(px(CARD_WIDTH)).h(px(CARD_HEIGHT));
    let container = match card {
        Card::Elevated => {
            let fill = if disabled {
                tint(CARD_ELEVATED, card_elevated::DISABLED_CONTAINER_OPACITY)
            } else {
                rgb(CARD_ELEVATED).into()
            };
            shaped(container, card_elevated::CONTAINER_SHAPE).bg(fill)
        }
        Card::Filled => {
            let fill = if disabled {
                tint(CARD_FILLED, card_filled::DISABLED_CONTAINER_OPACITY)
            } else {
                rgb(CARD_FILLED).into()
            };
            shaped(container, card_filled::CONTAINER_SHAPE).bg(fill)
        }
        Card::Outlined => {
            let outline = if disabled {
                tint(CARD_OUTLINE, card_outlined::DISABLED_OUTLINE_OPACITY)
            } else {
                rgb(CARD_OUTLINE).into()
            };
            shaped(container, card_outlined::CONTAINER_SHAPE)
                .bg(rgb(PAPER))
                .border(px(card_outlined::OUTLINE_WIDTH))
                .border_color(outline)
        }
    };
    container.shadow(shadows(card_elevation(card, state)))
}

/// The icon a badge sits on, in Material's usual 24 px. A plain square stands in for the symbol.
pub const ICON: f32 = 24.;
pub const ICON_GREY: u32 = 0xd2d2d7;

/// A badge built only from its tokens: a dot with no label, or a large one with a short label.
pub fn badge(label: Option<&'static str>) -> Div {
    match label {
        None => shaped(div().size(px(badge::SIZE)).bg(rgb(INK)), badge::SHAPE),
        Some(text) => {
            let large = div()
                .h(px(badge::LARGE_SIZE))
                .min_w(px(badge::LARGE_SIZE))
                .px(px(badge::WITH_CONTENT_HORIZONTAL_PADDING))
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(INK))
                .text_color(rgb(ON_INK))
                .child(text);
            typed(shaped(large, badge::LARGE_SHAPE), badge::LARGE_LABEL_TEXT_FONT)
        }
    }
}

/// A badge on the top right corner of an icon, placed as Google's `Badge.kt` places it.
pub fn badged_icon(label: Option<&'static str>) -> Div {
    let (left, top) = match label {
        None => (ICON - badge::OFFSET, badge::OFFSET - badge::SIZE),
        Some(_) => (
            ICON - badge::WITH_CONTENT_HORIZONTAL_OFFSET,
            badge::WITH_CONTENT_VERTICAL_OFFSET - badge::LARGE_SIZE,
        ),
    };
    div()
        .relative()
        .size(px(ICON))
        .rounded(px(4.))
        .bg(rgb(ICON_GREY))
        .child(badge(label).absolute().left(px(left)).top(px(top)))
}

fn caption(text: impl Into<SharedString>) -> Div {
    typed(div(), typescale::BODY_SMALL).text_color(tint(INK, 0.6)).child(text.into())
}

fn section(title: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_300))
        .child(typed(div(), typescale::TITLE_SMALL).text_color(rgb(INK)).child(title))
}

/// Every component in the Component Gallery, in alphabetical order. Only those with a page,
/// see `has_page`, can be opened; the rest are listed so the queue is visible.
pub const COMPONENTS: [&str; 60] = [
    "Accordion",
    "Alert",
    "Avatar",
    "Badge",
    "Breadcrumbs",
    "Button",
    "Button group",
    "Card",
    "Carousel",
    "Checkbox",
    "Color picker",
    "Combobox",
    "Date input",
    "Datepicker",
    "Drawer",
    "Dropdown menu",
    "Empty state",
    "Fieldset",
    "File",
    "File upload",
    "Footer",
    "Form",
    "Header",
    "Heading",
    "Hero",
    "Icon",
    "Image",
    "Label",
    "Link",
    "List",
    "Modal",
    "Navigation",
    "Pagination",
    "Popover",
    "Progress bar",
    "Progress indicator",
    "Quote",
    "Radio button",
    "Rating",
    "Rich text editor",
    "Search input",
    "Segmented control",
    "Select",
    "Separator",
    "Skeleton",
    "Skip link",
    "Slider",
    "Spinner",
    "Stack",
    "Stepper",
    "Table",
    "Tabs",
    "Text input",
    "Textarea",
    "Toast",
    "Toggle",
    "Tooltip",
    "Tree view",
    "Video",
    "Visually hidden",
];

/// Which components have a page so far.
pub fn has_page(name: &str) -> bool {
    matches!(
        name,
        "Badge"
            | "Button"
            | "Button group"
            | "Card"
            | "Checkbox"
            | "Combobox"
            | "Date input"
            | "Datepicker"
            | "Drawer"
            | "Dropdown menu"
            | "Header"
            | "Icon"
            | "List"
            | "Modal"
            | "Navigation"
            | "Progress bar"
            | "Progress indicator"
            | "Radio button"
            | "Search input"
            | "Segmented control"
            | "Separator"
            | "Slider"
            | "Tabs"
            | "Text input"
            | "Toast"
            | "Toggle"
            | "Tooltip"
    )
}

/// The gallery's own files, for the one icon it draws: a grid, for the library of components.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok(match path {
            "icons/arrow_drop_down.svg" => {
                Some(include_bytes!("../assets/icons/arrow_drop_down.svg").as_slice().into())
            }
            "icons/visibility.svg" => {
                Some(include_bytes!("../assets/icons/visibility.svg").as_slice().into())
            }
            "icons/visibility_off.svg" => {
                Some(include_bytes!("../assets/icons/visibility_off.svg").as_slice().into())
            }
            "icons/arrow_drop_up.svg" => {
                Some(include_bytes!("../assets/icons/arrow_drop_up.svg").as_slice().into())
            }
            "icons/check.svg" => {
                Some(include_bytes!("../assets/icons/check.svg").as_slice().into())
            }
            "icons/chevron_left.svg" => {
                Some(include_bytes!("../assets/icons/chevron_left.svg").as_slice().into())
            }
            "icons/chevron_right.svg" => {
                Some(include_bytes!("../assets/icons/chevron_right.svg").as_slice().into())
            }
            "icons/content_copy.svg" => {
                Some(include_bytes!("../assets/icons/content_copy.svg").as_slice().into())
            }
            "icons/content_cut.svg" => {
                Some(include_bytes!("../assets/icons/content_cut.svg").as_slice().into())
            }
            "icons/content_paste.svg" => {
                Some(include_bytes!("../assets/icons/content_paste.svg").as_slice().into())
            }
            "icons/delete.svg" => {
                Some(include_bytes!("../assets/icons/delete.svg").as_slice().into())
            }
            "icons/favorite.svg" => {
                Some(include_bytes!("../assets/icons/favorite.svg").as_slice().into())
            }
            "icons/grid_view.svg" => {
                Some(include_bytes!("../assets/icons/grid_view.svg").as_slice().into())
            }
            "icons/home.svg" => Some(include_bytes!("../assets/icons/home.svg").as_slice().into()),
            "icons/home_20.svg" => {
                Some(include_bytes!("../assets/icons/home_20.svg").as_slice().into())
            }
            "icons/home_40.svg" => {
                Some(include_bytes!("../assets/icons/home_40.svg").as_slice().into())
            }
            "icons/home_48.svg" => {
                Some(include_bytes!("../assets/icons/home_48.svg").as_slice().into())
            }
            "icons/inbox.svg" => {
                Some(include_bytes!("../assets/icons/inbox.svg").as_slice().into())
            }
            "icons/menu.svg" => Some(include_bytes!("../assets/icons/menu.svg").as_slice().into()),
            "icons/more_vert.svg" => {
                Some(include_bytes!("../assets/icons/more_vert.svg").as_slice().into())
            }
            "icons/notifications.svg" => {
                Some(include_bytes!("../assets/icons/notifications.svg").as_slice().into())
            }
            "icons/search.svg" => {
                Some(include_bytes!("../assets/icons/search.svg").as_slice().into())
            }
            "icons/send.svg" => Some(include_bytes!("../assets/icons/send.svg").as_slice().into()),
            "icons/settings.svg" => {
                Some(include_bytes!("../assets/icons/settings.svg").as_slice().into())
            }
            _ => None,
        })
    }

    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

pub struct Gallery {
    /// The playground button's label. Click the button, then type to change it.
    pub label: String,
    /// The component on screen, or the library when there is none.
    pub page: Option<&'static str>,
    focus: FocusHandle,
}

impl Gallery {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self { label: FIRST_LABEL.into(), page: Some("Button"), focus: cx.focus_handle() }
    }

    /// The playground: a small filled button that reacts to the mouse and the keyboard like a
    /// real one. Everything comes from the tokens. Drag its side padding or height in the
    /// Rustline panel, press Save, and it asks whether the change is for this button or for every
    /// small button.
    fn playground(&self, cx: &mut Context<Self>) -> Div {
        let container = div()
            .id("playground")
            .h(px(button_small::CONTAINER_HEIGHT))
            .px(px(button_small::LEADING_SPACE))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(rgb(INK))
            .text_color(rgb(ON_INK))
            .text_size(px(button_small::LABEL_TEXT.size))
            .line_height(px(button_small::LABEL_TEXT.line_height))
            .font_weight(FontWeight(button_small::LABEL_TEXT.weight as f32))
            .track_focus(&self.focus)
            .cursor_pointer()
            .hover(|style| style.bg(layered(INK, ON_INK, state::HOVER_OPACITY)))
            .focus(|style| style.bg(layered(INK, ON_INK, state::FOCUS_OPACITY)))
            .active(|style| {
                shaped(style, button_small::PRESSED_CONTAINER_SHAPE).bg(layered(
                    INK,
                    ON_INK,
                    state::PRESSED_OPACITY,
                ))
            })
            .on_click(cx.listener(|this, _, window, cx| {
                this.focus.focus(window, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let keystroke = &event.keystroke;
                if keystroke.modifiers.platform || keystroke.modifiers.control {
                    return;
                }
                match (keystroke.key.as_str(), &keystroke.key_char) {
                    ("backspace", _) => {
                        this.label.pop();
                    }
                    (_, Some(text)) => this.label.push_str(text),
                    _ => return,
                }
                cx.notify();
            }))
            .child(SharedString::from(self.label.clone()));
        target(container)
    }
}

impl Gallery {
    /// The library: every component by name, in alphabetical order. Those with a page open.
    fn library(&self, cx: &mut Context<Self>) -> Div {
        let heading = div()
            .flex()
            .flex_col()
            .gap(px(SPACE_150))
            .child(typed(div(), typescale::TITLE_LARGE).text_color(rgb(INK)).child("Components"))
            .child(caption("In alphabetical order. Those in ink have a page."));
        let mut list = div()
            .id("components")
            .overflow_y_scroll()
            .flex()
            .flex_wrap()
            .gap_x(px(SPACE_600))
            .gap_y(px(SPACE_150));
        for name in COMPONENTS {
            let cell =
                typed(div(), typescale::BODY_LARGE).w(px(180.)).h(px(28.)).flex().items_center();
            list = list.child(if has_page(name) {
                cell.id(name)
                    .text_color(rgb(INK))
                    .cursor_pointer()
                    .hover(|s| s.text_color(rgb(0x6e6e73)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = Some(name);
                        cx.notify();
                    }))
                    .child(name)
                    .into_any_element()
            } else {
                cell.text_color(rgb(0x8e8e93)).child(name).into_any_element()
            });
        }
        div().size_full().flex().flex_col().gap(px(SPACE_600)).child(heading).child(list)
    }

    /// A page's top line: the component's name and a word on which form, and the library icon.
    fn header(&self, name: &'static str, which: &'static str, cx: &mut Context<Self>) -> Div {
        let heading = div()
            .flex()
            .flex_col()
            .gap(px(SPACE_150))
            .child(typed(div(), typescale::TITLE_LARGE).text_color(rgb(INK)).child(name))
            .child(caption(which));
        // The library icon, top right: back to the list of components. Its 48 px target bleeds
        // into the margin, plus the 3 px the symbol keeps inside its own box, so the ink sits flush
        // with the page edge and level with the heading's cap height. Optical, not box maths.
        let library = div()
            .id("library")
            .size(px(target::MINIMUM))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(0xe8e8ed)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.page = None;
                cx.notify();
            }))
            .child(svg().path("icons/grid_view.svg").size(px(24.)).text_color(rgb(INK)));
        div()
            .flex()
            .justify_between()
            .items_start()
            .child(heading)
            .child(library.mr(px(-15.)).mt(px(-9.)))
    }

    /// The Button page: name, the five states, the playground.
    fn button_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Button", "Small, filled", cx))
            .child(states(|state| small_button(FIRST_LABEL, state)))
            .child(section("Playground").child(self.playground(cx)))
    }

    /// The Tooltip page: Material's plain tooltip and rich tooltip.
    fn tooltip_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Tooltip", "Explains the thing under the pointer", cx))
            .child(captioned([(plain_tooltip(), "Plain"), (rich_tooltip(), "Rich")]))
    }

    /// The Toggle page: Material's switch, on and off.
    fn toggle_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Toggle", "Turns one thing on or off, straight away", cx))
            .child(captioned([(switch_(true), "On"), (switch_(false), "Off")]))
    }

    /// The Toast page: Material's snackbar, one line with an action.
    fn toast_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Toast", "Says what just happened, with a way to undo it", cx))
            .child(div().flex().child(snackbar_with_action()))
    }

    /// The Text input page: a required and an optional field, a password hidden and shown, a
    /// field being typed in, and a phone field with its list of countries open.
    fn text_input_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Text input", "* marks a field that must be filled in", cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(SPACE_300))
                    .child(div().flex().gap(px(SPACE_400)).children([
                        text_field("Email", Need::Required, Entry::Placeholder("name@example.com")),
                        phone_field(false),
                    ]))
                    .child(div().flex().gap(px(SPACE_400)).children([
                        text_field("Password", Need::Required, Entry::Hidden("bluekettle")),
                        text_field("Password", Need::Required, Entry::Shown("bluekettle")),
                    ]))
                    .child(div().flex().gap(px(SPACE_400)).children([
                        text_field("City", Need::Required, Entry::Selected("London")),
                        phone_field(true),
                    ])),
            )
    }

    /// The Tabs page: a primary tab row and a secondary one, three tabs each, first selected.
    fn tabs_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Tabs", "Moves between pages of content", cx))
            .child(captioned([(tab_row(true), "Primary"), (tab_row(false), "Secondary")]))
    }

    /// The Slider page: a continuous slider at 60 per cent.
    fn slider_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Slider", "Continuous, 60 per cent", cx))
            .child(div().flex().child(continuous_slider()))
    }

    /// The Separator page: Material's divider, across and down.
    fn separator_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Separator", "Horizontal and vertical dividers", cx))
            .child(captioned([
                (horizontal_divider(), "Horizontal"),
                (vertical_divider(), "Vertical"),
            ]))
    }

    /// The Segmented control page: Material's outlined segmented button, and a soft one of ours.
    /// Each is one pill with one filled segment, and no line: a line under the chosen one means
    /// Tabs.
    fn segmented_control_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Segmented control", "Changes a setting on the same page", cx))
            .child(captioned([(segmented_button(), "Outlined"), (segmented_soft(), "Soft")]))
    }

    /// The Search input page: Material's search bar at rest, at its minimum width.
    fn search_input_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Search input", "Search bar at rest, 360 px", cx))
            .child(search_bar())
    }

    /// The Radio button page: one chosen, one not, each in its state layer.
    fn radio_button_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Radio button", "Selected and unselected", cx))
            .child(captioned([
                (radio_button(true), "Selected"),
                (radio_button(false), "Unselected"),
            ]))
    }

    /// The Progress indicator page: the circular indicator at 60 per cent in both sizes, and
    /// the loading indicator.
    fn progress_indicator_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header(
                "Progress indicator",
                "Circular, determinate, 60 per cent, and the loading indicator",
                cx,
            ))
            .child(captioned([
                (circular_indicator(circular::SIZE), "40 px"),
                (circular_indicator(circular::LARGE_SIZE), "Large, 48 px"),
                (loading_indicator(), "Loading indicator, 38 px"),
            ]))
    }

    /// The Progress bar page: the linear indicator at 60 per cent, 4 px tall and then 10 px.
    fn progress_bar_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Progress bar", "Linear, determinate, 60 per cent", cx))
            .child(captioned([
                (linear_indicator(linear::HEIGHT), "4 px"),
                (linear_indicator(linear::LARGE_HEIGHT), "Large, 10 px"),
            ]))
    }

    /// The Navigation page: Material's navigation bar across the page, one destination active.
    fn navigation_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Navigation", "Navigation bar, one destination active", cx))
            .child(navigation_bar())
    }

    /// The Modal page: Material's basic dialog at its narrowest.
    fn modal_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Modal", "Basic dialog, 280 px", cx))
            .child(div().flex().child(basic_dialog()))
    }

    /// The List page: one list with a one-line, a two-line and a three-line item.
    fn list_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("List", "One, two and three lines", cx))
            .child(list_of_three())
    }

    /// The Icon page: four symbols at the default 24 px, then one symbol at each size.
    fn icon_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Icon", "Material Symbols Outlined", cx))
            .child(captioned(ICON_SYMBOLS.map(|(name, path)| (symbol(path, icon::SIZE), name))))
            .child(
                section("Sizes").child(captioned(
                    ICON_SIZES.map(|(size, name, path)| (symbol(path, size), name)),
                )),
            )
    }

    /// The Header page: Material's small top app bar at rest, then scrolled, each across the
    /// page with its caption beneath.
    fn header_page(&self, cx: &mut Context<Self>) -> Div {
        let bar = |scrolled: bool, text: &'static str| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(SPACE_300))
                .child(top_app_bar(scrolled))
                .child(caption(text))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Header", "Small top app bar", cx))
            .child(bar(false, "At rest"))
            .child(bar(true, "Scrolled"))
    }

    /// The Dropdown menu page: the same three items as text, then with leading icons.
    fn dropdown_menu_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Dropdown menu", "Three items, open", cx))
            .child(captioned([(dropdown_menu(false), "Text"), (dropdown_menu(true), "With icons")]))
    }

    /// The Drawer page: the drawer down the left at the page's full height, as it would stand
    /// against a window's edge, and the heading beside it.
    fn drawer_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_start()
            .gap(px(SPACE_600))
            .child(navigation_drawer())
            .child(div().flex_1().child(self.header("Drawer", "Modal, one destination active", cx)))
    }

    /// The Datepicker page: the dialog at full size on the left, since it is taller than a
    /// heading leaves room for, and the heading beside it.
    fn datepicker_page(&self, cx: &mut Context<Self>) -> Div {
        div().flex().items_start().gap(px(SPACE_600)).child(date_picker_dialog()).child(
            div().flex_1().child(self.header("Datepicker", "The dialog, one date picked", cx)),
        )
    }

    /// The Date input page: the dialog at full size on the left, since it is taller than a
    /// heading leaves room for, and the heading beside it.
    fn date_input_page(&self, cx: &mut Context<Self>) -> Div {
        div().flex().items_start().gap(px(SPACE_600)).child(date_input_dialog()).child(
            div().flex_1().child(self.header("Date input", "The dialog, with a date typed", cx)),
        )
    }

    /// The Combobox page: the outlined field at rest, hovered, focused and disabled, then open
    /// with its menu under it.
    fn combobox_page(&self, cx: &mut Context<Self>) -> Div {
        // Not `captioned`: the open menu hangs over where its caption would sit, so that column
        // holds the caption down past the menu, and the fields line up at the top.
        let columns = COMBOBOX_STATES.map(|(state, open)| {
            let mut column = div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(SPACE_300))
                .child(combobox_field(state, open));
            if open {
                column = column.child(div().h(px(combobox_menu_height())));
            }
            column.child(caption(if open { "Open" } else { state.name() }))
        });
        let row = div().flex().items_start().gap(px(SPACE_400)).children(columns);
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Combobox", "Outlined, with a value", cx))
            .child(row)
    }

    /// The Checkbox page: the five states unselected, then selected.
    fn checkbox_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Checkbox", "Unselected and selected", cx))
            .child(section("Unselected").child(states(|state| checkbox(false, state))))
            .child(section("Selected").child(states(|state| checkbox(true, state))))
    }

    /// The Card page: a column per state, and in each the elevated, filled and outlined card
    /// stacked, with the kinds named down the left. A card's state shows in its shadow.
    fn card_page(&self, cx: &mut Context<Self>) -> Div {
        let stack = |make: &dyn Fn(Card) -> Div| {
            div().flex().flex_col().gap(px(SPACE_150)).children(Card::ALL.map(make))
        };
        let legend = stack(&|kind| {
            div().h(px(CARD_HEIGHT)).w(px(72.)).flex().items_center().child(caption(kind.name()))
        });
        let columns = CardState::ALL.map(|state| (stack(&|kind| card(kind, state)), state.name()));
        let row = captioned([(legend, "")].into_iter().chain(columns));
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Card", "Elevated, filled and outlined", cx))
            .child(row)
    }

    /// The Button group page: the standard group at rest and with its middle button pressed, then
    /// the connected group at rest, with its middle button selected, and with it pressed.
    fn button_group_page(&self, cx: &mut Context<Self>) -> Div {
        use Connected::*;
        let standard = captioned([
            (standard_group(None), "Standard"),
            (standard_group(Some(1)), "Middle pressed"),
        ]);
        let connected = captioned([
            (connected_group([Unselected; 3]), "Connected"),
            (connected_group([Unselected, Selected, Unselected]), "Middle selected"),
            (connected_group([Unselected, Pressed, Unselected]), "Middle pressed"),
        ]);
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Button group", "Small: standard and connected", cx))
            .child(standard)
            .child(connected)
    }

    /// The Badge page: name, the two sizes with one, two and more digits, then each on an icon.
    /// Material defines no states for a badge, so there is no state row and no playground.
    fn badge_page(&self, cx: &mut Context<Self>) -> Div {
        // Each badge sits centred in a large badge's height, so the dot is level with the pills.
        let level = |badge: Div| div().h(px(badge::LARGE_SIZE)).flex().items_center().child(badge);
        let sizes = captioned([
            (level(badge(None)), "Small"),
            (level(badge(Some("1"))), "Large"),
            (level(badge(Some("99"))), "Two digits"),
            (level(badge(Some("999+"))), "Three digits and more"),
        ]);
        let on_icons = captioned([(badged_icon(None), "Small"), (badged_icon(Some("3")), "Large")]);
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_600))
            .child(self.header("Badge", "Small and large", cx))
            .child(sizes)
            .child(section("On an icon").child(on_icons))
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = match self.page {
            Some("Badge") => self.badge_page(cx),
            Some("Button") => self.button_page(cx),
            Some("Button group") => self.button_group_page(cx),
            Some("Card") => self.card_page(cx),
            Some("Checkbox") => self.checkbox_page(cx),
            Some("Combobox") => self.combobox_page(cx),
            Some("Date input") => self.date_input_page(cx),
            Some("Datepicker") => self.datepicker_page(cx),
            Some("Drawer") => self.drawer_page(cx),
            Some("Dropdown menu") => self.dropdown_menu_page(cx),
            Some("Header") => self.header_page(cx),
            Some("Icon") => self.icon_page(cx),
            Some("List") => self.list_page(cx),
            Some("Modal") => self.modal_page(cx),
            Some("Navigation") => self.navigation_page(cx),
            Some("Progress bar") => self.progress_bar_page(cx),
            Some("Progress indicator") => self.progress_indicator_page(cx),
            Some("Radio button") => self.radio_button_page(cx),
            Some("Search input") => self.search_input_page(cx),
            Some("Segmented control") => self.segmented_control_page(cx),
            Some("Separator") => self.separator_page(cx),
            Some("Slider") => self.slider_page(cx),
            Some("Tabs") => self.tabs_page(cx),
            Some("Text input") => self.text_input_page(cx),
            Some("Toast") => self.toast_page(cx),
            Some("Toggle") => self.toggle_page(cx),
            Some("Tooltip") => self.tooltip_page(cx),
            _ => self.library(cx),
        };
        div().size_full().p(px(SPACE_600)).bg(rgb(PAPER)).child(page)
    }
}
