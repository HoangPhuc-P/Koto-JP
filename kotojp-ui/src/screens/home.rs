use crate::app::KotoAppView;
use crate::assets::{FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_progress_bar, svg_icon,
};
use crate::state::{AppTab, CoursesSubTab, PracticeSubMode, TARGET_JLPT_OPTIONS};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px,
};

/// Compute the Home Hero headline, supporting copy, and CTA label.
/// Never claims the daily goal is complete when `reviewed_today == 0`.
pub fn hero_copy(
    due: i32,
    reviewed_today: i32,
    daily_goal: i32,
) -> (String, &'static str, &'static str) {
    let goal = daily_goal.max(1);
    if due == 0 && reviewed_today == 0 {
        (
            "Sẵn sàng bắt đầu buổi học hôm nay!".to_string(),
            "Chọn bài học phù hợp trình độ và hoàn thành những thẻ đầu tiên của bạn.",
            "Bắt đầu học",
        )
    } else if reviewed_today >= goal {
        (
            "Hoàn thành mục tiêu hôm nay!".to_string(),
            "Bạn đã đạt nhịp học đề ra. Có thể học thêm từ mới hoặc nghỉ ngơi giữ chuỗi.",
            "Học thêm",
        )
    } else if due == 0 {
        (
            "Đã ôn hết thẻ đến hạn!".to_string(),
            "Bạn có thể học thêm từ mới hoặc ôn lại các bài đã học bất cứ lúc nào.",
            "Học thêm",
        )
    } else {
        (
            format!("Còn {} thẻ đến giờ ôn", due),
            "Ôn lại đúng lúc sắp quên giúp bạn nhớ từ vựng lâu và tự nhiên hơn.",
            "Ôn ngay",
        )
    }
}

pub fn render_home(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let content_w = (f32::from(window.viewport_size().width) - 268.0).max(320.0);
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .w_full()
        .min_w(px(0.0));

    // 1. Beginner onboarding banner: Target JLPT Level + Daily Pace
    if !app.state.onboarding_done {
        let cur_goal = app.state.daily_goal;
        let cur_lvl = app.state.target_jlpt_level.clone();
        let mut level_row = div().flex().flex_row().flex_wrap().gap(px(8.0));
        for (idx, (code, label)) in TARGET_JLPT_OPTIONS.iter().enumerate() {
            let code_str = *code;
            let selected = cur_lvl == code_str;
            level_row = level_row.child(
                koto_chip(("onboard-lvl", idx), None, *label, selected, theme).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.state.set_target_jlpt_level(code_str);
                        cx.notify();
                    }),
                ),
            );
        }

        root = root.child(
            div()
                .bg(theme.primary_soft)
                .border_1()
                .border_color(theme.primary)
                .rounded(px(16.0))
                .p(px(18.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(16.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.on_primary_soft)
                                .child("Chào mừng bạn đến với KotoJP!"),
                        )
                        .child(
                            koto_button(
                                "onboard-skip",
                                None,
                                "Để sau",
                                ButtonVariant::Ghost,
                                30.0,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.state.set_daily_goal(cur_goal);
                                    cx.notify();
                                },
                            )),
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
                                .text_color(theme.on_primary_soft)
                                .child("1. Trình độ mục tiêu của bạn:"),
                        )
                        .child(level_row),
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
                                .text_color(theme.on_primary_soft)
                                .child("2. Chọn nhịp học mỗi ngày (bạn có thể đổi lại bất cứ lúc nào trong Thống kê):"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(10.0))
                                .child(
                                    koto_button(
                                        "goal-10",
                                        Some(icons::TARGET),
                                        "10 thẻ · Nhẹ nhàng",
                                        ButtonVariant::Secondary,
                                        36.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.set_daily_goal(10);
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    koto_button(
                                        "goal-20",
                                        Some(icons::FLAME),
                                        "20 thẻ · Đều đặn (Khuyên dùng)",
                                        ButtonVariant::Primary,
                                        36.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.set_daily_goal(20);
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    koto_button(
                                        "goal-30",
                                        Some(icons::SPARKLES),
                                        "30 thẻ · Tăng tốc",
                                        ButtonVariant::Secondary,
                                        36.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.set_daily_goal(30);
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    koto_button(
                                        "home-placement-start",
                                        Some(icons::QUIZ),
                                        "Kiểm tra trình độ (2 phút)",
                                        ButtonVariant::Accent,
                                        36.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.start_placement_test();
                                        cx.notify();
                                    })),
                                ),
                        ),
                ),
        );
    }

    // 2. Single Zen-Clean Gradient Hero Card (scoped to target_jlpt_level)
    let due = app.state.stats.due_count;
    let reviewed_today = app.state.stats.reviewed_today;
    let goal = app.state.daily_goal.max(1);
    let (headline, sub_copy, cta_label) = hero_copy(due, reviewed_today, goal);
    let is_beginner = app.state.target_jlpt_level == "BEGINNER";
    let prog = (reviewed_today as f32 / goal as f32).clamp(0.0_f32, 1.0_f32);
    let (grad_a, grad_b) = theme.hero_gradient_colors();

    let mut hero_actions = div().flex().flex_row().flex_wrap().gap(px(10.0)).child(
        div()
            .id("hero-start-review")
            .h(px(48.0))
            .px(px(26.0))
            .rounded(px(14.0))
            .bg(gpui::white())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .cursor_pointer()
            .hover(|s| s.bg(gpui::rgb(0xEEF2FF)))
            .on_click(cx.listener(|this, _, _, cx| {
                let target = this.state.target_jlpt_level.clone();
                this.state.practice_level_filter =
                    if matches!(target.as_str(), "N5" | "N4" | "N3" | "N2" | "N1") {
                        target
                    } else {
                        String::new()
                    };
                this.state.start_flashcard_session(-1);
                this.state.practice_mode = PracticeSubMode::Flashcard;
                this.state.active_tab = AppTab::Practice;
                cx.notify();
            }))
            .child(svg_icon(icons::PLAY, 16.0, gpui::rgb(0x1E1B4B).into()))
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(15.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(gpui::rgb(0x1E1B4B))
                    .whitespace_nowrap()
                    .child(cta_label),
            ),
    );
    if is_beginner {
        hero_actions = hero_actions.child(
            div()
                .id("hero-open-kana")
                .h(px(48.0))
                .px(px(20.0))
                .rounded(px(14.0))
                .bg(gpui::hsla(0.0, 0.0, 1.0, 0.20))
                .border_1()
                .border_color(gpui::hsla(0.0, 0.0, 1.0, 0.50))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .hover(|s| s.bg(gpui::hsla(0.0, 0.0, 1.0, 0.30)))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.open_kana_starter();
                    cx.notify();
                }))
                .child(svg_icon(icons::BOOK, 16.0, gpui::white()))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(gpui::white())
                        .whitespace_nowrap()
                        .child("Học Bảng chữ cái"),
                ),
        );
    }

    let hero = div()
        .w_full()
        .rounded(px(20.0))
        .p(px(26.0))
        .bg(linear_gradient(
            135.0,
            linear_color_stop(grad_a, 0.0),
            linear_color_stop(grad_b, 1.0),
        ))
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(20.0))
        .child(
            div()
                .flex_1()
                .min_w(px(240.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(24.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(gpui::white())
                        .child(headline),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.0))
                        .text_color(gpui::rgb(0xEEF2FF))
                        .child(sub_copy),
                )
                .child(
                    div()
                        .mt(px(6.0))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .max_w(px(360.0))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(gpui::white())
                                .child(format!(
                                    "Mục tiêu hôm nay: {}/{} thẻ",
                                    reviewed_today, goal
                                )),
                        )
                        .child(koto_progress_bar(
                            prog,
                            8.0,
                            gpui::hsla(0.0, 0.0, 1.0, 0.28),
                            gpui::white(),
                        )),
                ),
        )
        .child(hero_actions);
    root = root.child(hero);

    // 2b. Level-Scoped Target Progress Card with quick N5..N1 switcher chips
    let cur_target = app.state.target_jlpt_level.clone();
    let active_lp = app.state.active_level_progress().cloned();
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
                            .child(if let Some(lp) = &active_lp {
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

    if let Some(lp) = &active_lp {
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
    root = root.child(target_card);

    // 3. 3 Clean KPI Cards (removed duplicated "Cần ôn hôm nay" already shown on Hero)
    let (mastered_val, mastered_sub) = if let Some(lp) = &active_lp {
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
    root = root.child(kpi_grid);

    // 3b. Level-Scoped Daily Plan Checklist Card
    let dp = app.state.daily_plan.clone();
    let step1_done = dp.reviewed_today >= dp.daily_goal.max(1);
    let step2_done = dp.grammar_reviewed_today > 0 || dp.kanji_reviewed_today > 0;
    let step3_done = dp.reading_done_today > 0;
    let plan_scope_lbl = if let Some(lp) = &active_lp {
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

    let checklist_card = koto_card(theme)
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
                                        .child(format!(
                                            "2. Ôn Ngữ pháp ({} đến hạn · {} đã ôn) & Kanji ({} đến hạn · {} đã ôn)",
                                            dp.grammar_due,
                                            dp.grammar_reviewed_today,
                                            dp.kanji_due,
                                            dp.kanji_reviewed_today
                                        )),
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
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.courses_sub_tab = CoursesSubTab::Grammar;
                                        this.state.reload_grammar();
                                        this.state.start_grammar_srs();
                                        this.state.active_tab = AppTab::Courses;
                                        cx.notify();
                                    })),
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
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.courses_sub_tab = CoursesSubTab::Kanji;
                                        this.state.reload_kanji_courses();
                                        this.state.start_kanji_srs();
                                        this.state.active_tab = AppTab::Courses;
                                        cx.notify();
                                    })),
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
        );
    root = root.child(checklist_card);

    // 4. Compact Leech Nudge Banner (only shown when leech_count > 0)
    if app.state.stats.leech_count > 0 {
        root = root.child(
            div()
                .w_full()
                .rounded(px(14.0))
                .bg(theme.accent_soft)
                .border_1()
                .border_color(theme.accent)
                .px(px(16.0))
                .py(px(12.0))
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
                        .items_center()
                        .gap(px(8.0))
                        .child(svg_icon(icons::SPARKLES, 16.0, theme.on_accent_soft))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.on_accent_soft)
                                .child(format!(
                                    "Bạn có {} từ hay quên — ôn lại ngay sẽ nhớ lâu hơn!",
                                    app.state.stats.leech_count
                                )),
                        ),
                )
                .child(
                    koto_button(
                        "home-leech-review",
                        Some(icons::PLAY),
                        "Ôn từ hay quên",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.start_leech_flashcard_session();
                        cx.notify();
                    })),
                ),
        );
    }

    // 5. Smart Suggested Lessons (prioritizes lessons with due cards / in-progress)
    let suggested = app.state.suggested_lessons(3);
    if !suggested.is_empty() {
        let lesson_cols = if content_w >= 820.0 {
            3
        } else if content_w >= 520.0 {
            2
        } else {
            1
        };
        let mut lesson_grid = div().flex().flex_col().gap(px(12.0)).w_full();
        for chunk in suggested.chunks(lesson_cols) {
            let mut lesson_row = div().flex().flex_row().gap(px(14.0)).w_full();
            for l in chunk {
                let pct = if l.total > 0 {
                    (l.mastered as f32 / l.total as f32).clamp(0.0_f32, 1.0_f32)
                } else {
                    0.0_f32
                };
                let lid = l.lesson;
                let btn_lbl = if l.due > 0 {
                    format!("Ôn {} thẻ", l.due)
                } else {
                    "Ôn lại bài".to_string()
                };
                lesson_row = lesson_row.child(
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
                                .child(koto_badge(
                                    None,
                                    format!("Bài {}", l.lesson),
                                    theme.primary_soft,
                                    theme.on_primary_soft,
                                    None,
                                ))
                                .child(
                                    div()
                                        .font_family(FONT_UI_FAMILY)
                                        .text_size(px(12.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme.text_muted)
                                        .child(format!("{}/{} từ", l.mastered, l.total)),
                                ),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(14.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child(l.title.clone()),
                        )
                        .child(koto_progress_bar(
                            pct,
                            6.0,
                            theme.surface_var,
                            theme.primary_button,
                        ))
                        .child(
                            div().flex().flex_row().child(
                                koto_button(
                                    ("home-lesson-go", lid as usize),
                                    Some(icons::PLAY),
                                    btn_lbl,
                                    ButtonVariant::Secondary,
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
            for _ in 0..(lesson_cols.saturating_sub(chunk.len())) {
                lesson_row = lesson_row.child(div().flex_1().min_w(px(0.0)));
            }
            lesson_grid = lesson_grid.child(lesson_row);
        }
        root = root.child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(15.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("Bài học đề xuất"),
                )
                .child(lesson_grid),
        );
    }

    root.into_any_element()
}
