mod grammar;
mod kana;
mod kanji;
mod reading;
mod vocab;

use crate::app::KotoAppView;
use crate::assets::icons;
use crate::components::koto_chip;
use crate::state::CoursesSubTab;
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Context, ParentElement, StatefulInteractiveElement, Styled, Window, div, px,
};

pub fn render_courses(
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

    let active_tab = app.state.courses_sub_tab;
    let active_lvl = app.state.courses_level_filter;
    let kanji_total: i32 = app.state.level_progress.iter().map(|s| s.kanji_total).sum();
    let mode_row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .child(
            koto_chip(
                "courses-tab-vocab",
                Some(icons::BOOK),
                format!(
                    "Từ vựng ({} bài · {} từ)",
                    app.state.lessons.len(),
                    app.state.stats.total_vocab
                ),
                active_tab == CoursesSubTab::Vocab,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.courses_sub_tab = CoursesSubTab::Vocab;
                cx.notify();
            })),
        )
        .child(
            koto_chip(
                "courses-tab-kanji",
                Some(icons::KANJI),
                if kanji_total > 0 {
                    format!("Kanji N5–N1 ({kanji_total} chữ)")
                } else {
                    "Kanji N5–N1".to_string()
                },
                active_tab == CoursesSubTab::Kanji,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.courses_sub_tab = CoursesSubTab::Kanji;
                this.state.reload_kanji_courses();
                cx.notify();
            })),
        )
        .child(
            koto_chip(
                "courses-tab-grammar",
                Some(icons::LAYERS),
                format!(
                    "Ngữ pháp N5–N1 ({} mẫu)",
                    app.state.core.grammar_count().unwrap_or(0)
                ),
                active_tab == CoursesSubTab::Grammar,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.courses_sub_tab = CoursesSubTab::Grammar;
                this.state.reload_grammar();
                cx.notify();
            })),
        )
        .child(
            koto_chip(
                "courses-tab-reading",
                Some(icons::EDIT),
                format!(
                    "Đọc hiểu (Dokkai · {})",
                    app.state.core.reading_count().unwrap_or(0)
                ),
                active_tab == CoursesSubTab::Reading,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.courses_sub_tab = CoursesSubTab::Reading;
                this.state.reload_reading_list();
                cx.notify();
            })),
        )
        .child(
            koto_chip(
                "courses-tab-kana",
                Some(icons::KANJI),
                "Bảng chữ cái",
                active_tab == CoursesSubTab::Kana,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.courses_sub_tab = CoursesSubTab::Kana;
                cx.notify();
            })),
        );
    root = root.child(mode_row);

    if active_tab == CoursesSubTab::Kana {
        return kana::render_kana_tab(app, root, theme, content_w, cx);
    }

    let mut header = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(8.0));
    let lvl_opts: Vec<(&str, Option<&'static str>)> = if active_tab == CoursesSubTab::Kanji {
        vec![
            ("N5", Some("N5")),
            ("N4", Some("N4")),
            ("N3", Some("N3")),
            ("N2", Some("N2")),
            ("N1", Some("N1")),
        ]
    } else {
        vec![
            ("Tất cả", None),
            ("N5", Some("N5")),
            ("N4", Some("N4")),
            ("N3", Some("N3")),
            ("N2", Some("N2")),
            ("N1", Some("N1")),
        ]
    };
    let effective_lvl = if active_tab == CoursesSubTab::Kanji {
        active_lvl.unwrap_or("N5")
    } else {
        active_lvl.unwrap_or("")
    };
    for (idx, (lbl, lvl)) in lvl_opts.into_iter().enumerate() {
        let selected = if active_tab == CoursesSubTab::Kanji {
            lvl == Some(effective_lvl)
        } else {
            active_lvl == lvl
        };
        header = header.child(
            koto_chip(("course-lvl", idx), None, lbl, selected, theme).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.state.courses_level_filter = lvl;
                    this.state.reload_grammar();
                    this.state.reload_reading_list();
                    this.state.reload_kanji_courses();
                    cx.notify();
                },
            )),
        );
    }
    root = root.child(header);

    match active_tab {
        CoursesSubTab::Kanji => kanji::render_kanji_tab(app, root, theme, content_w, cx),
        CoursesSubTab::Reading => reading::render_reading_tab(app, root, theme, content_w, cx),
        CoursesSubTab::Grammar => grammar::render_grammar_tab(app, root, theme, content_w, cx),
        CoursesSubTab::Vocab => {
            vocab::render_vocab_tab(app, root, theme, content_w, active_lvl, cx)
        }
        CoursesSubTab::Kana => kana::render_kana_tab(app, root, theme, content_w, cx),
    }
}
