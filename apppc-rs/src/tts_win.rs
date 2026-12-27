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

const MAX_ONLINE_TTS_CHARS: usize = 120;
const MAX_TTS_CACHE_BYTES: u64 = 100 * 1024 * 1024;
const MAX_TTS_CLIP_BYTES: usize = 2 * 1024 * 1024;
const ONLINE_TTS_TIMEOUT_SECS: u64 = 5;
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone)]
pub struct TtsRequest {
    pub text: String,
    pub rate: f32,
}

#[derive(Clone, Default)]
pub struct NativeTtsHandle {
    tx: Arc<Mutex<Option<mpsc::Sender<TtsRequest>>>>,
    shutting_down: Arc<AtomicBool>,
    online_fallback: Arc<AtomicBool>,
    data_dir: Arc<Mutex<Option<PathBuf>>>,
    active_sink: Arc<Mutex<Option<Sink>>>,
    prefetch_generation: Arc<AtomicU64>,
}

impl NativeTtsHandle {
    pub fn with_data_dir(data_dir: PathBuf) -> Self {
        Self {
            tx: Arc::new(Mutex::new(None)),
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
                if std::thread::Builder::new()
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
                    })
                    .is_err()
                {
                    let _ = ev_tx.send(PlatformEvent::TtsNotice(
                        "Không thể khởi tạo luồng phát âm thanh.".into(),
                    ));
                    let _ = sig_tx.try_send(());
                    return;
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
            let trimmed = truncate_tts_text(&raw);
            if trimmed.is_empty() {
                continue;
            }
            let digest = hex::encode(Sha256::digest(trimmed.as_bytes()));
            if seen.insert(digest.clone()) {
                unique.push((trimmed, cache_dir.join(format!("{digest}.mp3"))));
            }
        }

        let total = unique.len();
        if total == 0 {
            let _ = ev_tx_c.send(PlatformEvent::AudioPrefetchProgress {
                done: 0,
                total: 0,
                finished: true,
                message: "Không có mục từ mới cần tải âm thanh.".into(),
            });
            let _ = sig_tx_c.try_send(());
            return;
        }

        if std::thread::Builder::new()
            .name("kotojp-tts-prefetch".into())
            .spawn(move || {
                let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                else {
                    let _ = ev_tx_c.send(PlatformEvent::AudioPrefetchProgress {
                        done: 0,
                        total,
                        finished: true,
                        message: "Không thể khởi tạo runtime tải âm thanh.".into(),
                    });
                    let _ = sig_tx_c.try_send(());
                    return;
                };

                let mut done = 0usize;
                let mut failed = 0usize;
                for (text, cache_path) in unique {
                    if shutting_down.load(Ordering::Acquire)
                        || prefetch_gen.load(Ordering::Acquire) != generation
                    {
                        let _ = ev_tx_c.send(PlatformEvent::AudioPrefetchProgress {
                            done,
                            total,
                            finished: true,
                            message: format!("Đã hủy tải trước âm thanh ({done}/{total})."),
                        });
                        let _ = sig_tx_c.try_send(());
                        return;
                    }
                    if !cache_path.is_file()
                        && fetch_online_tts_mp3(&rt, &text, &cache_path).is_err()
                    {
                        failed += 1;
                    }
                    done += 1;
                    if done == total || done.is_multiple_of(5) {
                        let msg = if done == total {
                            if failed > 0 {
                                format!("Đã đệm {done}/{total} âm thanh ({failed} lỗi mạng).")
                            } else {
                                format!("Đã đệm xong {done}/{total} âm thanh ngoại tuyến.")
                            }
                        } else {
                            format!("Đang đệm âm thanh ngoại tuyến ({done}/{total})...")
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
                diagnostics::log_event(
                    "tts",
                    &format!("prefetch finished: total={total}, failed={failed}"),
                );
            })
            .is_err()
        {
            let _ = ev_tx.send(PlatformEvent::AudioPrefetchProgress {
                done: 0,
                total,
                finished: true,
                message: "Không thể tạo luồng tải trước âm thanh.".into(),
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
    }
}

/// Open Windows Speech settings (`ms-settings:speech`) without flashing a console window.
pub fn open_windows_speech_settings() {
    use std::os::windows::process::CommandExt;
    let _ = Command::new("cmd")
        .args(["/C", "start", "", "ms-settings:speech"])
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

fn truncate_tts_text(text: &str) -> String {
    text.trim()
        .chars()
        .take(MAX_ONLINE_TTS_CHARS)
        .collect::<String>()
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
    let digest = hex::encode(Sha256::digest(text.as_bytes()));
    cache_dir.join(format!("{digest}.mp3"))
}

pub fn tts_cache_stats_in_dir(cache_dir: &Path) -> (u64, usize) {
    let Ok(entries) = std::fs::read_dir(cache_dir) else {
        return (0, 0);
    };
    let mut total_bytes: u64 = 0;
    let mut count: usize = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("mp3"))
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
        if (name.ends_with(".mp3") || name.contains(".mp3.tmp")) && path.is_file() {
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
        if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("mp3"))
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

fn fetch_online_tts_mp3(
    rt: &tokio::runtime::Runtime,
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
    let url = format!(
        "https://translate.google.com/translate_tts?ie=UTF-8&tl=ja&client=tw-ob&q={encoded}"
    );

    let bytes = rt.block_on(async {
        let client = reqwest::Client::builder()
            .use_rustls_tls()
            .https_only(true)
            .connect_timeout(Duration::from_secs(ONLINE_TTS_TIMEOUT_SECS))
            .timeout(Duration::from_secs(ONLINE_TTS_TIMEOUT_SECS))
            .user_agent("Mozilla/5.0")
            .build()
            .map_err(|e| format!("Không khởi tạo được HTTP client cho TTS: {e}"))?;

        let resp = client
            .get(url)
            .send()
            .await
            .map_err(|_| "Không thể kết nối dịch vụ phát âm dự phòng.".to_string())?;
        if !resp.status().is_success() {
            return Err("Dịch vụ phát âm dự phòng tạm thời không phản hồi.".into());
        }
        if let Some(len) = resp.content_length()
            && len > MAX_TTS_CLIP_BYTES as u64
        {
            return Err("Tệp âm thanh dự phòng vượt quá giới hạn kích thước.".into());
        }
        let body = resp
            .bytes()
            .await
            .map_err(|_| "Lỗi đọc dữ liệu âm thanh dự phòng.".to_string())?;
        if body.is_empty() || body.len() > MAX_TTS_CLIP_BYTES {
            return Err("Dữ liệu âm thanh dự phòng không hợp lệ.".into());
        }
        Ok::<Vec<u8>, String>(body.to_vec())
    })?;

    let tmp_path = cache_path.with_extension(format!("mp3.tmp.{}", std::process::id()));
    std::fs::write(&tmp_path, &bytes).map_err(|e| format!("Không ghi được cache TTS: {e}"))?;
    if std::fs::rename(&tmp_path, cache_path).is_err() {
        let _ = std::fs::remove_file(&tmp_path);
        return Err("Không lưu được tệp âm thanh vào bộ nhớ đệm.".into());
    }
    enforce_cache_cap(cache_dir, MAX_TTS_CACHE_BYTES);
    Ok(())
}

fn play_mp3_in_process(
    stream_slot: &mut Option<(OutputStream, OutputStreamHandle)>,
    mp3_path: &Path,
    rate: f32,
    active_sink: &Arc<Mutex<Option<Sink>>>,
) -> Result<(), String> {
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

    let bytes = std::fs::read(mp3_path)
        .map_err(|e| format!("Không thể đọc tệp âm thanh trong bộ nhớ đệm: {e}"))?;
    let source = Decoder::new_mp3(Cursor::new(bytes))
        .map_err(|e| format!("Không thể giải mã âm thanh MP3: {e}"))?;
    let sink = Sink::try_new(handle)
        .map_err(|e| format!("Không thể tạo luồng phát âm thanh rodio: {e}"))?;
    sink.set_speed(rate.clamp(0.65, 1.25));
    sink.append(source);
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

fn find_japanese_voice_token() -> Option<windows::Win32::Media::Speech::ISpObjectToken> {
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
            if tokens.GetCount(&mut count).is_ok()
                && count > 0
                && let Ok(tok) = tokens.Item(0)
            {
                return Some(tok);
            }
        }
    }
    None
}

fn tts_worker_loop(
    rx: mpsc::Receiver<TtsRequest>,
    shutting_down: Arc<AtomicBool>,
    online_fallback: Arc<AtomicBool>,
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
    let mut online_err_until: Option<Instant> = None;
    let mut online_rt: Option<tokio::runtime::Runtime> = None;
    let mut audio_stream: Option<(OutputStream, OutputStreamHandle)> = None;

    while let Ok(mut req) = rx.recv() {
        while let Ok(newer) = rx.try_recv() {
            req = newer;
        }
        if shutting_down.load(Ordering::Acquire) {
            break;
        }

        if !voice_ready
            && let Some(ref v) = voice
            && let Some(tok) = find_japanese_voice_token()
            && unsafe { v.SetVoice(&tok) }.is_ok()
        {
            voice_ready = true;
            no_ja_until = None;
        }

        if !voice_ready {
            if online_fallback.load(Ordering::Acquire) {
                let text = truncate_tts_text(&req.text);
                if text.is_empty() {
                    continue;
                }
                let base_dir = data_dir
                    .lock()
                    .ok()
                    .and_then(|g| g.clone())
                    .unwrap_or_else(|| std::env::temp_dir().join("KotoJP_Data"));
                let cache_path = tts_cache_path(&base_dir.join("tts_cache"), &text);

                if !cache_path.is_file() {
                    if online_rt.is_none() {
                        online_rt = tokio::runtime::Builder::new_current_thread()
                            .enable_all()
                            .build()
                            .ok();
                    }
                    let Some(ref rt) = online_rt else {
                        continue;
                    };
                    if let Err(err) = fetch_online_tts_mp3(rt, &text, &cache_path) {
                        let should_notify = online_err_until.is_none_or(|t| Instant::now() >= t);
                        if should_notify {
                            online_err_until = Some(Instant::now() + Duration::from_secs(60));
                            let _ = ev_tx.send(PlatformEvent::TtsNotice(err));
                            let _ = sig_tx.try_send(());
                        }
                        continue;
                    }
                    online_err_until = None;
                }

                if let Err(err) =
                    play_mp3_in_process(&mut audio_stream, &cache_path, req.rate, &active_sink)
                {
                    let should_notify = online_err_until.is_none_or(|t| Instant::now() >= t);
                    if should_notify {
                        online_err_until = Some(Instant::now() + Duration::from_secs(60));
                        let _ = ev_tx.send(PlatformEvent::TtsNotice(err));
                        let _ = sig_tx.try_send(());
                    }
                }
                continue;
            }

            let should_notify = no_ja_until.is_none_or(|t| Instant::now() >= t);
            if should_notify {
                no_ja_until = Some(Instant::now() + Duration::from_secs(60));
                let _ = ev_tx.send(PlatformEvent::TtsNotice(
                    "Máy tính chưa cài gói giọng đọc tiếng Nhật. Hãy bấm \"Mở cài đặt giọng đọc\" để thêm tiếng Nhật, hoặc bật phát âm dự phòng qua mạng trong Thống kê.".into(),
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
    fn test_truncate_and_percent_encode() {
        let long: String = "あ".repeat(150);
        let tr = truncate_tts_text(&long);
        assert_eq!(tr.chars().count(), MAX_ONLINE_TTS_CHARS);
        assert_eq!(percent_encode_utf8("食べる"), "%E9%A3%9F%E3%81%B9%E3%82%8B");
        assert_eq!(percent_encode_utf8("a-b_c.d~1"), "a-b_c.d~1");
    }

    #[test]
    fn test_cache_cap_evicts_oldest() {
        let dir = std::env::temp_dir().join(format!("kotojp_tts_cap_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let p1 = dir.join("old.mp3");
        let p2 = dir.join("mid.mp3");
        let p3 = dir.join("new.mp3");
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
        std::fs::write(dir.join("a.mp3"), vec![1u8; 128]).unwrap();
        std::fs::write(dir.join("b.mp3"), vec![2u8; 256]).unwrap();
        std::fs::write(dir.join("b.mp3.tmp.1"), vec![3u8; 16]).unwrap();
        std::fs::write(dir.join("keep.txt"), b"hello").unwrap();

        assert_eq!(tts_cache_stats_in_dir(&dir), (384, 2));
        clear_tts_cache_in_dir(&dir).unwrap();
        assert_eq!(tts_cache_stats_in_dir(&dir), (0, 0));
        assert!(!dir.join("b.mp3.tmp.1").exists());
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
}
