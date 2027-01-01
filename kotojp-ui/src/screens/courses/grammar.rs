use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_progress_bar,
    koto_soft_card, svg_icon,
};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::input::Input;
use kotojp_core::models::ReviewRating;

pub(super) fn render_grammar_tab(
    app: &KotoAppView,
    mut root: gpui::Div,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let total_grammar = app.state.core.grammar_count().unwrap_or(0).max(0) as usize;
    let mastered_count = app.state.mastered_grammar_ids.len();
    let due_grammar = app.state.grammar_due_count;
    let mastery_pct = if total_grammar > 0 {
        (mastered_count as f32 / total_grammar as f32).clamp(0.0_f32, 1.0_f32)
    } else {
        0.0_f32
    };

    root = root.child(
        koto_card(theme)
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(220.0))
                            .child(Input::new(&app.grammar_search_input).cleanable(true)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(koto_badge(
                                None,
                                format!("{due_grammar} đến hạn SRS"),
                                if due_grammar > 0 {
                                    theme.accent_soft
                                } else {
                                    theme.surface_var
                                },
                                if due_grammar > 0 {
                                    theme.on_accent_soft
                                } else {
                                    theme.text_muted
                                },
                                None,
                            ))
                            .child(
                                koto_button(
                                    "grammar-srs-start",
                                    Some(icons::LAYERS),
                                    if app.state.grammar_srs_active {
                                        "Đóng SRS Ngữ pháp"
                                    } else {
                                        "Ôn Ngữ pháp (SRS)"
                                    },
                                    if app.state.grammar_srs_active {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Accent
                                    },
                                    36.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        if this.state.grammar_srs_active {
                                            this.state.close_grammar_srs();
                                        } else {
                                            this.state.start_grammar_srs();
                                        }
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                koto_button(
                                    "grammar-quiz-start",
                                    Some(icons::QUIZ),
                                    if app.state.grammar_quiz_active {
                                        "Đóng trắc nghiệm"
                                    } else {
                                        "Luyện trắc nghiệm"
                                    },
                                    if app.state.grammar_quiz_active {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Primary
                                    },
                                    36.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        if this.state.grammar_quiz_active {
                                            this.state.close_grammar_quiz();
                                        } else {
                                            this.state.start_grammar_quiz();
                                        }
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(200.0))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(12.5))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_secondary)
                                    .child(format!(
                                        "Tiến độ Ngữ pháp: {}/{} mẫu đã thuộc ({:.0}%)",
                                        mastered_count,
                                        total_grammar,
                                        mastery_pct * 100.0
                                    )),
                            )
                            .child(koto_progress_bar(
                                mastery_pct,
                                7.0,
                                theme.surface_var,
                                theme.good,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(6.0))
                            .child(
                                koto_chip(
                                    "gr-qmode-meaning",
                                    None,
                                    "Chọn nghĩa",
                                    app.state.grammar_quiz_mode != "fill_blank",
                                    theme,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.state.grammar_quiz_mode = "meaning".into();
                                        if this.state.grammar_quiz_active {
                                            this.state.start_grammar_quiz_by_mode("meaning");
                                        }
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                koto_chip(
                                    "gr-qmode-fill",
                                    None,
                                    "Điền vào câu",
                                    app.state.grammar_quiz_mode == "fill_blank",
                                    theme,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.state.grammar_quiz_mode = "fill_blank".into();
                                        if this.state.grammar_quiz_active {
                                            this.state.start_grammar_quiz_by_mode("fill_blank");
                                        }
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            ),
    );

    if app.state.grammar_srs_active {
        return root
            .child(render_grammar_srs_panel(app, theme, cx))
            .into_any_element();
    }

    if app.state.grammar_quiz_active {
        return root
            .child(render_grammar_quiz_panel(app, theme, content_w, cx))
            .into_any_element();
    }

    let items = app.state.grammar_entries.clone();
    if items.is_empty() {
        return root
            .child(
                koto_card(theme).child(
                    div()
                        .py(px(28.0))
                        .flex()
                        .justify_center()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.0))
                        .text_color(theme.text_muted)
                        .child("Không tìm thấy mẫu ngữ pháp phù hợp."),
                ),
            )
            .into_any_element();
    }
    let gcols = if content_w >= 760.0 { 2 } else { 1 };
    let mut grid = div().flex().flex_col().gap(px(12.0)).w_full();
    for (chunk_idx, chunk) in items.chunks(gcols).enumerate() {
        let mut row = div().flex().flex_row().gap(px(12.0)).w_full();
        for (gi, g) in chunk.iter().enumerate() {
            let global_gi = chunk_idx * gcols + gi;
            let (lbg, lfg) = theme.level_colors(&g.level);
            let ex1 = g.example_jp.clone();
            let ex2 = g.example2_jp.clone();
            let gid = g.id.clone();
            let is_mastered = app.state.mastered_grammar_ids.contains(&g.id);
            let mut card = koto_card(theme)
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(koto_badge(None, g.level.clone(), lbg, lfg, None))
                                .child(
                                    div()
                                        .font_family(FONT_JP_FAMILY)
                                        .text_size(px(17.5))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(theme.text_primary)
                                        .child(g.pattern.clone()),
                                ),
                        )
                        .child(
                            div().flex().flex_row().items_center().gap(px(6.0)).child(
                                koto_chip(
                                    ("gr-mastered", global_gi),
                                    Some(icons::CHECK),
                                    if is_mastered {
                                        "Đã thuộc"
                                    } else {
                                        "Đánh dấu thuộc"
                                    },
                                    is_mastered,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.state.toggle_grammar_mastered(&gid);
                                        cx.notify();
                                    },
                                )),
                            ),
                        ),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.0))
                        .text_color(theme.text_muted)
                        .child(g.romaji.clone()),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.primary)
                        .child(g.meaning_vi.clone()),
                )
                .child(koto_badge(
                    None,
                    format!("Cấu trúc: {}", g.formation),
                    theme.surface_var,
                    theme.text_secondary,
                    None,
                ))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(theme.text_secondary)
                        .child(g.explanation_vi.clone()),
                )
                .child(
                    koto_soft_card(theme.surface_var, theme.border)
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .font_family(FONT_JP_FAMILY)
                                        .text_size(px(13.5))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme.text_primary)
                                        .child(g.example_jp.clone()),
                                )
                                .child(
                                    div()
                                        .font_family(FONT_UI_FAMILY)
                                        .text_size(px(12.0))
                                        .text_color(theme.text_muted)
                                        .child(g.example_vi.clone()),
                                ),
                        )
                        .child(
                            koto_button(
                                ("gr-sp1", global_gi),
                                Some(icons::SPEAKER),
                                "",
                                ButtonVariant::Ghost,
                                28.0,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, _| {
                                    this.platform.speak_japanese(&ex1, 1.0);
                                },
                            )),
                        ),
                );
            if !g.example2_jp.is_empty() {
                card = card.child(
                    koto_soft_card(theme.surface_var, theme.border)
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .font_family(FONT_JP_FAMILY)
                                        .text_size(px(13.0))
                                        .text_color(theme.text_primary)
                                        .child(g.example2_jp.clone()),
                                )
                                .child(
                                    div()
                                        .font_family(FONT_UI_FAMILY)
                                        .text_size(px(12.0))
                                        .text_color(theme.text_muted)
                                        .child(g.example2_vi.clone()),
                                ),
                        )
                        .child(
                            koto_button(
                                ("gr-sp2", global_gi),
                                Some(icons::SPEAKER),
                                "",
                                ButtonVariant::Ghost,
                                28.0,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, _| {
                                    this.platform.speak_japanese(&ex2, 1.0);
                                },
                            )),
                        ),
                );
            }
            row = row.child(card);
        }
        for _ in 0..(gcols.saturating_sub(chunk.len())) {
            row = row.child(div().flex_1().min_w(px(0.0)));
        }
        grid = grid.child(row);
    }
    root.child(grid).into_any_element()
}

fn render_grammar_srs_panel(
    app: &KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let total = app.state.grammar_srs_queue.len();
    let Some(card) = app
        .state
        .grammar_srs_queue
        .get(app.state.grammar_srs_index)
        .cloned()
    else {
        return div()
            .w_full()
            .flex()
            .justify_center()
            .child(
                koto_card(theme)
                    .w_full()
                    .max_w(px(640.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .py(px(28.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(22.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.good)
                            .child(if total == 0 {
                                "Đã ôn hết thẻ Ngữ pháp đến hạn!"
                            } else {
                                "Hoàn thành phiên ôn Ngữ pháp SRS!"
                            }),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(14.0))
                            .text_color(theme.text_secondary)
                            .child(format!(
                                "Kết quả phiên này: {}/{} mẫu nhớ tốt",
                                app.state.grammar_srs_correct, app.state.grammar_srs_total
                            )),
                    )
                    .child(
                        koto_button(
                            "gr-srs-done-close",
                            None,
                            "Quay lại danh sách Ngữ pháp",
                            ButtonVariant::Primary,
                            36.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.close_grammar_srs();
                            cx.notify();
                        })),
                    ),
            )
            .into_any_element();
    };

    let (lbg, lfg) = theme.level_colors(&card.entry.level);
    let flipped = app.state.grammar_srs_flipped;
    let preview = app.state.grammar_srs_preview.clone();
    let ex1 = card.entry.example_jp.clone();

    let mut fc = koto_card(theme)
        .w_full()
        .max_w(px(680.0))
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(koto_badge(None, card.entry.level.clone(), lbg, lfg, None))
                .child(koto_badge(
                    None,
                    format!(
                        "Thẻ {}/{} · FSRS v5",
                        app.state.grammar_srs_index + 1,
                        total
                    ),
                    theme.primary_soft,
                    theme.on_primary_soft,
                    None,
                )),
        )
        .child(
            div()
                .py(px(16.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(32.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(card.entry.pattern.clone()),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.0))
                        .text_color(theme.text_muted)
                        .child(card.entry.romaji.clone()),
                ),
        );

    if !flipped {
        fc = fc.child(
            div().flex().justify_center().child(
                koto_button(
                    "gr-srs-flip",
                    Some(icons::LAYERS),
                    "Xem nghĩa & cách dùng",
                    ButtonVariant::Primary,
                    40.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.grammar_srs_flipped = true;
                    cx.notify();
                })),
            ),
        );
    } else {
        fc = fc
            .child(
                koto_soft_card(theme.surface_var, theme.border)
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(17.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.primary)
                            .child(card.entry.meaning_vi.clone()),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .text_color(theme.text_secondary)
                            .child(format!("Cấu trúc: {}", card.entry.formation)),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .text_color(theme.text_secondary)
                            .child(card.entry.explanation_vi.clone()),
                    )
                    .child(
                        div()
                            .pt(px(4.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .font_family(FONT_JP_FAMILY)
                                            .text_size(px(14.0))
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(theme.text_primary)
                                            .child(card.entry.example_jp.clone()),
                                    )
                                    .child(
                                        div()
                                            .font_family(FONT_UI_FAMILY)
                                            .text_size(px(12.0))
                                            .text_color(theme.text_muted)
                                            .child(card.entry.example_vi.clone()),
                                    ),
                            )
                            .child(
                                koto_button(
                                    "gr-srs-speak",
                                    Some(icons::SPEAKER),
                                    "",
                                    ButtonVariant::Secondary,
                                    28.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, _| {
                                        this.platform.speak_japanese(&ex1, 1.0);
                                    },
                                )),
                            ),
                    ),
            )
            .child(
                div().flex().flex_row().flex_wrap().gap(px(8.0)).children(
                    [
                        (
                            ReviewRating::Again,
                            "Quên",
                            preview
                                .as_ref()
                                .map(|p| p.again_label.clone())
                                .unwrap_or_else(|| "10p".into()),
                            theme.again_bg,
                            theme.again_fg,
                        ),
                        (
                            ReviewRating::Hard,
                            "Khó",
                            preview
                                .as_ref()
                                .map(|p| p.hard_label.clone())
                                .unwrap_or_else(|| "1n".into()),
                            theme.hard_bg,
                            theme.hard_fg,
                        ),
                        (
                            ReviewRating::Good,
                            "Tốt",
                            preview
                                .as_ref()
                                .map(|p| p.good_label.clone())
                                .unwrap_or_else(|| "3n".into()),
                            theme.good_bg,
                            theme.good_fg,
                        ),
                        (
                            ReviewRating::Easy,
                            "Dễ",
                            preview
                                .as_ref()
                                .map(|p| p.easy_label.clone())
                                .unwrap_or_else(|| "7n".into()),
                            theme.easy_bg,
                            theme.easy_fg,
                        ),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(idx, (rating, lbl, interval, bg, fg))| {
                        div()
                            .id(("gr-srs-rate", idx))
                            .flex_1()
                            .min_w(px(100.0))
                            .py(px(10.0))
                            .px(px(12.0))
                            .rounded(px(12.0))
                            .bg(bg)
                            .border_1()
                            .border_color(fg)
                            .cursor_pointer()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(2.0))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.submit_grammar_srs_rating(rating);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(13.5))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(fg)
                                    .child(lbl),
                            )
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(11.5))
                                    .text_color(fg)
                                    .child(interval),
                            )
                    }),
                ),
            );
    }

    div()
        .w_full()
        .flex()
        .justify_center()
        .child(fc)
        .into_any_element()
}

fn render_grammar_quiz_panel(
    app: &KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let total = app.state.grammar_quiz_questions.len();
    if let Some(q) = app
        .state
        .grammar_quiz_questions
        .get(app.state.grammar_quiz_index)
        .cloned()
    {
        let cur = app.state.grammar_quiz_index + 1;
        let is_last = cur == total;
        let opt_cols = if content_w >= 580.0 { 2 } else { 1 };
        let mut opts_grid = div().flex().flex_col().gap(px(10.0)).w_full();
        for (ri, pair) in q.options.chunks(opt_cols).enumerate() {
            let mut row = div().flex().flex_row().gap(px(10.0)).w_full();
            for (oi, opt_text) in pair.iter().enumerate() {
                let idx = ri * opt_cols + oi;
                let (bg, fg, b_col) = if let Some(chosen) = app.state.grammar_quiz_chosen_idx {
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
                        .id(("gr-quiz-opt", idx))
                        .flex_1()
                        .min_w(px(0.0))
                        .min_h(px(48.0))
                        .px(px(14.0))
                        .py(px(10.0))
                        .rounded(px(12.0))
                        .bg(bg)
                        .border_2()
                        .border_color(b_col)
                        .flex()
                        .flex_row()
                        .items_center()
                        .cursor_pointer()
                        .hover(|s| s.border_color(theme.primary))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.answer_grammar_quiz(idx);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(14.0))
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
            .max_w(px(720.0))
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
                            "Câu {}/{} · Điểm {}",
                            cur, total, app.state.grammar_quiz_score
                        ),
                        theme.primary_soft,
                        theme.on_primary_soft,
                        None,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .font_family(FONT_JP_FAMILY)
                            .text_size(px(26.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(q.prompt.clone()),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(13.5))
                            .text_color(theme.text_muted)
                            .child(q.sub_prompt.clone()),
                    ),
            )
            .child(opts_grid);

        if let Some(chosen) = app.state.grammar_quiz_chosen_idx {
            let ok = chosen as i32 == q.correct_index;
            let (bg, fg, b_col) = if ok {
                (theme.good_bg, theme.good_fg, theme.good)
            } else {
                (theme.again_bg, theme.again_fg, theme.again)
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
                                    .text_size(px(14.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(fg)
                                    .child(if ok {
                                        "Chính xác!".to_string()
                                    } else {
                                        format!("Chưa đúng — Đáp án: {}", q.correct_answer)
                                    }),
                            ),
                    )
                    .child(
                        koto_button(
                            "gr-quiz-next",
                            Some(icons::CHEVRON_RIGHT),
                            if is_last {
                                "Xem kết quả"
                            } else {
                                "Câu tiếp"
                            },
                            ButtonVariant::Primary,
                            34.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.next_grammar_quiz();
                            cx.notify();
                        })),
                    ),
            );
        }
        div()
            .w_full()
            .flex()
            .justify_center()
            .child(card)
            .into_any_element()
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
                    .text_size(px(22.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.primary)
                    .child(format!(
                        "Kết quả trắc nghiệm Ngữ pháp: {}/{}",
                        app.state.grammar_quiz_score, total
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(10.0))
                    .child(
                        koto_button(
                            "gr-quiz-restart",
                            Some(icons::SHUFFLE),
                            "Làm bộ mới",
                            ButtonVariant::Primary,
                            36.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.start_grammar_quiz();
                            cx.notify();
                        })),
                    )
                    .child(
                        koto_button(
                            "gr-quiz-exit",
                            None,
                            "Quay lại danh sách",
                            ButtonVariant::Secondary,
                            36.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.close_grammar_quiz();
                            cx.notify();
                        })),
                    ),
            )
            .into_any_element()
    }
}
