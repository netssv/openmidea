use crate::config::LanCredentials;
use crate::midea_crypto::{
    aes256_cbc_decrypt_raw, derive_tcp_key, encode_8370_encrypted, encode_8370_handshake, sha256,
};
use crate::midea_frame::{parse_hex_32, read_8370, unwrap_5a5a, wrap_5a5a};
use crate::midea_packet::{
    build_display_toggle_packet, build_query_packet, build_set_packet, parse_c0_response,
};
use crate::midea_props::{build_ext_set_packet, build_props_query_packet, parse_props_response};
use crate::midea_telemetry::{
    build_group_query_packet, parse_group1_response, parse_group2_response, parse_group5_response,
};
use crate::models::{AcState, WorkerCmd};
use std::io::Write;
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

const HANDSHAKE_RESP: u8 = 0x01;
const ENCRYPTED_RESP: u8 = 0x03;
const ERROR_RESP: u8 = 0x0F;

fn connect_and_auth(creds: &LanCredentials) -> Result<(TcpStream, [u8; 32]), String> {
    let addr = format!("{}:{}", creds.ip.trim(), creds.port)
        .to_socket_addrs()
        .map_err(|e| format!("bad address: {e}"))?
        .next()
        .ok_or_else(|| "no resolved address".to_string())?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))
        .map_err(|e| format!("connect: {e}"))?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
    stream.set_write_timeout(Some(Duration::from_secs(5))).ok();

    let token = hex::decode(creds.token_hex.trim()).map_err(|_| "bad token hex".to_string())?;
    let key = parse_hex_32(&creds.key_hex)?;
    let hs = encode_8370_handshake(&token, 0);
    stream.write_all(&hs).map_err(|e| format!("handshake send: {e}"))?;
    let (extra, frame) = read_8370(&mut stream)?;
    let ptype = extra & 0x0F;
    if ptype == ERROR_RESP {
        return Err("device rejected handshake".into());
    }
    if ptype != HANDSHAKE_RESP || frame.len() < 72 {
        return Err(format!("bad handshake resp type={ptype} len={}", frame.len()));
    }
    let tcp_key = derive_tcp_key(&frame[8..], &key)?;
    Ok((stream, tcp_key))
}

fn exchange(
    stream: &mut TcpStream,
    tcp_key: &[u8; 32],
    device_id: u64,
    payload: &[u8],
    seq: u16,
) -> Result<Vec<u8>, String> {
    let outer = wrap_5a5a(payload, device_id);
    let frame = encode_8370_encrypted(&outer, tcp_key, seq)?;
    stream.write_all(&frame).map_err(|e| format!("send: {e}"))?;
    let (extra, resp) = read_8370(stream)?;
    let ptype = extra & 0x0F;
    if ptype == ERROR_RESP {
        return Err("device returned error frame".into());
    }
    if ptype != ENCRYPTED_RESP || resp.len() < 40 {
        return Err(format!("unexpected resp type={ptype} len={}", resp.len()));
    }
    let header = &resp[..6];
    let enc = &resp[6..resp.len() - 32];
    let rx_hash = &resp[resp.len() - 32..];
    let plain = aes256_cbc_decrypt_raw(tcp_key, enc)?;

    let mut hash_in = Vec::with_capacity(6 + plain.len());
    hash_in.extend_from_slice(header);
    hash_in.extend_from_slice(&plain);
    if sha256(&hash_in) != rx_hash {
        return Err("v3 sha256 digest mismatch".into());
    }
    let pad = (header[5] >> 4) as usize;
    if plain.len() < 2 + pad {
        return Err("short decrypted payload".into());
    }
    let v2 = &plain[2..plain.len() - pad];
    unwrap_5a5a(v2)
}

/// Tests whether a token/key pair passes the V3 TCP handshake with the AC.
pub fn verify_handshake(ip: &str, port: u16, token_hex: &str, key_hex: &str) -> Result<(), String> {
    let creds = LanCredentials {
        ip: ip.to_string(),
        port,
        device_id: String::new(),
        token_hex: token_hex.to_string(),
        key_hex: key_hex.to_string(),
    };
    connect_and_auth(&creds).map(|_| ())
}

pub fn lan_roundtrip(
    creds: &LanCredentials,
    base: &AcState,
    pairs: Option<&[(String, String)]>,
) -> AcState {
    let t0 = Instant::now();
    let mut target = base.clone();
    if let Some(kvs) = pairs {
        for (k, v) in kvs {
            target.apply_kv(k, v);
        }
    }
    let dev_id = creds.device_id.trim().parse::<u64>().unwrap_or(0);
    let result = connect_and_auth(creds).and_then(|(mut stream, tcp_key)| {
        thread::sleep(Duration::from_millis(150));
        let mut seq = 1u16;
        if let Some(kvs) = pairs {
            if kvs.iter().any(|(k, _)| k == "toggle_display") {
                let _ = exchange(&mut stream, &tcp_key, dev_id, &build_display_toggle_packet(target.sound), seq);
                seq += 1;
            } else {
                let is_ext = |k: &str| matches!(k, "breeze_away" | "vertical_swing_angle" | "rate_select");
                if kvs.iter().any(|(k, _)| !is_ext(k)) {
                    let _ = exchange(&mut stream, &tcp_key, dev_id, &build_set_packet(&target), seq);
                    seq += 1;
                }
                for (k, _) in kvs.iter() {
                    if let Some(p) = build_ext_set_packet(k, &target, seq as u8) {
                        let _ = exchange(&mut stream, &tcp_key, dev_id, &p, seq);
                        seq += 1;
                    }
                }
            }
        }
        let raw = exchange(&mut stream, &tcp_key, dev_id, &build_query_packet(), seq)?;
        seq = seq.wrapping_add(1);
        let mut st = parse_c0_response(&raw, &target).ok_or_else(|| "could not parse C0 frame".to_string())?;
        if let Ok(bp) = exchange(&mut stream, &tcp_key, dev_id, &build_props_query_packet(seq as u8), seq) {
            parse_props_response(&bp, &mut st);
        }
        seq = seq.wrapping_add(1);
        // Best-effort hardware telemetry (Group 1=compressor, 2=indoor fan, 5=outdoor fan).
        if let Ok(g1) = exchange(&mut stream, &tcp_key, dev_id, &build_group_query_packet(1, 0x04), seq) {
            parse_group1_response(&g1, &mut st);
        }
        seq = seq.wrapping_add(1);
        if let Ok(g2) = exchange(&mut stream, &tcp_key, dev_id, &build_group_query_packet(2, 0x05), seq) {
            parse_group2_response(&g2, &mut st);
        }
        seq = seq.wrapping_add(1);
        if let Ok(g5) = exchange(&mut stream, &tcp_key, dev_id, &build_group_query_packet(5, 0x06), seq) {
            parse_group5_response(&g5, &mut st);
        }
        Ok(st)
    });

    match result {
        Ok(mut st) => {
            st.sync_ms = Some(t0.elapsed().as_millis() as u64);
            st.ip = creds.ip.clone();
            st.port = creds.port;
            st.device_id = creds.device_id.clone();
            st
        }
        Err(err) => {
            let mut st = base.clone();
            st.online = false;
            st.demo_mode = false;
            st.error = Some(err);
            st.sync_ms = Some(t0.elapsed().as_millis() as u64);
            st.updated_at = chrono::Local::now().format("%H:%M:%S").to_string();
            st
        }
    }
}

pub fn spawn_worker(mut creds: LanCredentials, initial_sound: bool) -> (Sender<WorkerCmd>, Receiver<AcState>) {
    let (tx_cmd, rx_cmd) = mpsc::channel::<WorkerCmd>();
    let (tx_state, rx_state) = mpsc::channel::<AcState>();
    thread::spawn(move || {
        let mut last = AcState::sample_demo();
        last.sound = initial_sound;
        while let Ok(cmd) = rx_cmd.recv() {
            let pairs = match &cmd { WorkerCmd::Refresh => None, WorkerCmd::Set(kvs) => Some(kvs.as_slice()) };
            let mut next = lan_roundtrip(&creds, &last, pairs);
            if !next.online && !creds.device_id.trim().is_empty() {
                if let Some(ip) = crate::midea_discover::discover_lan_devices(2500).get(creds.device_id.trim()).cloned() {
                    if ip != creds.ip { creds.ip = ip; next = lan_roundtrip(&creds, &last, pairs); }
                }
            }
            last = next.clone();
            let _ = tx_state.send(next);
        }
    });
    (tx_cmd, rx_state)
}
