use crate::error::KotoJpError;
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine as _;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};

pub const SYNC_AAD: &[u8] = b"kotojp-sync-v1";
pub const BACKUP_ENC_PREFIX: &str = "KOTOENC2:";
pub const BACKUP_ENC_V1_PREFIX: &str = "KOTOENC1:";
const BACKUP_ENC_V2_AAD: &[u8] = b"kotojp-backup-enc-v2";
const BACKUP_ENC_V1_AAD: &[u8] = b"kotojp-backup-enc-v1";
const NONCE_LEN: usize = 12;
const SALT_LEN: usize = 16;
const KDF_V1_ROUNDS: u32 = 20_000;
const PBKDF2_V2_ITERATIONS: u32 = 600_000;
const MAX_DECOMPRESSED_BYTES: usize = 32 * 1024 * 1024;

#[inline]
fn zeroize_bytes(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        // SAFETY: `b` is a valid, aligned, uniquely borrowed mutable reference.
        unsafe { std::ptr::write_volatile(b, 0) };
    }
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
}

/// Decode a 32-byte AES-256 key encoded in URL-safe base64 (no padding) or standard base64.
pub fn decode_sync_key(key_b64: &str) -> Result<[u8; 32], KotoJpError> {
    let trimmed = key_b64.trim();
    let bytes = URL_SAFE_NO_PAD
        .decode(trimmed)
        .or_else(|_| STANDARD.decode(trimmed))
        .map_err(|_| KotoJpError::InvalidInput {
            msg: "Khóa đồng bộ không hợp lệ.".into(),
        })?;
    bytes.try_into().map_err(|_| KotoJpError::InvalidInput {
        msg: "Khóa đồng bộ phải đúng 32 bytes.".into(),
    })
}

/// Compress JSON with gzip and encrypt with AES-256-GCM (`[nonce 12B || ciphertext + tag]`).
pub fn encrypt_sync_payload(json: &str, key_32: &[u8; 32]) -> Result<Vec<u8>, KotoJpError> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(json.as_bytes())?;
    let gz = encoder.finish()?;

    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce_bytes);
    let cipher = Aes256Gcm::new_from_slice(key_32).map_err(|_| KotoJpError::InvalidInput {
        msg: "Không thể khởi tạo mã hóa AES-256.".into(),
    })?;
    let ciphertext = cipher
        .encrypt(
            Nonce::from_slice(&nonce_bytes),
            Payload {
                msg: &gz,
                aad: SYNC_AAD,
            },
        )
        .map_err(|_| KotoJpError::InvalidInput {
            msg: "Mã hóa gói đồng bộ thất bại.".into(),
        })?;

    let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Decrypt `[nonce 12B || ciphertext + tag]` with AES-256-GCM and gunzip (32 MB safety cap).
pub fn decrypt_sync_payload(blob: &[u8], key_32: &[u8; 32]) -> Result<String, KotoJpError> {
    if blob.len() < NONCE_LEN + 16 {
        return Err(KotoJpError::InvalidInput {
            msg: "Gói đồng bộ bị thiếu hoặc hỏng.".into(),
        });
    }
    let (nonce_bytes, ct) = blob.split_at(NONCE_LEN);
    let cipher = Aes256Gcm::new_from_slice(key_32).map_err(|_| KotoJpError::InvalidInput {
        msg: "Khóa giải mã không hợp lệ.".into(),
    })?;
    let gz = cipher
        .decrypt(
            Nonce::from_slice(nonce_bytes),
            Payload {
                msg: ct,
                aad: SYNC_AAD,
            },
        )
        .map_err(|_| KotoJpError::InvalidInput {
            msg: "Sai khóa hoặc dữ liệu đồng bộ bị sửa đổi.".into(),
        })?;

    let decoder = GzDecoder::new(&gz[..]);
    let mut limited = decoder.take((MAX_DECOMPRESSED_BYTES + 1) as u64);
    let mut out = Vec::new();
    limited.read_to_end(&mut out)?;
    if out.len() > MAX_DECOMPRESSED_BYTES {
        return Err(KotoJpError::InvalidInput {
            msg: "Gói đồng bộ vượt quá kích thước an toàn.".into(),
        });
    }
    String::from_utf8(out).map_err(|_| KotoJpError::InvalidInput {
        msg: "Nội dung đồng bộ không phải UTF-8 hợp lệ.".into(),
    })
}

/// Gunzip raw bytes with a safety limit (used for `dict_core.json.gz` & `kanji_joyo.json.gz`).
pub fn gunzip_utf8(gz_bytes: &[u8]) -> Result<String, KotoJpError> {
    let decoder = GzDecoder::new(gz_bytes);
    let mut limited = decoder.take((MAX_DECOMPRESSED_BYTES + 1) as u64);
    let mut out = Vec::new();
    limited.read_to_end(&mut out)?;
    if out.len() > MAX_DECOMPRESSED_BYTES {
        return Err(KotoJpError::InvalidInput {
            msg: "Tệp dữ liệu nén vượt quá kích thước an toàn.".into(),
        });
    }
    String::from_utf8(out).map_err(|_| KotoJpError::InvalidInput {
        msg: "Tệp dữ liệu nén không phải UTF-8 hợp lệ.".into(),
    })
}

pub fn is_encrypted_backup(content: &str) -> bool {
    let trimmed = content.trim_start_matches('\u{FEFF}').trim_start();
    trimmed.starts_with(BACKUP_ENC_PREFIX) || trimmed.starts_with(BACKUP_ENC_V1_PREFIX)
}

fn derive_passphrase_key_v1(passphrase: &str, salt: &[u8; SALT_LEN]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(salt);
    hasher.update(b":");
    hasher.update(passphrase.as_bytes());
    let mut key: [u8; 32] = hasher.finalize().into();

    for round in 1..KDF_V1_ROUNDS {
        let mut h = Sha256::new();
        h.update(key);
        h.update(salt);
        h.update(round.to_le_bytes());
        key = h.finalize().into();
    }
    key
}

/// Pure-Rust PBKDF2-HMAC-SHA256 (RFC 2898 / RFC 7914) producing a 32-byte key.
/// Precomputes HMAC ipad/opad states once before the 600,000-iteration loop.
pub(crate) fn pbkdf2_hmac_sha256_32(passphrase: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut key_block = [0u8; 64];
    if passphrase.len() > 64 {
        let hashed = Sha256::digest(passphrase);
        key_block[..32].copy_from_slice(&hashed);
    } else {
        key_block[..passphrase.len()].copy_from_slice(passphrase);
    }

    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= key_block[i];
        opad[i] ^= key_block[i];
    }

    let mut ipad_base = Sha256::new();
    ipad_base.update(ipad);
    let mut opad_base = Sha256::new();
    opad_base.update(opad);

    zeroize_bytes(&mut key_block);
    zeroize_bytes(&mut ipad);
    zeroize_bytes(&mut opad);

    // Block index 1 (big-endian u32) for dkLen = 32 bytes.
    let mut inner = ipad_base.clone();
    inner.update(salt);
    inner.update(1u32.to_be_bytes());
    let inner_hash = inner.finalize();
    let mut outer = opad_base.clone();
    outer.update(inner_hash);
    let mut u: [u8; 32] = outer.finalize().into();
    let mut dk = u;

    for _ in 1..iterations {
        let mut inner_i = ipad_base.clone();
        inner_i.update(u);
        let h_in = inner_i.finalize();
        let mut outer_i = opad_base.clone();
        outer_i.update(h_in);
        u = outer_i.finalize().into();
        for j in 0..32 {
            dk[j] ^= u[j];
        }
    }

    zeroize_bytes(&mut u);
    dk
}

/// Compress backup JSON with gzip, stretch passphrase with PBKDF2-HMAC-SHA256 (600,000 iterations,
/// random 16-byte salt), encrypt with AES-256-GCM + AAD, and return `"KOTOENC2:<base64>"`.
pub fn encrypt_backup_with_passphrase(json: &str, passphrase: &str) -> Result<String, KotoJpError> {
    if passphrase.is_empty() {
        return Err(KotoJpError::InvalidInput {
            msg: "Mật khẩu mã hóa sao lưu không được để trống.".into(),
        });
    }
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(json.as_bytes())?;
    let gz = encoder.finish()?;

    let mut salt = [0u8; SALT_LEN];
    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce_bytes);

    let mut key = pbkdf2_hmac_sha256_32(passphrase.as_bytes(), &salt, PBKDF2_V2_ITERATIONS);
    let cipher_res = Aes256Gcm::new_from_slice(&key);
    zeroize_bytes(&mut key);
    let cipher = cipher_res.map_err(|_| KotoJpError::InvalidInput {
        msg: "Không thể khởi tạo mã hóa AES-256.".into(),
    })?;
    let ciphertext = cipher
        .encrypt(
            Nonce::from_slice(&nonce_bytes),
            Payload {
                msg: &gz,
                aad: BACKUP_ENC_V2_AAD,
            },
        )
        .map_err(|_| KotoJpError::InvalidInput {
            msg: "Mã hóa tệp sao lưu thất bại.".into(),
        })?;

    let mut blob = Vec::with_capacity(SALT_LEN + NONCE_LEN + ciphertext.len());
    blob.extend_from_slice(&salt);
    blob.extend_from_slice(&nonce_bytes);
    blob.extend_from_slice(&ciphertext);

    Ok(format!("{BACKUP_ENC_PREFIX}{}", STANDARD.encode(blob)))
}

/// Decrypt a `"KOTOENC2:<base64>"` (PBKDF2-HMAC-SHA256) or legacy `"KOTOENC1:<base64>"`
/// (20k SHA-256 rounds) passphrase-protected backup into UTF-8 JSON.
pub fn decrypt_backup_with_passphrase(
    content: &str,
    passphrase: &str,
) -> Result<String, KotoJpError> {
    let trimmed = content.trim_start_matches('\u{FEFF}').trim();
    let (is_v2, b64) = if let Some(rest) = trimmed.strip_prefix(BACKUP_ENC_PREFIX) {
        (true, rest)
    } else if let Some(rest) = trimmed.strip_prefix(BACKUP_ENC_V1_PREFIX) {
        (false, rest)
    } else {
        return Err(KotoJpError::InvalidInput {
            msg: "Tệp không đúng định dạng sao lưu mã hóa KotoJP.".into(),
        });
    };
    if passphrase.is_empty() {
        return Err(KotoJpError::InvalidInput {
            msg: "Tệp sao lưu này được mã hóa. Vui lòng nhập mật khẩu để giải mã.".into(),
        });
    }

    let blob = STANDARD
        .decode(b64.trim())
        .map_err(|_| KotoJpError::InvalidInput {
            msg: "Nội dung tệp sao lưu mã hóa bị hỏng.".into(),
        })?;
    if blob.len() < SALT_LEN + NONCE_LEN + 16 {
        return Err(KotoJpError::InvalidInput {
            msg: "Tệp sao lưu mã hóa bị thiếu dữ liệu hoặc bị hỏng.".into(),
        });
    }

    let mut salt = [0u8; SALT_LEN];
    salt.copy_from_slice(&blob[..SALT_LEN]);
    let nonce_bytes = &blob[SALT_LEN..SALT_LEN + NONCE_LEN];
    let ct = &blob[SALT_LEN + NONCE_LEN..];

    let (mut key, aad) = if is_v2 {
        (
            pbkdf2_hmac_sha256_32(passphrase.as_bytes(), &salt, PBKDF2_V2_ITERATIONS),
            BACKUP_ENC_V2_AAD,
        )
    } else {
        (
            derive_passphrase_key_v1(passphrase, &salt),
            BACKUP_ENC_V1_AAD,
        )
    };
    let cipher_res = Aes256Gcm::new_from_slice(&key);
    zeroize_bytes(&mut key);
    let cipher = cipher_res.map_err(|_| KotoJpError::InvalidInput {
        msg: "Không thể khởi tạo khóa giải mã.".into(),
    })?;
    let gz = cipher
        .decrypt(Nonce::from_slice(nonce_bytes), Payload { msg: ct, aad })
        .map_err(|_| KotoJpError::InvalidInput {
            msg: "Sai mật khẩu hoặc tệp sao lưu đã bị sửa đổi.".into(),
        })?;

    gunzip_utf8(&gz)
}
