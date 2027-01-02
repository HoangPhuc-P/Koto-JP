use crate::app::KotoAppView;
use crate::assets::{FONT_UI_FAMILY, icons};
use crate::components::{
    ButtonVariant, koto_badge, koto_button, koto_card, koto_chip, koto_progress_bar,
    koto_qr_matrix, koto_soft_card,
};
use crate::state::UpdatePhase;
use crate::theme::KotoTheme;
use gpui::{Context, Div, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px};
use gpui_component::input::Input;

pub(super) fn render_backup_card(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> Div {
    let mut backup_card = koto_card(theme)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child("Sao lưu & Khôi phục"),
        )
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.0))
                .text_color(theme.text_muted)
                .child("Lưu tiến độ học tập ra tệp riêng để cất giữ hoặc chuyển sang điện thoại, máy tính khác."),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(8.0))
                .child(
                    koto_button(
                        "stats-qr-sync",
                        Some(icons::QR_CODE),
                        if app.state.lan_sync_session.is_some() {
                            "Tắt mã QR"
                        } else {
                            "Đồng bộ QR với điện thoại"
                        },
                        ButtonVariant::Primary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.state.lan_sync_session.is_some() {
                            this.platform.stop_lan_sync();
                            this.state.lan_sync_session = None;
                            this.state.lan_sync_status.clear();
                        } else {
                            this.state.lan_sync_is_error = false;
                            this.state.lan_sync_status = "Đang khởi tạo máy chủ đồng bộ nội bộ...".into();
                            this.platform.start_lan_sync(this.state.core.clone());
                        }
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "stats-backup-export",
                        Some(icons::DOWNLOAD),
                        "Xuất sao lưu",
                        ButtonVariant::Secondary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.export_backup_via(this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "stats-backup-import",
                        Some(icons::UPLOAD),
                        "Khôi phục tệp",
                        ButtonVariant::Secondary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.import_backup_via(this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "stats-export-anki",
                        Some(icons::DOWNLOAD),
                        "Xuất thẻ sang Anki (.tsv)",
                        ButtonVariant::Secondary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.export_anki_tsv_via(this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "stats-import-anki",
                        Some(icons::UPLOAD),
                        "Nhập thẻ Anki (.tsv)",
                        ButtonVariant::Secondary,
                        36.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.import_anki_tsv_via(this.platform.as_ref());
                        cx.notify();
                    })),
                ),
        )
        .child(
            koto_soft_card(theme.surface_var, theme.border)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("Đồng bộ thư mục Cloud (2 chiều)"),
                )
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(12.0))
                        .text_color(theme.text_muted)
                        .child(if app.state.auto_backup_dir.is_empty() {
                            "Chưa chọn thư mục (OneDrive / Google Drive / iCloud Drive).".to_string()
                        } else {
                            format!("Thư mục: {}", app.state.auto_backup_dir)
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            koto_chip(
                                "stats-cloud-enc-toggle",
                                None,
                                if app.state.cloud_sync_encrypt {
                                    "Mã hóa .kotojp.enc: Bật"
                                } else {
                                    "Mã hóa .kotojp.enc: Tắt"
                                },
                                app.state.cloud_sync_encrypt,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                let next = !this.state.cloud_sync_encrypt;
                                this.state.cloud_sync_encrypt = next;
                                let _ = this.state.core.set_setting(
                                    "cloud_sync_encrypted".into(),
                                    if next { "1" } else { "0" }.into(),
                                );
                                cx.notify();
                            })),
                        ),
                )
                .child(if app.state.cloud_sync_encrypt {
                    div()
                        .w_full()
                        .child(Input::new(&app.cloud_passphrase_input).cleanable(true))
                        .into_any_element()
                } else {
                    div().into_any_element()
                })
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(
                            koto_button(
                                "stats-autobackup-pick",
                                Some(icons::BOOK),
                                if app.state.auto_backup_dir.is_empty() {
                                    "Chọn thư mục Cloud"
                                } else {
                                    "Đổi thư mục"
                                },
                                ButtonVariant::Secondary,
                                32.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.pick_auto_backup_dir_via(this.platform.as_ref());
                                cx.notify();
                            })),
                        )
                        .child(if !app.state.auto_backup_dir.is_empty() {
                            koto_button(
                                "stats-cloud-sync-now",
                                Some(icons::SYNC),
                                "Đồng bộ ngay",
                                ButtonVariant::Primary,
                                32.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.sync_cloud_dir_via(this.platform.as_ref());
                                cx.notify();
                            }))
                            .into_any_element()
                        } else {
                            div().into_any_element()
                        })
                        .child(if !app.state.auto_backup_dir.is_empty() {
                            koto_button(
                                "stats-autobackup-clear",
                                Some(icons::CLOSE),
                                "Tắt",
                                ButtonVariant::Ghost,
                                32.0,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.clear_auto_backup_dir();
                                cx.notify();
                            }))
                            .into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                )
                .child(if !app.state.cloud_sync_summary.is_empty() {
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(11.5))
                        .text_color(theme.good)
                        .child(app.state.cloud_sync_summary.clone())
                        .into_any_element()
                } else {
                    div().into_any_element()
                }),
        );
    if let Some(sess) = app.state.lan_sync_session.clone() {
        let cell_px = if sess.qr_size > 40 { 3.5 } else { 4.5 };
        backup_card = backup_card.child(
            koto_soft_card(theme.surface_var, theme.primary)
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(14.0))
                .child(koto_qr_matrix(&sess.qr_modules, sess.qr_size, cell_px))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(180.0))
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child("Quét bằng KotoJP trên điện thoại"),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.5))
                                .text_color(theme.text_secondary)
                                .child(format!(
                                    "Địa chỉ LAN: {}:{}",
                                    sess.ips.first().map(|s| s.as_str()).unwrap_or("—"),
                                    sess.port
                                )),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(12.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme.primary)
                                .child(format!("Mã PIN: {}", sess.pin)),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(10.5))
                                .text_color(theme.text_muted)
                                .child(format!(
                                    "Mã xác thực: {}…",
                                    sess.cert_fp.chars().take(12).collect::<String>()
                                )),
                        )
                        .child(
                            div()
                                .font_family(FONT_UI_FAMILY)
                                .text_size(px(11.0))
                                .text_color(theme.text_muted)
                                .child("Kết nối mã hóa nội bộ · Tự đóng sau 3 phút"),
                        )
                        .child({
                            let pairing_uri = format!(
                                "kotojp://sync?v=2&ips={}&port={}&key={}&pin={}&fp={}",
                                sess.ips.join(","),
                                sess.port,
                                sess.key_b64,
                                sess.pin,
                                sess.cert_fp,
                            );
                            div().flex().flex_row().pt(px(2.0)).child(
                                koto_button(
                                    "stats-qr-copy-uri",
                                    Some(icons::SYNC),
                                    "Sao chép mã ghép nối",
                                    ButtonVariant::Secondary,
                                    30.0,
                                    theme,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                            pairing_uri.clone(),
                                        ));
                                        this.state.lan_sync_is_error = false;
                                        this.state.lan_sync_status =
                                            "Đã sao chép mã ghép nối vào bộ nhớ tạm.".into();
                                        cx.notify();
                                    },
                                )),
                            )
                        }),
                ),
        );
    }
    if !app.state.lan_sync_status.is_empty() {
        backup_card = backup_card.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(12.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(if app.state.lan_sync_is_error {
                    theme.again
                } else {
                    theme.good
                })
                .child(app.state.lan_sync_status.clone()),
        );
    }
    if !app.state.backup_status.is_empty() {
        backup_card = backup_card.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(12.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(if app.state.backup_is_error {
                    theme.again
                } else {
                    theme.good
                })
                .child(app.state.backup_status.clone()),
        );
    }

    backup_card
}

pub(super) fn render_update_card(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> Div {
    let mut update_card = koto_card(theme).flex().flex_col().gap(px(10.0)).child(
        div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(16.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child("Cập nhật ứng dụng"),
            )
            .child(koto_badge(
                None,
                format!("v{}", app.state.update.current_version),
                theme.primary_soft,
                theme.on_primary_soft,
                None,
            )),
    );

    update_card = match app.state.update.phase {
        UpdatePhase::Idle => update_card.child(
            div().flex().flex_row().child(
                koto_button(
                    "upd-check",
                    Some(icons::SYNC),
                    "Kiểm tra cập nhật",
                    ButtonVariant::Primary,
                    36.0,
                    theme,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.update.phase = UpdatePhase::Checking;
                    this.state.update.message = "Đang kiểm tra phiên bản mới...".into();
                    this.platform.trigger_check_update();
                    cx.notify();
                })),
            ),
        ),
        UpdatePhase::Checking => update_card.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(13.5))
                .text_color(theme.text_secondary)
                .child(app.state.update.message.clone()),
        ),
        UpdatePhase::UpToDate => update_card.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(koto_badge(
                    Some(icons::CHECK),
                    format!(
                        "Bạn đang dùng bản mới nhất (v{})",
                        app.state.update.current_version
                    ),
                    theme.good_bg,
                    theme.good_fg,
                    None,
                ))
                .child(
                    koto_button(
                        "upd-recheck",
                        Some(icons::SYNC),
                        "Kiểm tra lại",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.update.phase = UpdatePhase::Checking;
                        this.state.update.message = "Đang kiểm tra...".into();
                        this.platform.trigger_check_update();
                        cx.notify();
                    })),
                ),
        ),
        UpdatePhase::Available => {
            let mb = (app.state.update.size_bytes as f64) / (1024.0 * 1024.0);
            let ver = app.state.update.latest_version.clone();
            let mut blk = update_card.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(14.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.primary)
                            .child(format!("Có bản mới v{} · {:.1} MB", ver, mb)),
                    ),
            );
            if !app.state.update.release_notes.is_empty() {
                blk = blk.child(
                    koto_soft_card(theme.surface_var, theme.border).child(
                        div()
                            .font_family(FONT_UI_FAMILY)
                            .text_size(px(12.5))
                            .text_color(theme.text_secondary)
                            .child(app.state.update.release_notes.clone()),
                    ),
                );
            }
            blk.child(
                div().flex().flex_row().child(
                    koto_button(
                        "upd-install",
                        Some(icons::DOWNLOAD),
                        "Cập nhật ngay",
                        ButtonVariant::Primary,
                        38.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.update.phase = UpdatePhase::Downloading;
                        this.state.update.percent = 0;
                        this.state.update.message = format!(
                            "Đang tải phiên bản v{}...",
                            this.state.update.latest_version
                        );
                        this.platform
                            .trigger_install_update(this.state.core.clone());
                        cx.notify();
                    })),
                ),
            )
        }
        UpdatePhase::Downloading
        | UpdatePhase::Verifying
        | UpdatePhase::Testing
        | UpdatePhase::Installing => {
            let frac = (app.state.update.percent as f32) / 100.0_f32;
            update_card
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_secondary)
                        .child(app.state.update.message.clone()),
                )
                .child(koto_progress_bar(
                    frac,
                    8.0,
                    theme.surface_var,
                    theme.primary_button,
                ))
        }
        UpdatePhase::Error => update_card
            .child(
                div()
                    .font_family(FONT_UI_FAMILY)
                    .text_size(px(13.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.again)
                    .child(app.state.update.message.clone()),
            )
            .child(
                div().flex().flex_row().child(
                    koto_button(
                        "upd-retry",
                        Some(icons::SYNC),
                        "Thử lại",
                        ButtonVariant::Primary,
                        34.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.update.phase = UpdatePhase::Checking;
                        this.state.update.message = "Đang kiểm tra lại...".into();
                        this.platform.trigger_check_update();
                        cx.notify();
                    })),
                ),
            ),
    };

    update_card
}

pub(super) fn render_audio_pack_card(
    app: &mut KotoAppView,
    theme: &KotoTheme,
    cx: &mut Context<KotoAppView>,
) -> Div {
    let cache_bytes = app.state.audio_cache_bytes;
    let cache_files = app.state.audio_cache_files;
    let cache_mb = cache_bytes as f64 / (1024.0 * 1024.0);
    let mut audio_pack_card = koto_card(theme)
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
                .gap(px(8.0))
                .child(
                    div()
                        .font_family(FONT_UI_FAMILY)
                        .text_size(px(16.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("Bộ đệm giọng VOICEVOX nội bộ"),
                )
                .child(koto_badge(
                    Some(icons::SPEAKER),
                    format!("{cache_files} tệp · {cache_mb:.1} MB"),
                    theme.primary_soft,
                    theme.on_primary_soft,
                    None,
                )),
        )
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(12.5))
                .text_color(theme.text_muted)
                .child("Tạo trước tệp âm thanh từ VOICEVOX cục bộ (N5–N1) để nghe nhanh ngay cả khi tắt VOICEVOX."),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(8.0))
                .child(
                    koto_button(
                        "audio-prefetch-n5",
                        Some(icons::DOWNLOAD),
                        "Đệm N5",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state
                            .prefetch_audio_level_via("N5", this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "audio-prefetch-n4",
                        Some(icons::DOWNLOAD),
                        "Đệm N4",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state
                            .prefetch_audio_level_via("N4", this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "audio-prefetch-n3",
                        Some(icons::DOWNLOAD),
                        "Đệm N3",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state
                            .prefetch_audio_level_via("N3", this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "audio-prefetch-n2",
                        Some(icons::DOWNLOAD),
                        "Đệm N2",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state
                            .prefetch_audio_level_via("N2", this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "audio-prefetch-n1",
                        Some(icons::DOWNLOAD),
                        "Đệm N1",
                        ButtonVariant::Secondary,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state
                            .prefetch_audio_level_via("N1", this.platform.as_ref());
                        cx.notify();
                    })),
                )
                .child(
                    koto_button(
                        "audio-cache-clear",
                        Some(icons::CLOSE),
                        "Xóa bộ đệm",
                        ButtonVariant::Ghost,
                        32.0,
                        theme,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.clear_audio_cache_via(this.platform.as_ref());
                        cx.notify();
                    })),
                ),
        );
    if app.state.audio_prefetch_total > 0 {
        let pfrac = (app.state.audio_prefetch_done as f32 / app.state.audio_prefetch_total as f32)
            .clamp(0.0, 1.0);
        audio_pack_card = audio_pack_card.child(koto_progress_bar(
            pfrac,
            6.0,
            theme.surface_var,
            theme.primary_button,
        ));
    }
    if !app.state.audio_prefetch_message.is_empty() {
        audio_pack_card = audio_pack_card.child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(12.0))
                .text_color(theme.text_secondary)
                .child(app.state.audio_prefetch_message.clone()),
        );
    }

    audio_pack_card
}

pub(super) fn render_about_card(theme: &KotoTheme, cx: &mut Context<KotoAppView>) -> Div {
    koto_card(theme)
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .child(
            div()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(14.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child("Giới thiệu, Giấy phép & Quyền riêng tư"),
        )
        .child(
            koto_button(
                "stats-open-legal",
                Some(icons::BOOK),
                "Xem chi tiết",
                ButtonVariant::Secondary,
                34.0,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.legal_modal_open = true;
                cx.notify();
            })),
        )
}
