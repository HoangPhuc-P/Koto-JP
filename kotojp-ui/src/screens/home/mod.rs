mod hero;
mod progress;

use crate::app::KotoAppView;
use crate::assets::{FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_progress_bar, svg_icon,
};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window,
    div, px,
};

pub use hero::hero_copy;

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

    if let Some(banner) = hero::render_onboarding_banner(app, theme, cx) {
        root = root.child(banner);
    }
    root = root.child(hero::render_hero_card(app, theme, cx));

    let active_lp = app.state.active_level_progress().cloned();
    let is_beginner = app.state.target_jlpt_level == "BEGINNER";
    root = root.child(progress::render_target_progress_card(
        app,
        active_lp.as_ref(),
        is_beginner,
        theme,
        cx,
    ));
    root = root.child(progress::render_kpi_grid(
        app,
        active_lp.as_ref(),
        content_w,
        theme,
    ));
    root = root.child(progress::render_checklist_card(
        app,
        active_lp.as_ref(),
        is_beginner,
        theme,
        cx,
    ));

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
