//! The panel beside the app. Built on GPUI's own inspector.

use std::{cell::RefCell, ops::RangeInclusive, path::Path, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Context, Div, DivInspectorState, Inspector, InspectorElementId,
    MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Stateful, Window, canvas, div, prelude::*,
    px, relative, rgb,
};

use crate::{Editor, Error, Place};

const INK: u32 = 0x1d1d1f;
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
    /// The value being dragged, before it is saved.
    dragging: Option<u16>,
    /// A value let go of on a token, waiting for the person to say what it applies to.
    pending: Option<u16>,
    message: Option<String>,
}

type Shared = Rc<RefCell<Session>>;

/// Adds Rustline to an app. `editor` decides which files it may change.
pub fn init(editor: Editor, cx: &mut App) {
    let session =
        Rc::new(RefCell::new(Session { editor, dragging: None, pending: None, message: None }));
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

fn panel(
    inspector: &mut Inspector,
    session: &Shared,
    window: &mut Window,
    cx: &mut Context<Inspector>,
) -> AnyElement {
    let choosing = inspector.is_picking();
    let body = if choosing {
        let mut session = session.borrow_mut();
        session.message = None;
        session.pending = None;
        div().child(heading("Choose something to adjust")).child(note("Click it in the app."))
    } else {
        div()
            .flex()
            .flex_col()
            .gap_6()
            .children(inspector.render_inspector_states(window, cx))
            .child(button("choose", "Choose something else", true).on_click(cx.listener(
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
    let (saved, token, dragging, pending, can_undo, message) = {
        let mut session = session.borrow_mut();
        let saved = session.editor.side_padding(&place);
        let token = session.editor.token(&place);
        let Session { dragging, pending, message, editor } = &*session;
        (saved, token, *dragging, *pending, editor.can_undo(), message.clone())
    };
    let (saved, token) = match (saved, token) {
        (Ok(saved), Ok(token)) => (saved, token),
        (Err(why), _) | (_, Err(why)) => {
            return div().child(heading("Nothing to adjust")).child(note(why.to_string()));
        }
    };
    let value = dragging.or(pending).map_or(saved, f32::from);
    if state.base_style.padding.left != Some(px(value).into()) {
        preview(id.clone(), value, window, cx);
    }

    let limits = session.borrow().editor.limits();
    let whole = value.round() as u16;
    let allowed = |to: Option<u16>| to.filter(|to| limits.contains(to));
    let step = |name: &'static str, label: &'static str, to: Option<u16>| {
        let (session, place) = (session.clone(), place.clone());
        button(name, label, to.is_some()).on_click(move |_, window, _| {
            if let Some(to) = to {
                save(&session, &place, to);
                window.refresh();
            }
        })
    };
    let undo = {
        let session = session.clone();
        button("undo", "Undo", can_undo).on_click(move |_, window, _| {
            let mut session = session.borrow_mut();
            session.pending = None;
            session.message = match session.editor.undo() {
                Ok(()) => None,
                Err(why) => Some(why.to_string()),
            };
            window.refresh();
        })
    };
    // A token is shared. Letting go asks whether the change is for this element or all of them.
    let choice = |name: &'static str, label: &'static str, all: bool| {
        let (session, place) = (session.clone(), place.clone());
        button(name, label, true).on_click(move |_, window, _| {
            apply(&session, &place, all);
            window.refresh();
        })
    };
    let file = Path::new(location.file()).file_name().unwrap_or_default().to_string_lossy();
    let status = message.unwrap_or_else(|| match (dragging, pending, &token) {
        (Some(_), ..) if whole == *limits.start() => {
            format!("{whole} px is the smallest this design allows.")
        }
        (Some(_), ..) if whole == *limits.end() => {
            format!("{whole} px is the largest this design allows.")
        }
        (Some(_), ..) => "Let go to save.".into(),
        (None, Some(_), Some(token)) => {
            format!("{} is shared. Save {whole} px for this one, or for all of them?", token.name)
        }
        (None, _, Some(token)) if can_undo => format!("Saved. It was {}.", token.name),
        (None, _, Some(token)) => format!("Drag to change it. It is {}.", token.name),
        (None, ..) if can_undo => format!("Saved in {file}."),
        (None, ..) => "Drag to change it.".into(),
    });
    let row = if pending.is_some() {
        div().flex().gap_2().child(choice("this", "This one only", false)).child(choice(
            "all",
            "All of them",
            true,
        ))
    } else {
        div()
            .flex()
            .gap_2()
            .child(step("less", "Less", allowed(whole.checked_sub(1))))
            .child(step("more", "More", allowed(whole.checked_add(1))))
            .child(undo)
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
        .child(slider(id, value, limits.clone(), place.clone(), session.clone()))
        .child(row)
        .child(note(status))
}

/// Saves a plain number. A token is not saved yet: the person chooses first.
fn save(session: &Shared, place: &Place, pixels: u16) {
    let mut session = session.borrow_mut();
    session.pending = None;
    session.message = match session.editor.set_side_padding(place, pixels) {
        Ok(()) => None,
        Err(Error::Token(_)) => {
            session.pending = Some(pixels);
            None
        }
        Err(why) => Some(why.to_string()),
    };
}

/// Saves the pending value for this element alone, or for everything that uses the token.
fn apply(session: &Shared, place: &Place, all: bool) {
    let mut session = session.borrow_mut();
    let Some(pixels) = session.pending.take() else { return };
    let result = if all {
        session.editor.set_token(place, pixels)
    } else {
        session.editor.detach(place, pixels)
    };
    session.message = match result {
        Ok(()) if all => {
            Some("Saved for all of them. The others change when the app is rebuilt.".into())
        }
        Ok(()) => None,
        Err(why) => Some(why.to_string()),
    };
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
    place: Place,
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
                let dragged = session.borrow_mut().dragging.take();
                if let Some(to) = dragged {
                    save(&session, &place, to);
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
fn button(name: &'static str, label: &'static str, enabled: bool) -> Stateful<Div> {
    let face = div()
        .id("face")
        .flex_1()
        .h(px(BUTTON))
        .px_4()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(rgb(LINE))
        .text_size(px(14.))
        .line_height(px(20.))
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(label);
    let face = if enabled {
        face.group_hover(name, |style| style.bg(rgb(HOVER)))
            .group_active(name, |style| style.bg(rgb(PRESSED)))
    } else {
        face.opacity(0.38)
    };
    div()
        .id(name)
        .group(name)
        .h(px(TARGET))
        .flex()
        .items_center()
        .when(enabled, |target| target.cursor_pointer())
        .child(face)
}
