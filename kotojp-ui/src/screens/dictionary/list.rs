use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_soft_card, svg_icon,
};
use crate::state::JLPT_FILTER_OPTIONS;
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::input::Input;
use gpui_component::scroll::ScrollableElement;

pub(super) fn render_vocab_list_pane(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let has_active_filter = !app.state.search_query.trim().is_empty()
        || app.state.dict_source_filter != 0
        || !app.state.dict_level_filter.is_empty()
        || app.state.lesson_filter != -1
        || app.state.status_filter != 0;

    let left_w = (content_w * 0.37).clamp(270.0, 388.0);
    let mut pane = koto_card(theme)
        .w(px(left_w))
        .flex_shrink_0()
        .h_full()
        .min_h(px(0.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap(px(9.0))
        .child(Input::new(&app.dict_search_input).cleanable(true));

    // Source filter chips (All / Curriculum N5-N1 / Extended N5-N1 / My Mined Words)
    let mut src_row = div().flex().flex_row().flex_wrap().gap(px(5.0));
    for (sf, lbl) in [
        (0, "Tất cả"),
        (1, "Giáo trình N5–N1"),
        (2, "Từ điển mở rộng"),
        (3, "Từ của tôi"),
    ] {
        src_row = src_row.child(
            koto_chip(
                ("dict-src", sf as usize),
                None,
                lbl,
                app.state.dict_source_filter == sf && app.state.lesson_filter == -1,
                theme,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.state.dict_source_filter = sf;
                this.state.lesson_filter = -1;
                this.state.dict_limit = 100;
                this.state.reload_dict_lookup();
                this.sync_inputs_from_state(window, cx);
                cx.notify();
            })),
        );
    }
    if app.state.lesson_filter > 0 {
        let lid = app.state.lesson_filter;
        src_row = src_row.child(
            koto_chip(
                "dict-lesson-active",
                Some(icons::CLOSE),
                format!("Bài {lid}"),
                true,
                theme,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.state.lesson_filter = -1;
                this.state.reload_dict_lookup();
                this.sync_inputs_from_state(window, cx);
                cx.notify();
            })),
        );
    }
    pane = pane.child(src_row);

    // JLPT level filter chips (calling quick_lookup_with_level)
    let mut lvl_row = div().flex().flex_row().flex_wrap().gap(px(5.0));
    for (idx, (code, lbl)) in JLPT_FILTER_OPTIONS.iter().enumerate() {
        let code_str = *code;
        lvl_row = lvl_row.child(
            koto_chip(
                ("dict-lvl", idx),
                None,
                *lbl,
                app.state.dict_level_filter == code_str,
                theme,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.state.dict_level_filter = code_str.to_string();
                this.state.dict_limit = 100;
                this.state.reload_dict_lookup();
                this.sync_inputs_from_state(window, cx);
                cx.notify();
            })),
        );
    }
    pane = pane.child(lvl_row);

    // Recent search history chips when input is empty
    if app.state.search_query.trim().is_empty() && !app.state.search_history.is_empty() {
        let mut hrow = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(5.0));
        for (hi, hq) in app
            .state
            .search_history
            .clone()
            .into_iter()
            .take(5)
            .enumerate()
        {
            let hqc = hq.clone();
            hrow = hrow.child(
                koto_chip(("dict-hist", hi), Some(icons::HISTORY), hq, false, theme).on_click(
                    cx.listener(move |this, _, window, cx| {
                        this.state.search_query = hqc.clone();
                        this.state.reload_dict_lookup();
                        this.sync_inputs_from_state(window, cx);
                        cx.notify();
                    }),
                ),
            );
        }
        hrow = hrow.child(
            koto_button(
                "dict-hist-clear",
                None,
                "Xóa lịch sử",
                ButtonVariant::Ghost,
                24.0,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.clear_search_history();
                cx.notify();
            })),
        );
        pane = pane.child(hrow);
    }

    // Deinflection hint banner
    if let Some(m) = app.state.dict_deinflections.first() {
        pane = pane.child(
            koto_soft_card(theme.primary_soft, theme.primary)
                .py(px(6.0))
                .px(px(10.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(11.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.on_primary_soft)
                        .child(format!(
                            "Tách thể: '{}' → {} ({})",
                            m.surface, m.base_form, m.reason
                        )),
                ),
        );
    }

    // Result count indicator
    let shown = app.state.dict_entries.len();
    let count_label = if has_active_filter {
        format!("{shown} kết quả")
    } else {
        format!("{shown} mục đang hiển thị (23.000+ từ)")
    };
    pane = pane.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(11.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted)
                    .child(count_label),
            )
            .child(if has_active_filter {
                koto_button(
                    "dict-reset-inline",
                    None,
                    "Đặt lại",
                    ButtonVariant::Ghost,
                    24.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.state.reset_dict_filters();
                    this.sync_inputs_from_state(window, cx);
                    cx.notify();
                }))
                .into_any_element()
            } else {
                div().into_any_element()
            }),
    );

    // Scrollable paginated list
    let selected_id = app.state.selected_dict_entry.as_ref().map(|e| e.id.clone());
    let mut list_scroll = div()
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .overflow_y_scrollbar()
        .id("dict-vocab-list-scroll")
        .flex()
        .flex_col()
        .gap(px(6.0))
        .pr(px(12.0));

    if app.state.dict_entries.is_empty() {
        list_scroll = list_scroll.child(
            div()
                .py(px(32.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .text_color(theme.text_muted)
                        .child("Không tìm thấy từ vựng phù hợp"),
                )
                .child(if has_active_filter {
                    koto_button(
                        "dict-reset-empty",
                        None,
                        "Đặt lại bộ lọc",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.state.reset_dict_filters();
                        this.sync_inputs_from_state(window, cx);
                        cx.notify();
                    }))
                    .into_any_element()
                } else {
                    div().into_any_element()
                }),
        );
    } else {
        for (idx, e) in app.state.dict_entries.iter().enumerate() {
            let is_sel = selected_id.as_deref() == Some(e.id.as_str());
            let ec = e.clone();
            let short_meaning = if !e.meaning_vi.is_empty() {
                e.meaning_vi.clone()
            } else {
                e.meaning_en.clone()
            };
            let badge_txt = if e.level == "EXP" || e.level.is_empty() {
                "Mở rộng".to_string()
            } else {
                e.level.clone()
            };

            let mut item = div()
                .id(("dict-word-row", idx))
                .w_full()
                .min_w(px(0.0))
                .overflow_hidden()
                .p(px(10.0))
                .rounded(px(12.0))
                .bg(if is_sel {
                    theme.primary_soft
                } else {
                    theme.surface_var
                })
                .border_color(if is_sel { theme.primary } else { theme.border })
                .cursor_pointer()
                .hover(|s| s.border_color(theme.primary))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.state.select_dict_entry(ec.clone());
                    this.sync_inputs_from_state(window, cx);
                    cx.notify();
                }))
                .flex()
                .flex_col()
                .gap(px(3.0));
            item = if is_sel {
                item.border_2()
            } else {
                item.border_1()
            };

            let top = div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_baseline()
                        .gap(px(6.0))
                        .min_w(px(0.0))
                        .child(
                            div()
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(16.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(if is_sel {
                                    theme.on_primary_soft
                                } else {
                                    theme.text_primary
                                })
                                .child(e.kanji.clone()),
                        )
                        .child(
                            div()
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(if is_sel {
                                    theme.on_primary_soft
                                } else {
                                    theme.primary
                                })
                                .child(e.hiragana.clone()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(if e.is_in_srs {
                            svg_icon(icons::CHECK, 12.5, theme.good).into_any_element()
                        } else {
                            div().into_any_element()
                        })
                        .child(koto_badge(
                            None,
                            badge_txt,
                            theme.surface,
                            theme.text_secondary,
                            None,
                        )),
                );

            item = item.child(top).child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(12.5))
                    .text_color(if is_sel {
                        theme.on_primary_soft
                    } else {
                        theme.text_secondary
                    })
                    .truncate()
                    .child(short_meaning),
            );
            list_scroll = list_scroll.child(item);
        }

        if app.state.dict_entries.len() as i32 >= app.state.dict_limit && app.state.dict_limit < 500
        {
            list_scroll = list_scroll.child(
                koto_button(
                    "dict-load-more",
                    None,
                    "Tải thêm kết quả",
                    ButtonVariant::Secondary,
                    34.0,
                    theme,
                )
                .w_full()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.state.dict_limit = (this.state.dict_limit + 100).min(500);
                    this.state.reload_dict_lookup();
                    this.sync_inputs_from_state(window, cx);
                    cx.notify();
                })),
            );
        }
    }

    pane.child(
        div()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(list_scroll),
    )
    .into_any_element()
}
