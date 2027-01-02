use super::{ACTION_CONTEXT, CloseOverlay, KotoAppView, ToggleSpotlight};
use crate::assets::{FONT_UI_FAMILY, icons};
use crate::components::{ButtonVariant, koto_badge, koto_button, svg_icon};
use crate::overlays::render_overlays;
use crate::screens;
use crate::state::{AppTab, PracticeSubMode};
use crate::theme::{KotoTheme, ThemeMode};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::TitleBar;
use gpui_component::scroll::ScrollableElement;
use kotojp_core::models::ReviewRating;

fn tab_icon(tab: AppTab) -> &'static str {
    match tab {
        AppTab::Home => icons::HOME,
        AppTab::Dictionary => icons::SEARCH,
        AppTab::Practice => icons::LAYERS,
        AppTab::Courses => icons::BOOK,
        AppTab::Stats => icons::BAR_CHART,
    }
}

impl Render for KotoAppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = KotoTheme::from_mode(self.state.theme_mode);

        // 1. Clean Integrated Titlebar
        let title_bar = TitleBar::new().child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .pl(px(6.0))
                .child(
                    gpui::img(icons::APP_ICON_PNG)
                        .size(px(20.0))
                        .rounded(px(5.0))
                        .flex_shrink_0(),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("KotoJP"),
                ),
        );

        // 2. Left Sidebar (220px) — 5 clean navigation tabs + Settings gear in footer
        let mut nav_list = div().flex().flex_col().gap(px(6.0)).w_full();
        for tab in AppTab::ALL {
            let active = !self.state.show_settings_view && self.state.active_tab == tab;
            let badge = if tab == AppTab::Home {
                self.state.stats.due_count
            } else {
                0
            };
            let bg = if active {
                theme.primary_button
            } else {
                theme.surface
            };
            let fg = if active {
                theme.on_primary
            } else {
                theme.text_primary
            };
            let border = if active {
                theme.primary_button
            } else {
                theme.border
            };

            let mut item = div()
                .id(("nav-tab", tab as usize))
                .w_full()
                .h(px(42.0))
                .px(px(12.0))
                .rounded(px(12.0))
                .bg(bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| {
                    if active {
                        s.bg(theme.primary_hover)
                    } else {
                        s.bg(theme.surface_var).border_color(theme.border_strong)
                    }
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.show_settings_view = false;
                    this.state.active_tab = tab;
                    if tab == AppTab::Stats {
                        this.refresh_audio_cache_stats_async(cx);
                    }
                    this.sync_quiz_audio_loop(cx);
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(svg_icon(tab_icon(tab), 17.0, fg))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(14.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(fg)
                                .child(tab.label()),
                        ),
                );

            if badge > 0 {
                item = item.child(koto_badge(
                    None,
                    format!("{}", badge),
                    if active {
                        theme.surface
                    } else {
                        theme.accent_soft
                    },
                    if active {
                        theme.primary_button
                    } else {
                        theme.on_accent_soft
                    },
                    None,
                ));
            }
            nav_list = nav_list.child(item);
        }

        let (theme_ico, theme_lbl) = if self.state.theme_mode == ThemeMode::Light {
            (icons::MOON, "Chế độ tối")
        } else {
            (icons::SUN, "Chế độ sáng")
        };

        let spotlight_tip = if self.platform.is_macos() {
            "Phím tắt: Cmd + K"
        } else {
            "Phím tắt: Ctrl + K"
        };

        let sidebar = div()
            .w(px(220.0))
            .h_full()
            .min_h(px(0.0))
            .overflow_hidden()
            .flex_shrink_0()
            .bg(theme.surface)
            .border_r_1()
            .border_color(theme.border)
            .px(px(14.0))
            .py(px(14.0))
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(10.0))
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .overflow_y_scrollbar()
                    .id("sidebar-nav-scroll")
                    .child(nav_list),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(div().h(px(1.0)).w_full().bg(theme.border))
                    .child(
                        koto_button(
                            "sidebar-spotlight",
                            Some(icons::SEARCH),
                            "Tra cứu nhanh",
                            ButtonVariant::Secondary,
                            36.0,
                            &theme,
                        )
                        .w_full()
                        .tooltip(move |window, cx| {
                            gpui_component::tooltip::Tooltip::new(spotlight_tip).build(window, cx)
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_spotlight_ui(None, window, cx);
                            cx.notify();
                        })),
                    )
                    .child(
                        koto_button(
                            "sidebar-settings",
                            Some(icons::SETTINGS),
                            "Cài đặt & Đồng bộ",
                            if self.state.show_settings_view {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            },
                            36.0,
                            &theme,
                        )
                        .w_full()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.show_settings_view = !this.state.show_settings_view;
                            if this.state.show_settings_view {
                                this.refresh_audio_cache_stats_async(cx);
                            }
                            cx.notify();
                        })),
                    )
                    .child(
                        koto_button(
                            "sidebar-theme-toggle",
                            Some(theme_ico),
                            theme_lbl,
                            ButtonVariant::Secondary,
                            36.0,
                            &theme,
                        )
                        .w_full()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_theme(window, cx);
                        })),
                    ),
            );

        // 3. Zen-Clean Top Header Bar (active tab title ONLY — zero duplicated badges!)
        let header = div()
            .w_full()
            .h(px(54.0))
            .flex_shrink_0()
            .bg(theme.surface)
            .border_b_1()
            .border_color(theme.border)
            .px(px(22.0))
            .flex()
            .flex_row()
            .items_center()
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(19.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(if self.state.show_settings_view {
                        "Cài đặt & Đồng bộ"
                    } else {
                        self.state.active_tab.label()
                    }),
            );

        // Optional dismissible notice banner when Japanese voice pack is missing
        let tts_banner = self.state.tts_notice.clone().map(|msg| {
            div()
                .w_full()
                .flex_shrink_0()
                .bg(theme.accent_soft)
                .border_b_1()
                .border_color(theme.accent)
                .px(px(22.0))
                .py(px(8.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.5))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme.on_accent_soft)
                        .child(msg),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            koto_button(
                                "tts-notice-settings",
                                Some(icons::SPEAKER),
                                "Mở cài đặt giọng đọc",
                                ButtonVariant::Secondary,
                                28.0,
                                &theme,
                            )
                            .on_click(cx.listener(|this, _, _, _| {
                                this.platform.open_tts_settings();
                            })),
                        )
                        .child(
                            koto_button(
                                "tts-notice-close",
                                Some(icons::CLOSE),
                                "",
                                ButtonVariant::Ghost,
                                26.0,
                                &theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.tts_notice = None;
                                cx.notify();
                            })),
                        ),
                )
        });

        // 4. Main Active Content Area
        let active_content: AnyElement = if self.state.show_settings_view {
            div()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex_1()
                        .min_h(px(0.0))
                        .w_full()
                        .overflow_y_scrollbar()
                        .id("settings-view-scroll")
                        .pl(px(22.0))
                        .pr(px(24.0))
                        .py(px(18.0))
                        .child(screens::stats::render_settings_page(
                            self, &theme, window, cx,
                        )),
                )
                .into_any_element()
        } else {
            match self.state.active_tab {
                AppTab::Dictionary => div()
                    .flex_1()
                    .min_h(px(0.0))
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .p(px(18.0))
                    .child(screens::dictionary::render_dictionary(
                        self, &theme, window, cx,
                    ))
                    .into_any_element(),
                tab => {
                    let inner = match tab {
                        AppTab::Home => screens::home::render_home(self, &theme, window, cx),
                        AppTab::Practice => {
                            screens::practice::render_practice(self, &theme, window, cx)
                        }
                        AppTab::Courses => {
                            screens::courses::render_courses(self, &theme, window, cx)
                        }
                        AppTab::Stats => screens::stats::render_stats(self, &theme, window, cx),
                        AppTab::Dictionary => unreachable!(),
                    };
                    div()
                        .flex_1()
                        .min_h(px(0.0))
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex_1()
                                .min_h(px(0.0))
                                .w_full()
                                .overflow_y_scrollbar()
                                .id(("main-tab-scroll", tab as usize))
                                .pl(px(22.0))
                                .pr(px(24.0))
                                .py(px(18.0))
                                .child(inner),
                        )
                        .into_any_element()
                }
            }
        };

        let overlays = render_overlays(self, &theme, window, cx);

        // 5. Root Shell with keyboard shortcuts
        let mut main_col = div()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(header);
        if let Some(banner) = tts_banner {
            main_col = main_col.child(banner);
        }
        main_col = main_col.child(active_content);

        let mut shell = div()
            .key_context(ACTION_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &ToggleSpotlight, window, cx| {
                if this.state.spotlight_open {
                    this.state.spotlight_open = false;
                    window.focus(&this.focus_handle, cx);
                } else {
                    this.open_spotlight_ui(None, window, cx);
                }
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CloseOverlay, window, cx| {
                if this.state.spotlight_open
                    || this.state.placement_open
                    || this.state.legal_modal_open
                    || this.state.lesson_picker_open
                    || this.state.fc_lesson_picker_open
                    || this.state.quiz_lesson_picker_open
                {
                    let was_spotlight = this.state.spotlight_open;
                    this.state.spotlight_open = false;
                    this.state.placement_open = false;
                    this.state.legal_modal_open = false;
                    this.state.lesson_picker_open = false;
                    this.state.fc_lesson_picker_open = false;
                    this.state.quiz_lesson_picker_open = false;
                    if was_spotlight {
                        window.focus(&this.focus_handle, cx);
                    }
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, window, cx| {
                let key = ev.keystroke.key.as_str();

                // Spotlight arrow navigation (works even while Spotlight input is focused)
                if this.state.spotlight_open {
                    match key {
                        "up" => {
                            this.state.move_spotlight_selection(-1);
                            cx.notify();
                        }
                        "down" => {
                            this.state.move_spotlight_selection(1);
                            cx.notify();
                        }
                        _ => {}
                    }
                    return;
                }

                if ev.keystroke.modifiers.control
                    || ev.keystroke.modifiers.alt
                    || ev.keystroke.modifiers.platform
                    || this.any_input_focused(window, cx)
                    || this.state.active_tab != AppTab::Practice
                {
                    return;
                }

                match this.state.practice_mode {
                    PracticeSubMode::Flashcard => match key {
                        "space" => {
                            this.state.flip_flashcard(this.platform.as_ref());
                            cx.notify();
                        }
                        "r" => {
                            this.state.shuffle_flashcards();
                            this.clear_typing_input(window, cx);
                            cx.notify();
                        }
                        "a" => {
                            if let Some(c) = this.state.fc_queue.get(this.state.fc_index) {
                                let s = if c.hiragana.is_empty() {
                                    &c.kanji
                                } else {
                                    &c.hiragana
                                };
                                this.platform.speak_japanese(s, 1.0);
                            }
                        }
                        "s" => {
                            this.state.toggle_current_fc_favorite();
                            cx.notify();
                        }
                        "z" | "backspace" if this.state.can_undo_fc => {
                            this.state.undo_flashcard();
                            this.clear_typing_input(window, cx);
                            cx.notify();
                        }
                        // Lock rating keys 1-4 until the card is flipped!
                        "1" if this.state.fc_flipped => {
                            this.state.submit_flashcard_rating(ReviewRating::Again);
                            this.schedule_auto_backup(cx);
                            cx.notify();
                        }
                        "2" if this.state.fc_flipped => {
                            this.state.submit_flashcard_rating(ReviewRating::Hard);
                            this.schedule_auto_backup(cx);
                            cx.notify();
                        }
                        "3" if this.state.fc_flipped => {
                            this.state.submit_flashcard_rating(ReviewRating::Good);
                            this.schedule_auto_backup(cx);
                            cx.notify();
                        }
                        "4" if this.state.fc_flipped => {
                            this.state.submit_flashcard_rating(ReviewRating::Easy);
                            this.schedule_auto_backup(cx);
                            cx.notify();
                        }
                        _ => {}
                    },
                    PracticeSubMode::Quiz => {
                        if this.state.quiz_chosen_idx.is_none() {
                            let chosen = match key {
                                "1" => Some(0),
                                "2" => Some(1),
                                "3" => Some(2),
                                "4" => Some(3),
                                _ => None,
                            };
                            if let Some(idx) = chosen {
                                this.state.answer_quiz(idx);
                                this.sync_quiz_audio_loop(cx);
                                this.schedule_auto_backup(cx);
                                cx.notify();
                            }
                        } else if matches!(key, "enter" | "space") {
                            this.state.next_quiz_question(Some(this.platform.as_ref()));
                            this.sync_quiz_audio_loop(cx);
                            cx.notify();
                        }
                    }
                    PracticeSubMode::Typing | PracticeSubMode::MockExam => {}
                }
            }))
            .relative()
            .size_full()
            .bg(theme.background)
            .flex()
            .flex_col()
            .child(title_bar)
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_hidden()
                    .flex()
                    .flex_row()
                    .child(sidebar)
                    .child(main_col),
            );

        for ov in overlays {
            shell = shell.child(ov);
        }

        shell
    }
}
