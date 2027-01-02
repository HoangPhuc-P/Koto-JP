use crate::app::KotoAppView;
use crate::assets::{FONT_UI_FAMILY, icons};
use crate::components::{ButtonVariant, koto_button, koto_card, koto_chip, koto_soft_card};
use crate::state::TARGET_JLPT_OPTIONS;
use crate::theme::KotoTheme;
use gpui::{Context, Div, ParentElement, StatefulInteractiveElement, Styled, div, px};

pub(super) fn render_settings_card(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> Div {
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
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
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
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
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
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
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
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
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

    settings_card
}
