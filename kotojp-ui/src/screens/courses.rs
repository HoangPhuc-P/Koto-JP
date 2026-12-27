use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_progress_bar,
    koto_soft_card, svg_icon,
};
use crate::state::CoursesSubTab;
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::input::Input;

pub fn render_courses(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let content_w = (f32::from(window.viewport_size().width) - 268.0).max(320.0);
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .w_full()
        .min_w(px(0.0));

    let active_tab = app.state.courses_sub_tab;
    let active_lvl = app.state.courses_level_filter;
    let mode_row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .child(
            koto_chip(
                "courses-tab-vocab",
                Some(icons::BOOK),
                format!(
                    "Từ vựng ({} bài · {} từ)",
                    app.state.lessons.len(),
                    app.state.stats.total_vocab
                ),
                active_tab == CoursesSubTab::Vocab,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.courses_sub_tab = CoursesSubTab::Vocab;
                cx.notify();
            })),
        )
        .child(
            koto_chip(
                "courses-tab-grammar",
                Some(icons::LAYERS),
                format!(
                    "Ngữ pháp N5–N1 ({} mẫu)",
                    app.state.core.grammar_count().unwrap_or(0)
                ),
                active_tab == CoursesSubTab::Grammar,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.courses_sub_tab = CoursesSubTab::Grammar;
                this.state.reload_grammar();
                cx.notify();
            })),
        )
        .child(
            koto_chip(
                "courses-tab-kana",
                Some(icons::KANJI),
                "Bảng chữ cái",
                active_tab == CoursesSubTab::Kana,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.courses_sub_tab = CoursesSubTab::Kana;
                cx.notify();
            })),
        );
    root = root.child(mode_row);

    if active_tab == CoursesSubTab::Kana {
        return render_kana_tab(app, root, theme, content_w, cx);
    }

    let mut header = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(8.0));
    for (idx, (lbl, lvl)) in [
        ("Tất cả", None),
        ("N5", Some("N5")),
        ("N4", Some("N4")),
        ("N3", Some("N3")),
        ("N2", Some("N2")),
        ("N1", Some("N1")),
    ]
    .into_iter()
    .enumerate()
    {
        header = header.child(
            koto_chip(("course-lvl", idx), None, lbl, active_lvl == lvl, theme).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.state.courses_level_filter = lvl;
                    this.state.reload_grammar();
                    cx.notify();
                }),
            ),
        );
    }
    root = root.child(header);

    if active_tab == CoursesSubTab::Grammar {
        let total_grammar = app.state.core.grammar_count().unwrap_or(0).max(0) as usize;
        let mastered_count = app.state.mastered_grammar_ids.len();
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
                            koto_button(
                                "grammar-quiz-start",
                                Some(icons::QUIZ),
                                if app.state.grammar_quiz_active {
                                    "Đóng trắc nghiệm"
                                } else {
                                    "Luyện trắc nghiệm Ngữ pháp"
                                },
                                if app.state.grammar_quiz_active {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Primary
                                },
                                36.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.state.grammar_quiz_active {
                                    this.state.close_grammar_quiz();
                                } else {
                                    this.state.start_grammar_quiz();
                                }
                                cx.notify();
                            })),
                        ),
                )
                .child(
                    div()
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
                ),
        );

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
        return root.child(grid).into_any_element();
    }

    let lessons: Vec<_> = app
        .state
        .lessons
        .iter()
        .filter(|l| active_lvl.is_none_or(|lv| l.level == lv))
        .cloned()
        .collect();
    if lessons.is_empty() {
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
                        .child("Chưa có dữ liệu bài học."),
                ),
            )
            .into_any_element();
    }

    let cols = if content_w >= 860.0 {
        3
    } else if content_w >= 540.0 {
        2
    } else {
        1
    };
    let mut grid = div().flex().flex_col().gap(px(12.0)).w_full();

    for chunk in lessons.chunks(cols) {
        let mut row = div().flex().flex_row().gap(px(12.0)).w_full();
        for l in chunk {
            let pct = if l.total > 0 {
                (l.mastered as f32 / l.total as f32).clamp(0.0_f32, 1.0_f32)
            } else {
                0.0_f32
            };
            let due_lbl = if l.due > 0 {
                format!("Ôn thẻ ({})", l.due)
            } else {
                "Ôn lại bài".to_string()
            };
            let lid = l.lesson;

            row = row.child(
                koto_card(theme)
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(koto_badge(
                                        None,
                                        format!("Bài {}", l.lesson),
                                        theme.primary_soft,
                                        theme.on_primary_soft,
                                        None,
                                    ))
                                    .child(koto_badge(
                                        None,
                                        l.level.clone(),
                                        match l.level.as_str() {
                                            "N5" => theme.n5_bg,
                                            "N4" => theme.n4_bg,
                                            "N2" => theme.n2_bg,
                                            "N1" => theme.n1_bg,
                                            _ => theme.easy_bg,
                                        },
                                        match l.level.as_str() {
                                            "N5" => theme.n5_fg,
                                            "N4" => theme.n4_fg,
                                            "N2" => theme.n2_fg,
                                            "N1" => theme.n1_fg,
                                            _ => theme.easy_fg,
                                        },
                                        None,
                                    )),
                            )
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(12.5))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_muted)
                                    .child(format!(
                                        "{}/{} ({:.0}%)",
                                        l.mastered,
                                        l.total,
                                        pct * 100.0_f32
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(15.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(l.title.clone()),
                    )
                    .child(koto_progress_bar(
                        pct,
                        7.0,
                        theme.surface_var,
                        theme.primary_button,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(
                                koto_button(
                                    ("lesson-view-words", lid as usize),
                                    Some(icons::SEARCH),
                                    "Xem từ",
                                    ButtonVariant::Secondary,
                                    32.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        this.state.open_lesson_in_dictionary(lid);
                                        this.sync_inputs_from_state(window, cx);
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                koto_button(
                                    ("lesson-review-cards", lid as usize),
                                    Some(icons::PLAY),
                                    due_lbl,
                                    if l.due > 0 {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    },
                                    32.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.state.start_lesson_practice_session(lid);
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            );
        }
        for _ in 0..(cols.saturating_sub(chunk.len())) {
            row = row.child(div().flex_1().min_w(px(0.0)));
        }
        grid = grid.child(row);
    }

    root.child(grid).into_any_element()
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

fn render_kana_tab(
    app: &KotoAppView,
    mut root: gpui::Div,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let is_hira = app.state.kana_script != "katakana";
    root = root.child(
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        koto_chip("kana-script-hira", None, "Hiragana (71)", is_hira, theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.set_kana_script("hiragana");
                                cx.notify();
                            })),
                    )
                    .child(
                        koto_chip("kana-script-kata", None, "Katakana (71)", !is_hira, theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.set_kana_script("katakana");
                                cx.notify();
                            })),
                    ),
            )
            .child(
                koto_button(
                    "kana-quiz-toggle",
                    Some(icons::QUIZ),
                    if app.state.kana_quiz_active {
                        "Xem bảng chữ cái"
                    } else {
                        "Luyện nhận diện Kana"
                    },
                    if app.state.kana_quiz_active {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Primary
                    },
                    36.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if this.state.kana_quiz_active {
                        this.state.close_kana_quiz();
                    } else {
                        this.state.start_kana_quiz();
                    }
                    cx.notify();
                })),
            ),
    );

    if app.state.kana_quiz_active
        && let Some(target) = app.state.kana_quiz_item.clone()
    {
        let sp = target.kana.clone();
        let mut opts_row = div().flex().flex_row().flex_wrap().gap(px(10.0)).w_full();
        for (idx, opt) in app.state.kana_quiz_options.iter().enumerate() {
            let (bg, fg, b_col) = if let Some(chosen) = app.state.kana_quiz_chosen {
                if opt == &target.romaji {
                    (theme.good_bg, theme.good_fg, theme.good)
                } else if idx == chosen {
                    (theme.again_bg, theme.again_fg, theme.again)
                } else {
                    (theme.surface_var, theme.text_muted, theme.border)
                }
            } else {
                (theme.surface_var, theme.text_primary, theme.border_strong)
            };
            opts_row = opts_row.child(
                div()
                    .id(("kana-quiz-opt", idx))
                    .flex_1()
                    .min_w(px(110.0))
                    .h(px(52.0))
                    .rounded(px(12.0))
                    .bg(bg)
                    .border_2()
                    .border_color(b_col)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.primary))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.answer_kana_quiz(idx);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(18.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(fg)
                            .child(opt.clone()),
                    ),
            );
        }

        let mut card = koto_card(theme)
            .w_full()
            .max_w(px(580.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.0))
            .child(koto_badge(
                None,
                format!(
                    "Điểm: {}/{}",
                    app.state.kana_quiz_score, app.state.kana_quiz_total
                ),
                theme.primary_soft,
                theme.on_primary_soft,
                None,
            ))
            .child(
                div()
                    .font_family(FONT_JP_FAMILY)
                    .text_size(px(64.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(target.kana.clone()),
            )
            .child(
                koto_button(
                    "kana-quiz-speak",
                    Some(icons::SPEAKER),
                    "Nghe phát âm",
                    ButtonVariant::Secondary,
                    32.0,
                    theme,
                )
                .on_click(cx.listener(move |this, _, _, _| {
                    this.platform.speak_japanese(&sp, 0.9);
                })),
            )
            .child(opts_row);

        if app.state.kana_quiz_chosen.is_some() {
            card = card
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.0))
                        .text_color(theme.text_secondary)
                        .child(format!("Mẹo nhớ: {}", target.mnemonic_vi)),
                )
                .child(
                    koto_button(
                        "kana-quiz-next",
                        Some(icons::CHEVRON_RIGHT),
                        "Chữ tiếp theo",
                        ButtonVariant::Primary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.next_kana_quiz();
                        cx.notify();
                    })),
                );
        }
        return root
            .child(div().w_full().flex().justify_center().child(card))
            .into_any_element();
    }

    // Group Kana items by `group_name` preserving order
    let mut groups: Vec<(String, Vec<_>)> = Vec::new();
    for item in &app.state.kana_items {
        if let Some((_, list)) = groups.iter_mut().find(|(name, _)| name == &item.group_name) {
            list.push(item.clone());
        } else {
            groups.push((item.group_name.clone(), vec![item.clone()]));
        }
    }

    let cols = if content_w >= 800.0 {
        5
    } else if content_w >= 540.0 {
        3
    } else {
        2
    };

    let mut global_idx = 0usize;
    for (group_name, items) in groups {
        let mut grid = div().flex().flex_col().gap(px(8.0)).w_full();
        for chunk in items.chunks(cols) {
            let mut row = div().flex().flex_row().gap(px(8.0)).w_full();
            for item in chunk {
                let sp = item.kana.clone();
                let cur_id = global_idx;
                global_idx += 1;
                row = row.child(
                    div()
                        .id(("kana-card", cur_id))
                        .flex_1()
                        .min_w(px(0.0))
                        .p(px(12.0))
                        .rounded(px(12.0))
                        .bg(theme.surface)
                        .border_1()
                        .border_color(theme.border)
                        .cursor_pointer()
                        .hover(|s| s.border_color(theme.primary).bg(theme.primary_soft))
                        .on_click(cx.listener(move |this, _, _, _| {
                            this.platform.speak_japanese(&sp, 0.9);
                        }))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(30.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child(item.kana.clone()),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.primary)
                                .child(item.romaji.clone()),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(11.0))
                                .text_color(theme.text_muted)
                                .child(item.mnemonic_vi.clone()),
                        ),
                );
            }
            for _ in 0..(cols.saturating_sub(chunk.len())) {
                row = row.child(div().flex_1().min_w(px(0.0)));
            }
            grid = grid.child(row);
        }
        root = root.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_secondary)
                        .child(group_name),
                )
                .child(grid),
        );
    }

    root.into_any_element()
}
