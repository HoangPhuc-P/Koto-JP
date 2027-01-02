use crate::app::KotoAppView;
use crate::assets::{FONT_UI_FAMILY, icons};
use crate::components::{ButtonVariant, koto_button, koto_chip, koto_progress_bar, svg_icon};
use crate::state::{AppTab, PracticeSubMode, TARGET_JLPT_OPTIONS};
use crate::theme::KotoTheme;
use gpui::{
    Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    linear_color_stop, linear_gradient, px,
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

pub(super) fn render_onboarding_banner(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> Option<Div> {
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

        return Some(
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
    None
}

pub(super) fn render_hero_card(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> Div {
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

    div()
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
        .child(hero_actions)
}
