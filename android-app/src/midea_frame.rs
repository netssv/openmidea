use crate::midea_crypto::{aes128_ecb_decrypt, aes128_ecb_encrypt, md5_sign_key, v2_sign};
use chrono::{Datelike, Timelike, Utc};
use std::io::Read;
use std::net::TcpStream;

pub fn parse_hex_32(s: &str) -> Result<[u8; 32], String> {
    let bytes = hex::decode(s.trim()).map_err(|_| "invalid hex credential".to_string())?;
    if bytes.len() < 32 {
        return Err("credential shorter than 32 bytes".into());
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes[..32]);
    Ok(out)
}

fn v2_timestamp() -> [u8; 8] {
    let now = Utc::now();
    [
        (now.timestamp_subsec_micros() / 10_000) as u8,
        now.second() as u8,
        now.minute() as u8,
        now.hour() as u8,
        now.day() as u8,
        now.month() as u8,
        (now.year() % 100) as u8,
        (now.year() / 100) as u8,
    ]
}

pub fn wrap_5a5a(payload: &[u8], device_id: u64) -> Vec<u8> {
    let ecb_key = md5_sign_key();
    let enc = aes128_ecb_encrypt(&ecb_key, payload);
    let total = 40 + enc.len() + 16;
    let mut pkt = Vec::with_capacity(total);
    pkt.extend_from_slice(&[0x5A, 0x5A, 0x01, 0x11]);
    pkt.extend_from_slice(&(total as u16).to_le_bytes());
    pkt.extend_from_slice(&[0x20, 0x00, 0x00, 0x00, 0x00, 0x00]);
    pkt.extend_from_slice(&v2_timestamp());
    pkt.extend_from_slice(&device_id.to_le_bytes());
    pkt.extend_from_slice(&[0u8; 12]);
    pkt.extend_from_slice(&enc);
    let sig = v2_sign(&pkt);
    pkt.extend_from_slice(&sig);
    pkt
}

pub fn unwrap_5a5a(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 56 || data[0] != 0x5A || data[1] != 0x5A {
        return Err("unsupported v2 packet".into());
    }
    let len = u16::from_le_bytes([data[4], data[5]]) as usize;
    if len < 56 || data.len() < len {
        return Err(format!("truncated v2 packet: {len}"));
    }
    let pkt = &data[..len];
    let rx_sig = &pkt[len - 16..];
    if v2_sign(&pkt[..len - 16]) != rx_sig {
        return Err("v2 md5 signature mismatch".into());
    }
    let ecb_key = md5_sign_key();
    aes128_ecb_decrypt(&ecb_key, &pkt[40..len - 16])
}

/// Reads a full V3 `8370` frame: 6-byte header + `hdr[2..4]` + 2-byte packet id.
pub fn read_8370(stream: &mut TcpStream) -> Result<(u8, Vec<u8>), String> {
    let mut hdr = [0u8; 6];
    stream.read_exact(&mut hdr).map_err(|e| format!("tcp read: {e}"))?;
    if hdr[0] != 0x83 || hdr[1] != 0x70 {
        return Err(format!("bad frame hdr: {:02x}{:02x}", hdr[0], hdr[1]));
    }
    if hdr[4] != 0x20 {
        return Err(format!("bad magic byte: 0x{:02x}", hdr[4]));
    }
    let len = u16::from_be_bytes([hdr[2], hdr[3]]) as usize + 2;
    if len < 2 || len > 4096 {
        return Err(format!("invalid frame length: {len}"));
    }
    let mut body = vec![0u8; len];
    stream.read_exact(&mut body).map_err(|e| format!("tcp body: {e}"))?;
    let mut full = Vec::with_capacity(6 + len);
    full.extend_from_slice(&hdr);
    full.extend_from_slice(&body);
    Ok((hdr[5], full))
}
