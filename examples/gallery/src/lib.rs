//! Every component Rustline has tokens for, in every state Material defines, so a designer can
//! review each one on screen. Every size comes from `rustline_design`. The colours are our own.

use std::borrow::Cow;

use gpui::{
    AssetSource, BoxShadow, Context, Div, FocusHandle, FontWeight, Hsla, KeyDownEvent, Rgba,
    SharedString, Window, div, hsla, point, prelude::*, px, rgb, svg,
};
use rustline_design::component::{button_filled, button_small, combobox_outlined as combobox};
use rustline_design::reference::{SPACE_150, SPACE_300, SPACE_400, SPACE_600};
use rustline_design::system::{Corner, TypeStyle, elevation, state, target, typescale};

/// The gallery, in pixels. The Rustline panel sits beside it, as in the one-button app.
pub const WIDTH: f32 = 960.;
pub const HEIGHT: f32 = 520.;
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

/// A small filled button fixed in one state, built only from its tokens.
pub fn small_button(label: &'static str, state: State) -> Div {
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
    target(container)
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
    div().flex().items_end().gap(px(SPACE_400)).children(items)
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
    matches!(name, "Button" | "Combobox")
}

/// The gallery's own files, for the one icon it draws: a grid, for the library of components.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok(match path {
            "icons/grid_view.svg" => {
                Some(include_bytes!("../assets/icons/grid_view.svg").as_slice().into())
            }
            "icons/arrow_drop_down.svg" => {
                Some(include_bytes!("../assets/icons/arrow_drop_down.svg").as_slice().into())
            }
            "icons/arrow_drop_up.svg" => {
                Some(include_bytes!("../assets/icons/arrow_drop_up.svg").as_slice().into())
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
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = match self.page {
            Some("Button") => self.button_page(cx),
            Some("Combobox") => self.combobox_page(cx),
            _ => self.library(cx),
        };
        div().size_full().p(px(SPACE_600)).bg(rgb(PAPER)).child(page)
    }
}
