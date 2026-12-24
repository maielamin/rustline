//! The panel beside the app. Built on GPUI's own inspector.
//!
//! One row per property the chosen element lets you change, with a slider that previews as you
//! drag. **Save** writes them. **Reset** puts the files back as they were when the app was built.
//! If a value comes from a shared token, Save asks whether the change is for this one or all.

use std::{
    cell::RefCell, collections::HashMap, ops::RangeInclusive, path::Path, rc::Rc, sync::Arc,
    sync::LazyLock,
};

use gpui::{
    AnyElement, App, Bounds, Context, Div, DivInspectorState, Image, ImageFormat, Inspector,
    InspectorElementId, Length, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Stateful,
    Window, canvas, div, img, prelude::*, px, relative, rgb,
};

use crate::{Editor, Place, Property, Token};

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
    /// The property under the mouse during a drag, and its value.
    dragging: Option<(Property, u16)>,
    /// Values let go of, shown in the app, not saved yet.
    unsaved: HashMap<Property, u16>,
    /// Save reached a token: waiting to hear whether it is for this one or all of them.
    asking: Option<Property>,
    message: Option<String>,
}

impl Session {
    fn clear(&mut self) {
        self.dragging = None;
        self.unsaved.clear();
        self.asking = None;
        self.message = None;
    }

    fn shown(&self, property: Property, saved: f32) -> f32 {
        match self.dragging {
            Some((p, value)) if p == property => f32::from(value),
            _ => self.unsaved.get(&property).map_or(saved, |&v| f32::from(v)),
        }
    }
}

type Shared = Rc<RefCell<Session>>;

/// Adds Rustline to an app. `editor` decides which files it may change.
pub fn init(editor: Editor, cx: &mut App) {
    let session = Rc::new(RefCell::new(Session {
        editor,
        dragging: None,
        unsaved: HashMap::new(),
        asking: None,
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
        // The pick control, top left: choose something else. Its 48 px target bleeds 12 px into
        // the margin, plus the 3 px the symbol keeps inside its own box, so the ink sits flush with
        // the text below it. Optical alignment, not box maths.
        let pick = div()
            .id("pick")
            .size(px(TARGET))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(HOVER)))
            .active(|s| s.bg(rgb(PRESSED)))
            .on_click(cx.listener(|inspector, _, window, _| {
                inspector.start_picking();
                window.refresh();
            }))
            .child(img(GRID_ICON.clone()).size(px(24.)));
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(div().flex().justify_start().mt(px(-12.)).mb(px(-12.)).ml(px(-15.)).child(pick))
            .children(inspector.render_inspector_states(window, cx))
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
    // Everything the rows need, read in one borrow.
    struct Row {
        property: Property,
        saved: f32,
        shown: f32,
        token: Option<Token>,
        limits: RangeInclusive<u16>,
    }
    let (rows, dragging, unsaved, asking, changed, message) = {
        let mut session = session.borrow_mut();
        let properties = match session.editor.properties(&place) {
            Ok(properties) => properties,
            Err(why) => {
                return div().child(heading("Nothing to adjust")).child(note(why.to_string()));
            }
        };
        let mut rows = Vec::new();
        for property in properties {
            let (saved, token) = match (
                session.editor.value(&place, property),
                session.editor.token_of(&place, property),
            ) {
                (Ok(saved), Ok(token)) => (saved, token),
                (Err(why), _) | (_, Err(why)) => {
                    return div().child(heading("Nothing to adjust")).child(note(why.to_string()));
                }
            };
            let shown = session.shown(property, saved);
            let limits = session.editor.limits_of(property);
            rows.push(Row { property, saved, shown, token, limits });
        }
        let changed = session.editor.has_changes(&place);
        let Session { dragging, unsaved, asking, message, .. } = &*session;
        (rows, *dragging, unsaved.clone(), *asking, changed, message.clone())
    };
    if rows.is_empty() {
        return div()
            .child(heading("Nothing to adjust"))
            .child(note("This element has no number Rustline can change."));
    }
    let wanted: Vec<(Property, f32)> = rows.iter().map(|r| (r.property, r.shown)).collect();
    if wanted.iter().any(|&(property, value)| !previewed(&state.base_style, property, value)) {
        preview(id.clone(), wanted, window, cx);
    }

    let action = |name: &'static str, label: &'static str, kind: Kind, enabled: bool, act: Act| {
        let (session, place) = (session.clone(), place.clone());
        button(name, label, kind, enabled).on_click(move |_, window, _| {
            act(&session, &place);
            window.refresh();
        })
    };
    let row_of = |property: Property| rows.iter().find(|r| r.property == property);
    // Only a limit, a save or a refusal gets a line of text. The rows say the rest.
    let status = message.or_else(|| {
        let (property, value) = dragging?;
        let limits = row_of(property)?.limits.clone();
        if value == *limits.start() {
            Some(format!("{value} px is the smallest this design allows."))
        } else if value == *limits.end() {
            Some(format!("{value} px is the largest this design allows."))
        } else {
            None
        }
    });

    let mut column = div().flex().flex_col().gap_4();
    for row in &rows {
        let _ = row.saved;
        let mut title = div().flex().flex_col().child(heading(row.property.label()));
        if let Some(token) = &row.token {
            title = title.child(note(token.name.clone()).text_sm());
        }
        column = column
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(title)
                    .child(div().text_2xl().child(format!("{} px", row.shown))),
            )
            .child(slider(
                id.clone(),
                row.property,
                row.shown,
                row.limits.clone(),
                session.clone(),
            ));
        // Save stopped at this row's token: the question sits under its slider.
        if asking == Some(row.property) {
            column = column.child(
                div()
                    .flex()
                    .gap_2()
                    .child(action("this", "This one only", Kind::Secondary, true, apply_this))
                    .child(action("all", "All of them", Kind::Secondary, true, apply_all)),
            );
        }
    }
    if asking.is_none() {
        column = column.child(
            div()
                .flex()
                .gap_2()
                .child(action("save", "Save", Kind::Primary, !unsaved.is_empty(), save))
                .child(action(
                    "reset",
                    "Reset",
                    Kind::Secondary,
                    !unsaved.is_empty() || changed,
                    reset,
                )),
        );
    }
    if let Some(status) = status {
        column = column.child(note(status));
    }
    column
}

/// Google's `grid_view` symbol, embedded as bytes: the panel runs inside other people's apps and
/// cannot count on an icon file being served there. Licence beside the file.
static GRID_ICON: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../assets/grid_view.svg").to_vec(),
    ))
});

/// Whether the running app already shows this value for the property.
fn previewed(style: &gpui::StyleRefinement, property: Property, value: f32) -> bool {
    let length = px(value);
    match property {
        Property::SidePadding => style.padding.left == Some(length.into()),
        Property::Height => style.size.height == Some(Length::Definite(length.into())),
        Property::Gap => style.gap.width == Some(length.into()),
        Property::CornerRadius => style.corner_radii.top_left == Some(length.into()),
    }
}

type Act = fn(&Shared, &Place);

/// Saves the values let go of, in reading order. At a token, stops and asks.
fn save(session: &Shared, place: &Place) {
    let mut session = session.borrow_mut();
    save_pending(&mut session, place);
}

fn save_pending(session: &mut Session, place: &Place) {
    for property in Property::ALL {
        let Some(&pixels) = session.unsaved.get(&property) else { continue };
        if matches!(session.editor.token_of(place, property), Ok(Some(_))) {
            session.asking = Some(property);
            session.message = None;
            return;
        }
        let result = session.editor.set(place, property, pixels);
        if !finish(session, place, property, result, None) {
            return;
        }
    }
}

/// Writes the number in place of the token, so only this element changes. Then carries on saving.
fn apply_this(session: &Shared, place: &Place) {
    let mut session = session.borrow_mut();
    let Some(property) = session.asking.take() else { return };
    let Some(&pixels) = session.unsaved.get(&property) else { return };
    let result = session.editor.detach_property(place, property, pixels);
    if finish(&mut session, place, property, result, None) {
        save_pending(&mut session, place);
    }
}

/// Writes the number into the token's own line, so everything that uses it changes.
fn apply_all(session: &Shared, place: &Place) {
    let mut session = session.borrow_mut();
    let Some(property) = session.asking.take() else { return };
    let Some(&pixels) = session.unsaved.get(&property) else { return };
    let token = session.editor.token_of(place, property).ok().flatten();
    let result = session.editor.set_token_of(place, property, pixels);
    if finish(&mut session, place, property, result, token) {
        save_pending(&mut session, place);
    }
}

/// Records the outcome of one save. Returns whether it worked.
fn finish(
    session: &mut Session,
    place: &Place,
    property: Property,
    result: Result<(), crate::Error>,
    token: Option<Token>,
) -> bool {
    session.asking = None;
    let name = |path: &Path| path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    match (result, token) {
        (Ok(()), Some(token)) => {
            session.unsaved.remove(&property);
            session.message = Some(format!(
                "Saved for all of them in {}. The others change when the app is rebuilt.",
                name(&token.file)
            ));
            true
        }
        (Ok(()), None) => {
            session.unsaved.remove(&property);
            session.message = Some(format!("Saved in {}.", name(Path::new(&place.file))));
            true
        }
        (Err(why), _) => {
            session.message = Some(why.to_string());
            false
        }
    }
}

/// Drops what is not saved and puts the files back as they were when the app was built.
fn reset(session: &Shared, place: &Place) {
    let mut session = session.borrow_mut();
    let result = session.editor.reset(place);
    session.clear();
    session.message = result.err().map(|why| why.to_string());
}

/// Shows values in the running app without saving them.
fn preview(
    id: InspectorElementId,
    values: Vec<(Property, f32)>,
    window: &mut Window,
    cx: &mut App,
) {
    window.defer(cx, move |window, cx| {
        window.with_inspector_state::<DivInspectorState, _>(Some(&id), cx, |state, _| {
            let Some(state) = state else { return };
            for &(property, value) in &values {
                let length = px(value);
                match property {
                    Property::SidePadding => {
                        state.base_style.padding.left = Some(length.into());
                        state.base_style.padding.right = Some(length.into());
                    }
                    Property::Height => {
                        state.base_style.size.height = Some(Length::Definite(length.into()));
                    }
                    Property::Gap => {
                        state.base_style.gap.width = Some(length.into());
                        state.base_style.gap.height = Some(length.into());
                    }
                    Property::CornerRadius => {
                        let corners = &mut state.base_style.corner_radii;
                        corners.top_left = Some(length.into());
                        corners.top_right = Some(length.into());
                        corners.bottom_left = Some(length.into());
                        corners.bottom_right = Some(length.into());
                    }
                }
            }
        });
        window.refresh();
    });
}

fn slider(
    id: InspectorElementId,
    property: Property,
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
            session.asking = None;
            session.dragging = Some((property, at(event.position.x, &track.borrow())));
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
                if session.dragging.is_some_and(|(p, now)| p == property && now != to) {
                    session.dragging = Some((property, to));
                    window.refresh();
                    let _ = (&id, cx);
                }
            });
            window.on_mouse_event(move |_: &MouseUpEvent, _, window, _| {
                let mut session = session.borrow_mut();
                if let Some((p, to)) = session.dragging
                    && p == property
                {
                    session.dragging = None;
                    session.unsaved.insert(property, to);
                    window.refresh();
                }
            });
        },
    )
    .absolute()
    .size_full();
    div()
        .id(gpui::ElementId::Name(format!("slider-{}", property.label()).into()))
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
