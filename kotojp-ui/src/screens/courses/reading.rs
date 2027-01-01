use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_furigana, koto_soft_card,
};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

fn parse_bracket_furigana(text: &str) -> Vec<kotojp_core::models::RubySegment> {
    let mut segs = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut plain = String::new();
    let is_kanji = |c: char| ('\u{4E00}'..='\u{9FFF}').contains(&c) || c == '々';
    while i < chars.len() {
        if chars[i] == '['
            && let Some(close) = chars[i + 1..].iter().position(|&c| c == ']')
        {
            let ruby: String = chars[i + 1..i + 1 + close].iter().collect();
            let plain_chars: Vec<char> = plain.chars().collect();
            let mut k_start = plain_chars.len();
            while k_start > 0 && is_kanji(plain_chars[k_start - 1]) {
                k_start -= 1;
            }
            if k_start < plain_chars.len() && !ruby.is_empty() {
                if k_start > 0 {
                    segs.push(kotojp_core::models::RubySegment {
                        base: plain_chars[..k_start].iter().collect(),
                        ruby: None,
                    });
                }
                segs.push(kotojp_core::models::RubySegment {
                    base: plain_chars[k_start..].iter().collect(),
                    ruby: Some(ruby),
                });
                plain.clear();
                i = i + 1 + close + 1;
                continue;
            }
        }
        plain.push(chars[i]);
        i += 1;
    }
    if !plain.is_empty() {
        segs.push(kotojp_core::models::RubySegment {
            base: plain,
            ruby: None,
        });
    }
    segs
}

pub(super) fn render_reading_tab(
    app: &KotoAppView,
    root: gpui::Div,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    if let Some(detail) = app.state.active_reading.clone() {
        let (lbg, lfg) = theme.level_colors(&detail.level);
        let show_furi = app.state.reading_show_furigana;
        let show_vi = app.state.reading_show_translation;
        let submitted = app.state.reading_submitted;
        let passage_text = if show_furi && !detail.passage_furigana.trim().is_empty() {
            detail.passage_furigana.clone()
        } else {
            detail.passage_jp.clone()
        };
        let speak_txt = detail.passage_jp.clone();

        let header = div()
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
                    .child(
                        koto_button(
                            "reading-back",
                            None,
                            "← Danh sách bài",
                            ButtonVariant::Secondary,
                            32.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.close_reading_passage();
                            cx.notify();
                        })),
                    )
                    .child(koto_badge(None, detail.level.clone(), lbg, lfg, None)),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(
                        koto_chip(
                            "reading-toggle-furi",
                            None,
                            if show_furi {
                                "Furigana: Bật"
                            } else {
                                "Furigana: Tắt"
                            },
                            show_furi,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.reading_show_furigana = !this.state.reading_show_furigana;
                            cx.notify();
                        })),
                    )
                    .child(
                        koto_chip(
                            "reading-toggle-vi",
                            None,
                            if show_vi {
                                "Ẩn dịch tiếng Việt"
                            } else {
                                "Hiện dịch tiếng Việt"
                            },
                            show_vi,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.reading_show_translation =
                                !this.state.reading_show_translation;
                            cx.notify();
                        })),
                    )
                    .child(
                        koto_button(
                            "reading-speak",
                            Some(icons::SPEAKER),
                            "Nghe bài đọc",
                            ButtonVariant::Secondary,
                            32.0,
                            theme,
                        )
                        .on_click(cx.listener(move |this, _, _, _| {
                            this.platform.speak_japanese(&speak_txt, 0.95);
                        })),
                    ),
            );

        let mut card = koto_card(theme)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .font_family(FONT_JP_FAMILY)
                            .text_size(px(22.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(detail.title_jp.clone()),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(13.5))
                            .text_color(theme.text_secondary)
                            .child(detail.title_vi.clone()),
                    ),
            )
            .child(koto_soft_card(theme.surface_var, theme.border).child(
                if show_furi && detail.passage_furigana.contains('[') {
                    let mut lines = div().flex().flex_col().gap(px(8.0));
                    for line in passage_text.split('\n') {
                        let segs = parse_bracket_furigana(line);
                        lines = lines.child(koto_furigana(&segs, 16.0, 10.5, theme));
                    }
                    lines.into_any_element()
                } else {
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(16.0))
                        .line_height(px(27.0))
                        .text_color(theme.text_primary)
                        .child(passage_text)
                        .into_any_element()
                },
            ));

        if show_vi && !detail.translation_vi.trim().is_empty() {
            card = card.child(
                koto_soft_card(theme.primary_soft, theme.primary).child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .line_height(px(21.0))
                        .text_color(theme.on_primary_soft)
                        .child(detail.translation_vi.clone()),
                ),
            );
        }

        if !detail.key_vocab.is_empty() {
            let mut kv_row = div().flex().flex_row().flex_wrap().gap(px(6.0));
            for (ki, word) in detail.key_vocab.iter().enumerate() {
                let w = word.clone();
                kv_row = kv_row.child(
                    koto_chip(
                        ("reading-kv", ki),
                        Some(icons::SEARCH),
                        word.clone(),
                        false,
                        theme,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_spotlight_ui(Some(w.clone()), window, cx);
                        cx.notify();
                    })),
                );
            }
            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_secondary)
                            .child("Từ vựng trọng tâm (bấm để tra nhanh):"),
                    )
                    .child(kv_row),
            );
        }

        for (qi, q) in detail.questions.iter().enumerate() {
            let picked = app.state.reading_answers.get(qi).copied().flatten();
            let mut q_box = koto_soft_card(theme.surface_var, theme.border)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(format!("Câu {}: {}", qi + 1, q.question_jp)),
                );
            if !q.question_vi.is_empty() {
                q_box = q_box.child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(theme.text_secondary)
                        .child(q.question_vi.clone()),
                );
            }
            let mut opts = div().flex().flex_col().gap(px(6.0));
            for (oi, opt) in q.options.iter().enumerate() {
                let (bg, fg, bcol) = if submitted {
                    if oi as i32 == q.correct_index {
                        (theme.good_bg, theme.good_fg, theme.good)
                    } else if picked == Some(oi) {
                        (theme.again_bg, theme.again_fg, theme.again)
                    } else {
                        (theme.surface, theme.text_muted, theme.border)
                    }
                } else if picked == Some(oi) {
                    (theme.primary_soft, theme.on_primary_soft, theme.primary)
                } else {
                    (theme.surface, theme.text_primary, theme.border_strong)
                };
                opts = opts.child(
                    div()
                        .id(("reading-q-opt", qi * 16 + oi))
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(10.0))
                        .bg(bg)
                        .border_1()
                        .border_color(bcol)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.answer_reading_question(qi, oi);
                            cx.notify();
                        }))
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(opt.clone()),
                );
            }
            q_box = q_box.child(opts);
            if submitted && !q.explanation_vi.trim().is_empty() {
                q_box = q_box.child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(theme.text_secondary)
                        .child(format!("Giải thích: {}", q.explanation_vi)),
                );
            }
            card = card.child(q_box);
        }

        if let Some((sc, tot)) = app.state.reading_last_score {
            card = card.child(
                koto_soft_card(theme.good_bg, theme.good).child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.good_fg)
                        .child(format!("Đã chấm bài: đúng {sc}/{tot} câu!")),
                ),
            );
        } else {
            card = card.child(
                div().flex().flex_row().child(
                    koto_button(
                        "reading-submit",
                        Some(icons::CHECK),
                        "Chấm điểm bài đọc",
                        ButtonVariant::Primary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.submit_reading_answers();
                        cx.notify();
                    })),
                ),
            );
        }

        return root.child(card).into_any_element();
    }

    let list = app.state.reading_summaries.clone();
    if list.is_empty() {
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
                        .child("Chưa có bài đọc hiểu cho cấp độ này."),
                ),
            )
            .into_any_element();
    }

    let cols = if content_w >= 820.0 { 2 } else { 1 };
    let mut grid = div().flex().flex_col().gap(px(12.0)).w_full();
    for (ci, chunk) in list.chunks(cols).enumerate() {
        let mut row = div().flex().flex_row().gap(px(12.0)).w_full();
        for (ri, r) in chunk.iter().enumerate() {
            let idx = ci * cols + ri;
            let rid = r.id.clone();
            let (lbg, lfg) = theme.level_colors(&r.level);
            let status_badge = if r.completed {
                koto_badge(
                    Some(icons::CHECK),
                    format!("Hoàn thành · {}/{}", r.best_score, r.total_questions),
                    theme.good_bg,
                    theme.good_fg,
                    None,
                )
            } else if r.attempts > 0 {
                koto_badge(
                    None,
                    format!("Cao nhất: {}/{}", r.best_score, r.total_questions),
                    theme.primary_soft,
                    theme.on_primary_soft,
                    None,
                )
            } else {
                koto_badge(
                    None,
                    format!("{} câu hỏi", r.question_count),
                    theme.surface_var,
                    theme.text_muted,
                    None,
                )
            };
            row = row.child(
                koto_card(theme)
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(px(6.0))
                            .child(koto_badge(None, r.level.clone(), lbg, lfg, None))
                            .child(status_badge),
                    )
                    .child(
                        div()
                            .font_family(FONT_JP_FAMILY)
                            .text_size(px(17.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(r.title_jp.clone()),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(13.0))
                            .text_color(theme.text_secondary)
                            .child(r.title_vi.clone()),
                    )
                    .child(
                        div().flex().flex_row().child(
                            koto_button(
                                ("reading-open", idx),
                                Some(icons::PLAY),
                                if r.completed {
                                    "Đọc lại"
                                } else {
                                    "Đọc bài"
                                },
                                if r.completed {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Primary
                                },
                                32.0,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.state.open_reading_passage(&rid);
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
