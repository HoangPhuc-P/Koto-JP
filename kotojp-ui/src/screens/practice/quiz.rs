use super::render_lesson_dropdown;
use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_dropdown_button,
    koto_soft_card, svg_icon,
};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

pub(super) fn render_quiz(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let total = app.state.quiz_questions.len();
    let cur = (app.state.quiz_index + 1).min(total.max(1));
    let is_last = total > 0 && app.state.quiz_index + 1 == total;

    let mut modes = div().flex().flex_row().flex_wrap().gap(px(8.0));
    let lesson_btn_lbl = if app.state.quiz_lesson_filter < 0 {
        "Tất cả bài".to_string()
    } else if app.state.quiz_lesson_filter == 0 {
        "Từ của tôi".to_string()
    } else {
        format!("Bài {}", app.state.quiz_lesson_filter)
    };
    modes = modes.child(
        koto_dropdown_button(
            "quiz-lesson-toggle",
            Some(icons::BOOK),
            lesson_btn_lbl,
            33.0,
            theme,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.state.quiz_lesson_picker_open = !this.state.quiz_lesson_picker_open;
            cx.notify();
        })),
    );
    for (qi, (qm, label)) in [
        ("meaning", "Chọn nghĩa"),
        ("reading", "Chọn cách đọc"),
        ("listening", "Nghe hiểu"),
        ("fill_blank", "Điền vào câu"),
    ]
    .iter()
    .enumerate()
    {
        let mode_str = *qm;
        modes = modes.child(
            koto_chip(
                ("quiz-mode", qi),
                None,
                *label,
                app.state.quiz_mode == mode_str,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state
                    .start_quiz_session(mode_str, Some(this.platform.as_ref()));
                this.sync_quiz_audio_loop(cx);
                cx.notify();
            })),
        );
    }

    let top = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(modes)
        .child(koto_badge(
            None,
            format!("Câu {}/{} · Điểm {}", cur, total, app.state.quiz_score),
            theme.primary_soft,
            theme.on_primary_soft,
            None,
        ));

    let body = if let Some(q) = app.state.quiz_questions.get(app.state.quiz_index).cloned() {
        let prompt_block = if app.state.quiz_mode == "listening" {
            let p_txt = q.prompt.clone();
            let p_loop = q.prompt.clone();
            let rate = app.state.quiz_audio_rate;
            let rate_lbl = if (rate - 0.75).abs() < 0.05 {
                "Tốc độ: 0.75x"
            } else {
                "Tốc độ: 1.0x"
            };
            let show_jp_text = !app.state.quiz_hide_text || app.state.quiz_chosen_idx.is_some();
            let mut blk = div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(18.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("Nghe phát âm (Shadowing) và chọn nghĩa đúng:"),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(
                            koto_button(
                                "quiz-listen-play",
                                Some(icons::SPEAKER),
                                "Nghe lại",
                                ButtonVariant::Primary,
                                36.0,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, _| {
                                    let r = this.state.quiz_audio_rate;
                                    this.platform.speak_japanese(&p_txt, r);
                                },
                            )),
                        )
                        .child(
                            koto_chip(
                                "quiz-listen-rate",
                                Some(icons::SPEAKER_SLOW),
                                rate_lbl,
                                (rate - 0.75).abs() < 0.05,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.state.toggle_quiz_audio_rate();
                                    this.platform
                                        .speak_japanese(&p_loop, this.state.quiz_audio_rate);
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            koto_chip(
                                "quiz-listen-loop",
                                Some(icons::SYNC),
                                if app.state.quiz_audio_loop {
                                    "Lặp lại: Bật"
                                } else {
                                    "Lặp lại: Tắt"
                                },
                                app.state.quiz_audio_loop,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.toggle_quiz_audio_loop();
                                if this.state.quiz_audio_loop
                                    && let Some(cur_q) =
                                        this.state.quiz_questions.get(this.state.quiz_index)
                                {
                                    this.platform
                                        .speak_japanese(&cur_q.prompt, this.state.quiz_audio_rate);
                                }
                                this.sync_quiz_audio_loop(cx);
                                cx.notify();
                            })),
                        )
                        .child(
                            koto_chip(
                                "quiz-listen-hide-text",
                                None,
                                if app.state.quiz_hide_text {
                                    "Đang ẩn chữ Nhật"
                                } else {
                                    "Ẩn chữ Nhật"
                                },
                                app.state.quiz_hide_text,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.toggle_quiz_hide_text();
                                cx.notify();
                            })),
                        ),
                );
            if show_jp_text {
                blk = blk.child(
                    koto_soft_card(theme.surface_var, theme.border).child(
                        div()
                            .font_family(FONT_JP_FAMILY)
                            .text_size(px(22.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(q.prompt.clone()),
                    ),
                );
            } else {
                blk = blk.child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(theme.text_muted)
                        .child("Chữ Nhật đang ẩn cho đến khi bạn trả lời câu hỏi."),
                );
            }
            blk
        } else {
            let mut d = div().flex().flex_col().gap(px(4.0)).child(
                div()
                    .font_family(FONT_JP_FAMILY)
                    .text_size(px(30.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(q.prompt.clone()),
            );
            if !q.sub_prompt.is_empty() {
                d = d.child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.0))
                        .text_color(theme.text_muted)
                        .child(q.sub_prompt.clone()),
                );
            }
            d
        };

        let opt_cols = if content_w >= 580.0 { 2 } else { 1 };
        let mut opts_grid = div().flex().flex_col().gap(px(10.0)).w_full();
        for (ri, pair) in q.options.chunks(opt_cols).enumerate() {
            let mut row = div().flex().flex_row().gap(px(10.0)).w_full();
            for (oi, opt_text) in pair.iter().enumerate() {
                let idx = ri * opt_cols + oi;
                let (bg, fg, b_col) = if let Some(chosen) = app.state.quiz_chosen_idx {
                    if idx as i32 == q.correct_index {
                        (theme.good_bg, theme.good_fg, theme.good)
                    } else if idx == chosen {
                        (theme.again_bg, theme.again_fg, theme.again)
                    } else {
                        (theme.surface_var, theme.text_muted, theme.border)
                    }
                } else {
                    (theme.surface_var, theme.text_primary, theme.border_strong)
                };

                row = row.child(
                    div()
                        .id(("quiz-opt", idx))
                        .flex_1()
                        .min_w(px(0.0))
                        .min_h(px(52.0))
                        .px(px(14.0))
                        .py(px(10.0))
                        .rounded(px(12.0))
                        .bg(bg)
                        .border_2()
                        .border_color(b_col)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .cursor_pointer()
                        .hover(|s| s.border_color(theme.primary))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.answer_quiz(idx);
                            this.sync_quiz_audio_loop(cx);
                            this.schedule_auto_backup(cx);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(px(6.0))
                                .bg(theme.surface)
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(11.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_muted)
                                .child(format!("{}", idx + 1)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(14.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(fg)
                                .child(opt_text.clone()),
                        ),
                );
            }
            opts_grid = opts_grid.child(row);
        }

        let mut card = koto_card(theme)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(prompt_block)
            .child(opts_grid);

        if let Some(chosen) = app.state.quiz_chosen_idx {
            let ok = chosen as i32 == q.correct_index;
            let (bg, fg, b_col) = if ok {
                (theme.good_bg, theme.good_fg, theme.good)
            } else {
                (theme.again_bg, theme.again_fg, theme.again)
            };
            let msg = if ok {
                "Chính xác!".to_string()
            } else {
                format!("Chưa đúng — Đáp án đúng: {}", q.correct_answer)
            };
            card = card.child(
                koto_soft_card(bg, b_col)
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(svg_icon(
                                if ok { icons::CHECK } else { icons::CLOSE },
                                16.0,
                                fg,
                            ))
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(14.5))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(fg)
                                    .child(msg),
                            ),
                    )
                    .child(
                        koto_button(
                            "quiz-next-btn",
                            Some(icons::CHEVRON_RIGHT),
                            if is_last {
                                "Xem kết quả"
                            } else {
                                "Câu tiếp theo"
                            },
                            ButtonVariant::Primary,
                            34.0,
                            theme,
                        )
                        .tooltip(|window, cx| {
                            gpui_component::tooltip::Tooltip::new("Phím tắt: Enter")
                                .build(window, cx)
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.next_quiz_question(Some(this.platform.as_ref()));
                            this.sync_quiz_audio_loop(cx);
                            cx.notify();
                        })),
                    ),
            );
        }

        card.into_any_element()
    } else {
        koto_card(theme)
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.0))
            .py(px(28.0))
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(24.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.primary)
                    .child(format!(
                        "Kết quả Trắc nghiệm: {}/{}",
                        app.state.quiz_score, total
                    )),
            )
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(14.0))
                    .text_color(theme.text_secondary)
                    .child(if total == 0 {
                        "Chưa đủ câu hỏi cho bài học này ở chế độ hiện tại."
                    } else {
                        "Làm thêm bộ câu hỏi mới để luyện phản xạ nhé!"
                    }),
            )
            .child(
                koto_button(
                    "quiz-restart",
                    Some(icons::SHUFFLE),
                    "Làm bộ mới",
                    ButtonVariant::Primary,
                    38.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    let m = this.state.quiz_mode.clone();
                    this.state
                        .start_quiz_session(&m, Some(this.platform.as_ref()));
                    this.sync_quiz_audio_loop(cx);
                    cx.notify();
                })),
            )
            .into_any_element()
    };

    let mut inner = div()
        .w_full()
        .max_w(px(720.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(top);

    if app.state.quiz_lesson_picker_open {
        inner = inner.child(render_lesson_dropdown(
            "quiz-lesson-pick",
            app.state.quiz_lesson_filter,
            app,
            theme,
            cx,
            |this, lid, _, cx| {
                this.state.quiz_lesson_filter = lid;
                let m = this.state.quiz_mode.clone();
                this.state
                    .start_quiz_session(&m, Some(this.platform.as_ref()));
                this.sync_quiz_audio_loop(cx);
            },
        ));
    }

    div()
        .w_full()
        .flex()
        .justify_center()
        .child(inner.child(body))
        .into_any_element()
}
