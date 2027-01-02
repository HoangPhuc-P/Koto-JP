use crate::app::KotoAppView;
use crate::assets::FONT_UI_FAMILY;
use crate::components::{koto_badge, koto_card, koto_progress_bar};
use crate::theme::KotoTheme;
use gpui::{
    Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};

pub(super) fn render_mastery_map_card(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> Div {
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
    koto_card(theme)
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
        .child(mastery_rows)
}

pub(super) fn render_exam_history_card(app: &KotoAppView, theme: &KotoTheme) -> Div {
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

    exam_hist_card
}
