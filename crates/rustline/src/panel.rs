//! The panel beside the app. Built on GPUI's own inspector.
//!
//! One row per property the chosen element lets you change, with a slider that previews as you
//! drag. **Save** writes it. **Reset** puts the file back as it was when the app was built. If the
//! value comes from a shared token, Save asks whether the change is for this one or all of them.

use std::{cell::RefCell, ops::RangeInclusive, path::Path, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Context, Div, DivInspectorState, Inspector, InspectorElementId,
    MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Stateful, Window, canvas, div, prelude::*,
    px, relative, rgb,
};

use crate::{Editor, Place, Token};

const INK: u32 = 0x1d1d1f;
const INK_HOVER: u32 = 0x3a3a3e;
const INK_PRESSED: u32 = 0x55555a;
const ON_INK: u32 = 0xffffff;
const QUIET: u32 = 0x5f5f66;
const LINE: u32 = 0xd8d8dd;
const SURFACE: u32 = 0xffffff;
const RUST: u32 = 0xb7410e;
const HOVER: u32 = 0xededed;
const PRESSED: u32 = 0xe4e4e4;
/// Material Design 3: the smallest area to press, and the height of a small button.
const TARGET: f32 = 48.;
const BUTTON: f32 = 40.;

struct Session {
    editor: Editor,
    /// The value under the mouse during a drag.
    dragging: Option<u16>,
    /// A value let go of, shown in the app, not saved yet.
    unsaved: Option<u16>,
    /// Save was pressed on a token: waiting to hear whether it is for this one or all of them.
    asking: bool,
    message: Option<String>,
}

impl Session {
    fn clear(&mut self) {
        self.dragging = None;
        self.unsaved = None;
        self.asking = false;
        self.message = None;
    }
}

type Shared = Rc<RefCell<Session>>;

/// Adds Rustline to an app. `editor` decides which files it may change.
pub fn init(editor: Editor, cx: &mut App) {
    let session = Rc::new(RefCell::new(Session {
        editor,
        dragging: None,
        unsaved: None,
        asking: false,
        message: None,
    }));
    let controls = session.clone();
    cx.register_inspector_element(move |_, _| {
        let session = controls.clone();
        move |id, state: &DivInspectorState, window: &mut Window, cx: &mut App| {
            element_controls(id, state, &session, window, cx)
        }
    });
    cx.set_inspector_renderer(Box::new(move |inspector, window, cx| {
        panel(inspector, &session, window, cx)
    }));
}

/// Opens the panel, ready to choose something.
pub fn show(window: &mut Window, cx: &mut App) {
    window.toggle_inspector(cx);
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// The one thing to do next: filled.
    Primary,
    /// A safe alternative: outlined.
    Secondary,
    /// A way out: plain text.
    Tertiary,
}

fn panel(
    inspector: &mut Inspector,
    session: &Shared,
    window: &mut Window,
    cx: &mut Context<Inspector>,
) -> AnyElement {
    let choosing = inspector.is_picking();
    let body = if choosing {
        session.borrow_mut().clear();
        div().child(heading("Choose something to adjust")).child(note("Click it in the app."))
    } else {
        div()
            .flex()
            .flex_col()
            .gap_6()
            .children(inspector.render_inspector_states(window, cx))
            .child(button("choose", "Choose another", Kind::Tertiary, true).on_click(cx.listener(
                |inspector, _, window, _| {
                    inspector.start_picking();
                    window.refresh();
                },
            )))
    };
    div()
        .size_full()
        .occlude()
        .p_8()
        .bg(rgb(SURFACE))
        .border_l_1()
        .border_color(rgb(LINE))
        .text_color(rgb(INK))
        .child(body)
        .into_any_element()
}

fn element_controls(
    id: InspectorElementId,
    state: &DivInspectorState,
    session: &Shared,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let location = id.path.source_location;
    let place = Place {
        file: location.file().into(),
        line: location.line() as usize,
        column: location.column() as usize,
    };
    let (saved, token, dragging, unsaved, asking, changed, message) = {
        let mut session = session.borrow_mut();
        let saved = session.editor.side_padding(&place);
        let token = session.editor.token(&place);
        let changed = session.editor.has_changes(&place);
        let Session { dragging, unsaved, asking, message, .. } = &*session;
        (saved, token, *dragging, *unsaved, *asking, changed, message.clone())
    };
    let (saved, token) = match (saved, token) {
        (Ok(saved), Ok(token)) => (saved, token),
        (Err(why), _) | (_, Err(why)) => {
            return div().child(heading("Nothing to adjust")).child(note(why.to_string()));
        }
    };
    let value = dragging.or(unsaved).map_or(saved, f32::from);
    if state.base_style.padding.left != Some(px(value).into()) {
        preview(id.clone(), value, window, cx);
    }

    let limits = session.borrow().editor.limits();
    let whole = value.round() as u16;
    let action = |name: &'static str, label: &'static str, kind: Kind, enabled: bool, act: Act| {
        let (session, place) = (session.clone(), place.clone());
        button(name, label, kind, enabled).on_click(move |_, window, _| {
            act(&session, &place);
            window.refresh();
        })
    };
    let status = message.unwrap_or_else(|| match (dragging, unsaved, asking, &token) {
        (Some(_), ..) if whole == *limits.start() => {
            format!("{whole} px is the smallest this design allows.")
        }
        (Some(_), ..) if whole == *limits.end() => {
            format!("{whole} px is the largest this design allows.")
        }
        (Some(_), ..) => String::new(),
        (None, Some(_), true, Some(token)) => {
            format!("{} is shared. Save {whole} px for this one, or for all of them?", token.name)
        }
        (None, Some(_), _, Some(token)) => format!("Not saved yet. It is {}, shared.", token.name),
        (None, Some(_), ..) => "Not saved yet.".into(),
        (None, None, _, Some(token)) => format!("It is {}, shared.", token.name),
        (None, None, ..) => "Drag to change it.".into(),
    });
    let row = if asking {
        div()
            .flex()
            .gap_2()
            .child(action("this", "This one only", Kind::Secondary, true, apply_this))
            .child(action("all", "All of them", Kind::Secondary, true, apply_all))
    } else {
        div()
            .flex()
            .gap_2()
            .child(action("save", "Save", Kind::Primary, unsaved.is_some(), save))
            .child(action("reset", "Reset", Kind::Secondary, unsaved.is_some() || changed, reset))
    };

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .child(heading("Side padding"))
                .child(div().text_2xl().child(format!("{value} px"))),
        )
        .child(slider(id, value, limits.clone(), session.clone()))
        .child(row)
        .child(note(status))
}

type Act = fn(&Shared, &Place);

/// Saves the value let go of. On a token, asks first.
fn save(session: &Shared, place: &Place) {
    let mut session = session.borrow_mut();
    let Some(pixels) = session.unsaved else { return };
    let shared = matches!(session.editor.token(place), Ok(Some(_)));
    if shared {
        session.asking = true;
        session.message = None;
        return;
    }
    let result = session.editor.set_side_padding(place, pixels);
    finish(&mut session, place, result, None);
}

/// Writes the number in place of the token, so only this element changes.
fn apply_this(session: &Shared, place: &Place) {
    let mut session = session.borrow_mut();
    let Some(pixels) = session.unsaved else { return };
    let result = session.editor.detach(place, pixels);
    finish(&mut session, place, result, None);
}

/// Writes the number into the token's own line, so everything that uses it changes.
fn apply_all(session: &Shared, place: &Place) {
    let mut session = session.borrow_mut();
    let Some(pixels) = session.unsaved else { return };
    let token = session.editor.token(place).ok().flatten();
    let result = session.editor.set_token(place, pixels);
    finish(&mut session, place, result, token);
}

fn finish(
    session: &mut Session,
    place: &Place,
    result: Result<(), crate::Error>,
    token: Option<Token>,
) {
    session.asking = false;
    session.message = Some(match (result, token) {
        (Ok(()), Some(token)) => {
            session.unsaved = None;
            format!(
                "Saved for all of them in {}. The others change when the app is rebuilt.",
                token.file.file_name().unwrap_or_default().to_string_lossy()
            )
        }
        (Ok(()), None) => {
            session.unsaved = None;
            format!(
                "Saved in {}.",
                Path::new(&place.file).file_name().unwrap_or_default().to_string_lossy()
            )
        }
        (Err(why), _) => why.to_string(),
    });
}

/// Drops what is not saved and puts the file back as it was when the app was built.
fn reset(session: &Shared, place: &Place) {
    let mut session = session.borrow_mut();
    let result = session.editor.reset(place);
    session.clear();
    session.message = Some(match result {
        Ok(()) => "Back to how it was built.".into(),
        Err(why) => why.to_string(),
    });
}

/// Shows a value in the running app without saving it.
fn preview(id: InspectorElementId, value: f32, window: &mut Window, cx: &mut App) {
    window.defer(cx, move |window, cx| {
        window.with_inspector_state::<DivInspectorState, _>(Some(&id), cx, |state, _| {
            if let Some(state) = state {
                state.base_style.padding.left = Some(px(value).into());
                state.base_style.padding.right = Some(px(value).into());
            }
        });
        window.refresh();
    });
}

fn slider(
    id: InspectorElementId,
    value: f32,
    limits: RangeInclusive<u16>,
    session: Shared,
) -> impl IntoElement {
    let (min, max) = (f32::from(*limits.start()), f32::from(*limits.end()));
    let filled = relative(((value - min) / (max - min)).clamp(0., 1.));
    let track: Rc<RefCell<Bounds<Pixels>>> = Rc::default();
    let at = move |x: Pixels, track: &Bounds<Pixels>| {
        let along = (x - track.origin.x) / track.size.width;
        (min + along.clamp(0., 1.) * (max - min)).round() as u16
    };
    let start = {
        let (session, track) = (session.clone(), track.clone());
        move |event: &gpui::MouseDownEvent, window: &mut Window, _: &mut App| {
            let mut session = session.borrow_mut();
            session.message = None;
            session.asking = false;
            session.dragging = Some(at(event.position.x, &track.borrow()));
            window.refresh();
        }
    };
    // Listens to the whole window, so a drag carries on outside the slider.
    let listen = canvas(
        move |bounds, _, _| *track.borrow_mut() = bounds,
        move |bounds, _, window, _| {
            let moving = session.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
                let mut session = moving.borrow_mut();
                let to = at(event.position.x, &bounds);
                if session.dragging.is_some_and(|now| now != to) {
                    session.dragging = Some(to);
                    preview(id.clone(), f32::from(to), window, cx);
                }
            });
            window.on_mouse_event(move |_: &MouseUpEvent, _, window, _| {
                let mut session = session.borrow_mut();
                if let Some(to) = session.dragging.take() {
                    session.unsaved = Some(to);
                    window.refresh();
                }
            });
        },
    )
    .absolute()
    .size_full();
    div()
        .id("slider")
        .relative()
        .h(px(TARGET))
        .flex()
        .items_center()
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, start)
        .child(div().absolute().w_full().h(px(4.)).rounded_full().bg(rgb(LINE)))
        .child(div().absolute().w(filled).h(px(4.)).rounded_full().bg(rgb(RUST)))
        .child(
            div().absolute().left(filled).ml(px(-10.)).size(px(20.)).rounded_full().bg(rgb(RUST)),
        )
        .child(listen)
}

fn heading(text: &'static str) -> Div {
    div().text_lg().font_weight(gpui::FontWeight::SEMIBOLD).child(text)
}

fn note(text: impl Into<gpui::SharedString>) -> Div {
    div().text_color(rgb(QUIET)).child(text.into())
}

/// The area you can press is taller than the button you can see.
fn button(name: &'static str, label: &'static str, kind: Kind, enabled: bool) -> Stateful<Div> {
    let face = div()
        .id("face")
        .flex_1()
        .h(px(BUTTON))
        .px_4()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(14.))
        .line_height(px(20.))
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(label);
    let face = match kind {
        Kind::Primary => face.bg(rgb(INK)).text_color(rgb(ON_INK)),
        Kind::Secondary => face.border_1().border_color(rgb(LINE)),
        Kind::Tertiary => face.text_color(rgb(QUIET)),
    };
    let face = match (enabled, kind) {
        (false, _) => face.opacity(0.38),
        (true, Kind::Primary) => face
            .group_hover(name, |style| style.bg(rgb(INK_HOVER)))
            .group_active(name, |style| style.bg(rgb(INK_PRESSED))),
        (true, _) => face
            .group_hover(name, |style| style.bg(rgb(HOVER)))
            .group_active(name, |style| style.bg(rgb(PRESSED))),
    };
    div()
        .id(name)
        .group(name)
        .flex_1()
        .h(px(TARGET))
        .flex()
        .items_center()
        .when(enabled, |target| target.cursor_pointer())
        .child(face)
}
