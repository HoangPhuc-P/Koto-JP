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

fn section_label_vi(section: &str) -> &'static str {
    match section {
        "moji_goi" | "vocab" | "kanji" | "vocab_kanji" => "Từ vựng & Chữ Hán (文字・語彙)",
        "bunpou" | "grammar" => "Ngữ pháp (文法)",
        "dokkai" | "reading" => "Đọc hiểu (読解)",
        "choukai" | "listening" => "Nghe hiểu · TTS (聴解)",
        _ => "Tổng hợp",
    }
}

fn format_mm_ss(secs: u64) -> String {
    let m = secs / 60;
    let s = secs % 60;
    format!("{m:02}:{s:02}")
}

pub(super) fn render_mock_exam(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    // 1. Finished scorecard view
    if let Some(res) = app.state.exam_result.clone() {
        let mut sections_col = div().flex().flex_col().gap(px(10.0)).w_full();
        for s in &res.sections {
            let frac = (s.score_pct as f32 / 100.0).clamp(0.0, 1.0);
            let bar_col = if s.passed_section {
                theme.good
            } else {
                theme.again
            };
            sections_col = sections_col.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(13.5))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .child(s.label_vi.clone()),
                            )
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(13.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(bar_col)
                                    .child(format!("{}/{} ({}%)", s.correct, s.total, s.score_pct)),
                            ),
                    )
                    .child(koto_progress_bar(frac, 8.0, theme.surface_var, bar_col)),
            );
        }

        let wrong_vocab_count = res.wrong_vocab_ids.len();
        let pass_bg = if res.passed {
            theme.good_bg
        } else {
            theme.again_bg
        };
        let pass_fg = if res.passed {
            theme.good_fg
        } else {
            theme.again_fg
        };
        let pass_border = if res.passed { theme.good } else { theme.again };

        let card = koto_card(theme)
            .w_full()
            .max_w(px(760.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                koto_soft_card(pass_bg, pass_border)
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(svg_icon(
                                if res.passed {
                                    icons::CHECK
                                } else {
                                    icons::CLOSE
                                },
                                22.0,
                                pass_fg,
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .font_family(FONT_UI_FAMILY)
                                            .text_size(px(20.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(pass_fg)
                                            .child(if res.passed {
                                                format!("ĐỖ JLPT {}!", res.level)
                                            } else {
                                                format!("CHƯA ĐẠT JLPT {}", res.level)
                                            }),
                                    )
                                    .child(
                                        div()
                                            .font_family(FONT_UI_FAMILY)
                                            .text_size(px(13.0))
                                            .text_color(pass_fg)
                                            .child(format!(
                                                "Đúng {}/{} câu · Điểm quy đổi: {}/100",
                                                res.total_correct,
                                                res.total_questions,
                                                res.score_100
                                            )),
                                    ),
                            ),
                    ),
            )
            .child(sections_col);

        let mut actions = div().flex().flex_row().flex_wrap().gap(px(10.0));
        if wrong_vocab_count > 0 {
            let lbl = if app.state.exam_mined_count > 0 {
                format!("Đã thêm {} từ sai vào SRS", app.state.exam_mined_count)
            } else {
                format!("+ Thêm vào SRS ({wrong_vocab_count} từ sai)")
            };
            actions = actions.child(
                koto_button(
                    "exam-mine-wrong",
                    Some(icons::PLUS),
                    lbl,
                    if app.state.exam_mined_count > 0 {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Accent
                    },
                    36.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if this.state.exam_mined_count > 0 {
                        return;
                    }
                    this.state.mine_wrong_exam_vocab();
                    cx.notify();
                })),
            );
        }
        actions = actions.child(
            koto_button(
                "exam-restart",
                Some(icons::SHUFFLE),
                "Thi đề khác",
                ButtonVariant::Primary,
                36.0,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.reset_mock_exam();
                cx.notify();
            })),
        );

        return div()
            .w_full()
            .flex()
            .justify_center()
            .child(card.child(actions))
            .into_any_element();
    }

    // 2. Active exam session
    if let Some(sess) = app.state.exam_session.clone() {
        let total = sess.questions.len();
        let idx = app.state.exam_index.min(total.saturating_sub(1));
        let remaining = app.state.exam_remaining_secs();
        let answered_count = app.state.exam_answers.iter().filter(|&&a| a >= 0).count();

        let header = div()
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
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(koto_badge(
                        None,
                        format!("JLPT {}", sess.level),
                        theme.primary_soft,
                        theme.on_primary_soft,
                        None,
                    ))
                    .child(koto_badge(
                        None,
                        format!("Câu {}/{total} (đã chọn {answered_count})", idx + 1),
                        theme.surface_var,
                        theme.text_secondary,
                        None,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(koto_badge(
                        Some(icons::HISTORY),
                        format!("Còn lại {}", format_mm_ss(remaining)),
                        if remaining < 120 {
                            theme.again_bg
                        } else {
                            theme.accent_soft
                        },
                        if remaining < 120 {
                            theme.again_fg
                        } else {
                            theme.on_accent_soft
                        },
                        None,
                    ))
                    .child(
                        koto_button(
                            "exam-finish-now",
                            Some(icons::CHECK),
                            "Nộp bài",
                            ButtonVariant::Primary,
                            32.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.finish_mock_exam();
                            cx.notify();
                        })),
                    ),
            );

        let mut card = koto_card(theme)
            .w_full()
            .max_w(px(760.0))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(header);

        if let Some(q) = sess.questions.get(idx).cloned() {
            let selected_opt = app.state.exam_answers.get(idx).copied().unwrap_or(-1);
            card = card.child(koto_badge(
                None,
                section_label_vi(&q.section),
                theme.surface_var,
                theme.primary,
                None,
            ));

            if !q.passage_context.trim().is_empty() {
                card = card.child(
                    koto_soft_card(theme.surface_var, theme.border).child(
                        div()
                            .font_family(FONT_JP_FAMILY)
                            .text_size(px(14.5))
                            .line_height(px(23.0))
                            .text_color(theme.text_primary)
                            .child(q.passage_context.clone()),
                    ),
                );
            }

            if !q.audio_text.trim().is_empty() {
                let txt = q.audio_text.clone();
                let txt_slow = q.audio_text.clone();
                card = card.child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(
                            koto_button(
                                "exam-choukai-play",
                                Some(icons::SPEAKER),
                                "Nghe câu hỏi (1.0x)",
                                ButtonVariant::Primary,
                                34.0,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, _| {
                                    this.platform.speak_japanese(&txt, 1.0);
                                },
                            )),
                        )
                        .child(
                            koto_button(
                                "exam-choukai-slow",
                                Some(icons::SPEAKER_SLOW),
                                "Nghe chậm (0.75x)",
                                ButtonVariant::Secondary,
                                34.0,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, _| {
                                    this.platform.speak_japanese(&txt_slow, 0.75);
                                },
                            )),
                        ),
                );
            }

            card = card.child(
                div()
                    .font_family(FONT_JP_FAMILY)
                    .text_size(px(20.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(q.prompt.clone()),
            );

            let opt_cols = if content_w >= 580.0 { 2 } else { 1 };
            let mut opts_grid = div().flex().flex_col().gap(px(10.0)).w_full();
            for (ri, pair) in q.options.chunks(opt_cols).enumerate() {
                let mut row = div().flex().flex_row().gap(px(10.0)).w_full();
                for (oi, opt) in pair.iter().enumerate() {
                    let oidx = ri * opt_cols + oi;
                    let is_sel = selected_opt == oidx as i32;
                    row = row.child(
                        div()
                            .id(("exam-opt", oidx))
                            .flex_1()
                            .min_w(px(0.0))
                            .min_h(px(48.0))
                            .px(px(14.0))
                            .py(px(10.0))
                            .rounded(px(12.0))
                            .bg(if is_sel {
                                theme.primary_soft
                            } else {
                                theme.surface_var
                            })
                            .border_2()
                            .border_color(if is_sel {
                                theme.primary
                            } else {
                                theme.border_strong
                            })
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .cursor_pointer()
                            .hover(|s| s.border_color(theme.primary))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.answer_mock_exam(oidx);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(12.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.text_muted)
                                    .child(format!("{}", oidx + 1)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(14.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(if is_sel {
                                        theme.on_primary_soft
                                    } else {
                                        theme.text_primary
                                    })
                                    .child(opt.clone()),
                            ),
                    );
                }
                opts_grid = opts_grid.child(row);
            }
            card = card.child(opts_grid);
        }

        let nav_row = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .child(
                koto_button(
                    "exam-prev",
                    None,
                    "Câu trước",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.prev_mock_exam();
                    cx.notify();
                })),
            )
            .child(
                koto_button(
                    "exam-cancel",
                    Some(icons::CLOSE),
                    "Thoát đề",
                    ButtonVariant::Ghost,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.reset_mock_exam();
                    cx.notify();
                })),
            )
            .child(if idx + 1 >= total {
                koto_button(
                    "exam-submit-last",
                    Some(icons::CHECK),
                    "Nộp bài",
                    ButtonVariant::Primary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.finish_mock_exam();
                    cx.notify();
                }))
            } else {
                koto_button(
                    "exam-next",
                    Some(icons::CHEVRON_RIGHT),
                    "Câu tiếp",
                    ButtonVariant::Primary,
                    34.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.next_mock_exam();
                    cx.notify();
                }))
            });

        return div()
            .w_full()
            .flex()
            .justify_center()
            .child(card.child(nav_row))
            .into_any_element();
    }

    // 3. Setup screen
    let sel_lvl = app.state.exam_level.clone();
    let sel_preset = app.state.exam_preset.clone();
    let mut lvl_row = div().flex().flex_row().flex_wrap().gap(px(8.0));
    for (idx, lvl) in ["N5", "N4", "N3", "N2", "N1"].into_iter().enumerate() {
        lvl_row = lvl_row.child(
            koto_chip(("exam-lvl", idx), None, lvl, sel_lvl == lvl, theme).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.state.exam_level = lvl.to_string();
                    cx.notify();
                },
            )),
        );
    }

    let setup_card = koto_card(theme)
        .w_full()
        .max_w(px(680.0))
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(20.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("Thi thử JLPT (4 kỹ năng)"),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .text_color(theme.text_secondary)
                        .child("Gồm 4 phần: Từ vựng & Kanji · Ngữ pháp · Đọc hiểu · Nghe hiểu (Choukai)."),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_secondary)
                        .child("Chọn cấp độ:"),
                )
                .child(lvl_row),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_secondary)
                        .child("Thời lượng:"),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(
                            koto_chip(
                                "exam-preset-quick",
                                Some(icons::FLAME),
                                "Nhanh 15 phút",
                                sel_preset == "quick",
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.exam_preset = "quick".into();
                                cx.notify();
                            })),
                        )
                        .child(
                            koto_chip(
                                "exam-preset-standard",
                                Some(icons::TARGET),
                                "Đầy đủ 35 phút (40 câu)",
                                matches!(sel_preset.as_str(), "full" | "standard"),
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.exam_preset = "full".into();
                                cx.notify();
                            })),
                        ),
                ),
        )
        .child(
            div().flex().flex_row().child(
                koto_button(
                    "exam-start-btn",
                    Some(icons::PLAY),
                    "Bắt đầu thi thử",
                    ButtonVariant::Primary,
                    40.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    let lvl = this.state.exam_level.clone();
                    let pre = this.state.exam_preset.clone();
                    this.state.start_mock_exam(&lvl, &pre);
                    this.ensure_exam_timer_running(cx);
                    cx.notify();
                })),
            ),
        );

    div()
        .w_full()
        .flex()
        .justify_center()
        .child(setup_card)
        .into_any_element()
}
