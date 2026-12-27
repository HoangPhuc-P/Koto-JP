use kotojp_ui::platform::PlatformEvent;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant, SystemTime};

const MAX_ONLINE_TTS_CHARS: usize = 120;
const MAX_TTS_CACHE_BYTES: u64 = 50 * 1024 * 1024;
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
    active_player: Arc<Mutex<Option<Child>>>,
}

impl NativeTtsHandle {
    pub fn with_data_dir(data_dir: PathBuf) -> Self {
        Self {
            tx: Arc::new(Mutex::new(None)),
            shutting_down: Arc::new(AtomicBool::new(false)),
            online_fallback: Arc::new(AtomicBool::new(false)),
            data_dir: Arc::new(Mutex::new(Some(data_dir))),
            active_player: Arc::new(Mutex::new(None)),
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
                let active_player = Arc::clone(&self.active_player);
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
                            active_player,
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

    pub fn shutdown(&self) {
        self.shutting_down.store(true, Ordering::Release);
        if let Ok(mut guard) = self.tx.lock() {
            guard.take();
        }
        stop_active_player(&self.active_player);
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

fn stop_active_player(slot: &Arc<Mutex<Option<Child>>>) {
    if let Ok(mut guard) = slot.lock()
        && let Some(mut child) = guard.take()
    {
        let _ = child.kill();
        let _ = child.wait();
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
                    .unwrap()
                    .to_ascii_uppercase(),
            );
            out.push(
                char::from_digit(lo as u32, 16)
                    .unwrap()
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

fn spawn_play_mp3(
    mp3_path: &Path,
    rate: f32,
    active_player: &Arc<Mutex<Option<Child>>>,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    stop_active_player(active_player);

    // Path is passed exclusively via environment variable to avoid any shell/script injection.
    let speed = if rate < 0.85 { "0.75" } else { "1.0" };
    let script = r#"
$path = $env:KOTOJP_TTS_FILE
$speed = [double]$env:KOTOJP_TTS_SPEED
if (-not (Test-Path -LiteralPath $path)) { exit 1 }
try {
    Add-Type -AssemblyName PresentationCore -ErrorAction Stop
    $mp = New-Object System.Windows.Media.MediaPlayer
    $mp.Open([Uri]::new($path))
    $waited = 0
    while (-not $mp.NaturalDuration.HasTimeSpan -and $waited -lt 25) {
        Start-Sleep -Milliseconds 100
        $waited++
    }
    $mp.SpeedRatio = $speed
    $mp.Play()
    if ($mp.NaturalDuration.HasTimeSpan) {
        $ms = [int]($mp.NaturalDuration.TimeSpan.TotalMilliseconds / $speed) + 250
        Start-Sleep -Milliseconds ([Math]::Min([Math]::Max($ms, 500), 15000))
    } else {
        Start-Sleep -Milliseconds 2500
    }
    $mp.Close()
} catch {
    $wmp = New-Object -ComObject WMPlayer.OCX
    $wmp.settings.rate = $speed
    $wmp.URL = $path
    Start-Sleep -Milliseconds 3500
    $wmp.controls.stop()
}
"#;

    let child = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            script,
        ])
        .env("KOTOJP_TTS_FILE", mp3_path)
        .env("KOTOJP_TTS_SPEED", speed)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Không thể phát âm thanh dự phòng: {e}"))?;

    if let Ok(mut guard) = active_player.lock() {
        *guard = Some(child);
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

    let categories = [
        SPCAT_VOICES,
        w!("HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Speech_OneCore\\Voices"),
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
    active_player: Arc<Mutex<Option<Child>>>,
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

                let _ = spawn_play_mp3(&cache_path, req.rate, &active_player);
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
        stop_active_player(&active_player);
        let sapi_rate = if req.rate < 0.85 { -3 } else { 0 };
        let wide: Vec<u16> = req.text.encode_utf16().chain(std::iter::once(0)).collect();
        let flags = (SPF_ASYNC.0 | SPF_PURGEBEFORESPEAK.0 | SPF_IS_NOT_XML.0) as u32;
        unsafe {
            let _ = voice.SetRate(sapi_rate);
            let _ = voice.Speak(PCWSTR(wide.as_ptr()), flags, None);
        }
    }

    stop_active_player(&active_player);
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
    fn test_online_fallback_defaults_off() {
        let handle = NativeTtsHandle::default();
        assert!(!handle.online_fallback.load(Ordering::Acquire));
        handle.set_online_fallback(true);
        assert!(handle.online_fallback.load(Ordering::Acquire));
    }
}
