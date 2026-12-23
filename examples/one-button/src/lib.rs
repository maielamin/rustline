use gpui::{Context, FontWeight, Window, div, prelude::*, px, rgb};

pub mod material;
use material as m3;

pub struct OneButton;

impl Render for OneButton {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // The area you can press is taller than the button you can see.
        let target = div()
            .id("save")
            .group("save")
            .h(px(m3::TARGET))
            .flex()
            .items_center()
            .cursor_pointer()
            .on_click(|_, _, _| {});
        let button = div()
            .id("face")
            .h(px(m3::HEIGHT))
            .min_w(px(m3::MIN_WIDTH))
            .px(px(16.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(rgb(m3::FILL))
            .group_hover("save", |style| style.bg(rgb(m3::FILL_HOVER)))
            .group_active("save", |style| style.bg(rgb(m3::FILL_PRESSED)))
            .text_color(rgb(m3::LABEL))
            .text_size(px(m3::LABEL_SIZE))
            .line_height(px(m3::LABEL_LINE))
            .font_weight(FontWeight::MEDIUM)
            .child("Save changes");
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0xf5f5f7))
            .child(target.child(button))
    }
}
