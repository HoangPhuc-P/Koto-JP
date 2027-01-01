use crate::diagnostics;
use kotojp_ui::platform::PlatformEvent;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant, SystemTime};

const MAX_TTS_CHUNK_CHARS: usize = 120;
const MAX_TTS_CHUNKS: usize = 8;
const MAX_TTS_CACHE_BYTES: u64 = 100 * 1024 * 1024;
const MAX_TTS_CLIP_BYTES: usize = 4 * 1024 * 1024;
const VOICEVOX_BASE_URL: &str = "http://127.0.0.1:50021";
const VOICEVOX_DEFAULT_SPEAKER: u32 = 2;
const VOICEVOX_CONNECT_TIMEOUT_SECS: u64 = 2;
const VOICEVOX_REQUEST_TIMEOUT_SECS: u64 = 8;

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
    /// When enabled, prefers local VOICEVOX Engine (`http://127.0.0.1:50021`) before macOS `say`.
    voicevox_enabled: Arc<AtomicBool>,
    data_dir: Arc<Mutex<Option<PathBuf>>>,
    prefetch_generation: Arc<AtomicU64>,
}

impl MacOsTtsHandle {
    pub fn with_data_dir(data_dir: PathBuf) -> Self {
        Self {
            tx: Arc::new(Mutex::new(None)),
            worker: Arc::new(Mutex::new(None)),
            active_child: Arc::new(Mutex::new(None)),
            shutting_down: Arc::new(AtomicBool::new(false)),
            voicevox_enabled: Arc::new(AtomicBool::new(false)),
            data_dir: Arc::new(Mutex::new(Some(data_dir))),
            prefetch_generation: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn set_online_fallback(&self, enabled: bool) {
        self.voicevox_enabled.store(enabled, Ordering::Release);
    }

    fn cache_dir(&self) -> PathBuf {
        let base_dir = self
            .data_dir
            .lock()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| std::env::temp_dir().join("KotoJP_Data"));
        base_dir.join("tts_cache")
    }

    pub fn prefetch_audio_pack(
        &self,
        texts: Vec<String>,
        ev_tx: &mpsc::Sender<PlatformEvent>,
        sig_tx: &async_channel::Sender<()>,
    ) {
        let generation = self.prefetch_generation.fetch_add(1, Ordering::AcqRel) + 1;
        let cache_dir = self.cache_dir();
        let ev_tx_c = ev_tx.clone();
        let sig_tx_c = sig_tx.clone();
        let shutting_down = Arc::clone(&self.shutting_down);
        let prefetch_gen = Arc::clone(&self.prefetch_generation);

        let mut seen = HashSet::new();
        let mut unique: Vec<(String, PathBuf)> = Vec::new();
        for raw in texts {
            for chunk in chunk_tts_text(&raw) {
                let path = tts_cache_path(&cache_dir, &chunk);
                if seen.insert(path.clone()) {
                    unique.push((chunk, path));
                }
            }
        }

        let total = unique.len();
        if total == 0 {
            let _ = ev_tx_c.send(PlatformEvent::AudioPrefetchProgress {
                done: 0,
                total: 0,
                finished: true,
                message: "Không có mục từ mới cần tạo âm thanh.".into(),
            });
            let _ = sig_tx_c.try_send(());
            return;
        }

        if std::thread::Builder::new()
            .name("kotojp-macos-voicevox-prefetch".into())
            .spawn(move || {
                let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                else {
                    let _ = ev_tx_c.send(PlatformEvent::AudioPrefetchProgress {
                        done: 0,
                        total,
                        finished: true,
                        message: "Không thể khởi tạo runtime tạo âm thanh nội bộ.".into(),
                    });
                    let _ = sig_tx_c.try_send(());
                    return;
                };
                let Ok(client) = build_voicevox_client() else {
                    let _ = ev_tx_c.send(PlatformEvent::AudioPrefetchProgress {
                        done: 0,
                        total,
                        finished: true,
                        message: "Không thể khởi tạo kết nối nội bộ tới VOICEVOX.".into(),
                    });
                    let _ = sig_tx_c.try_send(());
                    return;
                };
                if !ping_voicevox(&rt, &client) {
                    let _ = ev_tx_c.send(PlatformEvent::AudioPrefetchProgress {
                        done: 0,
                        total,
                        finished: true,
                        message: "Không tìm thấy VOICEVOX Engine tại 127.0.0.1:50021. Hãy mở VOICEVOX trên máy trước khi tạo bộ đệm.".into(),
                    });
                    let _ = sig_tx_c.try_send(());
                    return;
                }

                let mut done = 0usize;
                let mut failed = 0usize;
                let mut wrote_any = false;
                for (text, cache_path) in unique {
                    if shutting_down.load(Ordering::Acquire)
                        || prefetch_gen.load(Ordering::Acquire) != generation
                    {
                        if wrote_any {
                            enforce_cache_cap(&cache_dir, MAX_TTS_CACHE_BYTES);
                        }
                        let _ = ev_tx_c.send(PlatformEvent::AudioPrefetchProgress {
                            done,
                            total,
                            finished: true,
                            message: format!("Đã hủy tạo bộ đệm VOICEVOX ({done}/{total})."),
                        });
                        let _ = sig_tx_c.try_send(());
                        return;
                    }
                    if !cache_path.is_file() {
                        match fetch_voicevox_wav_with_client(&rt, &client, &text, &cache_path) {
                            Ok(()) => wrote_any = true,
                            Err(_) => failed += 1,
                        }
                    }
                    done += 1;
                    if done == total || done.is_multiple_of(5) {
                        let msg = if done == total {
                            if failed > 0 {
                                format!(
                                    "Đã tạo {done}/{total} âm thanh VOICEVOX ({failed} lỗi)."
                                )
                            } else {
                                format!(
                                    "Đã tạo xong {done}/{total} âm thanh VOICEVOX nội bộ."
                                )
                            }
                        } else {
                            format!("Đang tạo bộ đệm VOICEVOX ({done}/{total})...")
                        };
                        let _ = ev_tx_c.send(PlatformEvent::AudioPrefetchProgress {
                            done,
                            total,
                            finished: done == total,
                            message: msg,
                        });
                        let _ = sig_tx_c.try_send(());
                    }
                }
                if wrote_any {
                    enforce_cache_cap(&cache_dir, MAX_TTS_CACHE_BYTES);
                }
                diagnostics::log_event(
                    "tts",
                    &format!("macos voicevox prefetch finished: total={total}, failed={failed}"),
                );
            })
            .is_err()
        {
            let _ = ev_tx.send(PlatformEvent::AudioPrefetchProgress {
                done: 0,
                total,
                finished: true,
                message: "Không thể tạo luồng đệm âm thanh VOICEVOX.".into(),
            });
            let _ = sig_tx.try_send(());
        }
    }

    pub fn tts_cache_stats(&self) -> (u64, usize) {
        tts_cache_stats_in_dir(&self.cache_dir())
    }

    pub fn clear_tts_cache(&self) -> Result<(), String> {
        clear_tts_cache_in_dir(&self.cache_dir())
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
                let voicevox_enabled = Arc::clone(&self.voicevox_enabled);
                let data_dir = Arc::clone(&self.data_dir);
                let ev_tx_c = ev_tx.clone();
                let sig_tx_c = sig_tx.clone();
                match std::thread::Builder::new()
                    .name("kotojp-macos-tts".into())
                    .spawn(move || {
                        tts_worker_loop(
                            rx,
                            shutting_down,
                            active_child,
                            voicevox_enabled,
                            data_dir,
                            ev_tx_c,
                            sig_tx_c,
                        )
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
        self.prefetch_generation.fetch_add(1, Ordering::AcqRel);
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

fn chunk_tts_text(text: &str) -> Vec<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= MAX_TTS_CHUNK_CHARS {
        return vec![trimmed.to_string()];
    }

    let mut chunks = Vec::new();
    let mut start = 0usize;
    while start < chars.len() && chunks.len() < MAX_TTS_CHUNKS {
        let remaining = chars.len() - start;
        if remaining <= MAX_TTS_CHUNK_CHARS {
            let s: String = chars[start..].iter().collect();
            let s = s.trim();
            if !s.is_empty() {
                chunks.push(s.to_string());
            }
            break;
        }
        let hard_end = start + MAX_TTS_CHUNK_CHARS;
        let min_break = start + MAX_TTS_CHUNK_CHARS / 2;
        let mut split_at = None;
        for i in (min_break..hard_end).rev() {
            if matches!(
                chars[i],
                '。' | '！' | '？' | '、' | '!' | '?' | '.' | ',' | ';' | '；' | ' ' | '\n'
            ) {
                split_at = Some(i + 1);
                break;
            }
        }
        let end = split_at.unwrap_or(hard_end);
        let s: String = chars[start..end].iter().collect();
        let s = s.trim();
        if !s.is_empty() {
            chunks.push(s.to_string());
        }
        start = end;
    }
    chunks
}

fn percent_encode_utf8(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for byte in input.as_bytes() {
        let is_unreserved =
            byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'_' | b'.' | b'~');
        if is_unreserved {
            out.push(*byte as char);
        } else {
            out.push('%');
            let hi = (byte >> 4) & 0x0F;
            let lo = byte & 0x0F;
            out.push(
                char::from_digit(hi as u32, 16)
                    .unwrap_or('0')
                    .to_ascii_uppercase(),
            );
            out.push(
                char::from_digit(lo as u32, 16)
                    .unwrap_or('0')
                    .to_ascii_uppercase(),
            );
        }
    }
    out
}

fn tts_cache_path(cache_dir: &Path, text: &str) -> PathBuf {
    let digest = crate::updater::verify::hex_encode(&Sha256::digest(text.as_bytes()));
    cache_dir.join(format!("vv_{digest}.wav"))
}

fn is_cache_audio_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("wav") || e.eq_ignore_ascii_case("mp3"))
}

pub fn tts_cache_stats_in_dir(cache_dir: &Path) -> (u64, usize) {
    let Ok(entries) = std::fs::read_dir(cache_dir) else {
        return (0, 0);
    };
    let mut total_bytes: u64 = 0;
    let mut count: usize = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if is_cache_audio_ext(&path)
            && let Ok(meta) = entry.metadata()
            && meta.is_file()
        {
            total_bytes = total_bytes.saturating_add(meta.len());
            count += 1;
        }
    }
    (total_bytes, count)
}

pub fn clear_tts_cache_in_dir(cache_dir: &Path) -> Result<(), String> {
    if !cache_dir.exists() {
        return Ok(());
    }
    let entries = std::fs::read_dir(cache_dir)
        .map_err(|e| format!("Không thể đọc thư mục bộ nhớ đệm âm thanh: {e}"))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if (name.ends_with(".wav")
            || name.contains(".wav.tmp")
            || name.ends_with(".mp3")
            || name.contains(".mp3.tmp"))
            && path.is_file()
        {
            std::fs::remove_file(&path)
                .map_err(|e| format!("Không thể xóa tệp bộ nhớ đệm âm thanh: {e}"))?;
        }
    }
    Ok(())
}

fn enforce_cache_cap(cache_dir: &Path, max_bytes: u64) {
    let Ok(entries) = std::fs::read_dir(cache_dir) else {
        return;
    };
    let mut files: Vec<(SystemTime, u64, PathBuf)> = Vec::new();
    let mut total: u64 = 0;

    for entry in entries.flatten() {
        let path = entry.path();
        if is_cache_audio_ext(&path)
            && let Ok(meta) = entry.metadata()
            && meta.is_file()
        {
            let len = meta.len();
            let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            total = total.saturating_add(len);
            files.push((modified, len, path));
        }
    }

    if total <= max_bytes {
        return;
    }

    files.sort_by_key(|(m, _, _)| *m);
    for (_, len, path) in files {
        if total <= max_bytes {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(len);
        }
    }
}

fn is_loopback_voicevox_url(url: &str) -> bool {
    url.starts_with(&format!("{VOICEVOX_BASE_URL}/"))
}

fn build_voicevox_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .no_proxy()
        .connect_timeout(Duration::from_secs(VOICEVOX_CONNECT_TIMEOUT_SECS))
        .timeout(Duration::from_secs(VOICEVOX_REQUEST_TIMEOUT_SECS))
        .build()
        .map_err(|e| format!("Không khởi tạo được HTTP client nội bộ cho VOICEVOX: {e}"))
}

fn ping_voicevox(rt: &tokio::runtime::Runtime, client: &reqwest::Client) -> bool {
    let url = format!("{VOICEVOX_BASE_URL}/version");
    if !is_loopback_voicevox_url(&url) {
        return false;
    }
    rt.block_on(async {
        matches!(
            client
                .get(url)
                .timeout(Duration::from_secs(VOICEVOX_CONNECT_TIMEOUT_SECS))
                .send()
                .await,
            Ok(resp) if resp.status().is_success()
        )
    })
}

fn fetch_voicevox_wav_with_client(
    rt: &tokio::runtime::Runtime,
    client: &reqwest::Client,
    text: &str,
    cache_path: &Path,
) -> Result<(), String> {
    if cache_path.is_file() {
        return Ok(());
    }
    let Some(cache_dir) = cache_path.parent() else {
        return Err("Thư mục bộ nhớ đệm âm thanh không hợp lệ.".into());
    };
    std::fs::create_dir_all(cache_dir)
        .map_err(|e| format!("Không tạo được thư mục tts_cache: {e}"))?;

    let encoded = percent_encode_utf8(text);
    let query_url = format!(
        "{VOICEVOX_BASE_URL}/audio_query?text={encoded}&speaker={VOICEVOX_DEFAULT_SPEAKER}"
    );
    let synth_url = format!("{VOICEVOX_BASE_URL}/synthesis?speaker={VOICEVOX_DEFAULT_SPEAKER}");
    if !is_loopback_voicevox_url(&query_url) || !is_loopback_voicevox_url(&synth_url) {
        return Err("Địa chỉ VOICEVOX không hợp lệ (chỉ cho phép 127.0.0.1:50021).".into());
    }

    let bytes = rt.block_on(async {
        let q_resp =
            client.post(query_url).send().await.map_err(|_| {
                "Không kết nối được VOICEVOX nội bộ tại 127.0.0.1:50021.".to_string()
            })?;
        if !q_resp.status().is_success() {
            return Err("VOICEVOX nội bộ không phản hồi bước audio_query.".into());
        }
        let query_json = q_resp
            .text()
            .await
            .map_err(|_| "Lỗi đọc JSON truy vấn từ VOICEVOX.".to_string())?;

        let s_resp = client
            .post(synth_url)
            .header("Content-Type", "application/json")
            .body(query_json)
            .send()
            .await
            .map_err(|_| "Không tổng hợp được giọng đọc từ VOICEVOX nội bộ.".to_string())?;
        if !s_resp.status().is_success() {
            return Err("VOICEVOX nội bộ trả lỗi ở bước synthesis.".into());
        }
        if let Some(len) = s_resp.content_length()
            && len > MAX_TTS_CLIP_BYTES as u64
        {
            return Err("Tệp WAV VOICEVOX vượt quá giới hạn kích thước.".into());
        }
        let body = s_resp
            .bytes()
            .await
            .map_err(|_| "Lỗi đọc dữ liệu WAV từ VOICEVOX.".to_string())?;
        if body.len() < 12 || body.len() > MAX_TTS_CLIP_BYTES || !body.starts_with(b"RIFF") {
            return Err("Dữ liệu WAV từ VOICEVOX không hợp lệ.".into());
        }
        Ok::<Vec<u8>, String>(body.to_vec())
    })?;

    static TTS_TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = TTS_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = cache_path.with_extension(format!("wav.tmp.{}.{seq}", std::process::id()));
    std::fs::write(&tmp_path, &bytes).map_err(|e| format!("Không ghi được cache TTS: {e}"))?;
    if std::fs::rename(&tmp_path, cache_path).is_err() {
        let _ = std::fs::remove_file(&tmp_path);
        return Err("Không lưu được tệp WAV vào bộ nhớ đệm.".into());
    }
    Ok(())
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

fn spawn_afplay_wav(
    wav_path: &Path,
    rate: f32,
    active_child: &Arc<Mutex<Option<Child>>>,
    shutting_down: &Arc<AtomicBool>,
) -> bool {
    let clamped_rate = format!("{:.2}", rate.clamp(0.65, 1.25));
    if let Ok(mut guard) = active_child.lock() {
        if let Some(mut old) = guard.take() {
            let _ = old.kill();
            let _ = old.wait();
        }
        if shutting_down.load(Ordering::Acquire) {
            return false;
        }
        if let Ok(mut child) = Command::new("afplay")
            .arg("-r")
            .arg(clamped_rate)
            .arg("--")
            .arg(wav_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if shutting_down.load(Ordering::Acquire) {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
            *guard = Some(child);
            return true;
        }
    }
    false
}

fn tts_worker_loop(
    rx: mpsc::Receiver<TtsRequest>,
    shutting_down: Arc<AtomicBool>,
    active_child: Arc<Mutex<Option<Child>>>,
    voicevox_enabled: Arc<AtomicBool>,
    data_dir: Arc<Mutex<Option<PathBuf>>>,
    ev_tx: mpsc::Sender<PlatformEvent>,
    sig_tx: async_channel::Sender<()>,
) {
    let mut cached_voice: Option<String> = detect_preferred_japanese_voice();
    let mut no_ja_until: Option<Instant> = None;
    let mut vv_err_until: Option<Instant> = None;
    let mut vv_rt: Option<tokio::runtime::Runtime> = None;
    let mut vv_client: Option<reqwest::Client> = None;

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

        if voicevox_enabled.load(Ordering::Acquire) {
            let chunks = chunk_tts_text(&req.text);
            if let Some(first_chunk) = chunks.first() {
                let base_dir = data_dir
                    .lock()
                    .ok()
                    .and_then(|g| g.clone())
                    .unwrap_or_else(|| std::env::temp_dir().join("KotoJP_Data"));
                let cache_dir = base_dir.join("tts_cache");
                let cache_path = tts_cache_path(&cache_dir, first_chunk);

                let mut fetch_err: Option<String> = None;
                if !cache_path.is_file() {
                    if vv_rt.is_none() {
                        vv_rt = tokio::runtime::Builder::new_current_thread()
                            .enable_all()
                            .build()
                            .ok();
                    }
                    if vv_client.is_none() {
                        vv_client = build_voicevox_client().ok();
                    }
                    if let (Some(rt), Some(client)) = (vv_rt.as_ref(), vv_client.as_ref()) {
                        match fetch_voicevox_wav_with_client(rt, client, first_chunk, &cache_path) {
                            Ok(()) => enforce_cache_cap(&cache_dir, MAX_TTS_CACHE_BYTES),
                            Err(err) => fetch_err = Some(err),
                        }
                    } else {
                        fetch_err = Some("Không khởi tạo được kết nối nội bộ tới VOICEVOX.".into());
                    }
                }

                if fetch_err.is_none()
                    && spawn_afplay_wav(&cache_path, req.rate, &active_child, &shutting_down)
                {
                    vv_err_until = None;
                    continue;
                }
                if let Some(err) = fetch_err {
                    let should_notify = vv_err_until.is_none_or(|t| Instant::now() >= t);
                    if should_notify {
                        vv_err_until = Some(Instant::now() + Duration::from_secs(60));
                        let _ = ev_tx.send(PlatformEvent::TtsNotice(format!(
                            "{err} Đang tạm dùng giọng đọc macOS `say`."
                        )));
                        let _ = sig_tx.try_send(());
                    }
                }
            }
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
                    "Máy Mac chưa cài giọng đọc tiếng Nhật (Kyoko/Otoya). Hãy vào Cài đặt hệ thống → Trợ năng → Nội dung được đọc để tải giọng tiếng Nhật, hoặc bật VOICEVOX nội bộ (127.0.0.1:50021) trong Thống kê.".into(),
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
