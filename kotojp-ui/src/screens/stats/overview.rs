use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_forecast_14d, koto_heatmap_30d,
    koto_maturity_bar,
};
use crate::theme::KotoTheme;
use gpui::{
    Context, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};

pub(super) fn render_leech_card(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> Div {
    let mut leech_card = koto_card(theme).flex().flex_col().gap(px(10.0)).child(
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(16.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child("Từ hay quên"),
            )
            .child(if !app.state.leeches.is_empty() {
                koto_button(
                    "stats-leech-review",
                    Some(icons::PLAY),
                    "Ôn ngay nhóm này",
                    ButtonVariant::Primary,
                    32.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.start_leech_flashcard_session();
                    cx.notify();
                }))
                .into_any_element()
            } else {
                div().into_any_element()
            }),
    );

    if app.state.leeches.is_empty() {
        leech_card = leech_card.child(
            div()
                .py(px(20.0))
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.5))
                .text_color(theme.text_muted)
                .child("Tuyệt vời! Bạn chưa bị vấp từ nào quá 3 lần."),
        );
    } else {
        let mut list_col = div().flex().flex_col().gap(px(8.0)).w_full();
        for (idx, w) in app.state.leeches.clone().into_iter().enumerate() {
            let w_open = w.clone();
            let w_speak = if w.hiragana.is_empty() {
                w.kanji.clone()
            } else {
                w.hiragana.clone()
            };
            list_col = list_col.child(
                div()
                    .id(("stats-leech-row", idx))
                    .p(px(10.0))
                    .rounded(px(12.0))
                    .bg(theme.surface_var)
                    .border_1()
                    .border_color(theme.border)
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.primary))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.state.open_vocab_in_dictionary(w_open.clone());
                        this.sync_inputs_from_state(window, cx);
                        cx.notify();
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_baseline()
                            .gap(px(8.0))
                            .flex_1()
                            .min_w(px(0.0))
                            .child(
                                div()
                                    .font_family(FONT_JP_FAMILY)
                                    .text_size(px(16.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(w.kanji.clone()),
                            )
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(13.0))
                                    .text_color(theme.text_secondary)
                                    .child(format!("({}) — {}", w.hiragana, w.meaning)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(koto_badge(
                                None,
                                format!("{} lần", w.lapses),
                                theme.accent_soft,
                                theme.on_accent_soft,
                                None,
                            ))
                            .child(
                                koto_button(
                                    ("stats-leech-speak", idx),
                                    Some(icons::SPEAKER),
                                    "",
                                    ButtonVariant::Secondary,
                                    28.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.platform.speak_japanese(&w_speak, 1.0);
                                    },
                                )),
                            ),
                    ),
            );
        }
        leech_card = leech_card.child(list_col);
    }
    leech_card
}

pub(super) fn render_overview_cards(app: &KotoAppView, theme: &KotoTheme) -> (Div, Div, Div) {
    let heatmap_card = koto_card(theme)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child("Biểu đồ chuyên cần 30 ngày"),
        )
        .child(koto_heatmap_30d(&app.state.stats.heatmap_30d, theme));
    let forecast_card = koto_card(theme)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child("Dự báo ôn tập 14 ngày tới"),
        )
        .child(koto_forecast_14d(&app.state.forecast_14d, theme));
    let maturity_card = koto_card(theme)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child("Mức độ thành thạo thẻ học"),
        )
        .child(koto_maturity_bar(&app.state.maturity, theme));
    (heatmap_card, forecast_card, maturity_card)
}
