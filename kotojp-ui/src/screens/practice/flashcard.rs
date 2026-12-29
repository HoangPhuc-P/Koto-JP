use super::render_lesson_dropdown;
use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_dropdown_button, koto_progress_bar,
    koto_soft_card,
};
use crate::state::AppTab;
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, BoxShadow, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, hsla, point, px,
};
use kotojp_core::models::ReviewRating;

pub(super) fn render_flashcard(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    if app.state.fc_index >= app.state.fc_queue.len() {
        let acc = if app.state.fc_session_total > 0 {
            format!(
                "Bạn đã ôn {} thẻ · Ghi nhớ tốt {}/{} ({:.0}%)",
                app.state.fc_session_total,
                app.state.fc_session_correct,
                app.state.fc_session_total,
                (app.state.fc_session_correct as f32 / app.state.fc_session_total as f32) * 100.0
            )
        } else {
            "Bạn đã hoàn thành toàn bộ thẻ đến hạn trong hàng đợi này.".to_string()
        };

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
                        "Hoàn thành phiên học!",
                        theme.good_bg,
                        theme.good_fg,
                        None,
                    ))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(20.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child("Tuyệt vời! Đã ôn hết hàng đợi"),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(14.0))
                            .text_color(theme.text_secondary)
                            .child(acc),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(10.0))
                            .pt(px(6.0))
                            .child(if app.state.can_undo_fc && app.state.fc_index > 0 {
                                koto_button(
                                    "fc-done-undo",
                                    Some(icons::UNDO),
                                    "Hoàn tác thẻ cuối",
                                    ButtonVariant::Secondary,
                                    38.0,
                                    theme,
                                )
                                .tooltip(|window, cx| {
                                    gpui_component::tooltip::Tooltip::new(
                                        "Quay lại thẻ vừa chấm (Phím Z)",
                                    )
                                    .build(window, cx)
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.state.undo_flashcard();
                                    this.clear_typing_input(window, cx);
                                    cx.notify();
                                }))
                                .into_any_element()
                            } else {
                                div().into_any_element()
                            })
                            .child(
                                koto_button(
                                    "fc-reload",
                                    Some(icons::SYNC),
                                    if app.state.fc_lesson_filter > 0 {
                                        "Ôn lại bài này"
                                    } else {
                                        "Tải thêm thẻ"
                                    },
                                    ButtonVariant::Primary,
                                    38.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        let f = this.state.fc_lesson_filter;
                                        if f > 0 {
                                            this.state.start_lesson_practice_session(f);
                                        } else {
                                            this.state.start_flashcard_session(f);
                                        }
                                        this.clear_typing_input(window, cx);
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                koto_button(
                                    "fc-back-home",
                                    Some(icons::HOME),
                                    "Về Hôm nay",
                                    ButtonVariant::Secondary,
                                    38.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.state.active_tab = AppTab::Home;
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            )
            .into_any_element();
    }

    let card = app.state.fc_queue[app.state.fc_index].clone();
    let is_fav = card.is_favorite;
    let frac = (app.state.fc_index as f32) / (app.state.fc_queue.len().max(1) as f32);
    let speech = if card.hiragana.is_empty() {
        card.kanji.clone()
    } else {
        card.hiragana.clone()
    };
    let lesson_btn_lbl = if app.state.fc_lesson_filter < 0 {
        "Tất cả bài".to_string()
    } else if app.state.fc_lesson_filter == 0 {
        "Từ của tôi".to_string()
    } else {
        format!("Bài {}", app.state.fc_lesson_filter)
    };

    let top_bar = div()
        .w_full()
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
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(koto_badge(
                    None,
                    format!(
                        "Thẻ {}/{} · Bài {}",
                        app.state.fc_index + 1,
                        app.state.fc_queue.len(),
                        card.lesson
                    ),
                    theme.primary_soft,
                    theme.on_primary_soft,
                    None,
                ))
                .child(
                    koto_dropdown_button(
                        "fc-lesson-toggle",
                        Some(icons::BOOK),
                        lesson_btn_lbl,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.fc_lesson_picker_open = !this.state.fc_lesson_picker_open;
                        cx.notify();
                    })),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(8.0))
                .child(if app.state.can_undo_fc && app.state.fc_index > 0 {
                    koto_button(
                        "fc-undo-btn",
                        Some(icons::UNDO),
                        "Hoàn tác",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .tooltip(|window, cx| {
                        gpui_component::tooltip::Tooltip::new("Quay lại thẻ trước (Phím Z)")
                            .build(window, cx)
                    })
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.state.undo_flashcard();
                        this.clear_typing_input(window, cx);
                        cx.notify();
                    }))
                    .into_any_element()
                } else {
                    div().into_any_element()
                })
                .child(
                    koto_button(
                        "fc-speak-btn",
                        Some(icons::SPEAKER),
                        "Nghe",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .tooltip(|window, cx| {
                        gpui_component::tooltip::Tooltip::new("Nghe phát âm (Phím A)")
                            .build(window, cx)
                    })
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.platform.speak_japanese(&speech, 1.0);
                    })),
                )
                .child(
                    koto_button(
                        "fc-shuffle-btn",
                        Some(icons::SHUFFLE),
                        "Trộn thẻ",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .tooltip(|window, cx| {
                        gpui_component::tooltip::Tooltip::new("Trộn ngẫu nhiên (Phím R)")
                            .build(window, cx)
                    })
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.state.shuffle_flashcards();
                        this.clear_typing_input(window, cx);
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "fc-fav-btn",
                        Some(if is_fav {
                            icons::STAR_FILLED
                        } else {
                            icons::STAR
                        }),
                        "",
                        if is_fav {
                            ButtonVariant::Accent
                        } else {
                            ButtonVariant::Secondary
                        },
                        32.0,
                        theme,
                    )
                    .tooltip(|window, cx| {
                        gpui_component::tooltip::Tooltip::new("Đánh dấu yêu thích (Phím S)")
                            .build(window, cx)
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.toggle_current_fc_favorite();
                        cx.notify();
                    })),
                ),
        );

    let mut face_content = div()
        .w_full()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.0));

    if !app.state.fc_flipped {
        face_content = face_content
            .child(koto_badge(
                None,
                format!("{} · {}", card.word_type, card.level),
                theme.surface_var,
                theme.text_secondary,
                None,
            ))
            .child(
                div()
                    .font_family(FONT_JP_FAMILY)
                    .text_size(px(56.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(card.kanji.clone()),
            )
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.5))
                    .text_color(theme.text_muted)
                    .child("Chạm hoặc nhấp vào thẻ để xem đáp án"),
            );
    } else {
        let sub_parts: Vec<&str> = [
            if app.state.show_romaji && !card.romaji.is_empty() {
                Some(card.romaji.as_str())
            } else {
                None
            },
            if !card.hanviet.is_empty() {
                Some(card.hanviet.as_str())
            } else {
                None
            },
        ]
        .into_iter()
        .flatten()
        .collect();

        face_content = face_content.child(
            div()
                .font_family(FONT_JP_FAMILY)
                .text_size(px(30.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.primary)
                .child(card.hiragana.clone()),
        );
        if !sub_parts.is_empty() {
            face_content = face_content.child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(14.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted)
                    .child(sub_parts.join(" · ")),
            );
        }
        face_content = face_content.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(22.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child(card.meaning.clone()),
        );
        if !app.state.fc_current_note.is_empty() {
            face_content = face_content.child(
                koto_soft_card(theme.primary_soft, theme.primary)
                    .px(px(12.0))
                    .py(px(6.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .text_color(theme.on_primary_soft)
                            .child(format!("Ghi chú của bạn: {}", app.state.fc_current_note)),
                    ),
            );
        }
        if !card.example_jp.is_empty() {
            let ex_jp = card.example_jp.clone();
            face_content = face_content
                .child(
                    div()
                        .pt(px(8.0))
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(14.5))
                        .text_color(theme.text_secondary)
                        .child(card.example_jp.clone()),
                )
                .child(if !card.example_vi.is_empty() {
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.0))
                        .text_color(theme.text_muted)
                        .child(card.example_vi.clone())
                } else {
                    div()
                })
                .child(
                    div().pt(px(4.0)).child(
                        koto_button(
                            "fc-speak-ex",
                            Some(icons::SPEAKER),
                            "Đọc ví dụ",
                            ButtonVariant::Secondary,
                            30.0,
                            theme,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.platform.speak_japanese(&ex_jp, 0.95);
                        })),
                    ),
                );
        }
    }

    let card_surface = div()
        .id("fc-flip-card")
        .w_full()
        .min_h(px(280.0))
        .rounded(px(22.0))
        .bg(theme.surface)
        .border_color(if app.state.fc_flipped {
            theme.primary
        } else {
            theme.border
        })
        .border_1()
        .p(px(24.0))
        .flex()
        .flex_col()
        .cursor_pointer()
        .shadow(vec![BoxShadow {
            color: hsla(0.61_f32, 0.30_f32, 0.1_f32, 0.08_f32),
            offset: point(px(0.0), px(6.0)),
            blur_radius: px(18.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .hover(|s| s.border_color(theme.primary))
        .on_click(cx.listener(|this, _, _, cx| {
            this.state.flip_flashcard(this.platform.as_ref());
            cx.notify();
        }))
        .child(face_content);

    // Zen-Clean: Hide 4 FSRS rating buttons until card is flipped!
    let action_area: AnyElement = if !app.state.fc_flipped {
        koto_button(
            "fc-reveal-btn",
            None,
            "Hiện đáp án",
            ButtonVariant::Primary,
            48.0,
            theme,
        )
        .w_full()
        .tooltip(|window, cx| {
            gpui_component::tooltip::Tooltip::new("Phím tắt: Space").build(window, cx)
        })
        .on_click(cx.listener(|this, _, _, cx| {
            this.state.flip_flashcard(this.platform.as_ref());
            cx.notify();
        }))
        .into_any_element()
    } else {
        let prev = app.state.fc_preview.clone();
        let ratings = [
            (
                ReviewRating::Again,
                "Quên rồi",
                "1",
                prev.as_ref()
                    .map(|p| p.again_label.clone())
                    .unwrap_or_else(|| "1 phút".into()),
                theme.again_bg,
                theme.again_fg,
                theme.again,
            ),
            (
                ReviewRating::Hard,
                "Hơi khó",
                "2",
                prev.as_ref()
                    .map(|p| p.hard_label.clone())
                    .unwrap_or_else(|| "10 phút".into()),
                theme.hard_bg,
                theme.hard_fg,
                theme.hard,
            ),
            (
                ReviewRating::Good,
                "Nhớ tốt",
                "3",
                prev.as_ref()
                    .map(|p| p.good_label.clone())
                    .unwrap_or_else(|| "1 ngày".into()),
                theme.good_bg,
                theme.good_fg,
                theme.good,
            ),
            (
                ReviewRating::Easy,
                "Quá dễ",
                "4",
                prev.as_ref()
                    .map(|p| p.easy_label.clone())
                    .unwrap_or_else(|| "4 ngày".into()),
                theme.easy_bg,
                theme.easy_fg,
                theme.easy,
            ),
        ];

        let rate_cols = if content_w >= 620.0 { 4 } else { 2 };
        let mut rating_grid = div().flex().flex_col().gap(px(10.0)).w_full();
        for (r_chunk_idx, chunk) in ratings.chunks(rate_cols).enumerate() {
            let mut rating_row = div().flex().flex_row().gap(px(10.0)).w_full();
            for (c_idx, (rating, title, key_lbl, interval, bg, fg, b_col)) in
                chunk.iter().cloned().enumerate()
            {
                let ri = r_chunk_idx * rate_cols + c_idx;
                rating_row = rating_row.child(
                    div()
                        .id(("fc-rate", ri))
                        .flex_1()
                        .min_w(px(0.0))
                        .h(px(64.0))
                        .rounded(px(14.0))
                        .bg(bg)
                        .border_2()
                        .border_color(b_col)
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(2.0))
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.9))
                        .tooltip(move |window, cx| {
                            gpui_component::tooltip::Tooltip::new(format!("Phím tắt: {}", key_lbl))
                                .build(window, cx)
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.submit_flashcard_rating(rating);
                            this.schedule_auto_backup(cx);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(14.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(fg)
                                .child(title),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child(interval),
                        ),
                );
            }
            rating_grid = rating_grid.child(rating_row);
        }
        rating_grid.into_any_element()
    };

    let mut inner = div()
        .w_full()
        .max_w(px(720.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(top_bar);

    if app.state.fc_lesson_picker_open {
        inner = inner.child(render_lesson_dropdown(
            "fc-lesson-pick",
            app.state.fc_lesson_filter,
            app,
            theme,
            cx,
            |this, lid, window, cx| {
                if lid > 0 {
                    this.state.start_lesson_practice_session(lid);
                } else {
                    this.state.start_flashcard_session(lid);
                }
                this.clear_typing_input(window, cx);
            },
        ));
    }

    div()
        .w_full()
        .flex()
        .justify_center()
        .child(
            inner
                .child(koto_progress_bar(
                    frac,
                    7.0,
                    theme.surface_var,
                    theme.primary_button,
                ))
                .child(card_surface)
                .child(action_area),
        )
        .into_any_element()
}
