use gpui::{Context, Window, div, prelude::*, px, rgb};

pub struct OneButton;

impl Render for OneButton {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().items_center().justify_center().bg(rgb(0xf5f5f7)).child(
            div()
                .id("save")
                .px(px(8.))
                .py(px(12.))
                .rounded(px(10.))
                .bg(rgb(0x1d1d1f))
                .text_color(rgb(0xffffff))
                .child("Save changes"),
        )
    }
}
