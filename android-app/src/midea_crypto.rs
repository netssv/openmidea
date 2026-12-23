use aes::cipher::{
    block_padding::{NoPadding, Pkcs7},
    BlockDecryptMut, BlockEncryptMut, KeyInit, KeyIvInit,
};
use md5::{Digest as Md5Digest, Md5};
use rand::RngCore;
use sha2::Sha256;

type Aes256CbcEnc = cbc::Encryptor<aes::Aes256>;
type Aes256CbcDec = cbc::Decryptor<aes::Aes256>;
type Aes128EcbEnc = ecb::Encryptor<aes::Aes128>;
type Aes128EcbDec = ecb::Decryptor<aes::Aes128>;

const ZERO_IV: [u8; 16] = [0u8; 16];
pub const SIGN_KEY: &[u8] = b"xhdiwjnchekd4d512chdjx5d8e4c394D2D7S";

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize().into()
}

pub fn md5_sign_key() -> [u8; 16] {
    Md5::digest(SIGN_KEY).into()
}

pub fn v2_sign(data: &[u8]) -> [u8; 16] {
    let mut h = Md5::new();
    h.update(data);
    h.update(SIGN_KEY);
    h.finalize().into()
}

pub fn aes256_cbc_encrypt_raw(key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>, String> {
    if plaintext.is_empty() || plaintext.len() % 16 != 0 {
        return Err("invalid raw cbc encrypt length".into());
    }
    let mut buf = plaintext.to_vec();
    Aes256CbcEnc::new(key.into(), (&ZERO_IV).into())
        .encrypt_padded_mut::<NoPadding>(&mut buf, plaintext.len())
        .map_err(|_| "raw cbc encrypt failed".to_string())?;
    Ok(buf)
}

pub fn aes256_cbc_decrypt_raw(key: &[u8; 32], ciphertext: &[u8]) -> Result<Vec<u8>, String> {
    if ciphertext.is_empty() || ciphertext.len() % 16 != 0 {
        return Err("invalid raw cbc block length".into());
    }
    let mut buf = ciphertext.to_vec();
    Aes256CbcDec::new(key.into(), (&ZERO_IV).into())
        .decrypt_padded_mut::<NoPadding>(&mut buf)
        .map_err(|_| "raw cbc decrypt failed".to_string())?;
    Ok(buf)
}

pub fn aes128_ecb_encrypt(key: &[u8; 16], plaintext: &[u8]) -> Vec<u8> {
    let mut buf = vec![0u8; plaintext.len() + 16];
    buf[..plaintext.len()].copy_from_slice(plaintext);
    let enc = Aes128EcbEnc::new(key.into())
        .encrypt_padded_mut::<Pkcs7>(&mut buf, plaintext.len())
        .expect("aes128 ecb encrypt");
    enc.to_vec()
}

pub fn aes128_ecb_decrypt(key: &[u8; 16], ciphertext: &[u8]) -> Result<Vec<u8>, String> {
    if ciphertext.is_empty() || ciphertext.len() % 16 != 0 {
        return Err("invalid ecb length".into());
    }
    let mut buf = ciphertext.to_vec();
    let plain = Aes128EcbDec::new(key.into())
        .decrypt_padded_mut::<Pkcs7>(&mut buf)
        .map_err(|_| "aes128 ecb decrypt failed".to_string())?;
    Ok(plain.to_vec())
}

pub fn derive_tcp_key(response_64: &[u8], key: &[u8; 32]) -> Result<[u8; 32], String> {
    if response_64.len() != 64 {
        return Err(format!("handshake len: {} bytes", response_64.len()));
    }
    let plain = aes256_cbc_decrypt_raw(key, &response_64[..32])?;
    if sha256(&plain) != response_64[32..64] {
        return Err("handshake signature mismatch".into());
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = plain[i] ^ key[i];
    }
    Ok(out)
}

/// Builds a V3 `8370` handshake frame (type 0x00).
pub fn encode_8370_handshake(token: &[u8], seq: u16) -> Vec<u8> {
    let len = token.len() as u16;
    let mut frame = Vec::with_capacity(8 + token.len());
    frame.extend_from_slice(&[0x83, 0x70]);
    frame.extend_from_slice(&len.to_be_bytes());
    frame.extend_from_slice(&[0x20, 0x00]);
    frame.extend_from_slice(&seq.to_be_bytes());
    frame.extend_from_slice(token);
    frame
}

/// Builds a V3 `8370` encrypted request frame (type 0x06), matching msmart-ng.
pub fn encode_8370_encrypted(
    data: &[u8],
    tcp_key: &[u8; 32],
    seq: u16,
) -> Result<Vec<u8>, String> {
    let rem = (data.len() + 2) % 16;
    let pad = if rem != 0 { 16 - rem } else { 0 };
    let length = (data.len() + pad + 32) as u16;

    let mut header = [0u8; 6];
    header[0] = 0x83;
    header[1] = 0x70;
    header[2..4].copy_from_slice(&length.to_be_bytes());
    header[4] = 0x20;
    header[5] = ((pad as u8) << 4) | 0x06;

    let mut payload = Vec::with_capacity(2 + data.len() + pad);
    payload.extend_from_slice(&seq.to_be_bytes());
    payload.extend_from_slice(data);
    if pad > 0 {
        let mut r = vec![0u8; pad];
        rand::thread_rng().fill_bytes(&mut r);
        payload.extend_from_slice(&r);
    }

    let mut hash_in = Vec::with_capacity(header.len() + payload.len());
    hash_in.extend_from_slice(&header);
    hash_in.extend_from_slice(&payload);
    let mac = sha256(&hash_in);

    let enc = aes256_cbc_encrypt_raw(tcp_key, &payload)?;
    let mut frame = Vec::with_capacity(6 + enc.len() + 32);
    frame.extend_from_slice(&header);
    frame.extend_from_slice(&enc);
    frame.extend_from_slice(&mac);
    Ok(frame)
}

pub fn checksum_aa(data: &[u8]) -> u8 {
    let sum: u8 = data.iter().copied().fold(0u8, |a, b| a.wrapping_add(b));
    (!sum).wrapping_add(1)
}
