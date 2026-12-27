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

/// Remove leftover `.bak` executable and temporary update directory from a prior self-update.
pub fn cleanup_old_update_artifacts() {
    if let Ok(exe) = std::env::current_exe() {
        let bak_os = format!("{}.bak", exe.to_string_lossy());
        let bak_path = PathBuf::from(bak_os);
        if bak_path.exists() {
            let _ = std::fs::remove_file(&bak_path);
        }
    }
    let tmp_dir = std::env::temp_dir().join("kotojp-update");
    if tmp_dir.exists() {
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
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

            let raw_name = entry.name().to_string();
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
    needs_elevation: bool,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;

    let script_path = update_dir.join("apply-update.ps1");
    let script_content = r#"param(
    [Parameter(Mandatory=$true)][string]$TargetExe,
    [Parameter(Mandatory=$true)][string]$NewExe,
    [Parameter(Mandatory=$true)][int]$TargetPid,
    [string]$CompanionDir = ""
)
$ErrorActionPreference = "Stop"
$deadline = (Get-Date).AddSeconds(20)
while ((Get-Date) -lt $deadline) {
    if (-not (Get-Process -Id $TargetPid -ErrorAction SilentlyContinue)) { break }
    Start-Sleep -Milliseconds 250
}
Start-Sleep -Milliseconds 300
$bakExe = "$TargetExe.bak"
if (Test-Path -LiteralPath $bakExe) {
    Remove-Item -LiteralPath $bakExe -Force -ErrorAction SilentlyContinue
}
$movedOld = $false
try {
    if (Test-Path -LiteralPath $TargetExe) {
        Move-Item -LiteralPath $TargetExe -Destination $bakExe -Force
        $movedOld = $true
    }
    Move-Item -LiteralPath $NewExe -Destination $TargetExe -Force
    if (-not [string]::IsNullOrWhiteSpace($CompanionDir) -and (Test-Path -LiteralPath $CompanionDir)) {
        $targetDir = Split-Path -Parent $TargetExe
        Get-ChildItem -LiteralPath $CompanionDir -File -ErrorAction SilentlyContinue | Where-Object {
            $_.Extension -notin @('.exe', '.bak', '.db')
        } | ForEach-Object {
            Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $targetDir $_.Name) -Force -ErrorAction SilentlyContinue
        }
    }
    # Relaunch KotoJP non-elevated when possible via explorer.exe
    if (Test-Path -LiteralPath $TargetExe) {
        Start-Process -FilePath "explorer.exe" -ArgumentList ('"' + $TargetExe + '"')
    }
} catch {
    if ($movedOld -and (Test-Path -LiteralPath $bakExe) -and -not (Test-Path -LiteralPath $TargetExe)) {
        Move-Item -LiteralPath $bakExe -Destination $TargetExe -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $TargetExe) {
        Start-Process -FilePath "explorer.exe" -ArgumentList ('"' + $TargetExe + '"')
    }
    exit 1
}
"#;
    std::fs::write(&script_path, script_content)
        .map_err(|e| format!("Không thể tạo script cập nhật: {}", e))?;

    let pid_str = std::process::id().to_string();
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
        // Pass every path strictly via environment variables & quote with [char]34 so spaces in
        // paths (e.g. C:\Program Files\...) never split or break PowerShell parsing.
        let ps_elevate = "\
$q = [char]34; \
$argStr = \"-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File $q$($env:KOTOJP_UPD_SCRIPT)$q -TargetExe $q$($env:KOTOJP_UPD_TARGET)$q -NewExe $q$($env:KOTOJP_UPD_NEW)$q -TargetPid $($env:KOTOJP_UPD_PID) -CompanionDir $q$($env:KOTOJP_UPD_COMP)$q\"; \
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
    _needs_elevation: bool,
) -> Result<(), String> {
    Err("Tự động cài đặt bản cập nhật chỉ hỗ trợ trên Windows.".into())
}
