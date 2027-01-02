use crate::app::KotoAppView;
use crate::assets::{FONT_JP_FAMILY, FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_furigana, koto_pitch_accent,
    koto_soft_card, svg_icon,
};
use crate::kanji_strokes::{
    KanjiDrawCanvasProps, map_pixel_to_kanjivg, render_kanji_draw_canvas,
    render_kanji_stroke_diagram,
};
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::input::Input;
use gpui_component::scroll::ScrollableElement;

pub(super) fn render_vocab_detail_pane(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let mut scroll = div()
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .overflow_y_scrollbar()
        .id("dict-vocab-detail-scroll")
        .pr(px(14.0))
        .flex()
        .flex_col()
        .gap(px(13.0));

    let Some(e) = app.state.selected_dict_entry.clone() else {
        return koto_card(theme)
            .flex_1()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(14.0))
                    .text_color(theme.text_muted)
                    .child(
                        "Chọn một từ vựng bên trái để xem cách đọc, trọng âm, Kanji & chia thể.",
                    ),
            )
            .into_any_element();
    };

    let matched_srs_vocab = app
        .state
        .selected_vocab
        .as_ref()
        .filter(|v| e.vocab_id.as_ref() == Some(&v.id) || (e.is_in_srs && v.id == e.id))
        .cloned();

    // Badges row
    let (lbg, lfg) = theme.level_colors(&e.level);
    let mut badges = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(8.0))
        .child(koto_badge(
            None,
            if e.level == "EXP" {
                "Mở rộng".to_string()
            } else {
                e.level.clone()
            },
            lbg,
            lfg,
            None,
        ));
    if !e.word_type.is_empty() {
        badges = badges.child(koto_badge(
            None,
            e.word_type.clone(),
            theme.accent_soft,
            theme.on_accent_soft,
            None,
        ));
    }
    if !e.gairaigo_origin.is_empty() {
        badges = badges.child(koto_badge(
            None,
            format!("Gốc từ mượn: {}", e.gairaigo_origin),
            theme.primary_soft,
            theme.on_primary_soft,
            None,
        ));
    }
    scroll = scroll.child(badges);

    // Furigana
    if let Some(cache) = app.state.detail_cache.clone() {
        scroll = scroll.child(koto_furigana(&cache.rubies, 40.0, 14.0, theme));
    }

    // Visual Pitch Accent contour
    if e.pitch_accent >= 0 {
        scroll = scroll.child(koto_pitch_accent(&e.hiragana, e.pitch_accent, theme));
    }

    // Romaji + Hán Việt
    let sub_parts: Vec<&str> = [
        if app.state.show_romaji && !e.romaji.is_empty() {
            Some(e.romaji.as_str())
        } else {
            None
        },
        if !e.hanviet.is_empty() {
            Some(e.hanviet.as_str())
        } else {
            None
        },
    ]
    .into_iter()
    .flatten()
    .collect();
    if !sub_parts.is_empty() {
        scroll = scroll.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(14.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.text_muted)
                .child(sub_parts.join("  ·  ")),
        );
    }

    // Actions row
    let speech = if e.hiragana.is_empty() {
        e.kanji.clone()
    } else {
        e.hiragana.clone()
    };
    let s1 = speech.clone();
    let s2 = speech;
    let eid_mine = e.id.clone();

    let mut actions_row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(8.0))
        .child(
            koto_button(
                "dict-speak-fast",
                Some(icons::SPEAKER),
                "Nghe",
                ButtonVariant::Secondary,
                34.0,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, _| {
                this.platform.speak_japanese(&s1, 1.0);
            })),
        )
        .child(
            koto_button(
                "dict-speak-slow",
                Some(icons::SPEAKER_SLOW),
                "Nghe chậm",
                ButtonVariant::Secondary,
                34.0,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, _| {
                this.platform.speak_japanese(&s2, 0.7);
            })),
        );

    if let Some(ref sv) = matched_srs_vocab {
        let is_fav = sv.is_favorite;
        let is_mast = sv.is_mastered;
        let sv_for_fav = sv.clone();
        actions_row = actions_row
            .child(
                koto_button(
                    "dict-toggle-fav",
                    Some(if is_fav {
                        icons::STAR_FILLED
                    } else {
                        icons::STAR
                    }),
                    if is_fav { "Đã thích" } else { "Yêu thích" },
                    if is_fav {
                        ButtonVariant::Accent
                    } else {
                        ButtonVariant::Secondary
                    },
                    34.0,
                    theme,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.selected_vocab = Some(sv_for_fav.clone());
                    this.state.toggle_selected_favorite();
                    cx.notify();
                })),
            )
            .child(
                koto_button(
                    "dict-toggle-mastered",
                    Some(icons::CHECK),
                    if is_mast {
                        "Đã thuộc"
                    } else {
                        "Đánh dấu thuộc"
                    },
                    if is_mast {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    },
                    34.0,
                    theme,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.toggle_selected_mastered();
                    cx.notify();
                })),
            );
    } else {
        actions_row = actions_row.child(
            koto_button(
                "dict-mine-srs",
                Some(icons::PLUS),
                "Thêm vào thẻ ôn (SRS)",
                ButtonVariant::Primary,
                34.0,
                theme,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.mine_entry_to_srs(&eid_mine);
                cx.notify();
            })),
        );
    }
    scroll = scroll.child(actions_row);

    // Meanings (Vietnamese + English)
    if !e.meaning_vi.is_empty() {
        scroll = scroll.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(21.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child(e.meaning_vi.clone()),
        );
    }
    if !e.meaning_en.is_empty() {
        scroll = scroll.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(if e.meaning_vi.is_empty() { 19.0 } else { 14.0 }))
                .font_weight(if e.meaning_vi.is_empty() {
                    gpui::FontWeight::BOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(if e.meaning_vi.is_empty() {
                    theme.text_primary
                } else {
                    theme.text_secondary
                })
                .child(format!("EN: {}", e.meaning_en)),
        );
    }

    // Example sentence
    if !e.example_jp.is_empty() {
        let ex_jp = e.example_jp.clone();
        let mut ex_card = koto_soft_card(theme.surface_var, theme.border)
            .flex()
            .flex_col()
            .gap(px(5.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(11.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.primary)
                            .child("VÍ DỤ MINH HỌA"),
                    )
                    .child(
                        koto_button(
                            "dict-speak-ex",
                            Some(icons::SPEAKER),
                            "Đọc câu",
                            ButtonVariant::Secondary,
                            28.0,
                            theme,
                        )
                        .on_click(cx.listener(move |this, _, _, _| {
                            this.platform.speak_japanese(&ex_jp, 0.95);
                        })),
                    ),
            )
            .child(
                div()
                    .font_family(FONT_JP_FAMILY)
                    .text_size(px(16.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .child(e.example_jp.clone()),
            );
        if let Some(ref sv) = matched_srs_vocab
            && app.state.show_romaji
            && !sv.example_romaji.trim().is_empty()
        {
            ex_card = ex_card.child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(12.0))
                    .text_color(theme.text_muted)
                    .child(sv.example_romaji.clone()),
            );
        }
        if !e.example_vi.is_empty() {
            ex_card = ex_card.child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.5))
                    .text_color(theme.text_secondary)
                    .child(e.example_vi.clone()),
            );
        }
        // Quick-lookup Kanji chips inside example sentence (excluding headword Kanji).
        let ex_kanji: Vec<String> = {
            let mut seen = std::collections::HashSet::new();
            let mut list = Vec::new();
            for ch in e.example_jp.chars() {
                if kotojp_core::japanese::is_kanji_char(ch)
                    && !e.kanji.contains(ch)
                    && seen.insert(ch)
                {
                    list.push(ch.to_string());
                    if list.len() >= 8 {
                        break;
                    }
                }
            }
            list
        };
        if !ex_kanji.is_empty() {
            let mut k_row = div()
                .pt(px(4.0))
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(5.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(11.0))
                        .text_color(theme.text_muted)
                        .child("Kanji trong câu:"),
                );
            for (idx, kch) in ex_kanji.into_iter().enumerate() {
                let q = kch.clone();
                k_row = k_row.child(
                    koto_chip(("dict-ex-kanji", idx), None, kch, false, theme).on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.state.search_query = q.clone();
                            this.state.reload_dict_lookup();
                            this.sync_inputs_from_state(window, cx);
                            cx.notify();
                        }),
                    ),
                );
            }
            ex_card = ex_card.child(k_row);
        }
        scroll = scroll.child(ex_card);
    }

    // Interactive Kanji Breakdown + Compounds
    if !app.state.selected_kanji_breakdown.is_empty() {
        let mut ktiles = div().flex().flex_row().flex_wrap().gap(px(8.0));
        let active_ch = app
            .state
            .active_kanji_detail
            .as_ref()
            .map(|k| k.character.clone());
        for (ki, k) in app
            .state
            .selected_kanji_breakdown
            .clone()
            .into_iter()
            .enumerate()
        {
            let is_active = active_ch.as_deref() == Some(k.character.as_str());
            let kc = k.clone();
            ktiles = ktiles.child(
                div()
                    .id(("dict-kanji-tile", ki))
                    .p(px(10.0))
                    .rounded(px(12.0))
                    .bg(if is_active {
                        theme.primary_soft
                    } else {
                        theme.surface_var
                    })
                    .border_1()
                    .border_color(if is_active {
                        theme.primary
                    } else {
                        theme.border
                    })
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.primary))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.open_kanji_detail(kc.clone());
                        cx.notify();
                    }))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .font_family(FONT_JP_FAMILY)
                            .text_size(px(24.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if is_active {
                                theme.on_primary_soft
                            } else {
                                theme.text_primary
                            })
                            .child(k.character),
                    )
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if is_active {
                                theme.on_primary_soft
                            } else {
                                theme.primary
                            })
                            .child(if !k.hanviet.is_empty() {
                                k.hanviet.split(',').next().unwrap_or("").trim().to_string()
                            } else {
                                format!("{} nét", k.stroke_count)
                            }),
                    ),
            );
        }

        let mut kbox = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(svg_icon(icons::KANJI, 15.0, theme.primary))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(13.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child("Phân tích chữ Hán (bấm xem chi tiết & từ ghép)"),
                    ),
            )
            .child(ktiles);

        if let Some(kd) = app.state.active_kanji_detail.clone() {
            let mut kdet = koto_soft_card(theme.surface_var, theme.primary)
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(format!(
                            "{} — {} · {} nét · Bộ: {}",
                            kd.character,
                            if !kd.hanviet.is_empty() {
                                kd.hanviet.clone()
                            } else if !kd.meaning_vi.is_empty() {
                                kd.meaning_vi.clone()
                            } else {
                                kd.meaning_en.clone()
                            },
                            kd.stroke_count,
                            if kd.radical.is_empty() {
                                "—"
                            } else {
                                &kd.radical
                            }
                        )),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .text_color(theme.text_secondary)
                        .child(format!(
                            "Âm On: {}  |  Âm Kun: {}",
                            if kd.on_readings.is_empty() {
                                "—"
                            } else {
                                &kd.on_readings
                            },
                            if kd.kun_readings.is_empty() {
                                "—"
                            } else {
                                &kd.kun_readings
                            }
                        )),
                );
            if !kd.meaning_vi.is_empty() {
                kdet = kdet.child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child(format!("Nghĩa: {}", kd.meaning_vi)),
                );
            }
            if !kd.meaning_en.is_empty() {
                kdet = kdet.child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.0))
                        .text_color(theme.text_muted)
                        .child(format!("EN: {}", kd.meaning_en)),
                );
            }
            if !kd.stroke_paths.trim().is_empty() {
                let total_strokes = kd
                    .stroke_paths
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .count();
                let draw_mode = app.state.kanji_draw_mode;

                let mode_toggle = div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(
                        koto_chip("kanji-mode-view", None, "Xem nét", !draw_mode, theme).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.state.kanji_draw_mode = false;
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        koto_chip(
                            "kanji-mode-draw",
                            Some(icons::EDIT),
                            "Tập viết",
                            draw_mode,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.kanji_draw_mode = true;
                            cx.notify();
                        })),
                    );

                kdet = kdet.child(mode_toggle);

                if !draw_mode {
                    let step = app.state.active_kanji_stroke_step;
                    let shown = step.unwrap_or(total_strokes).min(total_strokes);
                    let diagram = render_kanji_stroke_diagram(&kd.stroke_paths, step, 132.0, theme);
                    let controls = div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.text_secondary)
                                .child(format!("Thứ tự nét KanjiVG: {shown} / {total_strokes}")),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(6.0))
                                .child(
                                    koto_button(
                                        "kanji-stroke-prev",
                                        None,
                                        "Trước",
                                        ButtonVariant::Secondary,
                                        28.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            let cur = this
                                                .state
                                                .active_kanji_stroke_step
                                                .unwrap_or(total_strokes);
                                            this.state.active_kanji_stroke_step =
                                                Some(cur.saturating_sub(1).max(1));
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    koto_button(
                                        "kanji-stroke-next",
                                        None,
                                        "Tiếp",
                                        ButtonVariant::Primary,
                                        28.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            let cur =
                                                this.state.active_kanji_stroke_step.unwrap_or(0);
                                            let next =
                                                if cur >= total_strokes { 1 } else { cur + 1 };
                                            this.state.active_kanji_stroke_step = Some(next);
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    koto_button(
                                        "kanji-stroke-all",
                                        None,
                                        "Tất cả",
                                        ButtonVariant::Ghost,
                                        28.0,
                                        theme,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            this.state.active_kanji_stroke_step = None;
                                            cx.notify();
                                        },
                                    )),
                                ),
                        );
                    kdet = kdet.child(
                        div()
                            .pt(px(4.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(12.0))
                            .child(diagram)
                            .child(controls),
                    );
                } else {
                    let idx = app.state.kanji_draw_stroke_idx;
                    let finished = idx >= total_strokes;
                    let canvas_size = 180.0_f32;
                    let bounds_slot = app.kanji_canvas_bounds.clone();
                    let canvas_el = render_kanji_draw_canvas(
                        KanjiDrawCanvasProps {
                            stroke_paths: &kd.stroke_paths,
                            current_stroke_idx: idx,
                            completed_user_strokes: &app.state.kanji_draw_completed_strokes,
                            active_user_points: &app.state.kanji_draw_current_points,
                            show_hint: app.state.kanji_draw_show_hint,
                            size_px: canvas_size,
                            bounds_slot: bounds_slot.clone(),
                        },
                        theme,
                    );
                    let bounds_down = bounds_slot.clone();
                    let bounds_move = bounds_slot;
                    let draw_pad = div()
                        .id("kanji-draw-pad")
                        .cursor_crosshair()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                                if this.state.kanji_draw_stroke_idx >= total_strokes {
                                    return;
                                }
                                let b = bounds_down.get();
                                if b.size.width <= px(0.0) || b.size.height <= px(0.0) {
                                    return;
                                }
                                let pt = map_pixel_to_kanjivg(ev.position, b, 8.0, canvas_size);
                                this.state.kanji_draw_active = true;
                                this.state.kanji_draw_current_points.clear();
                                this.state.kanji_draw_current_points.push(pt);
                                cx.notify();
                            }),
                        )
                        .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
                            if !this.state.kanji_draw_active {
                                return;
                            }
                            let b = bounds_move.get();
                            if b.size.width <= px(0.0) || b.size.height <= px(0.0) {
                                return;
                            }
                            let pt = map_pixel_to_kanjivg(ev.position, b, 8.0, canvas_size);
                            this.state.kanji_draw_current_points.push(pt);
                            cx.notify();
                        }))
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener(|this, _: &MouseUpEvent, _, cx| {
                                if !this.state.kanji_draw_active {
                                    return;
                                }
                                this.state.finish_kanji_stroke();
                                cx.notify();
                            }),
                        )
                        .on_mouse_up_out(
                            MouseButton::Left,
                            cx.listener(|this, _: &MouseUpEvent, _, cx| {
                                if !this.state.kanji_draw_active {
                                    return;
                                }
                                this.state.finish_kanji_stroke();
                                cx.notify();
                            }),
                        )
                        .child(canvas_el);

                    let mut draw_info = div()
                        .flex_1()
                        .min_w(px(160.0))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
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
                                    format!("Hoàn thành! Đã viết đúng {total_strokes}/{total_strokes} nét.")
                                } else {
                                    format!(
                                        "Viết nét {} / {} (kéo chuột theo thứ tự)",
                                        idx + 1,
                                        total_strokes
                                    )
                                }),
                        );

                    if let Some(fb) = app.state.kanji_draw_feedback.clone() {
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
                        draw_info = draw_info.child(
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

                    draw_info = draw_info.child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(6.0))
                            .child(
                                koto_button(
                                    "kanji-draw-hint",
                                    None,
                                    if app.state.kanji_draw_show_hint {
                                        "Ẩn gợi ý"
                                    } else {
                                        "Gợi ý nét"
                                    },
                                    ButtonVariant::Secondary,
                                    28.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.state.kanji_draw_show_hint =
                                            !this.state.kanji_draw_show_hint;
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                koto_button(
                                    "kanji-draw-reset",
                                    Some(icons::UNDO),
                                    "Viết lại",
                                    ButtonVariant::Ghost,
                                    28.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.state.reset_kanji_draw();
                                        cx.notify();
                                    },
                                )),
                            ),
                    );

                    kdet = kdet.child(
                        div()
                            .pt(px(4.0))
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(14.0))
                            .child(draw_pad)
                            .child(draw_info),
                    );
                }
            }
            if !app.state.active_kanji_compounds.is_empty() {
                let mut crow = div().flex().flex_row().flex_wrap().gap(px(6.0));
                for (ci, comp) in app
                    .state
                    .active_kanji_compounds
                    .clone()
                    .into_iter()
                    .take(6)
                    .enumerate()
                {
                    let comp_c = comp.clone();
                    crow = crow.child(
                        koto_chip(
                            ("kanji-comp", ci),
                            None,
                            format!("{} ({})", comp.kanji, comp.hiragana),
                            false,
                            theme,
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.state.select_dict_entry(comp_c.clone());
                                this.sync_inputs_from_state(window, cx);
                                cx.notify();
                            },
                        )),
                    );
                }
                kdet = kdet.child(crow);
            }
            kbox = kbox.child(kdet);
        }
        scroll = scroll.child(kbox);
    }

    // Collapsible 10-form Conjugation table
    if !app.state.selected_conjugations.is_empty() {
        let is_open = app.state.show_conjugations;
        let mut conj_box = div().flex().flex_col().gap(px(8.0)).child(
            koto_button(
                "dict-conj-toggle",
                Some(if is_open {
                    icons::CHEVRON_DOWN
                } else {
                    icons::CHEVRON_RIGHT
                }),
                format!(
                    "Bảng chia thể ({} dạng)",
                    app.state.selected_conjugations.len()
                ),
                ButtonVariant::Secondary,
                32.0,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.show_conjugations = !this.state.show_conjugations;
                cx.notify();
            })),
        );
        if is_open {
            let mut tbl = koto_soft_card(theme.surface_var, theme.border)
                .flex()
                .flex_col()
                .gap(px(5.0));
            for (ci, r) in app
                .state
                .selected_conjugations
                .clone()
                .into_iter()
                .enumerate()
            {
                let sp = r.reading.clone();
                tbl = tbl.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .py(px(3.0))
                        .child(
                            div()
                                .w(px(108.0))
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.text_muted)
                                .child(r.form_name),
                        )
                        .child(
                            div()
                                .flex_1()
                                .font_family(FONT_JP_FAMILY)
                                .text_size(px(14.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child(format!("{} ({})", r.japanese, r.romaji)),
                        )
                        .child(
                            koto_button(
                                ("conj-speak", ci),
                                Some(icons::SPEAKER),
                                "",
                                ButtonVariant::Ghost,
                                26.0,
                                theme,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, _| {
                                    this.platform.speak_japanese(&sp, 1.0);
                                },
                            )),
                        ),
                );
            }
            conj_box = conj_box.child(tbl);
        }
        scroll = scroll.child(conj_box);
    }

    // Personal Note Editor (synced via QR LAN Sync)
    scroll = scroll.child(
        koto_soft_card(theme.surface_var, theme.border)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(svg_icon(icons::EDIT, 14.0, theme.primary))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child("Ghi chú cá nhân (tự đồng bộ qua QR)"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(div().flex_1().child(Input::new(&app.user_note_input)))
                    .child(
                        koto_button(
                            "dict-save-note",
                            Some(icons::CHECK),
                            "Lưu",
                            ButtonVariant::Primary,
                            34.0,
                            theme,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            let val = this.user_note_input.read(cx).value().to_string();
                            this.state.save_selected_user_note(val);
                            cx.notify();
                        })),
                    ),
            ),
    );

    koto_card(theme)
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .min_h(px(0.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(scroll)
        .into_any_element()
}
