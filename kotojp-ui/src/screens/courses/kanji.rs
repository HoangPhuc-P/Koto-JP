use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_progress_bar, koto_soft_card,
};
use crate::kanji_strokes::{
    KanjiDrawCanvasProps, map_pixel_to_kanjivg, render_kanji_draw_canvas,
    render_kanji_stroke_diagram,
};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use kotojp_core::models::{KanjiCardEntry, ReviewRating};

pub(super) fn render_kanji_tab(
    app: &KotoAppView,
    mut root: gpui::Div,
    theme: &KotoTheme,
    content_w: f32,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let active_lvl = app.state.courses_level_filter.unwrap_or("N5");
    let summary = app
        .state
        .level_progress
        .iter()
        .find(|s| s.level == active_lvl);
    let kanji_total = summary
        .map(|s| s.kanji_total)
        .unwrap_or(app.state.kanji_entries.len() as i32)
        .max(0);
    let kanji_mastered = summary
        .map(|s| s.kanji_mastered)
        .unwrap_or_else(|| {
            app.state
                .kanji_entries
                .iter()
                .filter(|k| k.is_mastered)
                .count() as i32
        })
        .max(0);
    let kanji_due = app.state.kanji_due_count.max(0);
    let frac = if kanji_total > 0 {
        (kanji_mastered as f32 / kanji_total as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (lbg, lfg) = theme.level_colors(active_lvl);

    // 1. Level Kanji Progress Header Card
    root = root.child(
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
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(koto_badge(None, format!("JLPT {active_lvl}"), lbg, lfg, None))
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(15.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(format!(
                                        "Đã thuộc {kanji_mastered}/{kanji_total} chữ Kanji {active_lvl}"
                                    )),
                            )
                            .child(koto_badge(
                                None,
                                format!("{kanji_due} đến hạn SRS"),
                                if kanji_due > 0 {
                                    theme.accent_soft
                                } else {
                                    theme.surface_var
                                },
                                if kanji_due > 0 {
                                    theme.on_accent_soft
                                } else {
                                    theme.text_muted
                                },
                                None,
                            )),
                    )
                    .child(
                        koto_button(
                            "kanji-srs-start",
                            Some(icons::KANJI),
                            if app.state.kanji_srs_active {
                                "Đóng phiên ôn Kanji"
                            } else {
                                "Ôn Kanji (SRS)"
                            },
                            if app.state.kanji_srs_active {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Accent
                            },
                            36.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.state.kanji_srs_active {
                                this.state.close_kanji_srs();
                            } else {
                                this.state.start_kanji_srs();
                            }
                            cx.notify();
                        })),
                    ),
            )
            .child(koto_progress_bar(
                frac,
                8.0,
                theme.surface_var,
                theme.primary,
            )),
    );

    // 2. Interactive Kanji Review Panel (SRS session or clicked Kanji card)
    let panel_card: Option<KanjiCardEntry> = if app.state.kanji_srs_active {
        app.state
            .kanji_srs_queue
            .get(app.state.kanji_srs_index)
            .cloned()
    } else {
        app.state.active_course_kanji.clone()
    };

    if app.state.kanji_srs_active && panel_card.is_none() {
        let rev = app.state.kanji_srs_reviewed;
        let good = app.state.kanji_srs_good;
        root = root.child(
            koto_card(theme)
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .py(px(24.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(18.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.good)
                        .child("Hoàn thành phiên ôn Kanji!"),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .text_color(theme.text_secondary)
                        .child(format!("Đã ôn {rev} chữ · Nhớ tốt: {good}/{rev}")),
                )
                .child(
                    koto_button(
                        "kanji-srs-done-close",
                        Some(icons::CHECK),
                        "Quay lại danh sách",
                        ButtonVariant::Primary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.close_kanji_srs();
                        cx.notify();
                    })),
                ),
        );
    } else if let Some(entry) = panel_card {
        root = root.child(render_kanji_review_panel(
            app,
            entry,
            app.state.kanji_srs_active,
            theme,
            cx,
        ));
    }

    // 3. Kanji Card Grid
    if app.state.kanji_entries.is_empty() {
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
                        .child(format!("Chưa có dữ liệu Kanji cho cấp {active_lvl}.")),
                ),
            )
            .into_any_element();
    }

    let cols = if content_w >= 960.0 {
        5
    } else if content_w >= 720.0 {
        4
    } else if content_w >= 500.0 {
        3
    } else {
        2
    };
    let active_char = if app.state.kanji_srs_active {
        app.state
            .kanji_srs_queue
            .get(app.state.kanji_srs_index)
            .map(|e| e.info.character.clone())
    } else {
        app.state
            .active_course_kanji
            .as_ref()
            .map(|e| e.info.character.clone())
    };
    let mut grid = div().flex().flex_col().gap(px(10.0)).w_full();
    for (ci, chunk) in app.state.kanji_entries.chunks(cols).enumerate() {
        let mut row = div().flex().flex_row().gap(px(10.0)).w_full();
        for (ii, item) in chunk.iter().enumerate() {
            let gidx = ci * cols + ii;
            let k_click = item.clone();
            let is_selected = active_char.as_deref() == Some(item.info.character.as_str());
            let border_col = if is_selected {
                theme.primary
            } else if item.is_mastered {
                theme.good
            } else {
                theme.border
            };
            let bg_col = if is_selected {
                theme.primary_soft
            } else {
                theme.surface
            };
            let meaning = if !item.info.meaning_vi.trim().is_empty() {
                item.info.meaning_vi.clone()
            } else {
                item.info.meaning_en.clone()
            };
            let mut badges = div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(4.0))
                .child(koto_badge(
                    None,
                    format!("{} nét", item.info.stroke_count.max(1)),
                    theme.surface_var,
                    theme.text_muted,
                    None,
                ));
            if item.is_mastered {
                badges = badges.child(koto_badge(
                    None,
                    "Thuộc",
                    theme.good_bg,
                    theme.good_fg,
                    None,
                ));
            }
            if item.best_stroke_score > 0 {
                badges = badges.child(koto_badge(
                    None,
                    format!("{}đ", item.best_stroke_score),
                    theme.accent_soft,
                    theme.on_accent_soft,
                    None,
                ));
            }

            row = row.child(
                div()
                    .id(("course-kanji-card", gidx))
                    .flex_1()
                    .min_w(px(0.0))
                    .p(px(12.0))
                    .rounded(px(14.0))
                    .bg(bg_col)
                    .border_1()
                    .border_color(border_col)
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.primary))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.open_course_kanji(k_click.clone());
                        cx.notify();
                    }))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_baseline()
                            .justify_between()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .font_family(FONT_JP_FAMILY)
                                    .text_size(px(30.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(item.info.character.clone()),
                            )
                            .child(
                                div()
                                    .font_family(FONT_UI_FAMILY)
                                    .text_size(px(11.5))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.primary)
                                    .child(item.info.hanviet.clone()),
                            ),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .text_color(theme.text_secondary)
                            .line_clamp(1)
                            .child(meaning),
                    )
                    .child(badges),
            );
        }
        for _ in 0..(cols.saturating_sub(chunk.len())) {
            row = row.child(div().flex_1().min_w(px(0.0)));
        }
        grid = grid.child(row);
    }

    root.child(grid).into_any_element()
}

fn render_kanji_review_panel(
    app: &KotoAppView,
    entry: KanjiCardEntry,
    is_srs: bool,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let info = &entry.info;
    let stroke_paths = info.stroke_paths.clone();
    let total_strokes = stroke_paths
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .count();
    let has_strokes = total_strokes > 0;
    let (lbg, lfg) = theme.level_colors(&info.jlpt);
    let flipped = !is_srs || app.state.kanji_srs_flipped;
    let show_diagram = app.state.kanji_course_show_diagram;

    let mut header = div()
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
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(koto_badge(None, info.jlpt.clone(), lbg, lfg, None))
                .child(koto_badge(
                    None,
                    format!("{} nét", info.stroke_count.max(total_strokes as i32)),
                    theme.surface_var,
                    theme.text_secondary,
                    None,
                ))
                .when_some(
                    (entry.best_stroke_score > 0).then_some(entry.best_stroke_score),
                    |el, best| {
                        el.child(koto_badge(
                            None,
                            format!("Điểm viết tốt nhất: {best}/100"),
                            theme.good_bg,
                            theme.good_fg,
                            None,
                        ))
                    },
                ),
        );
    if is_srs {
        let total_q = app.state.kanji_srs_queue.len();
        let cur = (app.state.kanji_srs_index + 1).min(total_q);
        header = header.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(koto_badge(
                    None,
                    format!("Thẻ {cur}/{total_q}"),
                    theme.primary_soft,
                    theme.on_primary_soft,
                    None,
                ))
                .child(
                    koto_button(
                        "course-kanji-close-srs",
                        Some(icons::CLOSE),
                        "Đóng",
                        ButtonVariant::Ghost,
                        30.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.close_kanji_srs();
                        cx.notify();
                    })),
                ),
        );
    } else {
        header = header.child(
            koto_button(
                "course-kanji-close-detail",
                Some(icons::CLOSE),
                "Đóng",
                ButtonVariant::Ghost,
                30.0,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.active_course_kanji = None;
                cx.notify();
            })),
        );
    }

    // Stroke Canvas / Diagram Section
    let canvas_section = if has_strokes {
        let mode_btns = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(px(6.0))
            .child(
                koto_button(
                    "course-kanji-mode-draw",
                    Some(icons::EDIT),
                    "Tự viết chấm điểm",
                    if !show_diagram {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    },
                    30.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.kanji_course_show_diagram = false;
                    cx.notify();
                })),
            )
            .child(
                koto_button(
                    "course-kanji-mode-diagram",
                    Some(icons::KANJI),
                    "Xem thứ tự nét",
                    if show_diagram {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    },
                    30.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.kanji_course_show_diagram = true;
                    cx.notify();
                })),
            );

        if show_diagram {
            let step = app.state.kanji_course_stroke_step;
            let diagram = render_kanji_stroke_diagram(&stroke_paths, step, 170.0, theme);
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(mode_btns)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(12.0))
                        .child(diagram)
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(6.0))
                                .child(
                                    koto_button(
                                        "course-kanji-step-prev",
                                        None,
                                        "Nét trước",
                                        ButtonVariant::Secondary,
                                        28.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            let cur = this
                                                .state
                                                .kanji_course_stroke_step
                                                .unwrap_or(total_strokes.saturating_sub(1));
                                            this.state.kanji_course_stroke_step =
                                                Some(cur.saturating_sub(1));
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    koto_button(
                                        "course-kanji-step-next",
                                        None,
                                        "Nét sau",
                                        ButtonVariant::Secondary,
                                        28.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            let cur =
                                                this.state.kanji_course_stroke_step.unwrap_or(0);
                                            let next =
                                                (cur + 1).min(total_strokes.saturating_sub(1));
                                            this.state.kanji_course_stroke_step = Some(next);
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    koto_button(
                                        "course-kanji-step-all",
                                        None,
                                        "Tất cả nét",
                                        ButtonVariant::Ghost,
                                        28.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            this.state.kanji_course_stroke_step = None;
                                            cx.notify();
                                        },
                                    )),
                                ),
                        ),
                )
                .into_any_element()
        } else {
            let idx = app.state.kanji_course_draw_stroke_idx;
            let finished = idx >= total_strokes;
            let canvas_size = 180.0_f32;
            let bounds_slot = app.kanji_canvas_bounds.clone();
            let canvas_el = render_kanji_draw_canvas(
                KanjiDrawCanvasProps {
                    stroke_paths: &stroke_paths,
                    current_stroke_idx: idx,
                    completed_user_strokes: &app.state.kanji_course_draw_completed_strokes,
                    active_user_points: &app.state.kanji_course_draw_current_points,
                    show_hint: app.state.kanji_course_draw_show_hint,
                    size_px: canvas_size,
                    bounds_slot: bounds_slot.clone(),
                },
                theme,
            );
            let bounds_down = bounds_slot.clone();
            let bounds_move = bounds_slot;
            let draw_pad = div()
                .id("course-kanji-draw-pad")
                .cursor_crosshair()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                        if this.state.kanji_course_draw_stroke_idx >= total_strokes {
                            return;
                        }
                        let b = bounds_down.get();
                        if b.size.width <= px(0.0) || b.size.height <= px(0.0) {
                            return;
                        }
                        let pt = map_pixel_to_kanjivg(ev.position, b, 8.0, canvas_size);
                        this.state.kanji_course_draw_active = true;
                        this.state.kanji_course_draw_current_points.clear();
                        this.state.kanji_course_draw_current_points.push(pt);
                        cx.notify();
                    }),
                )
                .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
                    if !this.state.kanji_course_draw_active {
                        return;
                    }
                    let b = bounds_move.get();
                    if b.size.width <= px(0.0) || b.size.height <= px(0.0) {
                        return;
                    }
                    let pt = map_pixel_to_kanjivg(ev.position, b, 8.0, canvas_size);
                    this.state.kanji_course_draw_current_points.push(pt);
                    cx.notify();
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseUpEvent, _, cx| {
                        if !this.state.kanji_course_draw_active {
                            return;
                        }
                        this.state.finish_kanji_course_stroke();
                        cx.notify();
                    }),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseUpEvent, _, cx| {
                        if !this.state.kanji_course_draw_active {
                            return;
                        }
                        this.state.finish_kanji_course_stroke();
                        cx.notify();
                    }),
                )
                .child(canvas_el);

            let mut fb_col = div().flex().flex_col().gap(px(8.0)).child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(if finished {
                        theme.good
                    } else {
                        theme.text_primary
                    })
                    .child(if finished {
                        format!(
                            "Hoàn thành {total_strokes}/{total_strokes} nét · TB: {} điểm",
                            app.state.current_kanji_course_stroke_score()
                        )
                    } else {
                        format!(
                            "Viết nét {} / {} (kéo chuột theo thứ tự)",
                            idx + 1,
                            total_strokes
                        )
                    }),
            );

            if let Some(fb) = app.state.kanji_course_draw_feedback.clone() {
                let (bg, fg, border) = if fb.accepted {
                    (theme.good_bg, theme.good_fg, theme.good)
                } else {
                    (theme.again_bg, theme.again_fg, theme.again)
                };
                let dir_txt = if fb.direction_ok {
                    "Đúng hướng"
                } else {
                    "Sai hướng"
                };
                fb_col = fb_col.child(
                    koto_soft_card(bg, border)
                        .py(px(6.0))
                        .px(px(10.0))
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(fg)
                                .child(format!("Điểm: {}/100 · {dir_txt}", fb.score)),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.0))
                                .text_color(fg)
                                .child(fb.feedback_vi),
                        ),
                );
            }

            fb_col = fb_col.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(
                        koto_button(
                            "course-kanji-draw-hint",
                            None,
                            if app.state.kanji_course_draw_show_hint {
                                "Ẩn gợi ý"
                            } else {
                                "Gợi ý nét"
                            },
                            ButtonVariant::Secondary,
                            28.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.kanji_course_draw_show_hint =
                                !this.state.kanji_course_draw_show_hint;
                            cx.notify();
                        })),
                    )
                    .child(
                        koto_button(
                            "course-kanji-draw-reset",
                            Some(icons::UNDO),
                            "Viết lại",
                            ButtonVariant::Ghost,
                            28.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.reset_kanji_course_draw();
                            cx.notify();
                        })),
                    ),
            );

            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(mode_btns)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_start()
                        .gap(px(12.0))
                        .child(draw_pad)
                        .child(fb_col),
                )
                .into_any_element()
        }
    } else {
        div()
            .font_family(FONT_JP_FAMILY)
            .text_size(px(72.0))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme.text_primary)
            .px(px(24.0))
            .py(px(12.0))
            .child(info.character.clone())
            .into_any_element()
    };

    // Info & Recall Details
    let mut info_col = div()
        .flex_1()
        .min_w(px(220.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_baseline()
                .gap(px(12.0))
                .child(
                    div()
                        .font_family(FONT_JP_FAMILY)
                        .text_size(px(44.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(info.character.clone()),
                )
                .child(if flipped {
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(20.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.primary)
                        .child(info.hanviet.clone())
                        .into_any_element()
                } else {
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.0))
                        .text_color(theme.text_muted)
                        .child("Thử nhớ âm Hán Việt, nghĩa & viết nét...")
                        .into_any_element()
                }),
        );

    if flipped {
        let meaning_vi = if !info.meaning_vi.trim().is_empty() {
            info.meaning_vi.clone()
        } else {
            info.meaning_en.clone()
        };
        info_col = info_col.child(
            koto_soft_card(theme.surface_var, theme.border)
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(14.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child(format!("Nghĩa: {meaning_vi}")),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.0))
                        .text_color(theme.text_secondary)
                        .child(format!(
                            "Âm On: {} · Âm Kun: {}",
                            if info.on_readings.is_empty() {
                                "—"
                            } else {
                                info.on_readings.as_str()
                            },
                            if info.kun_readings.is_empty() {
                                "—"
                            } else {
                                info.kun_readings.as_str()
                            },
                        )),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(theme.text_muted)
                        .child(format!("Bộ thủ: {}", info.radical)),
                ),
        );

        let ratings = [
            (
                "kanji-rate-again",
                "Quên (1)",
                ReviewRating::Again,
                theme.again_bg,
                theme.again_fg,
                theme.again,
            ),
            (
                "kanji-rate-hard",
                "Khó (2)",
                ReviewRating::Hard,
                theme.hard_bg,
                theme.hard_fg,
                theme.hard,
            ),
            (
                "kanji-rate-good",
                "Tốt (3)",
                ReviewRating::Good,
                theme.good_bg,
                theme.good_fg,
                theme.good,
            ),
            (
                "kanji-rate-easy",
                "Dễ (4)",
                ReviewRating::Easy,
                theme.easy_bg,
                theme.easy_fg,
                theme.easy,
            ),
        ];
        let mut rate_row = div().flex().flex_row().flex_wrap().gap(px(8.0));
        for (id, label, rating, bg, fg, border) in ratings {
            rate_row = rate_row.child(
                div()
                    .id(id)
                    .px(px(14.0))
                    .py(px(8.0))
                    .rounded(px(10.0))
                    .bg(bg)
                    .border_1()
                    .border_color(border)
                    .cursor_pointer()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(fg)
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.submit_kanji_srs_rating(rating);
                        cx.notify();
                    })),
            );
        }
        info_col = info_col.child(rate_row);
    } else {
        info_col = info_col.child(
            koto_button(
                "kanji-srs-flip",
                Some(icons::SPARKLES),
                "Hiện đáp án & đánh giá FSRS",
                ButtonVariant::Primary,
                38.0,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.kanji_srs_flipped = true;
                cx.notify();
            })),
        );
    }

    koto_card(theme)
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(header)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_start()
                .gap(px(18.0))
                .child(canvas_section)
                .child(info_col),
        )
        .into_any_element()
}
