mod render;

use crate::platform::{PlatformBridge, PlatformEvent};
use crate::state::{AppTab, KotoUiState, PracticeSubMode};
use crate::theme::sync_gpui_component_theme;
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, KeyBinding, Subscription, Task,
    Window, actions,
};
use gpui_component::input::{InputEvent, InputState};
use kotojp_core::KotoJpCore;
use std::sync::Arc;
use std::time::Duration;

actions!(kotojp, [ToggleSpotlight, CloseOverlay]);

const ACTION_CONTEXT: &str = "KotoApp";

pub fn register_keybindings(cx: &mut App) {
    #[cfg(target_os = "macos")]
    cx.bind_keys([
        KeyBinding::new("cmd-k", ToggleSpotlight, Some(ACTION_CONTEXT)),
        KeyBinding::new("cmd-shift-j", ToggleSpotlight, Some(ACTION_CONTEXT)),
        KeyBinding::new("ctrl-k", ToggleSpotlight, Some(ACTION_CONTEXT)),
        KeyBinding::new("escape", CloseOverlay, Some(ACTION_CONTEXT)),
    ]);
    #[cfg(not(target_os = "macos"))]
    cx.bind_keys([
        KeyBinding::new("ctrl-k", ToggleSpotlight, Some(ACTION_CONTEXT)),
        KeyBinding::new("ctrl-shift-j", ToggleSpotlight, Some(ACTION_CONTEXT)),
        KeyBinding::new("escape", CloseOverlay, Some(ACTION_CONTEXT)),
    ]);
}

pub struct KotoAppView {
    pub state: KotoUiState,
    pub platform: Arc<dyn PlatformBridge>,
    pub focus_handle: FocusHandle,

    pub dict_search_input: Entity<InputState>,
    pub spotlight_search_input: Entity<InputState>,
    pub typing_answer_input: Entity<InputState>,
    pub user_note_input: Entity<InputState>,
    pub grammar_search_input: Entity<InputState>,
    pub cloud_passphrase_input: Entity<InputState>,
    pub kanji_canvas_bounds: std::rc::Rc<std::cell::Cell<gpui::Bounds<gpui::Pixels>>>,

    dict_search_task: Option<Task<()>>,
    spotlight_search_task: Option<Task<()>>,
    grammar_search_task: Option<Task<()>>,
    exam_timer_task: Option<Task<()>>,
    auto_backup_task: Option<Task<()>>,
    audio_cache_refresh_task: Option<Task<()>>,
    quiz_audio_loop_task: Option<Task<()>>,

    _subscriptions: Vec<Subscription>,
}

impl Focusable for KotoAppView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl KotoAppView {
    pub fn new(
        core: Arc<KotoJpCore>,
        platform: Box<dyn PlatformBridge>,
        start_event_poller: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        register_keybindings(cx);
        let platform: Arc<dyn PlatformBridge> = Arc::from(platform);
        let version = platform.app_version();
        let state = KotoUiState::new(core, version);
        sync_gpui_component_theme(state.theme_mode, Some(window), cx);

        let focus_handle = cx.focus_handle();

        let dict_search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Tìm Kanji, Hiragana, Romaji, Anh, Việt, Gairaigo...")
        });
        let spotlight_search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Tra nhanh: Kanji, Kana, Romaji, Anh, Việt hoặc dạng chia...")
        });
        let typing_answer_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Gõ Romaji (vd: senkyo → せんきょ) hoặc Hiragana...")
        });
        let user_note_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Thêm ghi chú mẹo nhớ cá nhân (đồng bộ qua QR)...")
        });
        let grammar_search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Tìm mẫu ngữ pháp, Romaji hoặc nghĩa tiếng Việt...")
        });
        let cloud_passphrase_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Mật khẩu mã hóa .kotojp.enc (tùy chọn)...")
                .masked(true)
        });
        let kanji_canvas_bounds = std::rc::Rc::new(std::cell::Cell::new(gpui::Bounds::default()));

        platform.set_global_hotkey_enabled(state.global_hotkey_enabled);
        platform.set_online_tts_fallback(state.audio_online_fallback);

        let subscriptions = vec![
            cx.subscribe_in(&dict_search_input, window, |this, input, ev, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    let q = input.read(cx).value().to_string();
                    this.state.search_query = q.clone();
                    this.state.dict_limit = 100;
                    this.state.dict_search_seq = this.state.dict_search_seq.wrapping_add(1);
                    let seq = this.state.dict_search_seq;
                    let core = Arc::clone(&this.state.core);
                    let sf = this.state.dict_source_filter;
                    let lf = this.state.lesson_filter;
                    let jlpt = this.state.dict_level_filter.clone();
                    let limit = this.state.dict_limit;
                    this.dict_search_task = Some(cx.spawn(async move |view, cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(80))
                            .await;
                        let res = cx
                            .background_executor()
                            .spawn(async move {
                                core.quick_lookup_with_level(q, sf, lf, jlpt, limit, 0)
                            })
                            .await;
                        if let Ok(lookup) = res {
                            let _ = view.update(cx, |v, cx| {
                                if v.state.dict_search_seq == seq {
                                    v.state.apply_dict_lookup_result(lookup);
                                    cx.notify();
                                }
                            });
                        }
                    }));
                } else if matches!(ev, InputEvent::PressEnter { .. }) {
                    let q = input.read(cx).value().to_string();
                    if !q.trim().is_empty() {
                        this.state.record_search_term(&q);
                        cx.notify();
                    }
                }
            }),
            cx.subscribe_in(&grammar_search_input, window, |this, input, ev, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    let q = input.read(cx).value().to_string();
                    this.state.grammar_search_query = q.clone();
                    this.state.grammar_search_seq = this.state.grammar_search_seq.wrapping_add(1);
                    let seq = this.state.grammar_search_seq;
                    let core = Arc::clone(&this.state.core);
                    let lvl = this.state.courses_level_filter.unwrap_or("").to_string();
                    this.grammar_search_task = Some(cx.spawn(async move |view, cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(60))
                            .await;
                        let res = cx
                            .background_executor()
                            .spawn(async move {
                                core.search_grammar(q, lvl, crate::state::GRAMMAR_LIST_LIMIT)
                            })
                            .await;
                        if let Ok(entries) = res {
                            let _ = view.update(cx, |v, cx| {
                                if v.state.grammar_search_seq == seq {
                                    v.state.grammar_entries = entries;
                                    cx.notify();
                                }
                            });
                        }
                    }));
                }
            }),
            cx.subscribe_in(
                &spotlight_search_input,
                window,
                |this, input, ev, window, cx| match ev {
                    InputEvent::Change => {
                        let q = input.read(cx).value().to_string();
                        this.state.spotlight_query = q.clone();
                        this.state.spotlight_selected_idx = 0;
                        this.state.spotlight_note_saved_toast.clear();
                        this.state.spotlight_search_seq =
                            this.state.spotlight_search_seq.wrapping_add(1);
                        let seq = this.state.spotlight_search_seq;
                        let core = Arc::clone(&this.state.core);
                        this.spotlight_search_task = Some(cx.spawn(async move |view, cx| {
                            cx.background_executor()
                                .timer(Duration::from_millis(60))
                                .await;
                            let res = cx
                                .background_executor()
                                .spawn(async move { core.quick_lookup_filtered(q, 0, -1, 20, 0) })
                                .await;
                            if let Ok(lookup) = res {
                                let _ = view.update(cx, |v, cx| {
                                    if v.state.spotlight_search_seq == seq {
                                        v.state.apply_spotlight_result(lookup);
                                        cx.notify();
                                    }
                                });
                            }
                        }));
                    }
                    InputEvent::PressEnter { .. } => {
                        let idx = this.state.spotlight_selected_idx;
                        if let Some(item) = this
                            .state
                            .spotlight_results
                            .get(idx)
                            .or_else(|| this.state.spotlight_results.first())
                            .cloned()
                        {
                            this.state.select_spotlight_entry(item);
                            this.sync_inputs_from_state(window, cx);
                            cx.notify();
                        }
                    }
                    _ => {}
                },
            ),
            cx.subscribe_in(&cloud_passphrase_input, window, |this, input, ev, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.state.cloud_sync_passphrase = input.read(cx).value().to_string();
                }
            }),
            cx.subscribe_in(
                &typing_answer_input,
                window,
                |this, input, ev, window, cx| match ev {
                    InputEvent::Change => {
                        let raw = input.read(cx).value().to_string();
                        this.state.update_typing_input(raw);
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        if this.state.typing_submitted {
                            this.state.next_typing_card();
                            this.clear_typing_input(window, cx);
                        } else {
                            this.state.submit_typing_answer(this.platform.as_ref());
                            this.schedule_auto_backup(cx);
                        }
                        cx.notify();
                    }
                    _ => {}
                },
            ),
        ];

        let mut state = state;
        if start_event_poller {
            state.maybe_check_update_daily(platform.as_ref());
        }

        if start_event_poller && let Some(sig_rx) = platform.event_signal() {
            let win_handle = window.window_handle();
            cx.spawn(async move |this, cx| {
                while sig_rx.recv().await.is_ok() {
                    let Ok(()) = cx.update_window(win_handle, |_, window, cx| {
                        let _ = this.update(cx, |view, cx| {
                            view.process_platform_events(window, cx);
                        });
                    }) else {
                        break;
                    };
                }
            })
            .detach();
        }

        Self {
            state,
            platform,
            focus_handle,
            dict_search_input,
            spotlight_search_input,
            typing_answer_input,
            user_note_input,
            grammar_search_input,
            cloud_passphrase_input,
            kanji_canvas_bounds,
            dict_search_task: None,
            spotlight_search_task: None,
            grammar_search_task: None,
            exam_timer_task: None,
            auto_backup_task: None,
            audio_cache_refresh_task: None,
            quiz_audio_loop_task: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn open_spotlight_ui(
        &mut self,
        initial_query: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.open_quick_lookup(initial_query);
        self.state.spotlight_just_opened = false;
        let q = self.state.spotlight_query.clone();
        self.spotlight_search_input.update(cx, |inp, cx| {
            inp.set_value(q, window, cx);
            inp.focus(window, cx);
        });
    }

    pub fn clear_typing_input(&mut self, window: &mut Window, cx: &mut App) {
        self.typing_answer_input.update(cx, |inp, cx| {
            inp.set_value(String::new(), window, cx);
        });
    }

    pub fn schedule_auto_backup(&mut self, cx: &mut Context<Self>) {
        let dir = self.state.auto_backup_dir.trim().to_string();
        if dir.is_empty() || self.state.cloud_sync_encrypt {
            return;
        }
        let core = Arc::clone(&self.state.core);
        let platform = Arc::clone(&self.platform);
        self.auto_backup_task = Some(cx.spawn(async move |view, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(800))
                .await;
            let res = cx
                .background_executor()
                .spawn(async move {
                    let dir_path = std::path::Path::new(&dir);
                    if dir_path.join("kotojp-auto-backup.kotojp.enc").is_file()
                        || crate::state::has_encrypted_backup_prefix(
                            &dir_path.join("kotojp-auto-backup.kotojp"),
                        )
                    {
                        return Ok(());
                    }
                    let Ok(json) = core.export_backup_json() else {
                        return Ok(());
                    };
                    platform.write_auto_backup(&dir, &json).map(|_| ())
                })
                .await;
            if let Err(err) = res {
                let _ = view.update(cx, |v, cx| {
                    v.state.backup_is_error = true;
                    v.state.backup_status = format!("Tự động sao lưu thất bại: {err}");
                    cx.notify();
                });
            }
        }));
    }

    pub fn refresh_audio_cache_stats_async(&mut self, cx: &mut Context<Self>) {
        if self.platform.is_macos() {
            return;
        }
        let platform = Arc::clone(&self.platform);
        self.audio_cache_refresh_task = Some(cx.spawn(async move |view, cx| {
            let (bytes, files) = cx
                .background_executor()
                .spawn(async move { platform.tts_cache_stats() })
                .await;
            let _ = view.update(cx, |v, cx| {
                if v.state.audio_cache_bytes != bytes || v.state.audio_cache_files != files {
                    v.state.audio_cache_bytes = bytes;
                    v.state.audio_cache_files = files;
                    cx.notify();
                }
            });
        }));
    }

    pub fn sync_quiz_audio_loop(&mut self, cx: &mut Context<Self>) {
        const MAX_QUIZ_AUDIO_REPLAYS: usize = 10;
        let should_loop = self.state.quiz_audio_loop
            && self.state.active_tab == AppTab::Practice
            && self.state.practice_mode == PracticeSubMode::Quiz
            && self.state.quiz_mode == "listening"
            && self.state.quiz_chosen_idx.is_none()
            && self
                .state
                .quiz_questions
                .get(self.state.quiz_index)
                .is_some();
        if !should_loop {
            self.quiz_audio_loop_task = None;
            return;
        }
        let started_idx = self.state.quiz_index;
        self.quiz_audio_loop_task = Some(cx.spawn(async move |view, cx| {
            for _ in 0..MAX_QUIZ_AUDIO_REPLAYS {
                cx.background_executor()
                    .timer(Duration::from_millis(3500))
                    .await;
                let keep_going = view
                    .update(cx, |v, _| {
                        let active = v.state.quiz_audio_loop
                            && v.state.active_tab == AppTab::Practice
                            && v.state.practice_mode == PracticeSubMode::Quiz
                            && v.state.quiz_mode == "listening"
                            && v.state.quiz_chosen_idx.is_none()
                            && v.state.quiz_index == started_idx;
                        if !active {
                            return false;
                        }
                        if let Some(q) = v.state.quiz_questions.get(v.state.quiz_index) {
                            v.platform
                                .speak_japanese(&q.prompt, v.state.quiz_audio_rate);
                            true
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        }));
    }

    pub fn ensure_exam_timer_running(&mut self, cx: &mut Context<Self>) {
        self.exam_timer_task = Some(cx.spawn(async move |view, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let keep_going = view
                    .update(cx, |v, cx| {
                        if v.state.exam_session.is_none() || v.state.exam_result.is_some() {
                            return false;
                        }
                        if v.state.exam_remaining_secs() == 0 {
                            v.state.finish_mock_exam();
                            cx.notify();
                            return false;
                        }
                        if v.state.active_tab == AppTab::Practice
                            && v.state.practice_mode == PracticeSubMode::MockExam
                        {
                            cx.notify();
                        }
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        }));
    }

    pub fn process_platform_events(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let events = self.platform.poll_events();
        if events.is_empty() {
            return;
        }
        for ev in events {
            match ev {
                PlatformEvent::OpenSpotlight => {
                    window.activate_window();
                    self.open_spotlight_ui(None, window, cx);
                }
                PlatformEvent::OpenQuickLookup(q) => {
                    window.activate_window();
                    self.open_spotlight_ui(q, window, cx);
                }
                PlatformEvent::LanSyncCompleted(msg) => {
                    self.state
                        .apply_platform_event(PlatformEvent::LanSyncCompleted(msg));
                    self.schedule_auto_backup(cx);
                }
                PlatformEvent::AudioPrefetchProgress {
                    done,
                    total,
                    finished,
                    message,
                } => {
                    self.state
                        .apply_platform_event(PlatformEvent::AudioPrefetchProgress {
                            done,
                            total,
                            finished,
                            message,
                        });
                    if finished {
                        self.refresh_audio_cache_stats_async(cx);
                    }
                }
                other => self.state.apply_platform_event(other),
            }
        }
        cx.notify();
    }

    pub fn sync_inputs_from_state(&mut self, window: &mut Window, cx: &mut App) {
        let sq = self.state.search_query.clone();
        self.dict_search_input.update(cx, |inp, cx| {
            if inp.value().as_ref() != sq.as_str() {
                inp.set_value(sq, window, cx);
            }
        });
        let note = self.state.selected_user_note.clone();
        self.user_note_input.update(cx, |inp, cx| {
            if inp.value().as_ref() != note.as_str() {
                inp.set_value(note, window, cx);
            }
        });
    }

    pub fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.toggle_theme();
        sync_gpui_component_theme(self.state.theme_mode, Some(window), cx);
        cx.notify();
    }

    fn any_input_focused(&self, window: &Window, cx: &App) -> bool {
        self.dict_search_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
            || self
                .spotlight_search_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .typing_answer_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .user_note_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .grammar_search_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .cloud_passphrase_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
    }
}
