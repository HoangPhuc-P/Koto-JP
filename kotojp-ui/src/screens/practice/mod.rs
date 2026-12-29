mod flashcard;
mod mock_exam;
mod quiz;
mod typing;

use self::flashcard::render_flashcard;
use self::mock_exam::render_mock_exam;
use self::quiz::render_quiz;
use self::typing::render_typing;
use crate::app::KotoAppView;
use crate::assets::icons;
use crate::components::koto_chip;
use crate::state::{JLPT_FILTER_OPTIONS, PracticeSubMode};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window,
    div, px,
};
use gpui_component::scroll::ScrollableElement;

pub fn render_practice(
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

    // Mode switcher: Thẻ ghi nhớ / Trắc nghiệm / Gõ đáp án / Thi thử JLPT
    let mut mode_row = div().flex().flex_row().flex_wrap().gap(px(8.0));
    for (pm, ico, label) in [
        (PracticeSubMode::Flashcard, icons::LAYERS, "Thẻ ghi nhớ"),
        (PracticeSubMode::Quiz, icons::QUIZ, "Trắc nghiệm"),
        (PracticeSubMode::Typing, icons::KEYBOARD, "Gõ đáp án"),
        (PracticeSubMode::MockExam, icons::TARGET, "Thi thử JLPT"),
    ] {
        mode_row = mode_row.child(
            koto_chip(
                ("practice-mode", pm as usize),
                Some(ico),
                label,
                app.state.practice_mode == pm,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.practice_mode = pm;
                if pm == PracticeSubMode::Quiz
                    && this.state.quiz_mode == "listening"
                    && let Some(q) = this.state.quiz_questions.get(this.state.quiz_index)
                {
                    this.platform
                        .speak_japanese(&q.prompt, this.state.quiz_audio_rate);
                }
                this.sync_quiz_audio_loop(cx);
                cx.notify();
            })),
        );
    }
    root = root.child(mode_row);

    // JLPT level filter chips (scoped to get_due_cards_by_level / generate_quiz_by_level)
    if app.state.practice_mode != PracticeSubMode::MockExam {
        let mut lvl_row = div().flex().flex_row().flex_wrap().gap(px(6.0));
        for (idx, (code, label)) in JLPT_FILTER_OPTIONS.iter().enumerate() {
            let code_str = *code;
            lvl_row = lvl_row.child(
                koto_chip(
                    ("practice-lvl", idx),
                    None,
                    *label,
                    app.state.practice_level_filter == code_str,
                    theme,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.state
                        .set_practice_level_filter(code_str, Some(this.platform.as_ref()));
                    this.clear_typing_input(window, cx);
                    this.sync_quiz_audio_loop(cx);
                    cx.notify();
                })),
            );
        }
        root = root.child(lvl_row);
    }

    let body = match app.state.practice_mode {
        PracticeSubMode::Quiz => render_quiz(app, theme, content_w, cx),
        PracticeSubMode::Typing => render_typing(app, theme, cx),
        PracticeSubMode::MockExam => render_mock_exam(app, theme, content_w, cx),
        PracticeSubMode::Flashcard => render_flashcard(app, theme, content_w, cx),
    };

    root.child(body).into_any_element()
}

pub(super) fn render_lesson_dropdown(
    id_prefix: &'static str,
    selected_lesson: i32,
    app: &KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
    on_select: impl Fn(&mut KotoAppView, i32, &mut Window, &mut Context<KotoAppView>) + 'static + Copy,
) -> AnyElement {
    let mut list = div()
        .w_full()
        .max_h(px(280.0))
        .overflow_y_scrollbar()
        .id((id_prefix, 0usize))
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border_strong)
        .rounded(px(12.0))
        .p(px(10.0))
        .flex()
        .flex_col()
        .gap(px(10.0));

    let mut top_row = div().flex().flex_row().flex_wrap().gap(px(6.0));
    top_row = top_row.child(
        koto_chip(
            (id_prefix, 9999usize),
            None,
            "Tất cả bài",
            selected_lesson == -1,
            theme,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            on_select(this, -1, window, cx);
            cx.notify();
        })),
    );
    list = list.child(top_row);

    let active_lvl = app.state.practice_level_filter.as_str();
    for lvl in ["N5", "N4", "N3", "N2", "N1"] {
        if !active_lvl.is_empty() && active_lvl != lvl {
            continue;
        }
        let group_lessons: Vec<_> = app
            .state
            .lessons
            .iter()
            .filter(|l| l.level == lvl)
            .cloned()
            .collect();
        if group_lessons.is_empty() {
            continue;
        }
        let mut chips = div().flex().flex_row().flex_wrap().gap(px(5.0));
        for l in group_lessons {
            let lid = l.lesson;
            chips = chips.child(
                koto_chip(
                    (id_prefix, lid as usize),
                    None,
                    format!("Bài {}", lid),
                    selected_lesson == lid,
                    theme,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    on_select(this, lid, window, cx);
                    cx.notify();
                })),
            );
        }
        list = list.child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .font_family(crate::assets::FONT_UI_FAMILY)
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_muted)
                        .child(lvl),
                )
                .child(chips),
        );
    }

    if app.state.custom_vocab_count > 0 {
        list = list.child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .font_family(crate::assets::FONT_UI_FAMILY)
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_muted)
                        .child("Từ của tôi"),
                )
                .child(
                    div().flex().flex_row().flex_wrap().gap(px(5.0)).child(
                        koto_chip(
                            (id_prefix, 9998usize),
                            None,
                            format!("Từ của tôi ({})", app.state.custom_vocab_count),
                            selected_lesson == 0,
                            theme,
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                on_select(this, 0, window, cx);
                                cx.notify();
                            },
                        )),
                    ),
                ),
        );
    }

    list.into_any_element()
}
