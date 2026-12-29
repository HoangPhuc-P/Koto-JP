use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use kotojp_core::KotoJpCore;
use kotojp_core::models::ReviewRating;
use kotojp_desktop_lib::lan_sync::run_sync_session;
use kotojp_ui::platform::PlatformEvent;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, SignatureScheme};
use sha2::{Digest, Sha256};
use std::sync::{Arc, mpsc};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::watch;
use tokio_rustls::TlsConnector;

const VOCAB_GZ: &[u8] = include_bytes!("../../data/vocab_data.json.gz");

#[derive(Debug)]
struct Sha256PinVerifier {
    expected_fp: [u8; 32],
}

impl ServerCertVerifier for Sha256PinVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let actual: [u8; 32] = Sha256::digest(end_entity.as_ref()).into();
        if actual == self.expected_fp {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General("cert pin mismatch".into()))
        }
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![
            SignatureScheme::ECDSA_NISTP256_SHA256,
            SignatureScheme::RSA_PSS_SHA256,
            SignatureScheme::ED25519,
        ]
    }
}

fn make_pinned_connector(fp_b64: &str) -> TlsConnector {
    let raw = URL_SAFE_NO_PAD.decode(fp_b64).expect("decode fp");
    let expected_fp: [u8; 32] = raw.try_into().expect("32 bytes");
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let cfg = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Sha256PinVerifier { expected_fp }))
        .with_no_client_auth();
    TlsConnector::from(Arc::new(cfg))
}

async fn send_tls_sync_request(
    port: u16,
    fp_b64: &str,
    pin: &str,
    body: &[u8],
) -> Result<(u16, Vec<u8>), String> {
    let connector = make_pinned_connector(fp_b64);
    let tcp = TcpStream::connect(("127.0.0.1", port))
        .await
        .map_err(|e| e.to_string())?;
    let name = ServerName::from("127.0.0.1".parse::<std::net::IpAddr>().unwrap());
    let mut tls = connector
        .connect(name, tcp)
        .await
        .map_err(|e| format!("tls: {e}"))?;

    let req = format!(
        "POST /kotojp/sync HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/octet-stream\r\nX-KotoJP-Pin: {pin}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    tls.write_all(req.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    tls.write_all(body).await.map_err(|e| e.to_string())?;
    tls.flush().await.map_err(|e| e.to_string())?;

    let mut resp = Vec::new();
    tls.read_to_end(&mut resp)
        .await
        .map_err(|e| e.to_string())?;
    let sep = resp
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("no header end")?;
    let head = String::from_utf8_lossy(&resp[..sep]);
    let status: u16 = head
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .nth(1)
        .unwrap_or("0")
        .parse()
        .unwrap_or(0);
    Ok((status, resp[sep + 4..].to_vec()))
}

#[tokio::test]
async fn test_tls_lan_sync_pin_verify_lockout_and_two_way_merge() {
    // 1. Wrong fingerprint must fail TLS handshake; valid TLS + 2-way merge succeeds.
    let pc = Arc::new(KotoJpCore::open(":memory:".into()).unwrap());
    pc.import_vocab_json_gzip(VOCAB_GZ.to_vec()).unwrap();
    pc.submit_review("vocab_18_01".into(), ReviewRating::Good, 500)
        .unwrap();

    let (ev_tx, ev_rx) = mpsc::channel();
    let (sig_tx, _sig_rx) = async_channel::bounded(16);
    let (cancel_tx, cancel_rx) = watch::channel(false);

    let pc_c = Arc::clone(&pc);
    let server = tokio::spawn(async move {
        run_sync_session(
            pc_c,
            ev_tx,
            sig_tx,
            cancel_tx,
            cancel_rx,
            true,
            Some("127.0.0.1:0"),
        )
        .await;
    });

    let sess = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Ok(PlatformEvent::LanSyncStarted(s)) = ev_rx.try_recv() {
                return s;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("server started");

    // Wrong cert pin rejected
    let wrong_fp = URL_SAFE_NO_PAD.encode([0xAAu8; 32]);
    let bad_tls = send_tls_sync_request(sess.port, &wrong_fp, &sess.pin, b"x").await;
    assert!(bad_tls.is_err(), "expected wrong cert pin to fail TLS");

    // Valid pinned TLS 2-way merge
    let phone = Arc::new(KotoJpCore::open(":memory:".into()).unwrap());
    phone.import_vocab_json_gzip(VOCAB_GZ.to_vec()).unwrap();
    phone
        .submit_review("vocab_18_02".into(), ReviewRating::Easy, 400)
        .unwrap();
    phone
        .set_user_note("vocab_18_02".into(), "Note from phone".into())
        .unwrap();

    let enc = kotojp_core::encrypt_sync_payload(
        phone.export_backup_json().unwrap(),
        sess.key_b64.clone(),
    )
    .unwrap();
    let (status, resp_body) = send_tls_sync_request(sess.port, &sess.cert_fp, &sess.pin, &enc)
        .await
        .expect("valid TLS sync");
    assert_eq!(status, 200);
    let merged_json = kotojp_core::decrypt_sync_payload(resp_body, sess.key_b64.clone()).unwrap();
    phone.import_backup_json(merged_json).unwrap();

    // Both PC and Phone now have BOTH reviewed cards and phone's note!
    assert_eq!(
        pc.get_vocab_by_id("vocab_18_02".into())
            .unwrap()
            .unwrap()
            .reps,
        1
    );
    assert_eq!(
        pc.get_user_note("vocab_18_02".into()).unwrap(),
        "Note from phone"
    );
    assert_eq!(
        phone
            .get_vocab_by_id("vocab_18_01".into())
            .unwrap()
            .unwrap()
            .reps,
        1
    );
    let _ = tokio::time::timeout(Duration::from_secs(3), server).await;

    // 2. Five wrong PIN attempts lock out and terminate the session.
    let (ev_tx2, ev_rx2) = mpsc::channel();
    let (sig_tx2, _sig_rx2) = async_channel::bounded(16);
    let (cancel_tx2, cancel_rx2) = watch::channel(false);
    let pc_c2 = Arc::clone(&pc);
    let server2 = tokio::spawn(async move {
        run_sync_session(
            pc_c2,
            ev_tx2,
            sig_tx2,
            cancel_tx2,
            cancel_rx2,
            true,
            Some("127.0.0.1:0"),
        )
        .await;
    });

    let sess2 = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Ok(PlatformEvent::LanSyncStarted(s)) = ev_rx2.try_recv() {
                return s;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("server2 started");

    let wrong_pin = if sess2.pin == "000000" {
        "000001"
    } else {
        "000000"
    };
    for _ in 0..5 {
        let res = send_tls_sync_request(sess2.port, &sess2.cert_fp, wrong_pin, b"bad").await;
        if let Ok((st, _)) = res {
            assert_eq!(st, 403);
        }
    }
    tokio::time::timeout(Duration::from_secs(5), server2)
        .await
        .expect("server2 must abort after 5 failed PIN attempts")
        .unwrap();
}
