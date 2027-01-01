use crate::diagnostics;
use kotojp_ui::platform::PlatformEvent;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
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
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone)]
pub struct TtsRequest {
    pub text: String,
    pub rate: f32,
}

#[derive(Clone, Default)]
pub struct NativeTtsHandle {
    tx: Arc<Mutex<Option<mpsc::Sender<TtsRequest>>>>,
    worker: Arc<Mutex<Option<std::thread::JoinHandle<()>>>>,
    shutting_down: Arc<AtomicBool>,
    /// When enabled, prefers local VOICEVOX Engine (`http://127.0.0.1:50021`) before OneCore/SAPI.
    /// Field name kept for API compatibility with the existing `audio_online_fallback` setting key.
    online_fallback: Arc<AtomicBool>,
    data_dir: Arc<Mutex<Option<PathBuf>>>,
    active_sink: Arc<Mutex<Option<Sink>>>,
    prefetch_generation: Arc<AtomicU64>,
}

impl NativeTtsHandle {
    pub fn with_data_dir(data_dir: PathBuf) -> Self {
        Self {
            tx: Arc::new(Mutex::new(None)),
            worker: Arc::new(Mutex::new(None)),
            shutting_down: Arc::new(AtomicBool::new(false)),
            online_fallback: Arc::new(AtomicBool::new(false)),
            data_dir: Arc::new(Mutex::new(Some(data_dir))),
            active_sink: Arc::new(Mutex::new(None)),
            prefetch_generation: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn set_online_fallback(&self, enabled: bool) {
        self.online_fallback.store(enabled, Ordering::Release);
    }

    pub fn set_data_dir(&self, dir: PathBuf) {
        if let Ok(mut guard) = self.data_dir.lock() {
            *guard = Some(dir);
        }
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
                let online_fallback = Arc::clone(&self.online_fallback);
                let data_dir = Arc::clone(&self.data_dir);
                let active_sink = Arc::clone(&self.active_sink);
                let ev_tx_c = ev_tx.clone();
                let sig_tx_c = sig_tx.clone();
                match std::thread::Builder::new()
                    .name("kotojp-sapi-tts".into())
                    .spawn(move || {
                        tts_worker_loop(
                            rx,
                            shutting_down,
                            online_fallback,
                            data_dir,
                            active_sink,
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
            .name("kotojp-voicevox-prefetch".into())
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
                        match fetch_voicevox_wav_with_client(
                            &rt,
                            &client,
                            &text,
                            &cache_path,
                            false,
                        ) {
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
                    &format!("voicevox prefetch finished: total={total}, failed={failed}"),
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

    pub fn shutdown(&self) {
        self.shutting_down.store(true, Ordering::Release);
        self.prefetch_generation.fetch_add(1, Ordering::AcqRel);
        if let Ok(mut guard) = self.tx.lock() {
            guard.take();
        }
        stop_active_sink(&self.active_sink);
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

/// Open Windows Speech settings (`ms-settings:speech`) directly without invoking cmd.exe.
pub fn open_windows_speech_settings() {
    use std::os::windows::process::CommandExt;
    let _ = Command::new("explorer.exe")
        .arg("ms-settings:speech")
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn stop_active_sink(slot: &Arc<Mutex<Option<Sink>>>) {
    if let Ok(mut guard) = slot.lock()
        && let Some(sink) = guard.take()
    {
        sink.stop();
    }
}

/// Split long Japanese/mixed text into safe chunks (<= `MAX_TTS_CHUNK_CHARS` chars each)
/// preferring sentence/clause boundaries so nothing is silently truncated.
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
    enforce_cap: bool,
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
    if enforce_cap {
        enforce_cache_cap(cache_dir, MAX_TTS_CACHE_BYTES);
    }
    Ok(())
}

fn play_wavs_in_process(
    stream_slot: &mut Option<(OutputStream, OutputStreamHandle)>,
    wav_paths: &[PathBuf],
    rate: f32,
    active_sink: &Arc<Mutex<Option<Sink>>>,
) -> Result<(), String> {
    if wav_paths.is_empty() {
        return Ok(());
    }
    stop_active_sink(active_sink);

    if stream_slot.is_none() {
        match OutputStream::try_default() {
            Ok(pair) => *stream_slot = Some(pair),
            Err(err) => {
                diagnostics::log_event("tts", &format!("no audio output device: {err}"));
                return Err("Không tìm thấy thiết bị phát âm thanh khả dụng trên máy này.".into());
            }
        }
    }

    let Some((_, handle)) = stream_slot.as_ref() else {
        return Err("Thiết bị phát âm thanh chưa sẵn sàng.".into());
    };

    let sink = Sink::try_new(handle)
        .map_err(|e| format!("Không thể tạo luồng phát âm thanh rodio: {e}"))?;
    sink.set_speed(rate.clamp(0.65, 1.25));
    for wav_path in wav_paths {
        let bytes = std::fs::read(wav_path)
            .map_err(|e| format!("Không thể đọc tệp âm thanh trong bộ nhớ đệm: {e}"))?;
        let source = Decoder::new_wav(Cursor::new(bytes))
            .map_err(|e| format!("Không thể giải mã âm thanh WAV: {e}"))?;
        sink.append(source);
    }
    sink.play();

    if let Ok(mut guard) = active_sink.lock() {
        *guard = Some(sink);
    }
    Ok(())
}

struct ComGuard(bool);

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}

fn find_japanese_voice_tokens() -> Vec<windows::Win32::Media::Speech::ISpObjectToken> {
    use windows::Win32::Media::Speech::{
        IEnumSpObjectTokens, ISpObjectTokenCategory, SPCAT_VOICES, SpObjectTokenCategory,
    };
    use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
    use windows_core::{PCWSTR, w};

    // Prefer modern natural Windows OneCore Japanese voices before legacy SAPI desktop voices.
    let categories = [
        w!("HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Speech_OneCore\\Voices"),
        SPCAT_VOICES,
    ];

    let mut out = Vec::new();
    for cat_id in categories {
        unsafe {
            let Ok(cat) = CoCreateInstance::<_, ISpObjectTokenCategory>(
                &SpObjectTokenCategory,
                None,
                CLSCTX_ALL,
            ) else {
                continue;
            };
            if cat.SetId(cat_id, false).is_err() {
                continue;
            }
            let Ok(tokens): Result<IEnumSpObjectTokens, _> =
                cat.EnumTokens(w!("Language=411"), PCWSTR::null())
            else {
                continue;
            };
            let mut count: u32 = 0;
            if tokens.GetCount(&mut count).is_ok() {
                for idx in 0..count {
                    if let Ok(tok) = tokens.Item(idx) {
                        out.push(tok);
                    }
                }
            }
        }
    }
    out
}

fn tts_worker_loop(
    rx: mpsc::Receiver<TtsRequest>,
    shutting_down: Arc<AtomicBool>,
    voicevox_enabled: Arc<AtomicBool>,
    data_dir: Arc<Mutex<Option<PathBuf>>>,
    active_sink: Arc<Mutex<Option<Sink>>>,
    ev_tx: mpsc::Sender<PlatformEvent>,
    sig_tx: async_channel::Sender<()>,
) {
    use windows::Win32::Media::Speech::{
        ISpVoice, SPF_ASYNC, SPF_IS_NOT_XML, SPF_PURGEBEFORESPEAK, SpVoice,
    };
    use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance};
    use windows_core::PCWSTR;

    let hr = unsafe { windows::Win32::System::Com::CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    // S_OK (0) or S_FALSE (1) mean COM initialized on this thread and must be uninitialized.
    let _com_guard = ComGuard(hr.is_ok());

    let voice = if hr.is_ok() {
        unsafe { CoCreateInstance::<_, ISpVoice>(&SpVoice, None, CLSCTX_ALL).ok() }
    } else {
        None
    };

    let mut voice_ready = false;
    let mut no_ja_until: Option<Instant> = None;
    let mut vv_err_until: Option<Instant> = None;
    let mut vv_rt: Option<tokio::runtime::Runtime> = None;
    let mut vv_client: Option<reqwest::Client> = None;
    let mut audio_stream: Option<(OutputStream, OutputStreamHandle)> = None;

    while let Ok(mut req) = rx.recv() {
        while let Ok(newer) = rx.try_recv() {
            req = newer;
        }
        if shutting_down.load(Ordering::Acquire) {
            break;
        }

        if !voice_ready && let Some(ref v) = voice {
            for tok in find_japanese_voice_tokens() {
                if unsafe { v.SetVoice(&tok) }.is_ok() {
                    voice_ready = true;
                    no_ja_until = None;
                    break;
                }
            }
        }

        if voicevox_enabled.load(Ordering::Acquire) {
            let chunks = chunk_tts_text(&req.text);
            if !chunks.is_empty() {
                let base_dir = data_dir
                    .lock()
                    .ok()
                    .and_then(|g| g.clone())
                    .unwrap_or_else(|| std::env::temp_dir().join("KotoJP_Data"));
                let cache_dir = base_dir.join("tts_cache");

                let mut cache_paths = Vec::with_capacity(chunks.len());
                let mut fetch_err: Option<String> = None;
                let mut wrote_any = false;
                for chunk in &chunks {
                    let cache_path = tts_cache_path(&cache_dir, chunk);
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
                        let (Some(rt), Some(client)) = (vv_rt.as_ref(), vv_client.as_ref()) else {
                            fetch_err =
                                Some("Không khởi tạo được kết nối nội bộ tới VOICEVOX.".into());
                            break;
                        };
                        if let Err(err) =
                            fetch_voicevox_wav_with_client(rt, client, chunk, &cache_path, false)
                        {
                            fetch_err = Some(err);
                            break;
                        }
                        wrote_any = true;
                    }
                    cache_paths.push(cache_path);
                }
                if wrote_any {
                    enforce_cache_cap(&cache_dir, MAX_TTS_CACHE_BYTES);
                }

                if fetch_err.is_none() {
                    vv_err_until = None;
                    if let Some(ref v) = voice {
                        unsafe {
                            let _ = v.Speak(
                                PCWSTR::null(),
                                (SPF_ASYNC.0 | SPF_PURGEBEFORESPEAK.0) as u32,
                                None,
                            );
                        }
                    }
                    match play_wavs_in_process(
                        &mut audio_stream,
                        &cache_paths,
                        req.rate,
                        &active_sink,
                    ) {
                        Ok(()) => continue,
                        Err(err) => fetch_err = Some(err),
                    }
                }

                if let Some(err) = fetch_err {
                    let should_notify = vv_err_until.is_none_or(|t| Instant::now() >= t);
                    if should_notify {
                        vv_err_until = Some(Instant::now() + Duration::from_secs(60));
                        let msg = if voice_ready {
                            format!("{err} Đang tạm dùng giọng Windows OneCore/SAPI.")
                        } else {
                            err
                        };
                        let _ = ev_tx.send(PlatformEvent::TtsNotice(msg));
                        let _ = sig_tx.try_send(());
                    }
                }
                if !voice_ready {
                    continue;
                }
            } else {
                continue;
            }
        }

        if !voice_ready {
            let should_notify = no_ja_until.is_none_or(|t| Instant::now() >= t);
            if should_notify {
                no_ja_until = Some(Instant::now() + Duration::from_secs(60));
                let _ = ev_tx.send(PlatformEvent::TtsNotice(
                    "Máy tính chưa cài gói giọng đọc tiếng Nhật. Hãy bấm \"Mở cài đặt giọng đọc\" để thêm tiếng Nhật, hoặc bật giọng đọc VOICEVOX nội bộ (127.0.0.1:50021) trong Thống kê.".into(),
                ));
                let _ = sig_tx.try_send(());
            }
            continue;
        }

        let Some(ref voice) = voice else {
            continue;
        };
        stop_active_sink(&active_sink);
        let sapi_rate = if req.rate < 0.85 { -3 } else { 0 };
        let wide: Vec<u16> = req.text.encode_utf16().chain(std::iter::once(0)).collect();
        let flags = (SPF_ASYNC.0 | SPF_PURGEBEFORESPEAK.0 | SPF_IS_NOT_XML.0) as u32;
        unsafe {
            let _ = voice.SetRate(sapi_rate);
            let _ = voice.Speak(PCWSTR(wide.as_ptr()), flags, None);
        }
    }

    stop_active_sink(&active_sink);
    if let Some(ref voice) = voice {
        unsafe {
            let _ = voice.Speak(
                PCWSTR::null(),
                (SPF_ASYNC.0 | SPF_PURGEBEFORESPEAK.0) as u32,
                None,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_and_percent_encode() {
        let long: String = "あ".repeat(150);
        let chunks = chunk_tts_text(&long);
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].chars().count(), MAX_TTS_CHUNK_CHARS);
        assert_eq!(chunks[1].chars().count(), 30);
        assert_eq!(chunks.concat(), long);

        let sentence_long = format!("{}。{}", "漢".repeat(80), "語".repeat(60));
        let s_chunks = chunk_tts_text(&sentence_long);
        assert_eq!(s_chunks.len(), 2);
        assert!(s_chunks[0].ends_with('。'));
        assert_eq!(s_chunks.concat(), sentence_long);

        assert_eq!(percent_encode_utf8("食べる"), "%E9%A3%9F%E3%81%B9%E3%82%8B");
        assert_eq!(percent_encode_utf8("a-b_c.d~1"), "a-b_c.d~1");
    }

    #[test]
    fn test_loopback_voicevox_url_guard() {
        assert!(is_loopback_voicevox_url("http://127.0.0.1:50021/version"));
        assert!(is_loopback_voicevox_url(
            "http://127.0.0.1:50021/audio_query?text=hi&speaker=2"
        ));
        assert!(!is_loopback_voicevox_url("https://example.com/audio_query"));
        assert!(!is_loopback_voicevox_url(
            "http://127.0.0.1:50021.evil.com/version"
        ));
    }

    #[test]
    fn test_cache_cap_evicts_oldest() {
        let dir = std::env::temp_dir().join(format!("kotojp_tts_cap_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let p1 = dir.join("old.wav");
        let p2 = dir.join("mid.mp3");
        let p3 = dir.join("new.wav");
        std::fs::write(&p1, vec![0u8; 40]).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(&p2, vec![0u8; 40]).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(&p3, vec![0u8; 40]).unwrap();

        enforce_cache_cap(&dir, 80);
        assert!(!p1.exists(), "oldest cache entry must be evicted");
        assert!(p2.exists());
        assert!(p3.exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_tts_cache_stats_and_clear() {
        let dir = std::env::temp_dir().join(format!("kotojp_tts_stats_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        assert_eq!(tts_cache_stats_in_dir(&dir), (0, 0));
        std::fs::write(dir.join("a.wav"), vec![1u8; 128]).unwrap();
        std::fs::write(dir.join("b.mp3"), vec![2u8; 256]).unwrap();
        std::fs::write(dir.join("b.wav.tmp.1"), vec![3u8; 16]).unwrap();
        std::fs::write(dir.join("keep.txt"), b"hello").unwrap();

        assert_eq!(tts_cache_stats_in_dir(&dir), (384, 2));
        clear_tts_cache_in_dir(&dir).unwrap();
        assert_eq!(tts_cache_stats_in_dir(&dir), (0, 0));
        assert!(!dir.join("b.wav.tmp.1").exists());
        assert!(dir.join("keep.txt").exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_online_fallback_defaults_off() {
        let handle = NativeTtsHandle::default();
        assert!(!handle.online_fallback.load(Ordering::Acquire));
        handle.set_online_fallback(true);
        assert!(handle.online_fallback.load(Ordering::Acquire));
    }

    #[test]
    fn test_no_powershell_in_tts_win() {
        let src = include_str!("tts_win.rs");
        // Split literal so this test itself does not trigger the check.
        let needle = ["power", "shell.exe"].concat();
        assert!(
            !src.to_ascii_lowercase().contains(&needle),
            "tts_win.rs must not invoke PowerShell for audio playback"
        );
    }

    #[test]
    fn test_no_google_speech_endpoint_in_tts_win() {
        let src = include_str!("tts_win.rs").to_ascii_lowercase();
        let host_needle = ["translate.", "google.com"].concat();
        let path_needle = ["translate_", "tts"].concat();
        assert!(
            !src.contains(&host_needle),
            "tts_win.rs must not reference Google Translate TTS host"
        );
        assert!(
            !src.contains(&path_needle),
            "tts_win.rs must not reference unofficial external TTS endpoint"
        );
    }
}
