use std::collections::HashMap;
use std::net::UdpSocket;
use std::time::{Duration, Instant};

const DISCOVERY_MSG: [u8; 72] = [
    0x5a, 0x5a, 0x01, 0x11, 0x48, 0x00, 0x92, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7f, 0x75, 0xbd, 0x6b, 0x3e, 0x4f, 0x8b, 0x76,
    0x2e, 0x84, 0x9c, 0x6e, 0x57, 0x8d, 0x65, 0x90, 0x03, 0x6e, 0x9d, 0x43, 0x42, 0xa5, 0x0f, 0x1f,
    0x56, 0x9e, 0xb8, 0xec, 0x91, 0x8e, 0x92, 0xe5,
];

/// Broadcasts a Midea LAN discovery packet and returns a map of `device_id -> ip`.
pub fn discover_lan_devices(timeout_ms: u64) -> HashMap<String, String> {
    let mut found = HashMap::new();
    let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else {
        return found;
    };
    let _ = sock.set_broadcast(true);
    let _ = sock.set_read_timeout(Some(Duration::from_millis(200)));

    for port in [6445u16, 20086u16] {
        for _ in 0..2 {
            let _ = sock.send_to(&DISCOVERY_MSG, ("255.255.255.255", port));
        }
    }

    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    let mut buf = [0u8; 512];
    while Instant::now() < deadline {
        match sock.recv_from(&mut buf) {
            Ok((len, addr)) => {
                if let Some(id) = parse_device_id(&buf[..len]) {
                    found.entry(id).or_insert_with(|| addr.ip().to_string());
                }
            }
            Err(_) => continue,
        }
    }
    found
}

fn parse_device_id(data: &[u8]) -> Option<String> {
    if data.len() < 48 {
        return None;
    }
    let slice = if data.starts_with(&[0x5a, 0x5a]) {
        data
    } else if data.starts_with(&[0x83, 0x70]) && data.len() > 24 {
        &data[8..data.len() - 16]
    } else {
        return None;
    };
    if slice.len() < 26 {
        return None;
    }
    let mut le = [0u8; 8];
    le[..6].copy_from_slice(&slice[20..26]);
    let id = u64::from_le_bytes(le);
    if id == 0 { None } else { Some(id.to_string()) }
}
