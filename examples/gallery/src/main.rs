use gallery::{Assets, Gallery, HEIGHT, PANEL, WIDTH};
use gpui::{App, Bounds, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;

fn main() {
    application().with_assets(Assets).run(|cx: &mut App| {
        #[cfg(debug_assertions)]
        {
            let built_at = std::env::current_exe()
                .and_then(|app| app.metadata()?.modified())
                .expect("the app should know when it was built");
            let project = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
            let editor = rustline::Editor::new(project, built_at, 16..=48)
                .expect("the project folder should exist");
            rustline::init(editor, cx);
        }
        let bounds = Bounds::centered(None, size(px(WIDTH + PANEL), px(HEIGHT)), cx);
        let window = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| {
                #[cfg(debug_assertions)]
                rustline::show(_window, cx);
                cx.new(Gallery::new)
            },
        );
        cx.spawn(async move |_| window.await.expect("the window should open")).detach();
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
