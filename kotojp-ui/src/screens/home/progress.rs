use crate::app::KotoAppView;
use crate::assets::{FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_progress_bar, svg_icon,
};
use crate::state::{AppTab, CoursesSubTab, PracticeSubMode};
use crate::theme::KotoTheme;
use gpui::{Context, Div, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px};

use kotojp_core::models::LevelProgressSummary;

pub(super) fn render_target_progress_card(
    app: &mut KotoAppView,
    active_lp: Option<&LevelProgressSummary>,
    is_beginner: bool,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> Div {
    let cur_target = app.state.target_jlpt_level.clone();
    let mut quick_lvl_chips = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(6.0));
    for (idx, code) in ["N5", "N4", "N3", "N2", "N1"].into_iter().enumerate() {
        let selected = cur_target == code;
        quick_lvl_chips = quick_lvl_chips.child(
            koto_chip(("home-lvl-chip", idx), None, code, selected, theme).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.state.set_target_jlpt_level(code);
                    cx.notify();
                },
            )),
        );
    }

    let mut target_card = koto_card(theme).flex().flex_col().gap(px(12.0)).child(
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
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(11.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_muted)
                            .child("MỤC TIÊU JLPT HIỆN TẠI"),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(18.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(if let Some(lp) = active_lp {
                                format!(
                                    "{} / {} từ {}",
                                    lp.vocab_mastered, lp.vocab_total, lp.level
                                )
                            } else if is_beginner {
                                "Nhập môn bảng chữ cái Kana".to_string()
                            } else {
                                format!(
                                    "{} / {} từ (Tất cả cấp)",
                                    app.state.stats.mastered_count, app.state.stats.total_vocab
                                )
                            }),
                    ),
            )
            .child(quick_lvl_chips),
    );

    if let Some(lp) = active_lp {
        let cells = [
            (
                "Từ vựng",
                lp.vocab_mastered,
                lp.vocab_total,
                lp.vocab_due,
                theme.primary,
            ),
            (
                "Kanji",
                lp.kanji_mastered,
                lp.kanji_total,
                lp.kanji_due,
                theme.accent,
            ),
            (
                "Ngữ pháp",
                lp.grammar_mastered,
                lp.grammar_total,
                lp.grammar_due,
                theme.good,
            ),
            (
                "Đọc hiểu",
                lp.reading_completed,
                lp.reading_total,
                0,
                theme.hard,
            ),
        ];
        let mut mini_row = div().flex().flex_row().flex_wrap().gap(px(12.0)).w_full();
        for (lbl, done, total, due_n, bar_col) in cells {
            let pct = if total > 0 {
                (done as f32 / total as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            mini_row = mini_row.child(
                div()
                    .flex_1()
                    .min_w(px(130.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(12.5))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_secondary)
                                    .child(lbl),
                            )
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(12.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(format!("{done}/{total}")),
                            ),
                    )
                    .child(koto_progress_bar(pct, 6.0, theme.surface_var, bar_col))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(11.0))
                            .text_color(theme.text_muted)
                            .child(if due_n > 0 {
                                format!("{due_n} đến hạn")
                            } else if lbl == "Đọc hiểu" {
                                "Đã hoàn thành".to_string()
                            } else {
                                "Không còn tồn đọng".to_string()
                            }),
                    ),
            );
        }
        target_card = target_card.child(mini_row);
        if lp.best_mock_score > 0 || lp.mock_exam_passed_count > 0 {
            target_card = target_card.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(koto_badge(
                        Some(icons::TARGET),
                        format!(
                            "Điểm thi thử {} cao nhất: {}/100",
                            lp.level, lp.best_mock_score
                        ),
                        theme.primary_soft,
                        theme.on_primary_soft,
                        None,
                    ))
                    .child(koto_badge(
                        Some(icons::CHECK),
                        format!("Đã đỗ {} lần", lp.mock_exam_passed_count),
                        if lp.mock_exam_passed_count > 0 {
                            theme.good_bg
                        } else {
                            theme.surface_var
                        },
                        if lp.mock_exam_passed_count > 0 {
                            theme.good_fg
                        } else {
                            theme.text_muted
                        },
                        None,
                    )),
            );
        }
    }

    target_card
}

pub(super) fn render_kpi_grid(
    app: &KotoAppView,
    active_lp: Option<&LevelProgressSummary>,
    content_w: f32,
    theme: &KotoTheme,
) -> Div {
    let (mastered_val, mastered_sub) = if let Some(lp) = active_lp {
        (
            format!("{}/{}", lp.vocab_mastered, lp.vocab_total),
            format!("{} từ {} đến hạn ôn", lp.vocab_due, lp.level),
        )
    } else {
        (
            format!(
                "{}/{}",
                app.state.stats.mastered_count, app.state.stats.total_vocab
            ),
            format!("{} từ mới sẵn sàng", app.state.stats.new_count),
        )
    };
    let cards = [
        (
            "CHUỖI NGÀY HỌC",
            format!("{} ngày", app.state.stats.streak_days),
            format!("Hôm nay: {} lượt ôn", app.state.stats.reviewed_today),
            theme.primary,
        ),
        (
            "TỪ ĐÃ THUỘC",
            mastered_val,
            mastered_sub,
            theme.text_primary,
        ),
        (
            "TỈ LỆ NHỚ",
            if app.state.stats.retention_rate > 0.0 {
                format!("{:.1}%", app.state.stats.retention_rate)
            } else {
                "—".to_string()
            },
            if app.state.stats.retention_rate > 0.0 {
                "Dựa trên các lượt ôn".to_string()
            } else {
                "Chưa có lượt ôn nào".to_string()
            },
            theme.good,
        ),
    ];

    let kpi_cols = if content_w >= 620.0 { 3 } else { 1 };
    let mut kpi_grid = div().flex().flex_col().gap(px(12.0)).w_full();
    for chunk in cards.chunks(kpi_cols) {
        let mut kpi_row = div().flex().flex_row().gap(px(14.0)).w_full();
        for (title, val, sub, col) in chunk {
            let is_streak = *title == "CHUỖI NGÀY HỌC";
            let freezes = app.state.daily_plan.streak_freezes;
            let freeze_recent = app.state.daily_plan.freeze_used_recently;
            let val_row = if is_streak {
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(26.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(*col)
                            .child(val.clone()),
                    )
                    .child(koto_badge(
                        Some(icons::FLAME),
                        if freeze_recent {
                            format!("Bảo vệ: {freezes} · Vừa dùng")
                        } else {
                            format!("Khiên bảo vệ: {freezes}")
                        },
                        theme.primary_soft,
                        theme.on_primary_soft,
                        None,
                    ))
                    .into_any_element()
            } else {
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(26.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(*col)
                    .child(val.clone())
                    .into_any_element()
            };
            kpi_row = kpi_row.child(
                koto_card(theme)
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(11.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_muted)
                            .child(*title),
                    )
                    .child(val_row)
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .text_color(theme.text_secondary)
                            .child(sub.clone()),
                    ),
            );
        }
        kpi_grid = kpi_grid.child(kpi_row);
    }

    kpi_grid
}

pub(super) fn render_checklist_card(
    app: &mut KotoAppView,
    active_lp: Option<&LevelProgressSummary>,
    is_beginner: bool,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> Div {
    let dp = app.state.daily_plan.clone();
    let step1_done = dp.reviewed_today >= dp.daily_goal.max(1);
    let step2_done = dp.grammar_reviewed_today > 0 || dp.kanji_reviewed_today > 0;
    let step3_done = dp.reading_done_today > 0;
    let plan_scope_lbl = if let Some(lp) = active_lp {
        format!("Lộ trình 3 bước hôm nay ({})", lp.level)
    } else if is_beginner {
        "Lộ trình nhập môn hôm nay".to_string()
    } else {
        "Lộ trình 3 bước hôm nay".to_string()
    };
    let done_count = [step1_done, step2_done, step3_done]
        .into_iter()
        .filter(|&b| b)
        .count();

    let mut steps_col = div().flex().flex_col().gap(px(8.0));
    if is_beginner {
        steps_col = steps_col.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .p(px(10.0))
                .rounded(px(10.0))
                .bg(theme.primary_soft)
                .border_1()
                .border_color(theme.primary)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(svg_icon(icons::KANJI, 16.0, theme.on_primary_soft))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.on_primary_soft)
                                .child("Khởi đầu: Học bảng chữ cái Hiragana / Katakana"),
                        ),
                )
                .child(
                    koto_button(
                        "daily-step-kana",
                        Some(icons::PLAY),
                        "Mở bảng Kana",
                        ButtonVariant::Primary,
                        30.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.open_kana_starter();
                        cx.notify();
                    })),
                ),
        );
    }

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
                .gap(px(8.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(15.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(plan_scope_lbl),
                )
                .child(koto_badge(
                    Some(icons::CHECK),
                    format!("{done_count}/3 hoàn thành"),
                    if done_count == 3 {
                        theme.good_bg
                    } else {
                        theme.primary_soft
                    },
                    if done_count == 3 {
                        theme.good_fg
                    } else {
                        theme.on_primary_soft
                    },
                    None,
                )),
        )
        .child(
            steps_col
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .p(px(10.0))
                        .rounded(px(10.0))
                        .bg(if step1_done {
                            theme.good_bg
                        } else {
                            theme.surface_var
                        })
                        .border_1()
                        .border_color(if step1_done { theme.good } else { theme.border })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(svg_icon(
                                    if step1_done {
                                        icons::CHECK
                                    } else {
                                        icons::LAYERS
                                    },
                                    16.0,
                                    if step1_done {
                                        theme.good_fg
                                    } else {
                                        theme.primary
                                    },
                                ))
                                .child(
                                    div()
                                        .font_family(FONT_UI_FAMILY)
                                        .text_size(px(13.5))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(if step1_done {
                                            theme.good_fg
                                        } else {
                                            theme.text_primary
                                        })
                                        .child(format!(
                                            "1. Ôn từ vựng ({}/{} thẻ)",
                                            dp.reviewed_today,
                                            dp.daily_goal.max(1)
                                        )),
                                ),
                        )
                        .child(
                            koto_button(
                                "daily-step-vocab",
                                Some(icons::PLAY),
                                if step1_done {
                                    "Ôn thêm"
                                } else {
                                    "Bắt đầu"
                                },
                                if step1_done {
                                    ButtonVariant::Ghost
                                } else {
                                    ButtonVariant::Primary
                                },
                                30.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                let code = this.state.active_level_code().to_string();
                                this.state.practice_level_filter = code;
                                this.state.start_flashcard_session(-1);
                                this.state.practice_mode = PracticeSubMode::Flashcard;
                                this.state.active_tab = AppTab::Practice;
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
                        .p(px(10.0))
                        .rounded(px(10.0))
                        .bg(if step2_done {
                            theme.good_bg
                        } else {
                            theme.surface_var
                        })
                        .border_1()
                        .border_color(if step2_done { theme.good } else { theme.border })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(svg_icon(
                                    if step2_done {
                                        icons::CHECK
                                    } else {
                                        icons::BOOK
                                    },
                                    16.0,
                                    if step2_done {
                                        theme.good_fg
                                    } else {
                                        theme.primary
                                    },
                                ))
                                .child(
                                    div()
                                        .font_family(FONT_UI_FAMILY)
                                        .text_size(px(13.5))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(if step2_done {
                                            theme.good_fg
                                        } else {
                                            theme.text_primary
                                        })
                                        .child({
                                            let g_new = active_lp
                                                .map(|lp| {
                                                    (lp.grammar_total - lp.grammar_mastered).max(0)
                                                })
                                                .unwrap_or(0);
                                            let k_new = active_lp
                                                .map(|lp| {
                                                    (lp.kanji_total - lp.kanji_mastered).max(0)
                                                })
                                                .unwrap_or(0);
                                            let g_part = if dp.grammar_due == 0 && g_new > 0 {
                                                format!("0 đến hạn · {g_new} mới")
                                            } else {
                                                format!(
                                                    "{} đến hạn · {} đã ôn",
                                                    dp.grammar_due, dp.grammar_reviewed_today
                                                )
                                            };
                                            let k_part = if dp.kanji_due == 0 && k_new > 0 {
                                                format!("0 đến hạn · {k_new} mới")
                                            } else {
                                                format!(
                                                    "{} đến hạn · {} đã ôn",
                                                    dp.kanji_due, dp.kanji_reviewed_today
                                                )
                                            };
                                            format!("2. Ôn Ngữ pháp ({g_part}) & Kanji ({k_part})")
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(6.0))
                                .child(
                                    koto_button(
                                        "daily-step-grammar",
                                        Some(icons::PLAY),
                                        "Ngữ pháp",
                                        if step2_done {
                                            ButtonVariant::Ghost
                                        } else {
                                            ButtonVariant::Secondary
                                        },
                                        30.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            this.state.courses_sub_tab = CoursesSubTab::Grammar;
                                            this.state.reload_grammar();
                                            this.state.start_grammar_srs();
                                            this.state.active_tab = AppTab::Courses;
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    koto_button(
                                        "daily-step-kanji",
                                        Some(icons::KANJI),
                                        "Kanji",
                                        if step2_done {
                                            ButtonVariant::Ghost
                                        } else {
                                            ButtonVariant::Accent
                                        },
                                        30.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            this.state.courses_sub_tab = CoursesSubTab::Kanji;
                                            this.state.reload_kanji_courses();
                                            this.state.start_kanji_srs();
                                            this.state.active_tab = AppTab::Courses;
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
                        .p(px(10.0))
                        .rounded(px(10.0))
                        .bg(if step3_done {
                            theme.good_bg
                        } else {
                            theme.surface_var
                        })
                        .border_1()
                        .border_color(if step3_done { theme.good } else { theme.border })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(svg_icon(
                                    if step3_done {
                                        icons::CHECK
                                    } else {
                                        icons::EDIT
                                    },
                                    16.0,
                                    if step3_done {
                                        theme.good_fg
                                    } else {
                                        theme.primary
                                    },
                                ))
                                .child(
                                    div()
                                        .font_family(FONT_UI_FAMILY)
                                        .text_size(px(13.5))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(if step3_done {
                                            theme.good_fg
                                        } else {
                                            theme.text_primary
                                        })
                                        .child(format!(
                                            "3. 1 bài Đọc hiểu đúng cấp ({} bài hôm nay)",
                                            dp.reading_done_today
                                        )),
                                ),
                        )
                        .child(
                            koto_button(
                                "daily-step-reading",
                                Some(icons::PLAY),
                                if step3_done {
                                    "Đọc thêm"
                                } else {
                                    "Đọc ngay"
                                },
                                if step3_done {
                                    ButtonVariant::Ghost
                                } else {
                                    ButtonVariant::Secondary
                                },
                                30.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.courses_sub_tab = CoursesSubTab::Reading;
                                this.state.reload_reading_list();
                                this.state.active_tab = AppTab::Courses;
                                cx.notify();
                            })),
                        ),
                ),
        )
}
