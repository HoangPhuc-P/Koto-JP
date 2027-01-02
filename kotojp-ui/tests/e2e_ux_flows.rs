use gpui::{AppContext, AssetSource, Entity, TestAppContext, VisualTestContext};
use gpui_component::Root;
use kotojp_core::KotoJpCore;
use kotojp_core::models::ReviewRating;
use kotojp_ui::platform::{UpdateAvailableInfo, UpdateProgressInfo};
use kotojp_ui::theme::{KotoTheme, dark_hex, light_hex};
use kotojp_ui::{
    AppTab, KotoAppView, KotoAssets, MockPlatformBridge, MockPlatformState, PlatformEvent,
    PracticeSubMode, ThemeMode, UpdatePhase, contrast_ratio, register_fonts,
};
use std::sync::Arc;

const VOCAB_GZ: &[u8] = include_bytes!("../../data/vocab_data.json.gz");
const DICT_GZ: &[u8] = include_bytes!("../../data/dict_core.json.gz");
const KANJI_GZ: &[u8] = include_bytes!("../../data/kanji_joyo.json.gz");
const GRAMMAR_GZ: &[u8] = include_bytes!("../../data/grammar_n5_n1.json.gz");
const READING_GZ: &[u8] = include_bytes!("../../data/reading_n5_n1.json.gz");

fn setup_core() -> Arc<KotoJpCore> {
    let core = Arc::new(KotoJpCore::open(":memory:".into()).expect("open in-memory core"));
    let count = core
        .import_vocab_json_gzip(VOCAB_GZ.to_vec())
        .expect("import vocab");
    assert_eq!(count, 7115);
    let dc = core
        .import_dictionary_pack_gzip(DICT_GZ.to_vec())
        .expect("import dict");
    assert!(dc >= 10_000);
    let kc = core
        .import_kanji_pack_gzip(KANJI_GZ.to_vec())
        .expect("import kanji");
    assert_eq!(kc, 2136);
    let gc = core
        .import_grammar_pack_gzip(GRAMMAR_GZ.to_vec())
        .expect("import grammar");
    assert!(gc >= 450, "expected >=450 grammar patterns, got {gc}");
    let rc = core
        .import_reading_pack_gzip(READING_GZ.to_vec())
        .expect("import reading");
    assert!(rc >= 50, "expected >=50 reading passages, got {rc}");
    core
}

fn mount_app(
    cx: &mut TestAppContext,
    core: Arc<KotoJpCore>,
) -> (
    Entity<KotoAppView>,
    &mut VisualTestContext,
    MockPlatformState,
) {
    let mock_state = MockPlatformState::new();
    let bridge = MockPlatformBridge::new(mock_state.clone());

    cx.update(|cx| {
        gpui_component::init(cx);
        register_fonts(cx);
    });

    let mut view_handle: Option<Entity<KotoAppView>> = None;
    let (_root, vcx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| KotoAppView::new(core.clone(), Box::new(bridge), false, window, cx));
        view_handle = Some(view.clone());
        Root::new(view, window, cx)
    });
    let view = view_handle.expect("KotoAppView handle");
    vcx.run_until_parked();
    (view, vcx, mock_state)
}

#[gpui::test]
fn flow_01_onboarding_and_stats_daily_goal(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.read_with(vcx, |v, _| {
        assert!(!v.state.onboarding_done);
        assert_eq!(v.state.daily_goal, 20);
        assert_eq!(v.state.stats.total_vocab, 7115);
        assert_eq!(v.state.stats.total_lessons, 238);
        assert_eq!(v.state.stats.retention_rate, 0.0);
    });

    view.update(vcx, |v, cx| {
        v.state.set_daily_goal(10);
        assert!(v.state.onboarding_done);
        assert_eq!(v.state.daily_goal, 10);
        assert_eq!(
            v.state
                .core
                .get_setting("daily_goal".into())
                .unwrap()
                .as_deref(),
            Some("10")
        );
        v.state.active_tab = AppTab::Stats;
        v.state.set_daily_goal(30);
        assert_eq!(v.state.daily_goal, 30);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_02_dictionary_courses_lesson_filter_and_reset(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Courses;
        v.state.courses_level_filter = Some("N5");
        let n5_lessons: Vec<_> = v.state.lessons.iter().filter(|l| l.level == "N5").collect();
        assert_eq!(n5_lessons.len(), 27);

        v.state.open_lesson_in_dictionary(1);
        assert_eq!(v.state.active_tab, AppTab::Dictionary);
        assert_eq!(v.state.lesson_filter, 1);
        assert!(!v.state.dict_entries.is_empty());

        v.state.search_query = "センキョ".into();
        v.state.lesson_filter = -1;
        v.state.dict_source_filter = 0;
        v.state.reload_dict_lookup();
        assert!(!v.state.dict_entries.is_empty());
        assert_eq!(v.state.dict_entries[0].kanji, "選挙");

        v.state.toggle_selected_favorite();
        v.state.toggle_selected_mastered();
        assert!(v.state.selected_vocab.as_ref().unwrap().is_favorite);
        assert!(v.state.selected_vocab.as_ref().unwrap().is_mastered);

        v.state.reset_dict_filters();
        assert_eq!(v.state.status_filter, 0);
        assert_eq!(v.state.lesson_filter, -1);

        let before = v.state.show_romaji;
        v.state.toggle_show_romaji();
        assert_ne!(v.state.show_romaji, before);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_03_spotlight_navigation_and_select(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.open_spotlight();
        assert!(v.state.spotlight_open);
        assert!(!v.state.spotlight_results.is_empty());
        assert_eq!(v.state.spotlight_selected_idx, 0);

        v.state.move_spotlight_selection(1);
        assert_eq!(v.state.spotlight_selected_idx, 1);
        v.state.move_spotlight_selection(-1);
        assert_eq!(v.state.spotlight_selected_idx, 0);
        v.state.move_spotlight_selection(-1);
        assert_eq!(
            v.state.spotlight_selected_idx,
            v.state.spotlight_results.len() - 1
        );

        let chosen = v.state.spotlight_results[0].clone();
        v.state.select_spotlight_entry(chosen.clone());
        assert!(!v.state.spotlight_open);
        assert_eq!(v.state.active_tab, AppTab::Dictionary);
        assert_eq!(v.state.selected_dict_entry.as_ref().unwrap().id, chosen.id);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_04_flashcard_flip_tts_rating_and_lesson_fallback(cx: &mut TestAppContext) {
    let (view, vcx, mock) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Practice;
        v.state.practice_mode = PracticeSubMode::Flashcard;
        assert!(!v.state.fc_flipped);

        v.state.flip_flashcard(v.platform.as_ref());
        assert!(v.state.fc_flipped);
        assert!(!mock.spoken_calls().is_empty());

        v.state.toggle_current_fc_favorite();
        assert!(v.state.fc_queue[v.state.fc_index].is_favorite);
        v.state.shuffle_flashcards();
        assert!(!v.state.fc_flipped);

        v.state.submit_flashcard_rating(ReviewRating::Good);
        assert_eq!(v.state.fc_index, 1);
        assert_eq!(v.state.fc_session_total, 1);
        assert_eq!(v.state.stats.reviewed_today, 1);
        assert!(v.state.can_undo_fc);

        // Undo reverts rating, index, session accuracy, and daily stats
        v.state.undo_flashcard();
        assert_eq!(v.state.fc_index, 0);
        assert_eq!(v.state.fc_session_total, 0);
        assert_eq!(v.state.fc_session_correct, 0);
        assert_eq!(v.state.stats.reviewed_today, 0);
        assert!(v.state.fc_flipped);
        assert!(!v.state.can_undo_fc);

        // Re-rate and continue
        v.state.submit_flashcard_rating(ReviewRating::Good);
        assert_eq!(v.state.stats.reviewed_today, 1);

        let l1 = v.state.core.search_vocab(String::new(), 1, 0, 200).unwrap();
        for w in l1 {
            let _ = v.state.core.toggle_mastered(w.id);
        }
        v.state.start_lesson_practice_session(1);
        assert!(!v.state.fc_queue.is_empty());
        assert_eq!(v.state.active_tab, AppTab::Practice);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_05_quiz_all_four_modes_and_listening_autoplay(cx: &mut TestAppContext) {
    let (view, vcx, mock) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Practice;
        v.state.practice_mode = PracticeSubMode::Quiz;
        let mut expected_reviewed = 0;
        for mode in ["meaning", "reading", "listening", "fill_blank"] {
            v.state.start_quiz_session(mode, Some(v.platform.as_ref()));
            assert!(!v.state.quiz_questions.is_empty(), "empty quiz for {mode}");
            if mode == "listening" {
                assert!(!mock.spoken_calls().is_empty(), "listening must auto-speak");
            }
            let correct_idx = v.state.quiz_questions[0].correct_index as usize;
            v.state.answer_quiz(correct_idx);
            expected_reviewed += 1;
            assert_eq!(v.state.quiz_score, 1);
            assert_eq!(v.state.stats.reviewed_today, expected_reviewed);
            v.state.next_quiz_question(Some(v.platform.as_ref()));
            assert_eq!(v.state.quiz_index, 1);
        }
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_06_backup_export_import_and_updater_events(cx: &mut TestAppContext) {
    let (view, vcx, mock) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Stats;
        v.state.show_settings_view = true;
        v.state.export_backup_via(v.platform.as_ref());
        assert!(!v.state.backup_is_error);
        assert!(
            !v.state.backup_status.contains("mock_backup"),
            "backup status must not expose raw file paths"
        );
        let exported = mock.exported_payloads.lock().unwrap()[0].1.clone();
        assert!(exported.contains("\"cards\""));

        *mock.next_import_result.lock().unwrap() = Ok(Some(("test.kotojp".into(), exported)));
        v.state.import_backup_via(v.platform.as_ref());
        assert!(!v.state.backup_is_error);
        assert!(v.state.backup_status.contains("Đã khôi phục"));

        mock.push_event(PlatformEvent::UpdateCheckDone(Ok(UpdateAvailableInfo {
            current_version: "2.8.0".into(),
            latest_version: "3.0.0".into(),
            size_bytes: 12_000_000,
            release_notes: "Zen-Clean Final".into(),
            verified: true,
            up_to_date: false,
        })));
        mock.push_event(PlatformEvent::UpdateProgress(UpdateProgressInfo {
            stage: "verifying".into(),
            downloaded: 12_000_000,
            total: 12_000_000,
            percent: 100,
            message: "Đang kiểm tra chữ ký...".into(),
        }));
        for ev in v.platform.poll_events() {
            v.state.apply_platform_event(ev);
        }
        assert_eq!(v.state.update.phase, UpdatePhase::Verifying);
        assert_eq!(v.state.update.latest_version, "3.0.0");
        assert!(v.state.update.verified);
        assert!(v.state.show_settings_view);
        v.state.show_settings_view = false;
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_07_all_tabs_theme_toggle_wcag_and_assets(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    let assets = KotoAssets;
    for path in assets.list("").unwrap() {
        assert!(
            assets.load(&path).unwrap().is_some(),
            "missing embedded asset: {path}"
        );
    }
    assert!(assets.load("icons/app-mark.svg").unwrap().is_some());
    assert!(assets.load("icons/undo.svg").unwrap().is_some());
    assert!(assets.load("icons/quiz.svg").unwrap().is_some());
    assert!(assets.load("icons/chevron-down.svg").unwrap().is_some());
    assert!(assets.load("icons/speaker-slow.svg").unwrap().is_some());
    let app_mark_svg =
        String::from_utf8(assets.load("icons/app-mark.svg").unwrap().unwrap().to_vec()).unwrap();
    assert!(
        !app_mark_svg.contains("<rect "),
        "app-mark SVG must have transparent background for single-color GPUI tinting"
    );
    assert!(contrast_ratio(light_hex::TEXT_PRIMARY, light_hex::SURFACE) >= 7.0);
    assert!(contrast_ratio(dark_hex::TEXT_PRIMARY, dark_hex::SURFACE) >= 7.0);

    for tab in AppTab::ALL {
        view.update(vcx, |v, cx| {
            v.state.active_tab = tab;
            cx.notify();
        });
        vcx.run_until_parked();
    }

    view.update(vcx, |v, cx| {
        assert_eq!(v.state.theme_mode, ThemeMode::Light);
        v.state.toggle_theme();
        assert_eq!(v.state.theme_mode, ThemeMode::Dark);
        let _ = KotoTheme::from_mode(v.state.theme_mode);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_08_quick_dictionary_deinflection_and_mine_to_srs(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());
    view.update(vcx, |v, cx| {
        v.state.open_quick_lookup(Some("tabenakatta".into()));
        assert!(v.state.spotlight_open);
        assert!(
            v.state
                .spotlight_results
                .iter()
                .any(|e| e.kanji == "食べる"),
            "deinflection should surface 食べる"
        );
        assert!(!v.state.spotlight_deinflections.is_empty());

        let ext = v
            .state
            .core
            .quick_lookup("猫".into(), 2, 10, 0)
            .unwrap()
            .entries
            .into_iter()
            .next()
            .expect("find extended word 猫");
        assert!(v.state.mine_entry_to_srs(&ext.id));
        assert_eq!(v.state.custom_vocab_count, 1);

        v.state.save_selected_user_note("Ghi chú test".into());
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_09_typing_mode_romaji_ime_and_fsrs_forecast(cx: &mut TestAppContext) {
    let (view, vcx, mock) = mount_app(cx, setup_core());
    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Practice;
        v.state.practice_mode = PracticeSubMode::Typing;
        let card = v.state.fc_queue[0].clone();
        v.state.update_typing_input(card.romaji.clone());
        assert!(!v.state.typing_input_kana.is_empty());
        v.state.submit_typing_answer(v.platform.as_ref());
        assert!(v.state.typing_submitted);
        assert!(!mock.spoken_calls().is_empty());
        assert_eq!(v.state.forecast_14d.len(), 14);
        assert!(
            v.state.maturity.new_count
                + v.state.maturity.learning_count
                + v.state.maturity.young_count
                + v.state.maturity.mature_count
                >= 807
        );
        v.state.set_fsrs_retention(0.95);
        assert!((v.state.fsrs_retention - 0.95).abs() < 0.001);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_10_unified_brand_png_and_lan_sync_events(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());
    let assets = KotoAssets;
    let png = assets
        .load("icons/app-icon.png")
        .unwrap()
        .expect("app-icon.png must be embedded");
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");

    view.update(vcx, |v, cx| {
        v.state.apply_platform_event(PlatformEvent::LanSyncStarted(
            kotojp_ui::platform::LanSyncSessionInfo {
                qr_modules: vec![true, false, false, true],
                qr_size: 2,
                ips: vec!["192.168.1.10".into()],
                port: 54321,
                pin: "123456".into(),
                key_b64: "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY".into(),
                cert_fp: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".into(),
                expires_at_sec: 9999999999,
            },
        ));
        assert!(v.state.lan_sync_session.is_some());
        v.state
            .apply_platform_event(PlatformEvent::LanSyncCompleted("OK".into()));
        assert!(v.state.lan_sync_session.is_none());
        assert!(!v.state.lan_sync_is_error);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_grammar_browser_and_kanjivg_stroke_step(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Courses;
        v.state.courses_sub_tab = kotojp_ui::CoursesSubTab::Grammar;
        v.state.courses_level_filter = Some("N5");
        v.state.reload_grammar();
        assert!(v.state.grammar_entries.len() >= 40);
        assert!(v.state.grammar_entries.iter().all(|g| g.level == "N5"));

        let k_mizu = v
            .state
            .core
            .lookup_kanji_breakdown("水".into())
            .unwrap()
            .into_iter()
            .next()
            .expect("水 kanji");
        assert!(!k_mizu.stroke_paths.is_empty());
        v.state.open_kanji_detail(k_mizu);
        assert!(v.state.active_kanji_stroke_step.is_none());
        v.state.active_kanji_stroke_step = Some(2);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_regression_state_sync_and_seq_invalidation(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        // 1. Synchronous reload bumps dict_search_seq / spotlight_search_seq
        let d_seq = v.state.dict_search_seq;
        v.state.reload_dict_lookup();
        assert!(v.state.dict_search_seq > d_seq);

        let s_seq = v.state.spotlight_search_seq;
        v.state.update_spotlight_query("taberu".into());
        assert!(v.state.spotlight_search_seq > s_seq);

        // 2. Starting lesson/leech session resets stale typing state
        v.state.typing_input_raw = "stale".into();
        v.state.typing_input_kana = "すたれ".into();
        v.state.typing_submitted = true;
        v.state.typing_is_correct = true;
        v.state.start_lesson_practice_session(1);
        assert!(!v.state.typing_submitted);
        assert!(!v.state.typing_is_correct);
        assert!(v.state.typing_input_raw.is_empty());

        // 3. open_vocab_in_dictionary synchronizes selected_dict_entry and detail_cache
        let sample = v.state.core.search_vocab(String::new(), 1, 0, 5).unwrap();
        let target = sample.into_iter().next().expect("lesson 1 word");
        v.state.open_vocab_in_dictionary(target.clone());
        assert_eq!(
            v.state
                .selected_dict_entry
                .as_ref()
                .and_then(|e| e.vocab_id.as_deref()),
            Some(target.id.as_str())
        );

        // 4. Case-insensitive .kotojp backup extension check & XMOD-2 synced settings reload
        let other = setup_core();
        other.set_setting("daily_goal".into(), "30".into()).unwrap();
        other
            .set_setting("onboarding_done".into(), "true".into())
            .unwrap();
        other
            .set_setting("show_romaji".into(), "false".into())
            .unwrap();
        other
            .set_setting("fsrs_retention".into(), "0.95".into())
            .unwrap();
        other
            .set_setting("new_cards_per_day".into(), "15".into())
            .unwrap();
        other
            .set_setting("auto_speak_on_flip".into(), "false".into())
            .unwrap();
        let exported = other.export_backup_json().unwrap();
        let mock_res = Ok(Some(("BACKUP.KOTOJP".into(), exported)));
        let mock_state = kotojp_ui::MockPlatformState::new();
        *mock_state.next_import_result.lock().unwrap() = mock_res;
        let bridge = kotojp_ui::MockPlatformBridge::new(mock_state);
        v.state.import_backup_via(&bridge);
        assert!(!v.state.backup_is_error);
        assert_eq!(v.state.daily_goal, 30);
        assert!(v.state.onboarding_done);
        assert!(!v.state.show_romaji);
        assert!((v.state.fsrs_retention - 0.95).abs() < 0.001);
        assert_eq!(v.state.new_cards_per_day, 15);
        assert!(!v.state.auto_speak_on_flip);

        // 5. LanSyncCompleted reloads synced settings & can_undo_fc
        v.state
            .core
            .set_setting("daily_goal".into(), "10".into())
            .unwrap();
        v.state
            .apply_platform_event(PlatformEvent::LanSyncCompleted("OK".into()));
        assert_eq!(v.state.daily_goal, 10);
        assert_eq!(v.state.can_undo_fc, v.state.core.can_undo_review());
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_11_v5_day0_hero_and_jlpt_onboarding(cx: &mut TestAppContext) {
    use kotojp_ui::screens::home::hero_copy;

    // Day-0: never claim daily goal is complete when reviewed_today == 0
    let (h0, _, cta0) = hero_copy(0, 0, 20);
    assert_eq!(h0, "Sẵn sàng bắt đầu buổi học hôm nay!");
    assert_eq!(cta0, "Bắt đầu học");
    assert!(!h0.contains("Hoàn thành mục tiêu"));

    // Caught up on due cards, but daily goal not met yet
    let (h1, _, cta1) = hero_copy(0, 5, 20);
    assert_eq!(h1, "Đã ôn hết thẻ đến hạn!");
    assert_eq!(cta1, "Học thêm");

    // Daily goal met
    let (h2, _, cta2) = hero_copy(0, 20, 20);
    assert_eq!(h2, "Hoàn thành mục tiêu hôm nay!");
    assert_eq!(cta2, "Học thêm");

    // Cards still due before goal met
    let (h3, _, cta3) = hero_copy(12, 0, 20);
    assert_eq!(h3, "Còn 12 thẻ đến giờ ôn");
    assert_eq!(cta3, "Ôn ngay");

    let (view, vcx, _) = mount_app(cx, setup_core());
    view.update(vcx, |v, cx| {
        v.state.set_target_jlpt_level("N3");
        assert_eq!(v.state.target_jlpt_level, "N3");
        assert_eq!(
            v.state
                .core
                .get_setting("target_jlpt_level".into())
                .unwrap()
                .as_deref(),
            Some("N3")
        );
        let suggested = v.state.suggested_lessons(3);
        assert_eq!(suggested.len(), 3);
        assert!(suggested.iter().all(|l| l.level == "N3"));

        v.state.set_target_jlpt_level("BEGINNER");
        assert_eq!(v.state.practice_level_filter, "");
        v.state.open_kana_starter();
        assert_eq!(v.state.active_tab, AppTab::Courses);
        assert_eq!(v.state.courses_sub_tab, kotojp_ui::CoursesSubTab::Kana);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_12_v5_jlpt_filters_in_practice_and_dictionary(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        // Practice JLPT filter scopes both flashcards and quizzes
        v.state.set_practice_level_filter("N5", None);
        assert!(!v.state.fc_queue.is_empty());
        assert!(v.state.fc_queue.iter().all(|c| c.level == "N5"));
        assert!(!v.state.quiz_questions.is_empty());
        for q in &v.state.quiz_questions {
            let entry = v
                .state
                .core
                .get_vocab_by_id(q.vocab_id.clone())
                .unwrap()
                .unwrap();
            assert_eq!(entry.level, "N5");
        }

        // Dictionary JLPT filter scopes quick_lookup_with_level
        v.state.search_query = "senkyo".into();
        v.state.dict_level_filter = "N3".into();
        v.state.reload_dict_lookup();
        assert!(v.state.dict_entries.iter().any(|e| e.kanji == "選挙"));
        assert!(v.state.dict_entries.iter().all(|e| e.level == "N3"));

        v.state.dict_level_filter = "N5".into();
        v.state.reload_dict_lookup();
        assert!(!v.state.dict_entries.iter().any(|e| e.kanji == "選挙"));

        // Reset clears dict_level_filter too
        v.state.reset_dict_filters();
        assert!(v.state.dict_level_filter.is_empty());
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_13_v5_kana_chart_and_mini_quiz(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.open_kana_starter();
        assert_eq!(v.state.kana_script, "hiragana");
        assert_eq!(v.state.kana_items.len(), 71);
        assert!(v.state.kana_items.iter().all(|k| !k.mnemonic_vi.is_empty()));

        v.state.set_kana_script("katakana");
        assert_eq!(v.state.kana_script, "katakana");
        assert_eq!(v.state.kana_items.len(), 71);

        v.state.start_kana_quiz();
        assert!(v.state.kana_quiz_active);
        let item = v.state.kana_quiz_item.clone().expect("kana quiz item");
        assert_eq!(v.state.kana_quiz_options.len(), 4);
        let right_idx = v
            .state
            .kana_quiz_options
            .iter()
            .position(|o| o == &item.romaji)
            .expect("correct option present");
        v.state.answer_kana_quiz(right_idx);
        assert_eq!(v.state.kana_quiz_score, 1);
        assert_eq!(v.state.kana_quiz_total, 1);

        v.state.next_kana_quiz();
        assert!(v.state.kana_quiz_chosen.is_none());
        v.state.close_kana_quiz();
        assert!(!v.state.kana_quiz_active);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_14_v5_grammar_search_mastery_and_quiz(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Courses;
        v.state.courses_sub_tab = kotojp_ui::CoursesSubTab::Grammar;
        v.state.courses_level_filter = Some("N5");
        v.state.grammar_search_query = "kara".into();
        v.state.reload_grammar();
        assert!(!v.state.grammar_entries.is_empty());

        let first_id = v.state.grammar_entries[0].id.clone();
        v.state.toggle_grammar_mastered(&first_id);
        assert!(v.state.mastered_grammar_ids.contains(&first_id));
        v.state.toggle_grammar_mastered(&first_id);
        assert!(!v.state.mastered_grammar_ids.contains(&first_id));

        v.state.start_grammar_quiz();
        assert!(v.state.grammar_quiz_active);
        assert!(!v.state.grammar_quiz_questions.is_empty());
        let ci = v.state.grammar_quiz_questions[0].correct_index as usize;
        v.state.answer_grammar_quiz(ci);
        assert_eq!(v.state.grammar_quiz_score, 1);
        v.state.next_grammar_quiz();
        assert_eq!(v.state.grammar_quiz_index, 1);
        v.state.close_grammar_quiz();
        assert!(!v.state.grammar_quiz_active);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_15_v5_audio_fallback_autobackup_anki_tsv_and_daily_update(cx: &mut TestAppContext) {
    let (view, vcx, mock) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        // Online TTS fallback toggle
        assert!(!v.state.audio_online_fallback);
        v.state.set_audio_online_fallback(true, v.platform.as_ref());
        assert!(v.state.audio_online_fallback);
        assert_eq!(
            v.state
                .core
                .get_setting("audio_online_fallback".into())
                .unwrap()
                .as_deref(),
            Some("1")
        );
        assert!(
            mock.online_tts_fallback_calls
                .lock()
                .unwrap()
                .ends_with(&[true])
        );

        // Auto-backup folder picker & quiet backup write
        *mock.next_auto_backup_dir.lock().unwrap() = Ok(Some("C:/Cloud/KotoJP".into()));
        v.state.pick_auto_backup_dir_via(v.platform.as_ref());
        assert_eq!(v.state.auto_backup_dir, "C:/Cloud/KotoJP");
        assert_eq!(mock.written_auto_backups.lock().unwrap().len(), 1);
        v.state.run_auto_backup_quietly(v.platform.as_ref());
        assert_eq!(mock.written_auto_backups.lock().unwrap().len(), 2);
        v.state.clear_auto_backup_dir();
        assert!(v.state.auto_backup_dir.is_empty());

        // Anki TSV export
        v.state.set_practice_level_filter("N5", None);
        v.state.export_anki_tsv_via(v.platform.as_ref());
        assert!(!v.state.backup_is_error);
        let tsv_calls = mock.exported_tsv_payloads.lock().unwrap();
        assert_eq!(tsv_calls.len(), 1);
        assert!(tsv_calls[0].0.ends_with(".tsv"));
        assert!(!tsv_calls[0].1.is_empty());

        // Passive daily auto-update check fires at most once per 24h
        let before_checks = *mock.check_update_calls.lock().unwrap();
        v.state.maybe_check_update_daily(v.platform.as_ref());
        assert_eq!(*mock.check_update_calls.lock().unwrap(), before_checks + 1);
        v.state.maybe_check_update_daily(v.platform.as_ref());
        assert_eq!(*mock.check_update_calls.lock().unwrap(), before_checks + 1);

        // Silent up-to-date response keeps phase Idle
        v.state
            .apply_platform_event(PlatformEvent::UpdateCheckDone(Ok(UpdateAvailableInfo {
                current_version: "5.0.0".into(),
                latest_version: "5.0.0".into(),
                size_bytes: 0,
                release_notes: String::new(),
                verified: true,
                up_to_date: true,
            })));
        assert_eq!(v.state.update.phase, UpdatePhase::Idle);

        // TTS settings button & macOS shortcut hint override
        v.platform.open_tts_settings();
        assert_eq!(*mock.open_tts_settings_calls.lock().unwrap(), 1);
        *mock.is_macos_override.lock().unwrap() = Some(true);
        assert!(v.platform.is_macos());
        *mock.is_macos_override.lock().unwrap() = Some(false);
        assert!(!v.platform.is_macos());
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_placement_test_applies_target_level(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.start_placement_test();
        assert!(v.state.placement_open);
        assert_eq!(v.state.placement_questions.len(), 10);

        for i in 0..v.state.placement_questions.len() {
            v.state.placement_index = i;
            let correct = v.state.placement_questions[i].correct_index.max(0) as usize;
            v.state.answer_placement_question(correct);
        }
        v.state.finish_placement_test();
        let res = v.state.placement_result.as_ref().expect("placement result");
        assert_eq!(res.score, 10);
        assert_eq!(v.state.target_jlpt_level, res.recommended_level);
        assert!(v.state.onboarding_done);
        assert!(!res.summary_vi.is_empty());

        v.state.close_placement_test();
        assert!(!v.state.placement_open);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_grammar_srs_and_fill_blank_quiz(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.courses_sub_tab = kotojp_ui::CoursesSubTab::Grammar;
        v.state.courses_level_filter = Some("N5");
        v.state.reload_grammar();
        assert_eq!(v.state.grammar_due_count, 0);

        v.state.start_grammar_srs();
        assert!(v.state.grammar_srs_active);
        assert!(!v.state.grammar_srs_queue.is_empty());
        assert!(v.state.grammar_srs_preview.is_some());

        v.state.grammar_srs_flipped = true;
        v.state.submit_grammar_srs_rating(ReviewRating::Good);
        assert_eq!(v.state.grammar_srs_total, 1);
        assert_eq!(v.state.grammar_srs_correct, 1);
        assert!(v.state.daily_plan.grammar_reviewed_today >= 1);
        v.state.close_grammar_srs();
        assert!(!v.state.grammar_srs_active);

        v.state.start_grammar_quiz_by_mode("fill_blank");
        assert!(v.state.grammar_quiz_active);
        assert_eq!(v.state.grammar_quiz_mode, "fill_blank");
        assert!(!v.state.grammar_quiz_questions.is_empty());
        v.state.close_grammar_quiz();
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_reading_dokkai_passage_and_submit(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.courses_sub_tab = kotojp_ui::CoursesSubTab::Reading;
        v.state.courses_level_filter = Some("N5");
        v.state.reload_reading_list();
        assert!(!v.state.reading_summaries.is_empty());

        let first_id = v.state.reading_summaries[0].id.clone();
        v.state.open_reading_passage(&first_id);
        let detail = v.state.active_reading.as_ref().expect("reading detail");
        let correct_indices: Vec<usize> = detail
            .questions
            .iter()
            .map(|q| q.correct_index.max(0) as usize)
            .collect();
        let qcount = correct_indices.len();
        assert!(qcount > 0);

        v.state.reading_show_furigana = false;
        v.state.reading_show_translation = true;

        for (qi, correct) in correct_indices.into_iter().enumerate() {
            v.state.answer_reading_question(qi, correct);
        }
        v.state.submit_reading_answers();
        assert!(v.state.reading_submitted);
        assert_eq!(
            v.state.reading_last_score,
            Some((qcount as i32, qcount as i32))
        );
        assert!(v.state.daily_plan.reading_done_today >= 1);

        v.state.close_reading_passage();
        assert!(v.state.active_reading.is_none());
        let updated = v
            .state
            .reading_summaries
            .iter()
            .find(|r| r.id == first_id)
            .expect("updated summary");
        assert!(updated.completed);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_jlpt_mock_exam_start_evaluate_and_mine(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.practice_mode = PracticeSubMode::MockExam;
        v.state.start_mock_exam("N5", "quick");
        let sess = v.state.exam_session.as_ref().expect("exam session");
        assert_eq!(sess.level, "N5");
        assert_eq!(sess.preset, "quick");
        assert!(!sess.questions.is_empty());
        let wrong_indices: Vec<usize> = sess
            .questions
            .iter()
            .map(|q| ((q.correct_index + 1) % 4) as usize)
            .collect();
        assert!(v.state.exam_remaining_secs() > 0);

        // Deliberately pick wrong index on all items to test wrong_vocab_ids mining
        for (i, wrong) in wrong_indices.into_iter().enumerate() {
            v.state.exam_index = i;
            v.state.answer_mock_exam(wrong);
        }
        v.state.finish_mock_exam();
        let res = v.state.exam_result.as_ref().expect("exam result");
        assert_eq!(res.sections.len(), 4);
        assert!(!res.passed);
        if !res.wrong_vocab_ids.is_empty() {
            let mined = v.state.mine_wrong_exam_vocab();
            assert!(mined > 0);
        }

        v.state.reset_mock_exam();
        assert!(v.state.exam_session.is_none());
        assert!(v.state.exam_result.is_none());
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_legal_modal_and_diagnostic_export(cx: &mut TestAppContext) {
    let (view, vcx, mock) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Stats;
        v.state.legal_modal_open = true;
        assert!(!kotojp_core::third_party_licenses_text().is_empty());
        assert!(!kotojp_core::privacy_policy_vi_text().is_empty());

        v.state.export_diagnostic_log_via(v.platform.as_ref());
        assert_eq!(mock.exported_diagnostic_logs.lock().unwrap().len(), 1);
        assert!(!v.state.diagnostic_export_status.is_empty());

        v.state.legal_modal_open = false;
        assert!(!v.state.legal_modal_open);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_two_way_cloud_sync_audio_pack_and_advanced_srs(cx: &mut TestAppContext) {
    let (view, vcx, mock) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Stats;

        // Progressive disclosure setting persistence
        assert!(!v.state.advanced_srs_expanded);
        v.state.toggle_advanced_srs_expanded();
        assert!(v.state.advanced_srs_expanded);
        assert_eq!(
            v.state
                .core
                .get_setting("advanced_srs_expanded".into())
                .unwrap()
                .as_deref(),
            Some("1")
        );

        // 2-way Cloud Sync with passphrase (.kotojp.enc)
        v.state.auto_backup_dir = "C:/Cloud/KotoJP".into();
        v.state.cloud_sync_encrypt = true;
        v.state.cloud_sync_passphrase = "secret-passphrase-42".into();
        v.state.sync_cloud_dir_via(v.platform.as_ref());
        assert!(!v.state.backup_is_error, "{}", v.state.backup_status);
        assert!(!v.state.cloud_sync_summary.is_empty());
        assert_eq!(mock.cloud_sync_calls.lock().unwrap().len(), 1);
        assert_eq!(
            mock.cloud_sync_calls.lock().unwrap()[0].1.as_deref(),
            Some("secret-passphrase-42")
        );
        assert_eq!(mock.written_auto_backups.lock().unwrap().len(), 1);

        // Offline audio pack prefetch & cache clear
        v.state.prefetch_audio_level_via("N5", v.platform.as_ref());
        assert_eq!(mock.prefetched_audio_texts.lock().unwrap().len(), 1);
        for ev in v.platform.poll_events() {
            v.state.apply_platform_event(ev);
        }
        assert!(!v.state.audio_prefetch_active);

        *mock.mock_tts_cache_stats.lock().unwrap() = (2_048_000, 12);
        v.state.refresh_audio_cache_stats(v.platform.as_ref());
        assert_eq!(v.state.audio_cache_files, 12);
        v.state.clear_audio_cache_via(v.platform.as_ref());
        assert_eq!(*mock.clear_tts_cache_calls.lock().unwrap(), 1);
        assert_eq!(v.state.audio_cache_files, 0);

        // Listening shadowing toggles
        v.state.toggle_quiz_audio_rate();
        assert!((v.state.quiz_audio_rate - 0.75).abs() < 0.01);
        v.state.toggle_quiz_hide_text();
        assert!(v.state.quiz_hide_text);
        v.state.toggle_quiz_audio_loop();
        assert!(v.state.quiz_audio_loop);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_n5_n1_parity_kanji_srs_exam_history_and_mastery_map(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        // 1. Level-scoped target switching on Home
        v.state.set_target_jlpt_level("N5");
        assert_eq!(v.state.target_jlpt_level, "N5");
        assert_eq!(v.state.active_level_code(), "N5");
        assert_eq!(v.state.practice_level_filter, "N5");
        assert_eq!(v.state.exam_level, "N5");
        assert_eq!(v.state.courses_level_filter, Some("N5"));
        let n5_lp = v
            .state
            .active_level_progress()
            .expect("N5 level progress")
            .clone();
        assert_eq!(n5_lp.level, "N5");
        assert!(n5_lp.vocab_total > 0 && n5_lp.vocab_total < v.state.stats.total_vocab);
        assert!(n5_lp.kanji_total > 0);
        assert_eq!(v.state.level_progress.len(), 5);
        assert_eq!(v.state.daily_plan.kanji_reviewed_today, 0);

        // Switching to N3 scopes active_level_progress and exam_level cleanly
        v.state.set_target_jlpt_level("N3");
        assert_eq!(
            v.state.active_level_progress().expect("N3 summary").level,
            "N3"
        );
        assert_eq!(v.state.exam_level, "N3");

        // 2. Courses Kanji sub-tab + interactive Kanji review (submit_kanji_review)
        v.state.set_target_jlpt_level("N5");
        v.state.active_tab = AppTab::Courses;
        v.state.courses_sub_tab = kotojp_ui::CoursesSubTab::Kanji;
        v.state.reload_kanji_courses();
        assert!(!v.state.kanji_entries.is_empty());

        v.state.start_kanji_srs();
        assert!(v.state.kanji_srs_active);
        assert!(!v.state.kanji_srs_queue.is_empty());
        let reviewed_char = v.state.kanji_srs_queue[0].info.character.clone();
        v.state.kanji_course_stroke_scores.push(88);
        v.state.kanji_srs_flipped = true;
        v.state.submit_kanji_srs_rating(ReviewRating::Good);
        assert_eq!(v.state.kanji_srs_reviewed, 1);
        assert_eq!(v.state.kanji_srs_good, 1);
        assert!(v.state.daily_plan.kanji_reviewed_today >= 1);
        let updated_k = v
            .state
            .kanji_entries
            .iter()
            .find(|k| k.info.character == reviewed_char)
            .expect("updated kanji entry");
        assert!(updated_k.reps >= 1);
        assert_eq!(updated_k.best_stroke_score, 88);
        v.state.close_kanji_srs();
        assert!(!v.state.kanji_srs_active);

        // 3. Mock exam persists to exam_history with full preset & TTS label
        v.state.active_tab = AppTab::Practice;
        v.state.practice_mode = PracticeSubMode::MockExam;
        v.state.start_mock_exam("N5", "full");
        let sess = v.state.exam_session.as_ref().expect("full exam session");
        assert_eq!(sess.preset, "full");
        assert_eq!(sess.questions.len(), 40);
        let correct_ans: Vec<usize> = sess
            .questions
            .iter()
            .map(|q| q.correct_index.max(0) as usize)
            .collect();
        for (i, ans) in correct_ans.into_iter().enumerate() {
            v.state.exam_index = i;
            v.state.answer_mock_exam(ans);
        }
        v.state.finish_mock_exam();
        let res = v.state.exam_result.as_ref().expect("exam result");
        assert!(res.passed);
        assert_eq!(res.score_100, 100);
        assert!(
            res.sections
                .iter()
                .any(|s| s.label_vi == "Nghe hiểu · TTS (聴解)"),
            "expected choukai TTS label in sections: {:?}",
            res.sections
                .iter()
                .map(|s| s.label_vi.as_str())
                .collect::<Vec<_>>()
        );

        // 4. Stats mastery map + exam history reflect persisted exam & kanji review
        v.state.active_tab = AppTab::Stats;
        assert_eq!(v.state.exam_history.len(), 1);
        assert_eq!(v.state.exam_history[0].jlpt_level, "N5");
        assert_eq!(v.state.exam_history[0].preset, "full");
        assert!(v.state.exam_history[0].passed);
        let n5_after = v
            .state
            .level_progress
            .iter()
            .find(|s| s.level == "N5")
            .expect("N5 after exam");
        assert_eq!(n5_after.best_mock_score, 100);
        assert_eq!(n5_after.mock_exam_passed_count, 1);
        cx.notify();
    });
    vcx.run_until_parked();
}
