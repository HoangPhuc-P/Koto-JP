use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_forecast_14d,
    koto_heatmap_30d, koto_maturity_bar, koto_progress_bar, koto_qr_matrix, koto_soft_card,
};
use crate::state::{TARGET_JLPT_OPTIONS, UpdatePhase};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::input::Input;

pub fn render_stats(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let content_w = (f32::from(window.viewport_size().width) - 268.0).max(320.0);

    // LEFT COLUMN: Heatmap (sole location!) + Leech Words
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

    // JLPT N5 -> N1 Mastery Map Card
    let mut mastery_rows = div().flex().flex_col().gap(px(8.0)).w_full();
    for (idx, lp) in app.state.level_progress.clone().into_iter().enumerate() {
        let (lbg, lfg) = theme.level_colors(&lp.level);
        let is_target = app.state.target_jlpt_level == lp.level;
        let lvl_code = lp.level.clone();
        let total_items =
            (lp.vocab_total + lp.kanji_total + lp.grammar_total + lp.reading_total).max(1);
        let done_items =
            lp.vocab_mastered + lp.kanji_mastered + lp.grammar_mastered + lp.reading_completed;
        let pct = (done_items as f32 / total_items as f32).clamp(0.0, 1.0);
        mastery_rows = mastery_rows.child(
            div()
                .id(("stats-mastery-row", idx))
                .p(px(10.0))
                .rounded(px(12.0))
                .bg(if is_target {
                    theme.primary_soft
                } else {
                    theme.surface_var
                })
                .border_1()
                .border_color(if is_target {
                    theme.primary
                } else {
                    theme.border
                })
                .cursor_pointer()
                .hover(|s| s.border_color(theme.primary))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.set_target_jlpt_level(&lvl_code);
                    cx.notify();
                }))
                .flex()
                .flex_col()
                .gap(px(6.0))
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
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(koto_badge(None, lp.level.clone(), lbg, lfg, None))
                                .child(
                                    div()
                                        .font_family(FONT_UI_FAMILY)
                                        .text_size(px(12.5))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme.text_primary)
                                        .child(format!("Tổng thể: {:.0}%", pct * 100.0)),
                                ),
                        )
                        .child(koto_badge(
                            None,
                            if lp.best_mock_score > 0 {
                                format!(
                                    "Thi thử: {}/100 ({} đỗ)",
                                    lp.best_mock_score, lp.mock_exam_passed_count
                                )
                            } else {
                                "Chưa thi thử".to_string()
                            },
                            if lp.mock_exam_passed_count > 0 {
                                theme.good_bg
                            } else {
                                theme.surface
                            },
                            if lp.mock_exam_passed_count > 0 {
                                theme.good_fg
                            } else {
                                theme.text_muted
                            },
                            None,
                        )),
                )
                .child(koto_progress_bar(pct, 6.0, theme.surface, theme.primary))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(12.0))
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(11.5))
                        .text_color(theme.text_secondary)
                        .child(format!("Từ: {}/{}", lp.vocab_mastered, lp.vocab_total))
                        .child(format!("Kanji: {}/{}", lp.kanji_mastered, lp.kanji_total))
                        .child(format!(
                            "Ngữ pháp: {}/{}",
                            lp.grammar_mastered, lp.grammar_total
                        ))
                        .child(format!(
                            "Đọc: {}/{}",
                            lp.reading_completed, lp.reading_total
                        )),
                ),
        );
    }
    let mastery_map_card = koto_card(theme)
        .flex()
        .flex_col()
        .gap(px(10.0))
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
                        .text_size(px(16.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("Bản đồ làm chủ JLPT N5 → N1"),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(11.5))
                        .text_color(theme.text_muted)
                        .child("Nhấn để chọn mục tiêu"),
                ),
        )
        .child(mastery_rows);

    // Recent Exam History Card
    let mut exam_hist_card = koto_card(theme).flex().flex_col().gap(px(10.0)).child(
        div()
            .font_family(FONT_UI_FAMILY)
            .text_size(px(16.0))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme.text_primary)
            .child("Lịch sử Thi thử"),
    );
    if app.state.exam_history.is_empty() {
        exam_hist_card = exam_hist_card.child(
            div()
                .py(px(12.0))
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.0))
                .text_color(theme.text_muted)
                .child("Chưa có lượt thi thử nào. Vào Luyện tập → Thi thử JLPT để bắt đầu."),
        );
    } else {
        let mut hcol = div().flex().flex_col().gap(px(6.0)).w_full();
        for rec in &app.state.exam_history {
            let (lbg, lfg) = theme.level_colors(&rec.jlpt_level);
            let preset_vi = if rec.preset == "full" {
                "Đầy đủ"
            } else {
                "Nhanh"
            };
            hcol = hcol.child(
                div()
                    .px(px(10.0))
                    .py(px(8.0))
                    .rounded(px(10.0))
                    .bg(theme.surface_var)
                    .border_1()
                    .border_color(theme.border)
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
                            .child(koto_badge(None, rec.jlpt_level.clone(), lbg, lfg, None))
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(13.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .child(format!("Đề {preset_vi}")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(13.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(if rec.passed { theme.good } else { theme.again })
                                    .child(format!("{}/100", rec.total_score)),
                            )
                            .child(koto_badge(
                                None,
                                if rec.passed { "Đỗ" } else { "Chưa đạt" },
                                if rec.passed {
                                    theme.good_bg
                                } else {
                                    theme.again_bg
                                },
                                if rec.passed {
                                    theme.good_fg
                                } else {
                                    theme.again_fg
                                },
                                None,
                            )),
                    ),
            );
        }
        exam_hist_card = exam_hist_card.child(hcol);
    }

    let left_col = div()
        .min_w(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(mastery_map_card)
        .child(exam_hist_card)
        .child(
            koto_card(theme)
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
                .child(koto_heatmap_30d(&app.state.stats.heatmap_30d, theme)),
        )
        .child(
            koto_card(theme)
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
                .child(koto_forecast_14d(&app.state.forecast_14d, theme)),
        )
        .child(
            koto_card(theme)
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
                .child(koto_maturity_bar(&app.state.maturity, theme)),
        )
        .child(leech_card);

    // RIGHT COLUMN: Study Settings + Backup/Restore (.kotojp) + Update Card
    let mut goal_row = div().flex().flex_row().flex_wrap().gap(px(8.0));
    for g in [10, 20, 30] {
        goal_row = goal_row.child(
            koto_chip(
                ("stats-goal", g as usize),
                None,
                format!("{} thẻ/ngày", g),
                app.state.daily_goal == g,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.set_daily_goal(g);
                cx.notify();
            })),
        );
    }

    let mut target_lvl_row = div().flex().flex_row().flex_wrap().gap(px(6.0));
    for (idx, (code, label)) in TARGET_JLPT_OPTIONS.iter().enumerate() {
        let code_str = *code;
        target_lvl_row = target_lvl_row.child(
            koto_chip(
                ("stats-target-lvl", idx),
                None,
                *label,
                app.state.target_jlpt_level == code_str,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.set_target_jlpt_level(code_str);
                cx.notify();
            })),
        );
    }

    let mut settings_card = koto_card(theme)
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child("Cài đặt học tập"),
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
                        .child("Trình độ mục tiêu"),
                )
                .child(target_lvl_row),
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
                        .child("Mục tiêu ôn tập mỗi ngày"),
                )
                .child(goal_row),
        )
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
                        .child("Hiển thị phiên âm chữ cái (Romaji)"),
                )
                .child(
                    koto_chip(
                        "stats-toggle-romaji",
                        None,
                        if app.state.show_romaji {
                            "Đang bật"
                        } else {
                            "Đang tắt"
                        },
                        app.state.show_romaji,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.toggle_show_romaji();
                        cx.notify();
                    })),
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
                    koto_button(
                        "stats-placement-start",
                        Some(icons::QUIZ),
                        "Kiểm tra trình độ (2 phút)",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.start_placement_test();
                        cx.notify();
                    })),
                )
                .child(
                    koto_chip(
                        "stats-advanced-srs-toggle",
                        Some(if app.state.advanced_srs_expanded {
                            icons::CHEVRON_DOWN
                        } else {
                            icons::CHEVRON_RIGHT
                        }),
                        "Cài đặt SRS nâng cao",
                        app.state.advanced_srs_expanded,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.toggle_advanced_srs_expanded();
                        cx.notify();
                    })),
                ),
        );

    if app.state.advanced_srs_expanded {
        settings_card = settings_card.child(
            koto_soft_card(theme.surface_var, theme.border)
                .flex()
                .flex_col()
                .gap(px(10.0))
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
                                .child("Tỉ lệ ghi nhớ mục tiêu (FSRS v5)"),
                        )
                        .child(
                            div().flex().flex_row().flex_wrap().gap(px(8.0)).children(
                                [
                                    (0.85, "85% · Nhẹ"),
                                    (0.90, "90% · Chuẩn"),
                                    (0.95, "95% · Chặt"),
                                ]
                                .into_iter()
                                .enumerate()
                                .map(|(i, (val, lbl))| {
                                    let sel = (app.state.fsrs_retention - val).abs() < 0.01;
                                    koto_chip(("stats-ret", i), None, lbl, sel, theme).on_click(
                                        cx.listener(move |this, _, _, cx| {
                                            this.state.set_fsrs_retention(val);
                                            cx.notify();
                                        }),
                                    )
                                }),
                            ),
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
                                .child("Số thẻ mới mỗi phiên"),
                        )
                        .child(div().flex().flex_row().flex_wrap().gap(px(8.0)).children(
                            [10, 20, 30].into_iter().map(|n| {
                                koto_chip(
                                    ("stats-new-cap", n as usize),
                                    None,
                                    format!("{n} thẻ mới"),
                                    app.state.new_cards_per_day == n,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.state.set_new_cards_per_day(n);
                                        cx.notify();
                                    },
                                ))
                            }),
                        )),
                ),
        );
    }

    settings_card = settings_card.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .child("Tự phát âm khi lật thẻ"),
            )
            .child(
                koto_chip(
                    "stats-toggle-autospeak",
                    None,
                    if app.state.auto_speak_on_flip {
                        "Đang bật"
                    } else {
                        "Đang tắt"
                    },
                    app.state.auto_speak_on_flip,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.toggle_auto_speak_on_flip();
                    cx.notify();
                })),
            ),
    );

    settings_card = settings_card.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(13.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.text_primary)
                            .child("Giọng đọc neural VOICEVOX nội bộ (tùy chọn)"),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(11.5))
                            .text_color(theme.text_muted)
                            .child("Kết nối VOICEVOX cục bộ (127.0.0.1:50021) — 100% offline, giọng tự nhiên."),
                    ),
            )
            .child(
                koto_chip(
                    "stats-toggle-online-tts",
                    None,
                    if app.state.audio_online_fallback {
                        "Đang bật"
                    } else {
                        "Đang tắt"
                    },
                    app.state.audio_online_fallback,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    let next = !this.state.audio_online_fallback;
                    this.state
                        .set_audio_online_fallback(next, this.platform.as_ref());
                    cx.notify();
                })),
            ),
    );

    if !app.platform.is_macos() {
        settings_card = settings_card.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child("Phím tắt toàn cục Ctrl+Shift+J"),
                )
                .child(
                    koto_chip(
                        "stats-toggle-hotkey",
                        None,
                        if app.state.global_hotkey_enabled {
                            "Đang bật"
                        } else {
                            "Đang tắt"
                        },
                        app.state.global_hotkey_enabled,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.toggle_global_hotkey(this.platform.as_ref());
                        cx.notify();
                    })),
                ),
        );
    }

    let mut backup_card = koto_card(theme)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child("Sao lưu & Khôi phục"),
        )
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.0))
                .text_color(theme.text_muted)
                .child("Lưu tiến độ học tập ra tệp riêng để cất giữ hoặc chuyển sang điện thoại, máy tính khác."),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(8.0))
                .child(
                    koto_button(
                        "stats-qr-sync",
                        Some(icons::QR_CODE),
                        if app.state.lan_sync_session.is_some() {
                            "Tắt mã QR"
                        } else {
                            "Đồng bộ QR với điện thoại"
                        },
                        ButtonVariant::Primary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.state.lan_sync_session.is_some() {
                            this.platform.stop_lan_sync();
                            this.state.lan_sync_session = None;
                            this.state.lan_sync_status.clear();
                        } else {
                            this.state.lan_sync_is_error = false;
                            this.state.lan_sync_status = "Đang khởi tạo máy chủ đồng bộ nội bộ...".into();
                            this.platform.start_lan_sync(this.state.core.clone());
                        }
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "stats-backup-export",
                        Some(icons::DOWNLOAD),
                        "Xuất sao lưu",
                        ButtonVariant::Secondary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.export_backup_via(this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "stats-backup-import",
                        Some(icons::UPLOAD),
                        "Khôi phục tệp",
                        ButtonVariant::Secondary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.import_backup_via(this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "stats-export-anki",
                        Some(icons::DOWNLOAD),
                        "Xuất thẻ sang Anki (.tsv)",
                        ButtonVariant::Secondary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.export_anki_tsv_via(this.platform.as_ref());
                        cx.notify();
                    })),
                ),
        )
        .child(
            koto_soft_card(theme.surface_var, theme.border)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("Đồng bộ thư mục Cloud (2 chiều)"),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.0))
                        .text_color(theme.text_muted)
                        .child(if app.state.auto_backup_dir.is_empty() {
                            "Chưa chọn thư mục (OneDrive / Google Drive / iCloud Drive).".to_string()
                        } else {
                            format!("Thư mục: {}", app.state.auto_backup_dir)
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            koto_chip(
                                "stats-cloud-enc-toggle",
                                None,
                                if app.state.cloud_sync_encrypt {
                                    "Mã hóa .kotojp.enc: Bật"
                                } else {
                                    "Mã hóa .kotojp.enc: Tắt"
                                },
                                app.state.cloud_sync_encrypt,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                let next = !this.state.cloud_sync_encrypt;
                                this.state.cloud_sync_encrypt = next;
                                let _ = this.state.core.set_setting(
                                    "cloud_sync_encrypted".into(),
                                    if next { "1" } else { "0" }.into(),
                                );
                                cx.notify();
                            })),
                        ),
                )
                .child(if app.state.cloud_sync_encrypt {
                    div()
                        .w_full()
                        .child(Input::new(&app.cloud_passphrase_input).cleanable(true))
                        .into_any_element()
                } else {
                    div().into_any_element()
                })
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(
                            koto_button(
                                "stats-autobackup-pick",
                                Some(icons::BOOK),
                                if app.state.auto_backup_dir.is_empty() {
                                    "Chọn thư mục Cloud"
                                } else {
                                    "Đổi thư mục"
                                },
                                ButtonVariant::Secondary,
                                32.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.pick_auto_backup_dir_via(this.platform.as_ref());
                                cx.notify();
                            })),
                        )
                        .child(if !app.state.auto_backup_dir.is_empty() {
                            koto_button(
                                "stats-cloud-sync-now",
                                Some(icons::SYNC),
                                "Đồng bộ ngay",
                                ButtonVariant::Primary,
                                32.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.sync_cloud_dir_via(this.platform.as_ref());
                                cx.notify();
                            }))
                            .into_any_element()
                        } else {
                            div().into_any_element()
                        })
                        .child(if !app.state.auto_backup_dir.is_empty() {
                            koto_button(
                                "stats-autobackup-clear",
                                Some(icons::CLOSE),
                                "Tắt",
                                ButtonVariant::Ghost,
                                32.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.clear_auto_backup_dir();
                                cx.notify();
                            }))
                            .into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                )
                .child(if !app.state.cloud_sync_summary.is_empty() {
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(11.5))
                        .text_color(theme.good)
                        .child(app.state.cloud_sync_summary.clone())
                        .into_any_element()
                } else {
                    div().into_any_element()
                }),
        );
    if let Some(sess) = app.state.lan_sync_session.clone() {
        let cell_px = if sess.qr_size > 40 { 3.5 } else { 4.5 };
        backup_card = backup_card.child(
            koto_soft_card(theme.surface_var, theme.primary)
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(14.0))
                .child(koto_qr_matrix(&sess.qr_modules, sess.qr_size, cell_px))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(180.0))
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child("Quét bằng KotoJP trên điện thoại"),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.5))
                                .text_color(theme.text_secondary)
                                .child(format!(
                                    "Địa chỉ LAN: {}:{}",
                                    sess.ips.first().map(|s| s.as_str()).unwrap_or("—"),
                                    sess.port
                                )),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.primary)
                                .child(format!("Mã PIN: {}", sess.pin)),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(10.5))
                                .text_color(theme.text_muted)
                                .child(format!(
                                    "Mã xác thực: {}…",
                                    sess.cert_fp.chars().take(12).collect::<String>()
                                )),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(11.0))
                                .text_color(theme.text_muted)
                                .child("Kết nối mã hóa nội bộ · Tự đóng sau 3 phút"),
                        )
                        .child({
                            let pairing_uri = format!(
                                "kotojp://sync?v=2&ips={}&port={}&key={}&pin={}&fp={}",
                                sess.ips.join(","),
                                sess.port,
                                sess.key_b64,
                                sess.pin,
                                sess.cert_fp,
                            );
                            div().flex().flex_row().pt(px(2.0)).child(
                                koto_button(
                                    "stats-qr-copy-uri",
                                    Some(icons::SYNC),
                                    "Sao chép mã ghép nối",
                                    ButtonVariant::Secondary,
                                    30.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                            pairing_uri.clone(),
                                        ));
                                        this.state.lan_sync_is_error = false;
                                        this.state.lan_sync_status =
                                            "Đã sao chép mã ghép nối vào bộ nhớ tạm.".into();
                                        cx.notify();
                                    },
                                )),
                            )
                        }),
                ),
        );
    }
    if !app.state.lan_sync_status.is_empty() {
        backup_card = backup_card.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(12.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(if app.state.lan_sync_is_error {
                    theme.again
                } else {
                    theme.good
                })
                .child(app.state.lan_sync_status.clone()),
        );
    }
    if !app.state.backup_status.is_empty() {
        backup_card = backup_card.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(12.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(if app.state.backup_is_error {
                    theme.again
                } else {
                    theme.good
                })
                .child(app.state.backup_status.clone()),
        );
    }

    let mut update_card = koto_card(theme).flex().flex_col().gap(px(10.0)).child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(16.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child("Cập nhật ứng dụng"),
            )
            .child(koto_badge(
                None,
                format!("v{}", app.state.update.current_version),
                theme.primary_soft,
                theme.on_primary_soft,
                None,
            )),
    );

    update_card = match app.state.update.phase {
        UpdatePhase::Idle => update_card.child(
            div().flex().flex_row().child(
                koto_button(
                    "upd-check",
                    Some(icons::SYNC),
                    "Kiểm tra cập nhật",
                    ButtonVariant::Primary,
                    36.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.update.phase = UpdatePhase::Checking;
                    this.state.update.message = "Đang kiểm tra phiên bản mới...".into();
                    this.platform.trigger_check_update();
                    cx.notify();
                })),
            ),
        ),
        UpdatePhase::Checking => update_card.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.5))
                .text_color(theme.text_secondary)
                .child(app.state.update.message.clone()),
        ),
        UpdatePhase::UpToDate => update_card.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(koto_badge(
                    Some(icons::CHECK),
                    format!(
                        "Bạn đang dùng bản mới nhất (v{})",
                        app.state.update.current_version
                    ),
                    theme.good_bg,
                    theme.good_fg,
                    None,
                ))
                .child(
                    koto_button(
                        "upd-recheck",
                        Some(icons::SYNC),
                        "Kiểm tra lại",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.update.phase = UpdatePhase::Checking;
                        this.state.update.message = "Đang kiểm tra...".into();
                        this.platform.trigger_check_update();
                        cx.notify();
                    })),
                ),
        ),
        UpdatePhase::Available => {
            let mb = (app.state.update.size_bytes as f64) / (1024.0 * 1024.0);
            let ver = app.state.update.latest_version.clone();
            let mut blk = update_card.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(14.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.primary)
                            .child(format!("Có bản mới v{} · {:.1} MB", ver, mb)),
                    ),
            );
            if !app.state.update.release_notes.is_empty() {
                blk = blk.child(
                    koto_soft_card(theme.surface_var, theme.border).child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .text_color(theme.text_secondary)
                            .child(app.state.update.release_notes.clone()),
                    ),
                );
            }
            blk.child(
                div().flex().flex_row().child(
                    koto_button(
                        "upd-install",
                        Some(icons::DOWNLOAD),
                        "Cập nhật ngay",
                        ButtonVariant::Primary,
                        38.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.update.phase = UpdatePhase::Downloading;
                        this.state.update.percent = 0;
                        this.state.update.message = format!(
                            "Đang tải phiên bản v{}...",
                            this.state.update.latest_version
                        );
                        this.platform
                            .trigger_install_update(this.state.core.clone());
                        cx.notify();
                    })),
                ),
            )
        }
        UpdatePhase::Downloading
        | UpdatePhase::Verifying
        | UpdatePhase::Testing
        | UpdatePhase::Installing => {
            let frac = (app.state.update.percent as f32) / 100.0_f32;
            update_card
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_secondary)
                        .child(app.state.update.message.clone()),
                )
                .child(koto_progress_bar(
                    frac,
                    8.0,
                    theme.surface_var,
                    theme.primary_button,
                ))
        }
        UpdatePhase::Error => update_card
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.again)
                    .child(app.state.update.message.clone()),
            )
            .child(
                div().flex().flex_row().child(
                    koto_button(
                        "upd-retry",
                        Some(icons::SYNC),
                        "Thử lại",
                        ButtonVariant::Primary,
                        34.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.update.phase = UpdatePhase::Checking;
                        this.state.update.message = "Đang kiểm tra lại...".into();
                        this.platform.trigger_check_update();
                        cx.notify();
                    })),
                ),
            ),
    };

    let cache_bytes = app.state.audio_cache_bytes;
    let cache_files = app.state.audio_cache_files;
    let cache_mb = cache_bytes as f64 / (1024.0 * 1024.0);
    let mut audio_pack_card = koto_card(theme)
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
                .gap(px(8.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(16.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("Bộ đệm giọng VOICEVOX nội bộ"),
                )
                .child(koto_badge(
                    Some(icons::SPEAKER),
                    format!("{cache_files} tệp · {cache_mb:.1} MB"),
                    theme.primary_soft,
                    theme.on_primary_soft,
                    None,
                )),
        )
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(12.5))
                .text_color(theme.text_muted)
                .child("Tạo trước tệp âm thanh từ VOICEVOX cục bộ (N5–N1) để nghe nhanh ngay cả khi tắt VOICEVOX."),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(8.0))
                .child(
                    koto_button(
                        "audio-prefetch-n5",
                        Some(icons::DOWNLOAD),
                        "Đệm N5",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state
                            .prefetch_audio_level_via("N5", this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "audio-prefetch-n4",
                        Some(icons::DOWNLOAD),
                        "Đệm N4",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state
                            .prefetch_audio_level_via("N4", this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "audio-prefetch-n3",
                        Some(icons::DOWNLOAD),
                        "Đệm N3",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state
                            .prefetch_audio_level_via("N3", this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "audio-prefetch-n2",
                        Some(icons::DOWNLOAD),
                        "Đệm N2",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state
                            .prefetch_audio_level_via("N2", this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "audio-prefetch-n1",
                        Some(icons::DOWNLOAD),
                        "Đệm N1",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state
                            .prefetch_audio_level_via("N1", this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "audio-cache-clear",
                        Some(icons::CLOSE),
                        "Xóa bộ đệm",
                        ButtonVariant::Ghost,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.clear_audio_cache_via(this.platform.as_ref());
                        cx.notify();
                    })),
                ),
        );
    if app.state.audio_prefetch_total > 0 {
        let pfrac = (app.state.audio_prefetch_done as f32 / app.state.audio_prefetch_total as f32)
            .clamp(0.0, 1.0);
        audio_pack_card = audio_pack_card.child(koto_progress_bar(
            pfrac,
            6.0,
            theme.surface_var,
            theme.primary_button,
        ));
    }
    if !app.state.audio_prefetch_message.is_empty() {
        audio_pack_card = audio_pack_card.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(12.0))
                .text_color(theme.text_secondary)
                .child(app.state.audio_prefetch_message.clone()),
        );
    }

    let about_card = koto_card(theme)
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(14.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child("Giới thiệu, Giấy phép & Quyền riêng tư"),
        )
        .child(
            koto_button(
                "stats-open-legal",
                Some(icons::BOOK),
                "Xem chi tiết",
                ButtonVariant::Secondary,
                34.0,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.legal_modal_open = true;
                cx.notify();
            })),
        );

    let right_col = div()
        .min_w(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(settings_card)
        .child(backup_card)
        .child(audio_pack_card)
        .child(update_card)
        .child(about_card);

    if content_w >= 840.0 {
        div()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(16.0))
            .w_full()
            .min_w(px(0.0))
            .child(left_col.flex_1())
            .child(right_col.flex_1())
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .min_w(px(0.0))
            .child(left_col)
            .child(right_col)
            .into_any_element()
    }
}
