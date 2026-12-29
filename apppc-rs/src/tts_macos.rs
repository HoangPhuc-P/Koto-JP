use kotojp_ui::platform::PlatformEvent;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct TtsRequest {
    pub text: String,
    pub rate: f32,
}

#[derive(Clone, Default)]
pub struct MacOsTtsHandle {
    tx: Arc<Mutex<Option<mpsc::Sender<TtsRequest>>>>,
    worker: Arc<Mutex<Option<std::thread::JoinHandle<()>>>>,
    active_child: Arc<Mutex<Option<Child>>>,
    shutting_down: Arc<AtomicBool>,
}

impl MacOsTtsHandle {
    pub fn set_online_fallback(&self, _enabled: bool) {
        // macOS ships built-in offline Japanese voices via `say`.
    }

    pub fn prefetch_audio_pack(
        &self,
        texts: Vec<String>,
        ev_tx: &mpsc::Sender<PlatformEvent>,
        sig_tx: &async_channel::Sender<()>,
    ) {
        let total = texts.len();
        let _ = ev_tx.send(PlatformEvent::AudioPrefetchProgress {
            done: total,
            total,
            finished: true,
            message: "macOS đã có sẵn giọng đọc ngoại tuyến qua hệ thống `say`.".into(),
        });
        let _ = sig_tx.try_send(());
    }

    pub fn tts_cache_stats(&self) -> (u64, usize) {
        (0, 0)
    }

    pub fn clear_tts_cache(&self) -> Result<(), String> {
        Ok(())
    }

    pub fn speak(
        &self,
        text: &str,
        rate: f32,
        ev_tx: &mpsc::Sender<PlatformEvent>,
        sig_tx: &async_channel::Sender<()>,
    ) {
        if text.trim().is_empty() || self.shutting_down.load(Ordering::Acquire) {
            return;
        }
        let sender = {
            let Ok(mut guard) = self.tx.lock() else {
                return;
            };
            if self.shutting_down.load(Ordering::Acquire) {
                return;
            }
            if let Some(tx) = guard.as_ref() {
                tx.clone()
            } else {
                let (tx, rx) = mpsc::channel::<TtsRequest>();
                let shutting_down = Arc::clone(&self.shutting_down);
                let active_child = Arc::clone(&self.active_child);
                let ev_tx_c = ev_tx.clone();
                let sig_tx_c = sig_tx.clone();
                match std::thread::Builder::new()
                    .name("kotojp-macos-tts".into())
                    .spawn(move || {
                        tts_worker_loop(rx, shutting_down, active_child, ev_tx_c, sig_tx_c)
                    }) {
                    Ok(handle) => {
                        if let Ok(mut wg) = self.worker.lock() {
                            *wg = Some(handle);
                        }
                    }
                    Err(_) => {
                        let _ = ev_tx.send(PlatformEvent::TtsNotice(
                            "Không thể khởi tạo luồng phát âm thanh.".into(),
                        ));
                        let _ = sig_tx.try_send(());
                        return;
                    }
                }
                *guard = Some(tx.clone());
                tx
            }
        };
        let _ = sender.send(TtsRequest {
            text: text.to_string(),
            rate,
        });
    }

    pub fn shutdown(&self) {
        self.shutting_down.store(true, Ordering::Release);
        stop_active_child(&self.active_child);
        if let Ok(mut guard) = self.tx.lock() {
            guard.take();
        }
        if let Ok(mut wg) = self.worker.lock()
            && let Some(handle) = wg.take()
        {
            let deadline = Instant::now() + Duration::from_millis(500);
            while !handle.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(10));
            }
            if handle.is_finished() {
                let _ = handle.join();
            }
        }
    }
}

/// Open macOS Accessibility / Spoken Content settings for installing Japanese voices.
pub fn open_macos_speech_settings() {
    let _ = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.Accessibility-Settings.extension")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn stop_active_child(slot: &Arc<Mutex<Option<Child>>>) {
    if let Ok(mut guard) = slot.lock()
        && let Some(mut child) = guard.take()
    {
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn reap_finished_child(slot: &Arc<Mutex<Option<Child>>>) {
    if let Ok(mut guard) = slot.lock()
        && let Some(child) = guard.as_mut()
        && matches!(child.try_wait(), Ok(Some(_)) | Err(_))
    {
        let _ = guard.take();
    }
}

fn detect_preferred_japanese_voice() -> Option<String> {
    let output = Command::new("say").arg("-v").arg("?").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    select_japanese_voice(&text)
}

fn select_japanese_voice(say_list_output: &str) -> Option<String> {
    let mut ja_voices: Vec<String> = Vec::new();
    for line in say_list_output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // `say -v '?'` format: "<Name>   <locale>   # <sample>"
        let before_comment = trimmed.split('#').next().unwrap_or(trimmed).trim();
        let mut tokens = before_comment.split_whitespace().collect::<Vec<_>>();
        let Some(locale) = tokens.pop() else {
            continue;
        };
        if !locale.to_ascii_lowercase().starts_with("ja_") && !locale.to_ascii_lowercase().eq("ja")
        {
            continue;
        }
        let name = tokens.join(" ");
        if !name.is_empty() {
            ja_voices.push(name);
        }
    }

    for preferred in ["Kyoko", "Otoya", "Eddy"] {
        if let Some(found) = ja_voices.iter().find(|v| {
            v.eq_ignore_ascii_case(preferred)
                || v.to_ascii_lowercase()
                    .starts_with(&format!("{} ", preferred.to_ascii_lowercase()))
        }) {
            return Some(found.clone());
        }
    }
    ja_voices.into_iter().next()
}

fn tts_worker_loop(
    rx: mpsc::Receiver<TtsRequest>,
    shutting_down: Arc<AtomicBool>,
    active_child: Arc<Mutex<Option<Child>>>,
    ev_tx: mpsc::Sender<PlatformEvent>,
    sig_tx: async_channel::Sender<()>,
) {
    let mut cached_voice: Option<String> = detect_preferred_japanese_voice();
    let mut no_ja_until: Option<Instant> = None;

    loop {
        let mut req = match rx.recv_timeout(Duration::from_millis(500)) {
            Ok(r) => r,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                reap_finished_child(&active_child);
                if shutting_down.load(Ordering::Acquire) {
                    break;
                }
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        while let Ok(newer) = rx.try_recv() {
            req = newer;
        }
        reap_finished_child(&active_child);
        if shutting_down.load(Ordering::Acquire) {
            break;
        }

        if cached_voice.is_none() {
            if let Some(until) = no_ja_until
                && Instant::now() < until
            {
                continue;
            }
            cached_voice = detect_preferred_japanese_voice();
            if cached_voice.is_none() {
                no_ja_until = Some(Instant::now() + Duration::from_secs(60));
                let _ = ev_tx.send(PlatformEvent::TtsNotice(
                    "Máy Mac chưa cài giọng đọc tiếng Nhật (Kyoko/Otoya). Hãy vào Cài đặt hệ thống → Trợ năng → Nội dung được đọc để tải giọng tiếng Nhật.".into(),
                ));
                let _ = sig_tx.try_send(());
                continue;
            }
            no_ja_until = None;
        }

        let Some(voice) = cached_voice.as_deref() else {
            continue;
        };

        let wpm = if req.rate < 0.85 {
            125u32
        } else {
            ((175.0 * req.rate).round() as u32).clamp(110, 260)
        };

        // Hold lock across shutdown check + spawn assignment to eliminate kill/spawn TOCTOU.
        if let Ok(mut guard) = active_child.lock() {
            if let Some(mut old) = guard.take() {
                let _ = old.kill();
                let _ = old.wait();
            }
            if shutting_down.load(Ordering::Acquire) {
                break;
            }
            if let Ok(mut child) = Command::new("say")
                .arg("-v")
                .arg(voice)
                .arg("-r")
                .arg(wpm.to_string())
                .arg("--")
                .arg(&req.text)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                if shutting_down.load(Ordering::Acquire) {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                *guard = Some(child);
            }
        }
    }

    stop_active_child(&active_child);
}
