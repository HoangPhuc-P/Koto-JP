use super::{
    CURRENT_VERSION, GithubReleasePayload, MAX_API_RESPONSE_BYTES, MAX_MANIFEST_BYTES,
    MAX_SIG_BYTES, ReleaseManifest,
};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use ed25519_dalek::{Signature, VerifyingKey};
use futures_util::StreamExt;
use reqwest::redirect::Policy;
use sha2::{Digest, Sha256};
#[cfg(any(not(target_os = "macos"), test))]
use std::io::{Read, Seek, SeekFrom};
#[cfg(any(not(target_os = "macos"), test))]
use std::path::Path;
use std::time::Duration;
#[cfg(windows)]
use std::time::Instant;

pub fn validate_https_github_url(url_str: &str, repo: &str) -> Result<reqwest::Url, String> {
    let parsed = reqwest::Url::parse(url_str.trim())
        .map_err(|_| "URL tải bản cập nhật không hợp lệ.".to_string())?;
    if parsed.scheme() != "https" {
        return Err("Chỉ cho phép kết nối an toàn khi cập nhật.".to_string());
    }
    let host = parsed
        .host_str()
        .map(|h| h.to_ascii_lowercase())
        .ok_or_else(|| "URL cập nhật thiếu tên miền.".to_string())?;

    let allowed = matches!(
        host.as_str(),
        "api.github.com"
            | "github.com"
            | "raw.githubusercontent.com"
            | "objects.githubusercontent.com"
            | "release-assets.githubusercontent.com"
            | "github-releases.githubusercontent.com"
    );
    if !allowed {
        return Err(format!("Từ chối tên miền không tin cậy: {}", host));
    }

    let lower_path = parsed.path().to_ascii_lowercase();
    if parsed.username() != "" || parsed.password().is_some() {
        return Err("Từ chối URL chứa thông tin xác thực không hợp lệ.".into());
    }
    if let Some(port) = parsed.port()
        && port != 443
    {
        return Err("Chỉ cho phép cổng HTTPS 443.".into());
    }
    if lower_path.contains("..")
        || lower_path.contains("%2e")
        || lower_path.contains("%2f")
        || lower_path.contains("%5c")
    {
        return Err("Từ chối đường dẫn chứa ký tự điều hướng không an toàn.".into());
    }

    if host == "api.github.com" {
        let expected_prefix = format!("/repos/{}/", repo.to_ascii_lowercase());
        if !lower_path.starts_with(&expected_prefix) {
            return Err(
                "Đường dẫn API trên api.github.com không thuộc repo phát hành chính thức.".into(),
            );
        }
    } else if host == "github.com" {
        let expected_prefix = format!("/{}/releases/download/", repo.to_ascii_lowercase());
        if !lower_path.starts_with(&expected_prefix) {
            return Err(
                "Đường dẫn tải trên github.com không thuộc repo phát hành chính thức.".into(),
            );
        }
    } else if host == "raw.githubusercontent.com" {
        let expected_prefix = format!("/{}/updater-metadata/", repo.to_ascii_lowercase());
        if !lower_path.starts_with(&expected_prefix) {
            return Err(
                "Đường dẫn metadata trên raw.githubusercontent.com không thuộc nhánh updater-metadata chính thức.".into(),
            );
        }
    }

    Ok(parsed)
}

pub fn verify_ed25519_signature(
    message: &[u8],
    sig_b64: &str,
    pubkey_b64: &str,
) -> Result<(), String> {
    let pub_bytes = BASE64
        .decode(pubkey_b64.trim())
        .map_err(|_| "Thông tin xác thực bản cập nhật không hợp lệ.".to_string())?;
    let pub_arr: [u8; 32] = pub_bytes
        .try_into()
        .map_err(|_| "Thông tin xác thực bản cập nhật không hợp lệ.".to_string())?;
    let verifying_key = VerifyingKey::from_bytes(&pub_arr)
        .map_err(|_| "Không thể kiểm tra an toàn bản cập nhật.".to_string())?;

    let sig_bytes = BASE64
        .decode(sig_b64.trim())
        .map_err(|_| "Thông tin xác thực bản cập nhật không hợp lệ.".to_string())?;
    let sig_arr: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| "Thông tin xác thực bản cập nhật không hợp lệ.".to_string())?;
    let signature = Signature::from_bytes(&sig_arr);

    verifying_key
        .verify_strict(message, &signature)
        .map_err(|_| "Bản cập nhật không an toàn hoặc đã bị thay đổi. Đã hủy cài đặt.".to_string())
}

pub(crate) fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub(crate) fn verify_filename(name: &str) -> Result<(), String> {
    let err = || "Tệp cập nhật không hợp lệ. Vui lòng thử lại sau.".to_string();
    if name.is_empty() || name.len() > 128 {
        return Err(err());
    }
    if name.starts_with('.') || name.ends_with('.') || name.ends_with(' ') || name.contains("..") {
        return Err(err());
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(err());
    }
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    let is_reserved = matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    );
    if is_reserved {
        return Err(err());
    }
    Ok(())
}

pub(super) async fn read_response_bounded(
    resp: reqwest::Response,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    if let Some(len) = resp.content_length()
        && len > max_bytes as u64
    {
        return Err("Thông tin bản cập nhật vượt quá giới hạn kích thước.".into());
    }
    let mut out = Vec::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res
            .map_err(|_| "Không thể đọc thông tin bản cập nhật. Vui lòng thử lại.".to_string())?;
        if out.len().saturating_add(chunk.len()) > max_bytes {
            return Err("Thông tin bản cập nhật vượt quá giới hạn kích thước.".into());
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

pub(super) async fn read_api_text_bounded(resp: reqwest::Response) -> Result<String, String> {
    let bytes = read_response_bounded(resp, MAX_API_RESPONSE_BYTES).await?;
    String::from_utf8(bytes).map_err(|_| "Thông tin bản cập nhật không hợp lệ.".to_string())
}

fn parse_semver_triple(raw: &str) -> Option<[u64; 3]> {
    let clean = raw.trim();
    let clean = clean.strip_prefix('v').unwrap_or(clean);
    let clean = clean.strip_prefix('V').unwrap_or(clean);
    let mut it = clean.split('.');
    let mut nums = [0u64; 3];
    for slot in &mut nums {
        let part = it.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *slot = part.parse::<u64>().ok()?;
    }
    it.next().is_none().then_some(nums)
}

pub fn is_newer_version(remote: &str, current: &str) -> Result<bool, String> {
    let r = parse_semver_triple(remote)
        .ok_or_else(|| format!("Phiên bản từ xa không hợp lệ: {}", remote))?;
    let c = parse_semver_triple(current)
        .ok_or_else(|| format!("Phiên bản hiện tại không hợp lệ: {}", current))?;
    Ok(r > c)
}

pub fn sha256_file_hex(path: &Path) -> Result<(u64, String), String> {
    let mut file = std::fs::File::open(path)
        .map_err(|e| format!("Không mở được file để kiểm tra SHA-256: {}", e))?;
    let mut hasher = Sha256::new();
    let mut total: u64 = 0;
    let mut buf = [0u8; 16 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Lỗi đọc file khi tính SHA-256: {}", e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((total, hex_encode(&hasher.finalize())))
}

#[cfg(any(not(target_os = "macos"), test))]
pub fn verify_pe_header(path: &Path) -> Result<(), String> {
    let mut file = std::fs::File::open(path)
        .map_err(|_| "Không thể mở tệp cập nhật vừa tải về.".to_string())?;
    let mut dos = [0u8; 64];
    file.read_exact(&mut dos)
        .map_err(|_| "Tệp cập nhật tải về bị lỗi hoặc không đầy đủ.".to_string())?;
    if &dos[0..2] != b"MZ" {
        return Err("Tệp tải về không phải ứng dụng Windows hợp lệ.".into());
    }
    let pe_offset = u32::from_le_bytes([dos[0x3c], dos[0x3d], dos[0x3e], dos[0x3f]]) as u64;
    file.seek(SeekFrom::Start(pe_offset))
        .map_err(|_| "Tệp cập nhật tải về bị lỗi.".to_string())?;
    let mut pe_sig = [0u8; 4];
    file.read_exact(&mut pe_sig)
        .map_err(|_| "Tệp cập nhật tải về bị lỗi.".to_string())?;
    if &pe_sig != b"PE\0\0" {
        return Err("Tệp tải về không phải ứng dụng Windows hợp lệ.".into());
    }
    Ok(())
}

pub(super) fn build_http_client(repo: &str) -> Result<reqwest::Client, String> {
    let repo_owned = repo.to_string();
    let redirect_policy = Policy::custom(move |attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("Không thể kết nối tới máy chủ cập nhật. Vui lòng thử lại.");
        }
        match validate_https_github_url(attempt.url().as_str(), &repo_owned) {
            Ok(_) => attempt.follow(),
            Err(err) => attempt.error(err),
        }
    });

    reqwest::Client::builder()
        .use_rustls_tls()
        .https_only(true)
        .redirect(redirect_policy)
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(60))
        .user_agent(format!("KotoJP-Desktop/{}", CURRENT_VERSION))
        .build()
        .map_err(|e| format!("Không thể khởi tạo HTTP client: {}", e))
}

pub(super) async fn download_small_asset(
    client: &reqwest::Client,
    url: &str,
    repo: &str,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    let parsed = validate_https_github_url(url, repo)?;
    let resp = client.get(parsed).send().await.map_err(|_| {
        "Không thể tải thông tin bản cập nhật. Hãy kiểm tra kết nối mạng.".to_string()
    })?;

    if !resp.status().is_success() {
        return Err("Không thể tải thông tin bản cập nhật lúc này. Vui lòng thử lại sau.".into());
    }

    read_response_bounded(resp, max_bytes).await
}

pub(super) async fn fetch_signed_manifest_and_sig(
    client: &reqwest::Client,
    release: &GithubReleasePayload,
    repo: &str,
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let tag = &release.tag_name;
    let raw_base = format!(
        "https://raw.githubusercontent.com/{}/updater-metadata",
        repo
    );
    let candidate_pairs = [
        (
            format!("{}/releases/{}/manifest.json", raw_base, tag),
            format!("{}/releases/{}/manifest.json.sig", raw_base, tag),
        ),
        (
            format!("{}/latest/manifest.json", raw_base),
            format!("{}/latest/manifest.json.sig", raw_base),
        ),
    ];

    for (m_url, s_url) in candidate_pairs {
        if let (Ok(m_bytes), Ok(s_bytes)) = (
            download_small_asset(client, &m_url, repo, MAX_MANIFEST_BYTES).await,
            download_small_asset(client, &s_url, repo, MAX_SIG_BYTES).await,
        ) {
            // Only accept metadata whose tag matches the current GitHub release.
            if let Ok(parsed) = serde_json::from_slice::<ReleaseManifest>(&m_bytes)
                && parsed.tag == *tag
            {
                return Ok((m_bytes, s_bytes));
            }
        }
    }

    // Legacy fallback: read from Release assets when updating from an older release format.
    let manifest_asset = release
        .assets
        .iter()
        .find(|a| a.name == "manifest.json")
        .ok_or_else(|| "Bản cập nhật mới chưa sẵn sàng. Vui lòng thử lại sau.".to_string())?;
    let sig_asset = release
        .assets
        .iter()
        .find(|a| a.name == "manifest.json.sig")
        .ok_or_else(|| "Bản cập nhật mới chưa sẵn sàng. Vui lòng thử lại sau.".to_string())?;

    let m_bytes = download_small_asset(
        client,
        &manifest_asset.browser_download_url,
        repo,
        MAX_MANIFEST_BYTES,
    )
    .await?;
    let s_bytes =
        download_small_asset(client, &sig_asset.browser_download_url, repo, MAX_SIG_BYTES).await?;
    Ok((m_bytes, s_bytes))
}

#[cfg(windows)]
const AUTHENTICODE_TIMEOUT: Duration = Duration::from_secs(15);

#[cfg(windows)]
fn get_authenticode_info(path: &Path) -> Option<(String, String)> {
    use std::io::Read as _;
    use std::os::windows::process::CommandExt;
    use std::process::Stdio;

    let ps = "$sig = Get-AuthenticodeSignature -LiteralPath $env:KOTOJP_CHECK_EXE; \
$tp = if ($sig.SignerCertificate) { $sig.SignerCertificate.Thumbprint } else { '' }; \
Write-Output \"$($sig.Status)|$tp\"";
    let mut child = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps])
        .env("KOTOJP_CHECK_EXE", path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(0x08000000)
        .spawn()
        .ok()?;

    let deadline = Instant::now() + AUTHENTICODE_TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    if !status.success() {
        return None;
    }
    let mut buf = Vec::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.by_ref().take(4096).read_to_end(&mut buf);
    }
    let raw = String::from_utf8_lossy(&buf).trim().to_string();
    let (st, tp) = raw.split_once('|')?;
    Some((st.trim().to_string(), tp.trim().to_ascii_uppercase()))
}

#[cfg(windows)]
pub(super) fn verify_authenticode_if_current_signed(
    current_exe: &Path,
    new_exe: &Path,
) -> Result<Option<String>, String> {
    if let Some((cur_status, cur_thumbprint)) = get_authenticode_info(current_exe)
        && cur_status == "Valid"
    {
        if cur_thumbprint.is_empty() {
            return Err("Không đọc được chứng chỉ ký của bản hiện tại. Đã hủy cài đặt.".into());
        }
        let Some((new_status, new_thumbprint)) = get_authenticode_info(new_exe) else {
            return Err("Không xác minh được chữ ký của bản cập nhật. Đã hủy cài đặt.".into());
        };
        if new_status != "Valid" || !new_thumbprint.eq_ignore_ascii_case(&cur_thumbprint) {
            return Err(
                "Chữ ký hoặc nhà phát hành của bản cập nhật không khớp. Đã hủy cài đặt.".into(),
            );
        }
        return Ok(Some(cur_thumbprint));
    }
    Ok(None)
}

#[cfg(not(any(windows, target_os = "macos")))]
pub(super) fn verify_authenticode_if_current_signed(
    _current_exe: &Path,
    _new_exe: &Path,
) -> Result<Option<String>, String> {
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::super::apply::extract_windows_zip_safe;
    use super::super::*;
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn test_https_github_url_allowlist() {
        assert!(
            validate_https_github_url(
                "https://api.github.com/repos/HoangPhuc-P/Koto-JP/releases/latest",
                "HoangPhuc-P/Koto-JP"
            )
            .is_ok()
        );
        assert!(validate_https_github_url(
            "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v2.7.0/KotoJP-windows-x64.zip",
            "HoangPhuc-P/Koto-JP"
        )
        .is_ok());
        assert!(validate_https_github_url(
            "https://raw.githubusercontent.com/HoangPhuc-P/Koto-JP/updater-metadata/latest/manifest.json",
            "HoangPhuc-P/Koto-JP"
        )
        .is_ok());
        assert!(
            validate_https_github_url(
                "https://raw.githubusercontent.com/HoangPhuc-P/Koto-JP/main/manifest.json",
                "HoangPhuc-P/Koto-JP"
            )
            .is_err()
        );
        assert!(validate_https_github_url(
            "https://raw.githubusercontent.com/other/repo/updater-metadata/latest/manifest.json",
            "HoangPhuc-P/Koto-JP"
        )
        .is_err());
        assert!(validate_https_github_url(
            "https://objects.githubusercontent.com/github-production-release-asset-123/asset.exe",
            "HoangPhuc-P/Koto-JP"
        )
        .is_ok());
        assert!(
            validate_https_github_url(
                "https://release-assets.githubusercontent.com/asset.exe",
                "HoangPhuc-P/Koto-JP"
            )
            .is_ok()
        );
        assert!(
            validate_https_github_url(
                "https://release-assets.githubusercontent.com/github-production-release-asset/1495820924/a4f7832a?sp=r&sv=2018-11-09&rsct=application%2Foctet-stream&sig=LZnVCE0%2F%2FQ%3D&jwt=eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJwYXRoIjoicmVsZWFzZWFzc2V0In0.sig",
                "HoangPhuc-P/Koto-JP"
            )
            .is_ok()
        );
        assert!(
            validate_https_github_url(
                "https://github-releases.githubusercontent.com/1495820924/asset?response-content-type=application%2Foctet-stream",
                "HoangPhuc-P/Koto-JP"
            )
            .is_ok()
        );
        assert!(
            validate_https_github_url(
                "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v4.5.0/sub%2fevil.zip",
                "HoangPhuc-P/Koto-JP"
            )
            .is_err()
        );

        assert!(
            validate_https_github_url(
                "http://github.com/HoangPhuc-P/Koto-JP/releases/download/v2.4.0/a.exe",
                "HoangPhuc-P/Koto-JP"
            )
            .is_err()
        );
        assert!(
            validate_https_github_url("https://evil.example.com/KotoJP.exe", "HoangPhuc-P/Koto-JP")
                .is_err()
        );
        assert!(
            validate_https_github_url(
                "https://github.com/other/repo/releases/download/v1.0.0/KotoJP.exe",
                "HoangPhuc-P/Koto-JP"
            )
            .is_err()
        );
        assert!(
            validate_https_github_url(
                "https://api.github.com/repos/other/repo/releases/latest",
                "HoangPhuc-P/Koto-JP"
            )
            .is_err()
        );
        assert!(
            validate_https_github_url(
                "https://github.com/HoangPhuc-P/Koto-JP/releases/download/../../other/repo/a.zip",
                "HoangPhuc-P/Koto-JP"
            )
            .is_err()
        );
        assert!(
            validate_https_github_url(
                "https://user:pass@api.github.com/repos/HoangPhuc-P/Koto-JP/releases/latest",
                "HoangPhuc-P/Koto-JP"
            )
            .is_err()
        );
        assert!(
            validate_https_github_url(
                "https://api.github.com:8443/repos/HoangPhuc-P/Koto-JP/releases/latest",
                "HoangPhuc-P/Koto-JP"
            )
            .is_err()
        );
    }

    #[test]
    fn test_ed25519_sign_and_tamper_rejection() {
        let seed = [7u8; 32];
        let signing_key = SigningKey::from_bytes(&seed);
        let pub_b64 = BASE64.encode(signing_key.verifying_key().to_bytes());
        let msg = b"{\"version\":\"2.4.0\"}";
        let sig_b64 = BASE64.encode(signing_key.sign(msg).to_bytes());

        assert!(verify_ed25519_signature(msg, &sig_b64, &pub_b64).is_ok());
        assert!(verify_ed25519_signature(b"{\"version\":\"2.4.1\"}", &sig_b64, &pub_b64).is_err());
        assert!(verify_ed25519_signature(msg, "invalid-b64", &pub_b64).is_err());
    }

    #[test]
    fn test_semver_anti_downgrade() {
        assert!(is_newer_version("2.4.1", "2.4.0").unwrap());
        assert!(is_newer_version("v2.5.0", "2.4.0").unwrap());
        assert!(!is_newer_version("2.4.0", "2.4.0").unwrap());
        assert!(!is_newer_version("2.3.9", "2.4.0").unwrap());
        assert!(is_newer_version("invalid", "2.4.0").is_err());
    }

    #[test]
    fn test_sha256_and_manifest_parsing() {
        let tmp = std::env::temp_dir().join(format!("kotojp_upd_test_{}.bin", std::process::id()));
        std::fs::write(&tmp, b"hello-kotojp").unwrap();
        let (size, digest) = sha256_file_hex(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(size, 12);
        assert_eq!(digest.len(), 64);

        let json = r#"{
          "schema_version": 1,
          "app": "KotoJP",
          "repo": "HoangPhuc-P/Koto-JP",
          "version": "2.5.0",
          "tag": "v2.5.0",
          "release_notes": "Bug fixes",
          "windows": {
            "filename": "KotoJP-windows-x64.exe",
            "size": 12345,
            "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "download_url": "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v2.5.0/KotoJP-windows-x64.exe"
          }
        }"#;
        let parsed: ReleaseManifest = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.version, "2.5.0");
        assert_eq!(parsed.windows.unwrap().filename, "KotoJP-windows-x64.exe");
        assert!(parsed.macos_dmg.is_none());
        assert!(parsed.macos_arm64.is_none());
        assert!(parsed.windows_installer.is_none());

        let v5_json = r#"{
          "schema_version": 1,
          "app": "KotoJP",
          "repo": "HoangPhuc-P/Koto-JP",
          "version": "5.0.0",
          "tag": "v5.0.0",
          "release_notes": "Cross-platform v5",
          "windows": {
            "filename": "KotoJP-windows-x64.zip",
            "size": 100,
            "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "download_url": "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v5.0.0/KotoJP-windows-x64.zip"
          },
          "windows_installer": {
            "filename": "KotoJP-Setup-5.0.0.exe",
            "size": 200,
            "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "download_url": "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v5.0.0/KotoJP-Setup-5.0.0.exe"
          },
          "macos_dmg": {
            "filename": "KotoJP-macos-x64.dmg",
            "size": 300,
            "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "download_url": "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v5.0.0/KotoJP-macos-x64.dmg"
          },
          "macos_arm64": {
            "filename": "KotoJP-macos-arm64.dmg",
            "size": 301,
            "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "download_url": "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v5.0.0/KotoJP-macos-arm64.dmg"
          }
        }"#;
        let v5: ReleaseManifest = serde_json::from_str(v5_json).unwrap();
        assert_eq!(
            v5.windows_installer.unwrap().filename,
            "KotoJP-Setup-5.0.0.exe"
        );
        assert_eq!(v5.macos_dmg.unwrap().filename, "KotoJP-macos-x64.dmg");
        assert_eq!(v5.macos_arm64.unwrap().filename, "KotoJP-macos-arm64.dmg");
    }

    #[test]
    fn test_verify_filename_allowlist() {
        assert!(verify_filename("KotoJP-windows-x64.zip").is_ok());
        assert!(verify_filename("KotoJP_Setup_5.0.0.exe").is_ok());
        assert!(verify_filename("KotoJP-macos-arm64.dmg").is_ok());

        for bad in [
            "",
            ".hidden",
            "trailing.",
            "trailing ",
            "../evil.exe",
            "dir/evil.exe",
            "dir\\evil.exe",
            "foo.exe:stream",
            "bad name.exe",
            "bad\0.exe",
            "CON.exe",
            "nul",
            "COM1.zip",
            "a..b.exe",
        ] {
            assert!(
                verify_filename(bad).is_err(),
                "expected rejection for {bad:?}"
            );
        }
    }

    #[test]
    fn test_select_platform_asset_macos_exact_arch() {
        let make_asset = |filename: &str, arch: Option<&str>| AssetManifest {
            filename: filename.into(),
            size: 100,
            sha256: "0".repeat(64),
            download_url: "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v5/a".into(),
            exe_sha256: None,
            arch: arch.map(|s| s.to_string()),
        };
        let arm_only = ReleaseManifest {
            schema_version: 1,
            app: "KotoJP".into(),
            repo: "HoangPhuc-P/Koto-JP".into(),
            version: "5.0.0".into(),
            tag: "v5.0.0".into(),
            release_notes: String::new(),
            windows: None,
            windows_installer: None,
            macos_dmg: None,
            macos_arm64: Some(make_asset("KotoJP-macos-arm64.dmg", Some("arm64"))),
        };
        assert_eq!(
            select_platform_asset_for(&arm_only, "macos", "aarch64")
                .unwrap()
                .filename,
            "KotoJP-macos-arm64.dmg"
        );
        assert!(
            select_platform_asset_for(&arm_only, "macos", "x86_64").is_err(),
            "x86_64 macOS must not silently fall back to arm64 asset"
        );

        let x64_only = ReleaseManifest {
            macos_dmg: Some(make_asset("KotoJP-macos-x64.dmg", Some("x64"))),
            macos_arm64: None,
            ..arm_only.clone()
        };
        assert_eq!(
            select_platform_asset_for(&x64_only, "macos", "x86_64")
                .unwrap()
                .filename,
            "KotoJP-macos-x64.dmg"
        );
        assert!(
            select_platform_asset_for(&x64_only, "macos", "aarch64").is_err(),
            "aarch64 macOS must not silently fall back to x64 asset"
        );

        let universal = ReleaseManifest {
            macos_dmg: Some(make_asset("KotoJP-macos.dmg", Some("universal"))),
            macos_arm64: None,
            ..arm_only
        };
        assert_eq!(
            select_platform_asset_for(&universal, "macos", "aarch64")
                .unwrap()
                .filename,
            "KotoJP-macos.dmg"
        );
        assert_eq!(
            select_platform_asset_for(&universal, "macos", "x86_64")
                .unwrap()
                .filename,
            "KotoJP-macos.dmg"
        );
    }

    #[test]
    fn test_embedded_config_present() {
        assert_eq!(GITHUB_REPO, "HoangPhuc-P/Koto-JP");
        let decoded = BASE64.decode(UPDATE_PUBLIC_KEY_B64.trim()).unwrap();
        assert_eq!(decoded.len(), 32);
    }

    #[test]
    fn test_extract_windows_zip_safe_and_blocks_zip_slip() {
        use zip::write::SimpleFileOptions;

        let tmp = std::env::temp_dir().join(format!("kotojp_zip_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let mut pe_stub = vec![0u8; 128];
        pe_stub[0] = b'M';
        pe_stub[1] = b'Z';
        pe_stub[0x3c] = 64;
        pe_stub[64..68].copy_from_slice(b"PE\0\0");

        let ok_zip = tmp.join("ok.zip");
        {
            let f = std::fs::File::create(&ok_zip).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            zw.start_file("KotoJP/KotoJP.exe", SimpleFileOptions::default())
                .unwrap();
            zw.write_all(&pe_stub).unwrap();
            zw.start_file("KotoJP/HuongDanSuDung.txt", SimpleFileOptions::default())
                .unwrap();
            zw.write_all(b"Huong dan nhanh").unwrap();
            zw.finish().unwrap();
        }
        let extract_ok = tmp.join("out_ok");
        let (exe_p, comp_dir) = extract_windows_zip_safe(&ok_zip, &extract_ok).unwrap();
        assert!(exe_p.is_file());
        assert_eq!(exe_p.file_name().unwrap(), "KotoJP.exe");
        assert!(comp_dir.unwrap().join("HuongDanSuDung.txt").is_file());

        // Regression: extracted EXE SHA-256 MUST be computed independently from outer ZIP SHA-256.
        let (_, zip_sha) = sha256_file_hex(&ok_zip).unwrap();
        let (_, exe_sha) = sha256_file_hex(&exe_p).unwrap();
        assert_eq!(exe_sha.len(), 64);
        assert_ne!(exe_sha, zip_sha);

        let evil_zip = tmp.join("evil.zip");
        {
            let f = std::fs::File::create(&evil_zip).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            zw.start_file("../evil.exe", SimpleFileOptions::default())
                .unwrap();
            zw.write_all(&pe_stub).unwrap();
            zw.finish().unwrap();
        }
        assert!(extract_windows_zip_safe(&evil_zip, &tmp.join("out_evil")).is_err());
        assert!(
            !tmp.join("out_evil").exists(),
            "failed extraction must clean up extract_dir"
        );

        let ads_zip = tmp.join("ads.zip");
        {
            let f = std::fs::File::create(&ads_zip).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            zw.start_file("KotoJP/foo.exe:bar", SimpleFileOptions::default())
                .unwrap();
            zw.write_all(&pe_stub).unwrap();
            zw.finish().unwrap();
        }
        assert!(extract_windows_zip_safe(&ads_zip, &tmp.join("out_ads")).is_err());

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
