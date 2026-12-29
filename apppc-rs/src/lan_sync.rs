use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use kotojp_core::KotoJpCore;
use kotojp_ui::platform::{LanSyncSessionInfo, PlatformEvent};
use qrcode::QrCode;
use rand::rngs::OsRng;
use rand::{Rng, RngCore};
use rcgen::{CertificateParams, DnType, KeyPair, SanType};
use rustls::ServerConfig;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use sha2::{Digest, Sha256};
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, watch};
use tokio_rustls::TlsAcceptor;

const MAX_SYNC_BODY_BYTES: usize = 16 * 1024 * 1024;
const SESSION_TIMEOUT_SECS: u64 = 180;
const MAX_CONCURRENT_CONNS: usize = 4;
const MAX_FAILED_PINS: usize = 5;
const HEADER_READ_TIMEOUT: Duration = Duration::from_secs(10);
const BODY_READ_TIMEOUT: Duration = Duration::from_secs(30);
const ERROR_EVENT_COOLDOWN_MS: u64 = 2000;

#[derive(Default)]
pub struct LanSyncHandle {
    cancel_tx: Mutex<Option<watch::Sender<bool>>>,
    generation: Arc<AtomicU64>,
}

impl LanSyncHandle {
    pub fn stop(&self) {
        self.generation.fetch_add(1, Ordering::AcqRel);
        if let Ok(mut guard) = self.cancel_tx.lock()
            && let Some(tx) = guard.take()
        {
            let _ = tx.send(true);
        }
    }

    pub fn start(
        &self,
        rt: &tokio::runtime::Runtime,
        core: Arc<KotoJpCore>,
        ev_tx: mpsc::Sender<PlatformEvent>,
        sig_tx: async_channel::Sender<()>,
    ) {
        let gen_id = self.generation.fetch_add(1, Ordering::AcqRel) + 1;
        if let Ok(mut guard) = self.cancel_tx.lock()
            && let Some(tx) = guard.take()
        {
            let _ = tx.send(true);
        }
        let (tx, rx) = watch::channel(false);
        if let Ok(mut guard) = self.cancel_tx.lock() {
            *guard = Some(tx.clone());
        }
        let gen_arc = Arc::clone(&self.generation);
        rt.spawn(async move {
            run_sync_session_inner(
                core,
                ev_tx,
                sig_tx,
                tx,
                rx,
                false,
                None,
                Some((gen_id, gen_arc)),
            )
            .await;
        });
    }
}

pub fn is_rfc1918_ipv4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    o[0] == 10 || (o[0] == 172 && (16..=31).contains(&o[1])) || (o[0] == 192 && o[1] == 168)
}

fn is_allowed_peer(ip: IpAddr, allow_loopback: bool) -> bool {
    match ip {
        IpAddr::V4(v4) => is_rfc1918_ipv4(v4) || (allow_loopback && v4.is_loopback()),
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                is_rfc1918_ipv4(mapped) || (allow_loopback && mapped.is_loopback())
            } else {
                allow_loopback && v6.is_loopback()
            }
        }
    }
}

fn collect_lan_ipv4s() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push_unique = |ip: Ipv4Addr| {
        if is_rfc1918_ipv4(ip) {
            let s = ip.to_string();
            if !out.contains(&s) {
                out.push(s);
            }
        }
    };

    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0")
        && sock.connect("8.8.8.8:80").is_ok()
        && let Ok(addr) = sock.local_addr()
        && let IpAddr::V4(v4) = addr.ip()
    {
        push_unique(v4);
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        if let Ok(output) = std::process::Command::new("ipconfig")
            .creation_flags(0x08000000)
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if !line.contains("IPv4") {
                    continue;
                }
                if let Some(after_colon) = line.rsplit(':').next() {
                    let cand = after_colon.trim().split('(').next().unwrap_or("").trim();
                    if let Ok(ip) = cand.parse::<Ipv4Addr>() {
                        push_unique(ip);
                    }
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("ifconfig").output() {
            let text = String::from_utf8_lossy(&output.stdout);
            for ip in parse_ifconfig_ipv4s(&text) {
                push_unique(ip);
            }
        }
    }

    out
}

#[cfg(any(target_os = "macos", test))]
fn parse_ifconfig_ipv4s(text: &str) -> Vec<Ipv4Addr> {
    let mut ips = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("inet ") else {
            continue;
        };
        if let Some(cand) = rest.split_whitespace().next()
            && let Ok(ip) = cand.parse::<Ipv4Addr>()
            && is_rfc1918_ipv4(ip)
        {
            ips.push(ip);
        }
    }
    ips
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn build_ephemeral_tls(ips: &[String]) -> Result<(TlsAcceptor, String), String> {
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());

    let mut params = CertificateParams::default();
    params
        .distinguished_name
        .push(DnType::CommonName, "KotoJP LAN Sync");
    for ip_str in ips {
        if let Ok(ip) = ip_str.parse::<IpAddr>() {
            params.subject_alt_names.push(SanType::IpAddress(ip));
        }
    }
    params
        .subject_alt_names
        .push(SanType::IpAddress(IpAddr::V4(Ipv4Addr::LOCALHOST)));

    let key_pair =
        KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).map_err(|e| e.to_string())?;
    let cert = params
        .self_signed(&key_pair)
        .map_err(|e| format!("Không thể tạo chứng chỉ TLS: {e}"))?;
    let cert_der_bytes = cert.der().to_vec();
    let fp_hash = Sha256::digest(&cert_der_bytes);
    let cert_fp = URL_SAFE_NO_PAD.encode(fp_hash);

    let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));
    let cert_der = CertificateDer::from(cert_der_bytes);
    let server_cfg = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("Không thể thiết lập phiên bản TLS: {e}"))?
        .with_no_client_auth()
        .with_single_cert(vec![cert_der], key_der)
        .map_err(|e| format!("Không thể cấu hình TLS server: {e}"))?;

    Ok((TlsAcceptor::from(Arc::new(server_cfg)), cert_fp))
}

fn build_qr_modules(uri: &str) -> Result<(Vec<bool>, usize), String> {
    let code = QrCode::new(uri.as_bytes()).map_err(|e| format!("Không thể tạo mã QR: {e}"))?;
    let size = code.width();
    let mut modules = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            modules.push(matches!(code[(x, y)], qrcode::Color::Dark));
        }
    }
    Ok((modules, size))
}

fn is_session_active(guard: &Option<(u64, Arc<AtomicU64>)>) -> bool {
    match guard {
        Some((id, cur)) => cur.load(Ordering::Acquire) == *id,
        None => true,
    }
}

fn emit_if_active(
    ev_tx: &mpsc::Sender<PlatformEvent>,
    sig_tx: &async_channel::Sender<()>,
    guard: &Option<(u64, Arc<AtomicU64>)>,
    ev: PlatformEvent,
) {
    if is_session_active(guard) {
        let _ = ev_tx.send(ev);
        let _ = sig_tx.try_send(());
    }
}

fn emit_error_rate_limited(
    ev_tx: &mpsc::Sender<PlatformEvent>,
    sig_tx: &async_channel::Sender<()>,
    guard: &Option<(u64, Arc<AtomicU64>)>,
    last_err_ms: &AtomicU64,
    err: String,
    force: bool,
) {
    if !is_session_active(guard) {
        return;
    }
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let prev = last_err_ms.load(Ordering::Relaxed);
    if force || now_ms.saturating_sub(prev) >= ERROR_EVENT_COOLDOWN_MS {
        last_err_ms.store(now_ms, Ordering::Relaxed);
        emit_if_active(ev_tx, sig_tx, guard, PlatformEvent::LanSyncError(err));
    }
}

pub async fn run_sync_session(
    core: Arc<KotoJpCore>,
    ev_tx: mpsc::Sender<PlatformEvent>,
    sig_tx: async_channel::Sender<()>,
    cancel_tx: watch::Sender<bool>,
    cancel_rx: watch::Receiver<bool>,
    allow_loopback: bool,
    bind_override: Option<&str>,
) {
    run_sync_session_inner(
        core,
        ev_tx,
        sig_tx,
        cancel_tx,
        cancel_rx,
        allow_loopback,
        bind_override,
        None,
    )
    .await;
}

#[allow(clippy::too_many_arguments)]
async fn run_sync_session_inner(
    core: Arc<KotoJpCore>,
    ev_tx: mpsc::Sender<PlatformEvent>,
    sig_tx: async_channel::Sender<()>,
    cancel_tx: watch::Sender<bool>,
    mut cancel_rx: watch::Receiver<bool>,
    allow_loopback: bool,
    bind_override: Option<&str>,
    gen_guard: Option<(u64, Arc<AtomicU64>)>,
) {
    let ips = if let Some(b) = bind_override {
        if let Ok(addr) = b.parse::<std::net::SocketAddr>() {
            vec![addr.ip().to_string()]
        } else {
            tokio::task::spawn_blocking(collect_lan_ipv4s)
                .await
                .unwrap_or_default()
        }
    } else {
        tokio::task::spawn_blocking(collect_lan_ipv4s)
            .await
            .unwrap_or_default()
    };

    if !is_session_active(&gen_guard) {
        return;
    }

    if ips.is_empty() {
        emit_if_active(
            &ev_tx,
            &sig_tx,
            &gen_guard,
            PlatformEvent::LanSyncError(
                "Không tìm thấy mạng Wi-Fi / LAN nội bộ trên máy tính.".into(),
            ),
        );
        return;
    }

    let (tls_acceptor, cert_fp) = match build_ephemeral_tls(&ips) {
        Ok(v) => v,
        Err(msg) => {
            emit_if_active(
                &ev_tx,
                &sig_tx,
                &gen_guard,
                PlatformEvent::LanSyncError(msg),
            );
            return;
        }
    };

    let bind_addr = bind_override.unwrap_or("0.0.0.0:0");
    let listener = match TcpListener::bind(bind_addr).await {
        Ok(l) => l,
        Err(e) => {
            emit_if_active(
                &ev_tx,
                &sig_tx,
                &gen_guard,
                PlatformEvent::LanSyncError(format!("Không thể mở cổng đồng bộ nội bộ: {e}")),
            );
            return;
        }
    };
    let port = match listener.local_addr() {
        Ok(a) => a.port(),
        Err(e) => {
            emit_if_active(
                &ev_tx,
                &sig_tx,
                &gen_guard,
                PlatformEvent::LanSyncError(format!("Không thể xác định cổng đồng bộ: {e}")),
            );
            return;
        }
    };

    let mut key_bytes = [0u8; 32];
    OsRng.fill_bytes(&mut key_bytes);
    let key_b64 = URL_SAFE_NO_PAD.encode(key_bytes);
    let pin_num: u32 = OsRng.gen_range(0..1_000_000);
    let pin = format!("{pin_num:06}");
    let host = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "KotoJP-PC".into());
    let host_clean: String = host
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(24)
        .collect();

    let uri = format!(
        "kotojp://sync?v=2&ips={}&port={port}&key={key_b64}&pin={pin}&fp={cert_fp}&host={host_clean}",
        ips.join(",")
    );

    let (qr_modules, qr_size) = match build_qr_modules(&uri) {
        Ok(q) => q,
        Err(msg) => {
            emit_if_active(
                &ev_tx,
                &sig_tx,
                &gen_guard,
                PlatformEvent::LanSyncError(msg),
            );
            return;
        }
    };

    let expires_at_sec = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() + SESSION_TIMEOUT_SECS)
        .unwrap_or(0);

    emit_if_active(
        &ev_tx,
        &sig_tx,
        &gen_guard,
        PlatformEvent::LanSyncStarted(LanSyncSessionInfo {
            qr_modules,
            qr_size,
            ips,
            port,
            pin: pin.clone(),
            key_b64: key_b64.clone(),
            cert_fp,
            expires_at_sec,
        }),
    );

    let deadline = tokio::time::Instant::now() + Duration::from_secs(SESSION_TIMEOUT_SECS);
    let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_CONNS));
    let failed_pins = Arc::new(AtomicUsize::new(0));
    let locked_out = Arc::new(AtomicBool::new(false));
    let last_err_ms = Arc::new(AtomicU64::new(0));
    let synced_once = Arc::new(AtomicBool::new(false));
    let pin_arc = Arc::new(pin);
    let key_arc = Arc::new(key_b64);

    loop {
        tokio::select! {
            _ = cancel_rx.changed() => {
                if *cancel_rx.borrow() {
                    break;
                }
            }
            _ = tokio::time::sleep_until(deadline) => {
                break;
            }
            accepted = listener.accept() => {
                match accepted {
                    Ok((tcp, peer)) => {
                        if locked_out.load(Ordering::Acquire)
                            || !is_allowed_peer(peer.ip(), allow_loopback)
                        {
                            drop(tcp);
                            continue;
                        }
                        let Ok(permit) = semaphore.clone().try_acquire_owned() else {
                            drop(tcp);
                            continue;
                        };
                        let acceptor = tls_acceptor.clone();
                        let core_c = Arc::clone(&core);
                        let pin_c = Arc::clone(&pin_arc);
                        let key_c = Arc::clone(&key_arc);
                        let ev_c = ev_tx.clone();
                        let sig_c = sig_tx.clone();
                        let cancel_c = cancel_tx.clone();
                        let fails_c = Arc::clone(&failed_pins);
                        let locked_c = Arc::clone(&locked_out);
                        let err_ms_c = Arc::clone(&last_err_ms);
                        let done_c = Arc::clone(&synced_once);
                        let gen_c = gen_guard.clone();

                        tokio::spawn(async move {
                            let _permit = permit;
                            let tls_res = tokio::time::timeout(
                                Duration::from_secs(5),
                                acceptor.accept(tcp),
                            )
                            .await;
                            let Ok(Ok(tls_stream)) = tls_res else {
                                return;
                            };

                            if locked_c.load(Ordering::Acquire) || !is_session_active(&gen_c) {
                                return;
                            }

                            match handle_connection(
                                tls_stream,
                                &core_c,
                                &pin_c,
                                &key_c,
                                &locked_c,
                                &gen_c,
                            )
                            .await
                            {
                                Ok(Some(summary)) => {
                                    done_c.store(true, Ordering::SeqCst);
                                    emit_if_active(
                                        &ev_c,
                                        &sig_c,
                                        &gen_c,
                                        PlatformEvent::LanSyncCompleted(summary),
                                    );
                                    tokio::time::sleep(Duration::from_millis(200)).await;
                                    let _ = cancel_c.send(true);
                                }
                                Ok(None) => {}
                                Err((is_bad_pin, err)) => {
                                    if is_bad_pin {
                                        let count = fails_c.fetch_add(1, Ordering::SeqCst) + 1;
                                        if count >= MAX_FAILED_PINS {
                                            locked_c.store(true, Ordering::Release);
                                            emit_error_rate_limited(
                                                &ev_c,
                                                &sig_c,
                                                &gen_c,
                                                &err_ms_c,
                                                "Đã hủy đồng bộ do nhập sai mã PIN quá 5 lần.".into(),
                                                true,
                                            );
                                            let _ = cancel_c.send(true);
                                            return;
                                        }
                                    }
                                    emit_error_rate_limited(
                                        &ev_c,
                                        &sig_c,
                                        &gen_c,
                                        &err_ms_c,
                                        err,
                                        false,
                                    );
                                }
                            }
                        });
                    }
                    Err(_) => break,
                }
            }
        }
    }

    if !synced_once.load(Ordering::SeqCst) {
        emit_if_active(&ev_tx, &sig_tx, &gen_guard, PlatformEvent::LanSyncStopped);
    }
}

async fn handle_connection(
    mut stream: tokio_rustls::server::TlsStream<TcpStream>,
    core: &Arc<KotoJpCore>,
    expected_pin: &str,
    key_b64: &str,
    locked_out: &Arc<AtomicBool>,
    gen_guard: &Option<(u64, Arc<AtomicU64>)>,
) -> Result<Option<String>, (bool, String)> {
    let mut buf = Vec::with_capacity(8192);
    let mut tmp = [0u8; 4096];

    // Overall deadline across the entire header read prevents Slowloris byte-dripping DoS.
    let header_deadline = tokio::time::Instant::now() + HEADER_READ_TIMEOUT;
    let header_end = match tokio::time::timeout_at(header_deadline, async {
        loop {
            let n = stream
                .read(&mut tmp)
                .await
                .map_err(|e| (false, format!("Lỗi đọc kết nối: {e}")))?;
            if n == 0 {
                return Ok(None);
            }
            buf.extend_from_slice(&tmp[..n]);
            if let Some(pos) = find_header_end(&buf) {
                return Ok(Some(pos));
            }
            if buf.len() > 16 * 1024 {
                write_http_response(
                    &mut stream,
                    "431 Request Header Fields Too Large",
                    "text/plain",
                    b"headers too large",
                )
                .await;
                return Ok(None);
            }
        }
    })
    .await
    {
        Ok(Ok(Some(pos))) => pos,
        Ok(Ok(None)) => return Ok(None),
        Ok(Err(e)) => return Err(e),
        Err(_) => return Err((false, "Kết nối đồng bộ bị hết thời gian.".to_string())),
    };

    let header_str = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = header_str.split("\r\n");
    let req_line = lines.next().unwrap_or("");
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    let mut content_len: Option<usize> = None;
    let mut bad_framing = false;
    let mut pin_header = String::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let vl = v.trim();
            if kl == "content-length" {
                match vl.parse::<usize>() {
                    Ok(n) if content_len.is_none() || content_len == Some(n) => {
                        content_len = Some(n);
                    }
                    _ => bad_framing = true,
                }
            } else if kl == "transfer-encoding" {
                bad_framing = true;
            } else if kl == "x-kotojp-pin" {
                pin_header = vl.to_string();
            }
        }
    }

    if method == "GET" && path == "/kotojp/ping" {
        write_http_response(&mut stream, "200 OK", "text/plain", b"kotojp-sync-v2").await;
        return Ok(None);
    }

    if method != "POST" || path != "/kotojp/sync" {
        write_http_response(&mut stream, "404 Not Found", "text/plain", b"not found").await;
        return Ok(None);
    }

    if !constant_time_eq(pin_header.as_bytes(), expected_pin.as_bytes()) {
        write_http_response(&mut stream, "403 Forbidden", "text/plain", b"invalid pin").await;
        return Err((true, "Điện thoại gửi sai mã PIN đồng bộ.".into()));
    }

    let content_len = content_len.unwrap_or(0);
    if bad_framing || content_len == 0 || content_len > MAX_SYNC_BODY_BYTES {
        write_http_response(
            &mut stream,
            "400 Bad Request",
            "text/plain",
            b"invalid body size",
        )
        .await;
        return Err((false, "Kích thước gói đồng bộ không hợp lệ.".into()));
    }

    let body_start = header_end + 4;
    let mut body = Vec::with_capacity(content_len.min(64 * 1024));
    if buf.len() > body_start {
        let take = (buf.len() - body_start).min(content_len);
        body.extend_from_slice(&buf[body_start..body_start + take]);
    }
    // Overall deadline across the entire body read prevents Slowloris byte-dripping DoS.
    let body_deadline = tokio::time::Instant::now() + BODY_READ_TIMEOUT;
    tokio::time::timeout_at(body_deadline, async {
        while body.len() < content_len {
            let n = stream
                .read(&mut tmp)
                .await
                .map_err(|e| (false, format!("Lỗi đọc dữ liệu đồng bộ: {e}")))?;
            if n == 0 {
                return Err((false, "Kết nối đồng bộ bị ngắt giữa chừng.".into()));
            }
            let need = content_len - body.len();
            body.extend_from_slice(&tmp[..n.min(need)]);
        }
        Ok::<(), (bool, String)>(())
    })
    .await
    .map_err(|_| (false, "Hết thời gian nhận dữ liệu đồng bộ.".to_string()))??;

    let core_bg = Arc::clone(core);
    let key_bg = key_b64.to_string();
    let locked_bg = Arc::clone(locked_out);
    let gen_bg = gen_guard.clone();
    let (enc_resp, cards_updated, logs_added) = tokio::task::spawn_blocking(move || {
        let incoming_json = kotojp_core::decrypt_sync_payload(body, key_bg.clone())
            .map_err(|e| format!("Giải mã đồng bộ thất bại: {e}"))?;
        if locked_bg.load(Ordering::Acquire) || !is_session_active(&gen_bg) {
            return Err("Phiên đồng bộ đã bị khóa hoặc đã hủy.".to_string());
        }
        let merge_res = core_bg
            .import_backup_json(incoming_json)
            .map_err(|e| format!("Gộp dữ liệu thất bại: {e}"))?;
        let merged_json = core_bg
            .export_backup_json()
            .map_err(|e| format!("Xuất dữ liệu gộp thất bại: {e}"))?;
        let enc_resp = kotojp_core::encrypt_sync_payload(merged_json, key_bg)
            .map_err(|e| format!("Mã hóa phản hồi thất bại: {e}"))?;
        Ok::<_, String>((enc_resp, merge_res.cards_updated, merge_res.logs_added))
    })
    .await
    .map_err(|e| (false, format!("Lỗi tác vụ đồng bộ nền: {e}")))?
    .map_err(|e| (false, e))?;

    write_http_response(&mut stream, "200 OK", "application/octet-stream", &enc_resp).await;

    Ok(Some(format!(
        "Đồng bộ QR bảo mật (TLS) thành công! Gộp {} mục, thêm {} lượt ôn mới.",
        cards_updated, logs_added
    )))
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

async fn write_http_response(
    stream: &mut tokio_rustls::server::TlsStream<TcpStream>,
    status: &str,
    content_type: &str,
    body: &[u8],
) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = tokio::time::timeout(Duration::from_secs(10), async {
        let _ = stream.write_all(header.as_bytes()).await;
        let _ = stream.write_all(body).await;
        let _ = stream.flush().await;
        let _ = stream.shutdown().await;
    })
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ifconfig_ipv4s() {
        let sample = "\
lo0: flags=8049<UP,LOOPBACK> mtu 16384
\tinet 127.0.0.1 netmask 0xff000000
en0: flags=8863<UP,BROADCAST,SMART,RUNNING> mtu 1500
\tinet6 fe80::1%en0 prefixlen 64
\tinet 192.168.1.42 netmask 0xffffff00 broadcast 192.168.1.255
utun0: flags=8051<UP,POINTOPOINT> mtu 1380
\tinet 10.0.0.5 --> 10.0.0.1 netmask 0xff000000
en1: flags=8863<UP> mtu 1500
\tinet 169.254.10.2 netmask 0xffff0000
";
        let ips = parse_ifconfig_ipv4s(sample);
        assert_eq!(
            ips,
            vec![Ipv4Addr::new(192, 168, 1, 42), Ipv4Addr::new(10, 0, 0, 5)]
        );
    }
}
