use super::MIN_FREE_SPACE_BYTES;
#[cfg(any(not(target_os = "macos"), test))]
use super::verify::verify_pe_header;
#[cfg(any(not(target_os = "macos"), test))]
use super::{MAX_ZIP_ENTRIES, MAX_ZIP_EXTRACT_BYTES};
#[cfg(any(not(target_os = "macos"), test))]
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "macos"))]
use std::time::{Duration, Instant};

/// Remove leftover `.bak` executable and temporary update directories from prior self-updates.
pub fn cleanup_old_update_artifacts() {
    if let Ok(exe) = std::env::current_exe() {
        let bak_os = format!("{}.bak", exe.to_string_lossy());
        let bak_path = PathBuf::from(bak_os);
        if bak_path.exists() {
            let _ = std::fs::remove_file(&bak_path);
        }
    }
    let tmp_root = std::env::temp_dir();
    if let Ok(entries) = std::fs::read_dir(&tmp_root) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let s = name.to_string_lossy();
            if s == "kotojp-update" || s.starts_with("kotojp-update-") {
                let p = entry.path();
                if p.is_dir() {
                    let _ = std::fs::remove_dir_all(&p);
                }
            }
        }
    }
}

/// Create a fresh CSPRNG-named staging directory under `%TEMP%` to mitigate pre-creation/TOCTOU.
pub(super) fn create_staging_dir() -> Result<PathBuf, String> {
    use rand::RngCore;
    use rand::rngs::OsRng;

    let tmp_root = std::env::temp_dir();
    for _ in 0..8 {
        let mut nonce = [0u8; 16];
        OsRng.fill_bytes(&mut nonce);
        let dir = tmp_root.join(format!(
            "kotojp-update-{}",
            super::verify::hex_encode(&nonce)
        ));
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Không tạo được thư mục tạm cập nhật: {}", e)),
        }
    }
    Err("Không tạo được thư mục tạm cập nhật duy nhất.".into())
}

#[cfg(windows)]
fn available_disk_space(dir: &Path) -> Result<u64, String> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(
            lpDirectoryName: *const u16,
            lpFreeBytesAvailableToCaller: *mut u64,
            lpTotalNumberOfBytes: *mut u64,
            lpTotalNumberOfFreeBytes: *mut u64,
        ) -> i32;
    }

    let wide: Vec<u16> = dir
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut free_to_caller: u64 = 0;
    let mut total: u64 = 0;
    let mut total_free: u64 = 0;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_to_caller,
            &mut total,
            &mut total_free,
        )
    };
    if ok == 0 {
        return Err("Không kiểm tra được dung lượng ổ đĩa trống.".into());
    }
    Ok(free_to_caller)
}

#[cfg(target_os = "macos")]
fn available_disk_space(dir: &Path) -> Result<u64, String> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let c_path = CString::new(dir.as_os_str().as_bytes())
        .map_err(|_| "Đường dẫn kiểm tra dung lượng ổ đĩa không hợp lệ.".to_string())?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(c_path.as_ptr(), &mut stat) };
    if rc != 0 {
        return Err("Không kiểm tra được dung lượng ổ đĩa trống.".into());
    }
    Ok((stat.f_bavail as u64).saturating_mul(stat.f_frsize as u64))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn available_disk_space(_dir: &Path) -> Result<u64, String> {
    Ok(u64::MAX)
}

pub(super) fn check_disk_space(dir: &Path, asset_size: u64) -> Result<(), String> {
    let required = ((asset_size as f64) * 2.5) as u64;
    let required = required.max(MIN_FREE_SPACE_BYTES);
    let free = available_disk_space(dir)?;
    if free < required {
        let need_mb = required / (1024 * 1024);
        let free_mb = free / (1024 * 1024);
        return Err(format!(
            "Ổ đĩa không đủ dung lượng trống (cần {} MB, còn {} MB).",
            need_mb, free_mb
        ));
    }
    Ok(())
}

#[cfg(any(not(target_os = "macos"), test))]
pub(super) fn find_preferred_exe(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates
        .iter()
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("KotoJP.exe"))
        })
        .cloned()
        .or_else(|| candidates.first().cloned())
}

/// Safely extract a portable Windows `.zip` update package, blocking Zip-Slip and zip bombs.
#[cfg(any(not(target_os = "macos"), test))]
pub fn extract_windows_zip_safe(
    zip_path: &Path,
    extract_dir: &Path,
) -> Result<(PathBuf, Option<PathBuf>), String> {
    let file = std::fs::File::open(zip_path)
        .map_err(|e| format!("Không mở được gói ZIP cập nhật: {}", e))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|_| "Tệp ZIP tải về bị hỏng hoặc không đúng định dạng.".to_string())?;

    if archive.len() > MAX_ZIP_ENTRIES {
        return Err("Gói ZIP cập nhật chứa quá nhiều tệp không hợp lệ.".into());
    }

    std::fs::create_dir_all(extract_dir)
        .map_err(|e| format!("Không tạo được thư mục giải nén cập nhật: {}", e))?;

    let result: Result<(PathBuf, Option<PathBuf>), String> = (|| {
        let mut total_written: u64 = 0;
        let mut exe_candidates = Vec::new();
        let mut buf = [0u8; 32 * 1024];

        for idx in 0..archive.len() {
            let mut entry = archive
                .by_index(idx)
                .map_err(|e| format!("Lỗi đọc mục trong gói ZIP: {}", e))?;

            let raw_name = entry
                .name()
                .map_err(|e| format!("Tên mục trong gói ZIP không hợp lệ: {}", e))?
                .into_owned();
            if raw_name.starts_with('\\') || raw_name.starts_with('/') || raw_name.contains(':') {
                return Err("Gói ZIP chứa đường dẫn không an toàn.".into());
            }
            if entry.is_symlink()
                || entry
                    .unix_mode()
                    .is_some_and(|m| (m & 0o170000) == 0o120000)
            {
                return Err("Gói ZIP chứa liên kết tượng trưng (symlink) không an toàn.".into());
            }
            let Some(rel_path) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
                return Err(format!(
                    "Từ chối giải nén đường dẫn không an toàn (Zip-Slip): {}",
                    raw_name
                ));
            };
            if rel_path.is_absolute()
                || rel_path.components().any(|c| {
                    matches!(
                        c,
                        std::path::Component::ParentDir
                            | std::path::Component::RootDir
                            | std::path::Component::Prefix(_)
                    )
                })
            {
                return Err(format!(
                    "Từ chối giải nén đường dẫn không an toàn: {}",
                    raw_name
                ));
            }

            if entry.is_dir() {
                continue;
            }

            let dest = extract_dir.join(&rel_path);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Không tạo được thư mục giải nén: {}", e))?;
            }

            let mut out_file = std::fs::File::create(&dest)
                .map_err(|e| format!("Không thể ghi file giải nén {:?}: {}", rel_path, e))?;
            loop {
                let n = entry
                    .read(&mut buf)
                    .map_err(|e| format!("Lỗi giải nén dữ liệu ZIP: {}", e))?;
                if n == 0 {
                    break;
                }
                total_written = total_written.saturating_add(n as u64);
                if total_written > MAX_ZIP_EXTRACT_BYTES {
                    return Err("Dung lượng giải nén vượt quá giới hạn an toàn cho phép.".into());
                }
                out_file
                    .write_all(&buf[..n])
                    .map_err(|e| format!("Lỗi ghi đĩa khi giải nén ZIP: {}", e))?;
            }
            out_file
                .flush()
                .map_err(|e| format!("Lỗi hoàn tất giải nén ZIP: {}", e))?;

            if dest
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
            {
                exe_candidates.push(dest);
            }
        }

        let exe_path = find_preferred_exe(&exe_candidates)
            .ok_or_else(|| "Gói ZIP cập nhật không chứa file thực thi KotoJP.exe.".to_string())?;
        verify_pe_header(&exe_path)?;
        let companion_dir = exe_path.parent().map(|p| p.to_path_buf());
        Ok((exe_path, companion_dir))
    })();

    if result.is_err() {
        let _ = std::fs::remove_dir_all(extract_dir);
    }
    result
}

#[cfg(not(target_os = "macos"))]
pub(super) fn run_preflight_self_test(new_exe: &Path) -> Result<(), String> {
    let mut cmd = std::process::Command::new(new_exe);
    cmd.arg("--self-test")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }

    let mut child = cmd
        .spawn()
        .map_err(|_| "Không thể kiểm tra bản cập nhật mới.".to_string())?;

    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("Kiểm tra bản cập nhật bị quá thời gian. Vui lòng thử lại.".into());
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Không thể kiểm tra bản cập nhật mới.".into());
            }
        }
    };

    if !status.success() {
        return Err("Bản cập nhật chưa sẵn sàng để cài đặt. Vui lòng thử lại sau.".into());
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub(super) fn is_parent_writable(exe_path: &Path) -> bool {
    let Some(parent) = exe_path.parent() else {
        return false;
    };
    let probe = parent.join(format!(".kotojp_write_probe_{}", std::process::id()));
    if std::fs::write(&probe, b"ok").is_ok() {
        let _ = std::fs::remove_file(&probe);
        true
    } else {
        false
    }
}

#[cfg(windows)]
pub(super) fn spawn_atomic_swap_helper(
    update_dir: &Path,
    target_exe: &Path,
    new_exe: &Path,
    companion_dir: Option<&Path>,
    expected_sha256: &str,
    expected_signer_thumbprint: Option<&str>,
    needs_elevation: bool,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;

    let script_path = update_dir.join("apply-update.ps1");
    let script_content = r#"param(
    [Parameter(Mandatory=$true)][string]$TargetExe,
    [Parameter(Mandatory=$true)][string]$NewExe,
    [Parameter(Mandatory=$true)][int]$TargetPid,
    [Parameter(Mandatory=$true)][string]$ExpectedSha256,
    [string]$ExpectedSignerThumbprint = "",
    [string]$CompanionDir = ""
)
$ErrorActionPreference = "Stop"

function Test-UpdateFileIntegrity {
    param(
        [Parameter(Mandatory=$true)][string]$FilePath,
        [Parameter(Mandatory=$true)][string]$Sha256,
        [string]$SignerThumbprint = ""
    )
    if (-not (Test-Path -LiteralPath $FilePath)) {
        throw "Update executable is missing: $FilePath"
    }
    $actualHash = (Get-FileHash -LiteralPath $FilePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actualHash -ne $Sha256.Trim().ToLowerInvariant()) {
        throw "SHA-256 verification failed for update executable"
    }
    if (-not [string]::IsNullOrWhiteSpace($SignerThumbprint)) {
        $sig = Get-AuthenticodeSignature -LiteralPath $FilePath
        if ($sig.Status -ne 'Valid' -or -not $sig.SignerCertificate) {
            throw "Authenticode signature invalid for update executable"
        }
        $actualTp = $sig.SignerCertificate.Thumbprint.ToUpperInvariant()
        if ($actualTp -ne $SignerThumbprint.Trim().ToUpperInvariant()) {
            throw "Authenticode signer thumbprint mismatch"
        }
    }
}

$deadline = (Get-Date).AddSeconds(20)
while ((Get-Date) -lt $deadline) {
    if (-not (Get-Process -Id $TargetPid -ErrorAction SilentlyContinue)) { break }
    Start-Sleep -Milliseconds 250
}
Start-Sleep -Milliseconds 300
$bakExe = "$TargetExe.bak"
$stagedExe = "$TargetExe.new"
if (Test-Path -LiteralPath $bakExe) {
    Remove-Item -LiteralPath $bakExe -Force
}
if (Test-Path -LiteralPath $stagedExe) {
    Remove-Item -LiteralPath $stagedExe -Force
}
$movedOld = $false
$swappedNew = $false
$copiedCompanions = New-Object System.Collections.Generic.List[object]
try {
    # Re-verify SHA-256 (and Authenticode if signed) inside the elevated context right before copy.
    Test-UpdateFileIntegrity -FilePath $NewExe -Sha256 $ExpectedSha256 -SignerThumbprint $ExpectedSignerThumbprint
    # Stage onto the target volume first so final swap is a same-volume rename.
    Copy-Item -LiteralPath $NewExe -Destination $stagedExe -Force
    if (-not (Test-Path -LiteralPath $stagedExe) -or (Get-Item -LiteralPath $stagedExe).Length -le 0) {
        throw "Staged executable is missing or empty"
    }
    Test-UpdateFileIntegrity -FilePath $stagedExe -Sha256 $ExpectedSha256 -SignerThumbprint $ExpectedSignerThumbprint
    if (Test-Path -LiteralPath $TargetExe) {
        Move-Item -LiteralPath $TargetExe -Destination $bakExe -Force
        $movedOld = $true
    }
    Move-Item -LiteralPath $stagedExe -Destination $TargetExe -Force
    $swappedNew = $true
    if (-not [string]::IsNullOrWhiteSpace($CompanionDir) -and (Test-Path -LiteralPath $CompanionDir)) {
        $targetDir = Split-Path -Parent $TargetExe
        $compRoot = (Resolve-Path -LiteralPath $CompanionDir).Path.TrimEnd('\', '/')
        Get-ChildItem -LiteralPath $compRoot -Recurse -File | Where-Object {
            $ext = $_.Extension.ToLowerInvariant()
            ($ext -notin @('.exe', '.bak', '.db')) -and (-not $_.Name.EndsWith('.db-wal')) -and (-not $_.Name.EndsWith('.db-shm'))
        } | ForEach-Object {
            $rel = $_.FullName.Substring($compRoot.Length).TrimStart('\', '/')
            $dest = Join-Path $targetDir $rel
            $destParent = Split-Path -Parent $dest
            if (-not (Test-Path -LiteralPath $destParent)) {
                New-Item -ItemType Directory -Path $destParent -Force | Out-Null
            }
            $existed = Test-Path -LiteralPath $dest
            $compBak = "$dest.kotojp_bak"
            if ($existed) {
                if (Test-Path -LiteralPath $compBak) {
                    Remove-Item -LiteralPath $compBak -Force
                }
                Copy-Item -LiteralPath $dest -Destination $compBak -Force
            }
            $copiedCompanions.Add([PSCustomObject]@{ Dest = $dest; Bak = $compBak; Existed = $existed })
            Copy-Item -LiteralPath $_.FullName -Destination $dest -Force
        }
    }
    # Clean up companion backups and staging executable only after full success.
    foreach ($rec in $copiedCompanions) {
        if ($rec.Existed -and (Test-Path -LiteralPath $rec.Bak)) {
            Remove-Item -LiteralPath $rec.Bak -Force -ErrorAction SilentlyContinue
        }
    }
    Remove-Item -LiteralPath $NewExe -Force -ErrorAction SilentlyContinue
} catch {
    $errMsg = "$(Get-Date -Format o) ERROR: $($_.Exception.Message)`r`n"
    try {
        $targetDir = Split-Path -Parent $TargetExe
        $logPath = Join-Path $targetDir "update-apply.log"
        Add-Content -LiteralPath $logPath -Value $errMsg -Encoding UTF8 -ErrorAction Stop
    } catch {
        try {
            $fallbackLog = Join-Path $env:TEMP "kotojp-update-apply.log"
            Add-Content -LiteralPath $fallbackLog -Value $errMsg -Encoding UTF8 -ErrorAction SilentlyContinue
        } catch {}
    }
    for ($i = $copiedCompanions.Count - 1; $i -ge 0; $i--) {
        $rec = $copiedCompanions[$i]
        try {
            if ($rec.Existed -and (Test-Path -LiteralPath $rec.Bak)) {
                Move-Item -LiteralPath $rec.Bak -Destination $rec.Dest -Force
            } elseif (-not $rec.Existed -and (Test-Path -LiteralPath $rec.Dest)) {
                Remove-Item -LiteralPath $rec.Dest -Force
            }
        } catch {}
    }
    if ($movedOld -and (Test-Path -LiteralPath $bakExe)) {
        if ($swappedNew -and (Test-Path -LiteralPath $TargetExe)) {
            Remove-Item -LiteralPath $TargetExe -Force -ErrorAction SilentlyContinue
        }
        Move-Item -LiteralPath $bakExe -Destination $TargetExe -Force -ErrorAction SilentlyContinue
    }
    Remove-Item -LiteralPath $stagedExe -Force -ErrorAction SilentlyContinue
    if (Test-Path -LiteralPath $TargetExe) {
        Start-Process -FilePath "explorer.exe" -ArgumentList ('"' + $TargetExe + '"')
    }
    exit 1
}
# Relaunch KotoJP outside rollback try/catch so a relaunch error never reverts a valid update.
if (Test-Path -LiteralPath $TargetExe) {
    Start-Process -FilePath "explorer.exe" -ArgumentList ('"' + $TargetExe + '"')
}
"#;
    std::fs::write(&script_path, script_content)
        .map_err(|e| format!("Không thể tạo script cập nhật: {}", e))?;

    let pid_str = std::process::id().to_string();
    let sha_str = expected_sha256.trim().to_ascii_lowercase();
    let tp_str = expected_signer_thumbprint
        .unwrap_or_default()
        .trim()
        .to_ascii_uppercase();
    let comp_str = companion_dir
        .map(|p| {
            let s = p.to_string_lossy().to_string();
            if s.len() > 3 {
                s.trim_end_matches(['\\', '/']).to_string()
            } else {
                s
            }
        })
        .unwrap_or_default();
    if needs_elevation {
        // Pass every path/hash strictly via environment variables & quote with [char]34 so spaces
        // in paths (e.g. C:\Program Files\...) never split or break PowerShell parsing.
        let ps_elevate = "\
$q = [char]34; \
$argStr = \"-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File $q$($env:KOTOJP_UPD_SCRIPT)$q -TargetExe $q$($env:KOTOJP_UPD_TARGET)$q -NewExe $q$($env:KOTOJP_UPD_NEW)$q -TargetPid $($env:KOTOJP_UPD_PID) -ExpectedSha256 $q$($env:KOTOJP_UPD_SHA)$q -ExpectedSignerThumbprint $q$($env:KOTOJP_UPD_TP)$q -CompanionDir $q$($env:KOTOJP_UPD_COMP)$q\"; \
try { Start-Process -FilePath 'powershell.exe' -ArgumentList $argStr -Verb RunAs -ErrorAction Stop | Out-Null } catch { exit 1223 }";
        let status = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                ps_elevate,
            ])
            .env("KOTOJP_UPD_SCRIPT", &script_path)
            .env("KOTOJP_UPD_TARGET", target_exe)
            .env("KOTOJP_UPD_NEW", new_exe)
            .env("KOTOJP_UPD_PID", &pid_str)
            .env("KOTOJP_UPD_SHA", &sha_str)
            .env("KOTOJP_UPD_TP", &tp_str)
            .env("KOTOJP_UPD_COMP", &comp_str)
            .creation_flags(0x08000000)
            .status()
            .map_err(|_| "Không thể khởi chạy trình cài đặt bản cập nhật.".to_string())?;
        if !status.success() {
            return Err("Bạn chưa cấp quyền cài đặt nên quá trình cập nhật đã dừng lại.".into());
        }
    } else {
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-File",
                &script_path.to_string_lossy(),
                "-TargetExe",
                &target_exe.to_string_lossy(),
                "-NewExe",
                &new_exe.to_string_lossy(),
                "-TargetPid",
                &pid_str,
                "-ExpectedSha256",
                &sha_str,
                "-ExpectedSignerThumbprint",
                &tp_str,
                "-CompanionDir",
                &comp_str,
            ])
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| format!("Không thể khởi chạy tiến trình cập nhật: {}", e))?;
    }
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos")))]
pub(super) fn spawn_atomic_swap_helper(
    _update_dir: &Path,
    _target_exe: &Path,
    _new_exe: &Path,
    _companion_dir: Option<&Path>,
    _expected_sha256: &str,
    _expected_signer_thumbprint: Option<&str>,
    _needs_elevation: bool,
) -> Result<(), String> {
    Err("Tự động cài đặt bản cập nhật chỉ hỗ trợ trên Windows.".into())
}
