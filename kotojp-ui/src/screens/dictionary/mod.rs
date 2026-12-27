mod detail;
mod list;

use self::detail::render_vocab_detail_pane;
use self::list::render_vocab_list_pane;
use crate::app::KotoAppView;
use crate::theme::KotoTheme;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};

pub fn render_dictionary(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let content_w = (f32::from(window.viewport_size().width) - 260.0).max(320.0);
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .w_full()
        .overflow_hidden()
        .child(
            div()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .overflow_hidden()
                .flex()
                .flex_row()
                .gap(px(14.0))
                .w_full()
                .child(render_vocab_list_pane(app, theme, content_w, cx))
                .child(render_vocab_detail_pane(app, theme, cx)),
        )
        .into_any_element()
}
