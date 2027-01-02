mod apply;
pub(crate) mod verify;

pub use apply::cleanup_old_update_artifacts;
#[cfg(target_os = "macos")]
use apply::{check_disk_space, create_staging_dir};
#[cfg(not(target_os = "macos"))]
use apply::{
    check_disk_space, create_staging_dir, extract_windows_zip_safe, is_parent_writable,
    run_preflight_self_test, spawn_atomic_swap_helper,
};
use verify::{
    build_http_client, fetch_signed_manifest_and_sig, is_newer_version, read_api_text_bounded,
    validate_https_github_url, verify_ed25519_signature, verify_filename,
};
#[cfg(not(target_os = "macos"))]
use verify::{verify_authenticode_if_current_signed, verify_pe_header};

use futures_util::StreamExt;
use kotojp_core::KotoJpCore;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::Write;
#[cfg(not(target_os = "macos"))]
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub(super) type ShutdownHook = Arc<dyn Fn() + Send + Sync>;
pub(super) static SHUTDOWN_HOOK: OnceLock<ShutdownHook> = OnceLock::new();

pub fn register_shutdown_hook(hook: impl Fn() + Send + Sync + 'static) {
    let _ = SHUTDOWN_HOOK.set(Arc::new(hook));
}

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GITHUB_REPO: &str = env!("KOTOJP_GITHUB_REPO");
pub const UPDATE_PUBLIC_KEY_B64: &str = env!("KOTOJP_UPDATE_PUBKEY");

pub(super) const MAX_API_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
pub(super) const MAX_MANIFEST_BYTES: usize = 512 * 1024;
pub(super) const MAX_SIG_BYTES: usize = 4 * 1024;
pub(super) const MIN_FREE_SPACE_BYTES: u64 = 50 * 1024 * 1024;
#[cfg(any(not(target_os = "macos"), test))]
pub(super) const MAX_ZIP_EXTRACT_BYTES: u64 = 256 * 1024 * 1024;
#[cfg(any(not(target_os = "macos"), test))]
pub(super) const MAX_ZIP_ENTRIES: usize = 256;

#[derive(Debug, Clone)]
pub struct UpdateCheckResult {
    pub up_to_date: bool,
    pub current_version: String,
    pub latest_version: String,
    pub size_bytes: u64,
    pub release_notes: String,
    pub verified: bool,
}

#[derive(Debug, Clone)]
pub struct UpdateProgressEvent {
    pub stage: String,
    pub downloaded: u64,
    pub total: u64,
    pub percent: u8,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReleaseManifest {
    pub schema_version: u32,
    pub app: String,
    pub repo: String,
    pub version: String,
    pub tag: String,
    #[serde(default)]
    pub release_notes: String,
    #[serde(default)]
    pub windows: Option<AssetManifest>,
    #[serde(default)]
    pub windows_installer: Option<AssetManifest>,
    #[serde(default)]
    pub macos_dmg: Option<AssetManifest>,
    #[serde(default)]
    pub macos_arm64: Option<AssetManifest>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssetManifest {
    pub filename: String,
    pub size: u64,
    pub sha256: String,
    pub download_url: String,
    #[serde(default)]
    pub exe_sha256: Option<String>,
    #[serde(default)]
    pub arch: Option<String>,
}

pub type WindowsAssetManifest = AssetManifest;

#[derive(Debug, Clone)]
pub struct VerifiedUpdate {
    pub version: String,
    pub filename: String,
    pub size: u64,
    pub sha256: String,
    pub exe_sha256: Option<String>,
    pub download_url: String,
}

pub(super) fn select_platform_asset_for<'a>(
    manifest: &'a ReleaseManifest,
    os: &str,
    arch: &str,
) -> Result<&'a AssetManifest, String> {
    match (os, arch) {
        ("macos", "aarch64") => manifest
            .macos_arm64
            .as_ref()
            .or_else(|| {
                manifest
                    .macos_dmg
                    .as_ref()
                    .filter(|a| matches!(a.arch.as_deref(), Some("universal" | "arm64")))
            })
            .ok_or_else(|| {
                "Bản phát hành này chưa có gói cập nhật macOS Apple Silicon (arm64).".to_string()
            }),
        ("macos", "x86_64") => manifest
            .macos_dmg
            .as_ref()
            .filter(|a| !matches!(a.arch.as_deref(), Some("arm64")))
            .ok_or_else(|| "Bản phát hành này chưa có gói cập nhật macOS Intel (x64).".to_string()),
        ("macos", _) => Err("Kiến trúc macOS không được hỗ trợ.".to_string()),
        ("windows", _) => manifest
            .windows
            .as_ref()
            .ok_or_else(|| "Bản phát hành này chưa có gói cập nhật cho Windows.".to_string()),
        _ => Err("Nền tảng này chưa hỗ trợ tự động cập nhật.".to_string()),
    }
}

fn select_platform_asset(manifest: &ReleaseManifest) -> Result<&AssetManifest, String> {
    select_platform_asset_for(manifest, std::env::consts::OS, std::env::consts::ARCH)
}

#[derive(Debug, Deserialize)]
pub(super) struct GithubReleaseAsset {
    pub(super) name: String,
    pub(super) browser_download_url: String,
    pub(super) size: u64,
}

#[derive(Debug, Deserialize)]
pub(super) struct GithubReleasePayload {
    pub(super) tag_name: String,
    #[serde(default)]
    pub(super) body: String,
    #[serde(default)]
    pub(super) assets: Vec<GithubReleaseAsset>,
}

#[derive(Default)]
pub(super) struct CachedUpdaterData {
    pub(super) etag: Option<String>,
    pub(super) cached_release_json: Option<String>,
    pub(super) verified_update: Option<VerifiedUpdate>,
}

#[derive(Default)]
pub struct UpdaterState {
    pub(super) inner: Mutex<CachedUpdaterData>,
    pub(super) in_flight: AtomicBool,
}

pub async fn check_for_update(state: &UpdaterState) -> Result<UpdateCheckResult, String> {
    let client = build_http_client(GITHUB_REPO)?;
    let api_url = format!(
        "https://api.github.com/repos/{}/releases/latest",
        GITHUB_REPO
    );
    let parsed_api = validate_https_github_url(&api_url, GITHUB_REPO)?;

    let (prev_etag, prev_body) = {
        let guard = state
            .inner
            .lock()
            .map_err(|_| "Lỗi trạng thái bộ nhớ kiểm tra cập nhật.".to_string())?;
        (guard.etag.clone(), guard.cached_release_json.clone())
    };

    let mut req = client
        .get(parsed_api)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(etag) = &prev_etag {
        req = req.header("If-None-Match", etag);
    }

    let resp = req.send().await.map_err(|e| {
        if e.is_timeout() {
            "Kết nối bị quá thời gian. Vui lòng thử lại.".to_string()
        } else {
            "Không thể kiểm tra cập nhật. Hãy kiểm tra kết nối mạng.".to_string()
        }
    })?;

    let status = resp.status().as_u16();
    let new_etag = resp
        .headers()
        .get(reqwest::header::ETAG)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let release_json_str = if status == 304 {
        prev_body.ok_or_else(|| "Chưa có dữ liệu cập nhật. Vui lòng thử lại.".to_string())?
    } else if status == 404 {
        return Err("Chưa có bản cập nhật mới nào.".into());
    } else if status == 403 || status == 429 {
        return Err("Máy chủ đang bận, vui lòng thử lại sau ít phút.".into());
    } else if !(200..300).contains(&status) {
        return Err("Không thể kiểm tra cập nhật lúc này. Vui lòng thử lại sau.".into());
    } else {
        read_api_text_bounded(resp).await?
    };

    let release: GithubReleasePayload = serde_json::from_str(&release_json_str)
        .map_err(|_| "Thông tin bản cập nhật không hợp lệ.".to_string())?;

    let (manifest_bytes, sig_bytes) =
        fetch_signed_manifest_and_sig(&client, &release, GITHUB_REPO).await?;
    let sig_str = String::from_utf8(sig_bytes)
        .map_err(|_| "Thông tin xác thực bản cập nhật không hợp lệ.".to_string())?;

    verify_ed25519_signature(&manifest_bytes, &sig_str, UPDATE_PUBLIC_KEY_B64)?;

    let manifest: ReleaseManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|_| "Thông tin bản cập nhật không hợp lệ.".to_string())?;

    if manifest.schema_version != 1 {
        return Err("Định dạng bản cập nhật không được hỗ trợ.".into());
    }
    if !manifest.app.eq_ignore_ascii_case("KotoJP") {
        return Err("Bản cập nhật không thuộc ứng dụng KotoJP.".into());
    }

    if !manifest.repo.eq_ignore_ascii_case(GITHUB_REPO) {
        return Err("Nguồn bản cập nhật không hợp lệ.".into());
    }
    if manifest.tag != release.tag_name {
        return Err("Thông tin phiên bản mới không đồng nhất. Vui lòng thử lại sau.".into());
    }

    let asset = select_platform_asset(&manifest)?.clone();

    let _ = validate_https_github_url(&asset.download_url, GITHUB_REPO)?;
    if asset.sha256.len() != 64 || !asset.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Thông tin kiểm tra an toàn bản cập nhật không hợp lệ.".into());
    }

    let release_asset = release
        .assets
        .iter()
        .find(|a| a.name == asset.filename)
        .ok_or_else(|| "Chưa tìm thấy tệp cập nhật cho nền tảng này.".to_string())?;
    if release_asset.size != asset.size {
        return Err("Thông tin tệp cập nhật không đồng nhất. Vui lòng thử lại sau.".into());
    }

    if let Ok(mut guard) = state.inner.lock() {
        if let Some(et) = new_etag {
            guard.etag = Some(et);
        }
        guard.cached_release_json = Some(release_json_str);
    }

    let newer = is_newer_version(&manifest.version, CURRENT_VERSION)?;
    let notes = if !manifest.release_notes.trim().is_empty() {
        manifest.release_notes.trim().to_string()
    } else {
        release.body.trim().to_string()
    };

    if !newer {
        if let Ok(mut guard) = state.inner.lock() {
            guard.verified_update = None;
        }
        return Ok(UpdateCheckResult {
            up_to_date: true,
            current_version: CURRENT_VERSION.to_string(),
            latest_version: manifest.version,
            size_bytes: asset.size,
            release_notes: notes,
            verified: true,
        });
    }

    let exe_sha256 = match &asset.exe_sha256 {
        Some(raw) => {
            let clean = raw.trim().to_ascii_lowercase();
            if clean.len() != 64 || !clean.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err("Thông tin kiểm tra an toàn EXE cập nhật không hợp lệ.".into());
            }
            Some(clean)
        }
        None => None,
    };

    let verified = VerifiedUpdate {
        version: manifest.version.clone(),
        filename: asset.filename,
        size: asset.size,
        sha256: asset.sha256.to_ascii_lowercase(),
        exe_sha256,
        download_url: asset.download_url,
    };
    if let Ok(mut guard) = state.inner.lock() {
        guard.verified_update = Some(verified);
    }

    Ok(UpdateCheckResult {
        up_to_date: false,
        current_version: CURRENT_VERSION.to_string(),
        latest_version: manifest.version,
        size_bytes: asset.size,
        release_notes: notes,
        verified: true,
    })
}

fn emit_progress(
    on_progress: &Arc<dyn Fn(UpdateProgressEvent) + Send + Sync>,
    stage: &str,
    downloaded: u64,
    total: u64,
    message: impl Into<String>,
) {
    let percent = if total > 0 {
        ((downloaded as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as u8
    } else {
        0
    };
    on_progress(UpdateProgressEvent {
        stage: stage.to_string(),
        downloaded,
        total,
        percent,
        message: message.into(),
    });
}

struct InFlightGuard<'a>(&'a AtomicBool);
impl Drop for InFlightGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

pub async fn download_and_apply_update(
    _core: Arc<KotoJpCore>,
    updater: &UpdaterState,
    on_progress: Arc<dyn Fn(UpdateProgressEvent) + Send + Sync>,
) -> Result<(), String> {
    if updater
        .in_flight
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Err("Đang có một tiến trình cập nhật khác đang chạy.".into());
    }
    let _in_flight_guard = InFlightGuard(&updater.in_flight);

    let update = {
        let guard = updater
            .inner
            .lock()
            .map_err(|_| "Lỗi trạng thái bộ nhớ cập nhật.".to_string())?;
        guard
            .verified_update
            .clone()
            .ok_or_else(|| "Vui lòng kiểm tra phiên bản mới trước khi cập nhật.".to_string())?
    };

    if !is_newer_version(&update.version, CURRENT_VERSION)? {
        return Err("Bạn đang sử dụng phiên bản mới nhất rồi.".into());
    }

    // Strict allowlist validation on manifest filename (defense in depth).
    verify_filename(&update.filename)?;

    let update_dir = create_staging_dir()?;

    check_disk_space(&update_dir, update.size)?;
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        check_disk_space(parent, update.size)?;
    }

    let part_path = update_dir.join(format!("{}.part", update.filename));
    let final_new_path = update_dir.join(&update.filename);

    let client = build_http_client(GITHUB_REPO)?;
    let parsed_url = validate_https_github_url(&update.download_url, GITHUB_REPO)?;

    emit_progress(
        &on_progress,
        "downloading",
        0,
        update.size,
        format!("Đang tải phiên bản v{}...", update.version),
    );

    let resp = client
        .get(parsed_url)
        .send()
        .await
        .map_err(|_| "Không thể tải bản cập nhật. Hãy kiểm tra kết nối mạng.".to_string())?;
    if !resp.status().is_success() {
        return Err("Không thể tải bản cập nhật lúc này. Vui lòng thử lại sau.".into());
    }

    let mut file =
        std::fs::File::create(&part_path).map_err(|e| format!("Không thể ghi file tạm: {}", e))?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut last_emit: u64 = 0;
    let mut stream = resp.bytes_stream();

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res.map_err(|e| {
            let _ = std::fs::remove_file(&part_path);
            format!("Kết nối bị gián đoạn khi đang tải: {}", e)
        })?;
        file.write_all(&chunk).map_err(|e| {
            let _ = std::fs::remove_file(&part_path);
            format!("Lỗi ghi đĩa khi đang tải: {}", e)
        })?;
        hasher.update(&chunk);
        downloaded += chunk.len() as u64;

        if downloaded > update.size {
            let _ = std::fs::remove_file(&part_path);
            return Err("Tệp cập nhật không hợp lệ. Vui lòng thử lại sau.".into());
        }

        if downloaded - last_emit >= 64 * 1024 || downloaded == update.size {
            last_emit = downloaded;
            emit_progress(
                &on_progress,
                "downloading",
                downloaded,
                update.size,
                format!("Đang tải v{}...", update.version),
            );
        }
    }
    file.flush()
        .map_err(|e| format!("Lỗi hoàn tất ghi file: {}", e))?;
    drop(file);

    emit_progress(
        &on_progress,
        "verifying",
        update.size,
        update.size,
        "Đang kiểm tra độ an toàn của bản cập nhật...",
    );

    if downloaded != update.size {
        let _ = std::fs::remove_file(&part_path);
        return Err("Tải bản cập nhật bị thiếu dữ liệu. Vui lòng thử lại.".into());
    }

    let actual_sha = verify::hex_encode(&hasher.finalize());
    if actual_sha != update.sha256 {
        let _ = std::fs::remove_file(&part_path);
        return Err("Tệp tải về không an toàn hoặc bị lỗi. Đã hủy cài đặt.".into());
    }

    #[cfg(target_os = "macos")]
    {
        if !update.filename.to_ascii_lowercase().ends_with(".dmg") {
            let _ = std::fs::remove_file(&part_path);
            return Err("Gói cập nhật macOS không đúng định dạng .dmg.".into());
        }
        if final_new_path.exists() {
            let _ = std::fs::remove_file(&final_new_path);
        }
        std::fs::rename(&part_path, &final_new_path)
            .map_err(|e| format!("Không thể chuẩn bị tệp DMG mới: {}", e))?;
        emit_progress(
            &on_progress,
            "installing",
            update.size,
            update.size,
            "Đã xác minh SHA-256. Đang mở gói cài đặt macOS (.dmg)...",
        );
        std::process::Command::new("open")
            .arg(&final_new_path)
            .spawn()
            .map_err(|e| format!("Không thể mở tệp cài đặt .dmg: {}", e))?;
        Ok(())
    }

    #[cfg(not(target_os = "macos"))]
    {
        let (final_new_exe, companion_dir, is_zip_package): (PathBuf, Option<PathBuf>, bool) =
            if update.filename.to_ascii_lowercase().ends_with(".zip") {
                let zip_path = update_dir.join(&update.filename);
                if zip_path.exists() {
                    let _ = std::fs::remove_file(&zip_path);
                }
                std::fs::rename(&part_path, &zip_path)
                    .map_err(|e| format!("Không thể chuẩn bị gói ZIP mới: {}", e))?;
                let extract_dir = update_dir.join("extracted");
                let (exe_p, comp_dir) = extract_windows_zip_safe(&zip_path, &extract_dir)?;
                let _ = std::fs::remove_file(&zip_path);
                (exe_p, comp_dir, true)
            } else {
                if let Err(err) = verify_pe_header(&part_path) {
                    let _ = std::fs::remove_file(&part_path);
                    return Err(err);
                }
                if final_new_path.exists() {
                    let _ = std::fs::remove_file(&final_new_path);
                }
                std::fs::rename(&part_path, &final_new_path)
                    .map_err(|e| format!("Không thể chuẩn bị file thực thi mới: {}", e))?;
                (final_new_path, None, false)
            };

        // Compute the actual EXE SHA-256 after extracting the verified ZIP so apply-update.ps1
        // compares EXE-to-EXE instead of EXE-to-ZIP (which always failed and silently rolled back).
        let target_exe_sha256 = if is_zip_package {
            let (_, actual_exe_sha) =
                verify::sha256_file_hex(&final_new_exe).inspect_err(|_| {
                    let _ = std::fs::remove_dir_all(&update_dir);
                })?;
            if let Some(expected_manifest_exe_sha) = &update.exe_sha256
                && actual_exe_sha != *expected_manifest_exe_sha
            {
                let _ = std::fs::remove_dir_all(&update_dir);
                return Err(
                    "Mã kiểm tra của KotoJP.exe bên trong gói ZIP không khớp manifest. Đã hủy cài đặt."
                        .into(),
                );
            }
            actual_exe_sha
        } else {
            update.sha256.clone()
        };

        let current_exe = std::env::current_exe()
            .map_err(|e| format!("Không xác định được đường dẫn ứng dụng hiện tại: {}", e))?;

        let expected_signer_thumbprint =
            match verify_authenticode_if_current_signed(&current_exe, &final_new_exe) {
                Ok(tp) => tp,
                Err(err) => {
                    let _ = std::fs::remove_dir_all(&update_dir);
                    return Err(err);
                }
            };

        emit_progress(
            &on_progress,
            "testing",
            update.size,
            update.size,
            "Đang kiểm tra khởi chạy an toàn...",
        );

        if let Err(err) = run_preflight_self_test(&final_new_exe) {
            let _ = std::fs::remove_dir_all(&update_dir);
            return Err(err);
        }

        emit_progress(
            &on_progress,
            "installing",
            update.size,
            update.size,
            "Đang cài đặt và khởi động lại KotoJP...",
        );

        let needs_elevation = !is_parent_writable(&current_exe);
        spawn_atomic_swap_helper(
            &update_dir,
            &current_exe,
            &final_new_exe,
            companion_dir.as_deref(),
            &target_exe_sha256,
            expected_signer_thumbprint.as_deref(),
            needs_elevation,
        )?;
        if let Some(hook) = SHUTDOWN_HOOK.get() {
            hook();
        }
        std::process::exit(0);
    }
}
