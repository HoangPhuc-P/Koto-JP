use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{ButtonVariant, koto_badge, koto_button, koto_card, koto_chip};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

pub(super) fn render_kana_tab(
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
