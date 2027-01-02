mod mastery_map;
mod overview;
mod settings;
mod sync_backup;

use crate::app::KotoAppView;
use crate::theme::KotoTheme;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};

pub fn render_stats(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let content_w = (f32::from(window.viewport_size().width) - 268.0).max(320.0);

    let mastery_map_card = mastery_map::render_mastery_map_card(app, theme, cx);
    let exam_hist_card = mastery_map::render_exam_history_card(app, theme);
    let (heatmap_card, forecast_card, maturity_card) = overview::render_overview_cards(app, theme);
    let leech_card = overview::render_leech_card(app, theme, cx);

    let left_col = div()
        .min_w(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(mastery_map_card)
        .child(exam_hist_card);

    let right_col = div()
        .min_w(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(heatmap_card)
        .child(forecast_card)
        .child(maturity_card)
        .child(leech_card);

    if content_w >= 840.0 {
        div()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(16.0))
            .w_full()
            .min_w(px(0.0))
            .child(left_col.flex_1())
            .child(right_col.flex_1())
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .min_w(px(0.0))
            .child(left_col)
            .child(right_col)
            .into_any_element()
    }
}

pub fn render_settings_page(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    window: &mut Window,
    cx: &mut Context<KotoAppView>,
) -> AnyElement {
    let content_w = (f32::from(window.viewport_size().width) - 268.0).max(320.0);

    let settings_card = settings::render_settings_card(app, theme, cx);
    let backup_card = sync_backup::render_backup_card(app, theme, cx);
    let audio_pack_card = sync_backup::render_audio_pack_card(app, theme, cx);
    let update_card = sync_backup::render_update_card(app, theme, cx);
    let about_card = sync_backup::render_about_card(theme, cx);

    let left_col = div()
        .min_w(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(settings_card)
        .child(audio_pack_card);

    let right_col = div()
        .min_w(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(backup_card)
        .child(update_card)
        .child(about_card);

    if content_w >= 840.0 {
        div()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(16.0))
            .w_full()
            .min_w(px(0.0))
            .child(left_col.flex_1())
            .child(right_col.flex_1())
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .min_w(px(0.0))
            .child(left_col)
            .child(right_col)
            .into_any_element()
    }
}
