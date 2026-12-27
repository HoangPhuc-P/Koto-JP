use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_progress_bar, koto_soft_card,
};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};

pub(super) fn render_typing(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    use gpui_component::input::Input;

    if app.state.fc_index >= app.state.fc_queue.len() {
        return div()
            .w_full()
            .flex()
            .justify_center()
            .pt(px(24.0))
            .child(
                koto_card(theme)
                    .w_full()
                    .max_w(px(560.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .child(koto_badge(
                        Some(icons::SPARKLES),
                        "Hoàn thành luyện gõ!",
                        theme.good_bg,
                        theme.good_fg,
                        None,
                    ))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(18.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(format!(
                                "Bạn vừa gõ {} thẻ · Đúng {}/{}",
                                app.state.fc_session_total,
                                app.state.fc_session_correct,
                                app.state.fc_session_total
                            )),
                    )
                    .child(
                        koto_button(
                            "typing-reload",
                            Some(icons::SYNC),
                            "Tải thêm thẻ",
                            ButtonVariant::Primary,
                            38.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.state
                                .start_flashcard_session(this.state.fc_lesson_filter);
                            this.typing_answer_input.update(cx, |inp, cx| {
                                inp.set_value(String::new(), window, cx);
                            });
                            cx.notify();
                        })),
                    ),
            )
            .into_any_element();
    }

    let card = app.state.fc_queue[app.state.fc_index].clone();
    let frac = (app.state.fc_index as f32) / (app.state.fc_queue.len().max(1) as f32);
    let submitted = app.state.typing_submitted;
    let is_ok = app.state.typing_is_correct;
    let speech = if card.hiragana.is_empty() {
        card.kanji.clone()
    } else {
        card.hiragana.clone()
    };

    let mut body = koto_card(theme)
        .w_full()
        .max_w(px(640.0))
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(koto_badge(
                    None,
                    format!(
                        "Thẻ {}/{} · {}",
                        app.state.fc_index + 1,
                        app.state.fc_queue.len(),
                        if card.lesson == 0 {
                            "Từ của tôi".to_string()
                        } else {
                            format!("Bài {}", card.lesson)
                        }
                    ),
                    theme.primary_soft,
                    theme.on_primary_soft,
                    None,
                ))
                .child(
                    koto_button(
                        "typing-speak",
                        Some(icons::SPEAKER),
                        "Nghe gợi ý",
                        ButtonVariant::Secondary,
                        30.0,
                        theme,
                    )
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.platform.speak_japanese(&speech, 1.0);
                    })),
                ),
        )
        .child(koto_progress_bar(
            frac,
            6.0,
            theme.surface_var,
            theme.primary_button,
        ))
        .child(
            div()
                .py(px(14.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(46.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(card.kanji.clone()),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_secondary)
                        .child(card.meaning.clone()),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(Input::new(&app.typing_answer_input).cleanable(true))
                .child(
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(14.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.primary)
                        .child(if app.state.typing_input_kana.is_empty() {
                            "Gõ Romaji để tự chuyển sang Hiragana (Active Recall)".to_string()
                        } else {
                            format!("Hiragana: {}", app.state.typing_input_kana)
                        }),
                ),
        );

    if submitted {
        body = body
            .child(
                koto_soft_card(
                    if is_ok { theme.good_bg } else { theme.again_bg },
                    if is_ok { theme.good } else { theme.again },
                )
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(if is_ok { theme.good_fg } else { theme.again_fg })
                        .child(if is_ok {
                            format!("Chính xác! {} ({})", card.hiragana, card.romaji)
                        } else {
                            format!(
                                "Chưa đúng — Đáp án đúng: {} ({})",
                                card.hiragana, card.romaji
                            )
                        }),
                )
                .child(if !app.state.fc_current_note.is_empty() {
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(if is_ok { theme.good_fg } else { theme.again_fg })
                        .child(format!("Ghi chú: {}", app.state.fc_current_note))
                } else if !card.note.is_empty() {
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(if is_ok { theme.good_fg } else { theme.again_fg })
                        .child(format!("Mẹo: {}", card.note))
                } else {
                    div()
                }),
            )
            .child(
                koto_button(
                    "typing-next",
                    Some(icons::CHEVRON_RIGHT),
                    "Thẻ tiếp theo (Enter)",
                    ButtonVariant::Primary,
                    44.0,
                    theme,
                )
                .w_full()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.state.next_typing_card();
                    this.typing_answer_input.update(cx, |inp, cx| {
                        inp.set_value(String::new(), window, cx);
                        inp.focus(window, cx);
                    });
                    cx.notify();
                })),
            );
    } else {
        body = body.child(
            koto_button(
                "typing-check",
                Some(icons::CHECK),
                "Kiểm tra đáp án (Enter)",
                ButtonVariant::Primary,
                44.0,
                theme,
            )
            .w_full()
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.submit_typing_answer(this.platform.as_ref());
                this.state.run_auto_backup_quietly(this.platform.as_ref());
                cx.notify();
            })),
        );
    }

    div()
        .w_full()
        .flex()
        .justify_center()
        .pt(px(8.0))
        .child(body)
        .into_any_element()
}
