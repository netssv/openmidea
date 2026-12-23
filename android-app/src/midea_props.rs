use crate::midea_packet::wrap_aa_frame;
use crate::models::AcState;

/// `PropertyId.SWING_UD_ANGLE` (0x0009): fixed vertical louver angle (0, 1, 25, 50, 75, 100).
pub const PROP_SWING_UD_ANGLE: u16 = 0x0009;
/// `PropertyId.BREEZE_AWAY` (0x0042): "Prevent Straight Wind" (2 = on, 1 = off).
pub const PROP_BREEZE_AWAY: u16 = 0x0042;
/// `PropertyId.RATE_SELECT` (0x0048): Gear / compressor power cap (50, 75, 100).
pub const PROP_RATE_SELECT: u16 = 0x0048;

/// Builds a `0xB0` `SetPropertiesCommand` frame for a single 1-byte property.
pub fn build_prop_set_packet(prop_id: u16, value: u8, msg_id: u8) -> Vec<u8> {
    let [lo, hi] = prop_id.to_le_bytes();
    let payload = [0xB0, 0x01, lo, hi, 0x01, value];
    wrap_aa_frame(0x02, &payload, msg_id)
}

pub fn build_breeze_away_set_packet(on: bool, msg_id: u8) -> Vec<u8> {
    build_prop_set_packet(PROP_BREEZE_AWAY, if on { 0x02 } else { 0x01 }, msg_id)
}

pub fn build_vertical_angle_set_packet(angle: u8, msg_id: u8) -> Vec<u8> {
    build_prop_set_packet(PROP_SWING_UD_ANGLE, angle, msg_id)
}

pub fn build_rate_select_set_packet(rate: u8, msg_id: u8) -> Vec<u8> {
    build_prop_set_packet(PROP_RATE_SELECT, rate, msg_id)
}

/// Returns a `0xB0` packet if `key` is an extended property (`breeze_away`, `vertical_swing_angle`, `rate_select`).
pub fn build_ext_set_packet(key: &str, state: &AcState, msg_id: u8) -> Option<Vec<u8>> {
    match key {
        "breeze_away" => Some(build_breeze_away_set_packet(state.breeze_away, msg_id)),
        "vertical_swing_angle" => Some(build_vertical_angle_set_packet(state.vertical_swing_angle, msg_id)),
        "rate_select" => Some(build_rate_select_set_packet(state.rate_select, msg_id)),
        _ => None,
    }
}

/// Builds a `0xB1` `GetPropertiesCommand` frame querying breeze away, vertical angle, and gear.
pub fn build_props_query_packet(msg_id: u8) -> Vec<u8> {
    let [b_lo, b_hi] = PROP_BREEZE_AWAY.to_le_bytes();
    let [u_lo, u_hi] = PROP_SWING_UD_ANGLE.to_le_bytes();
    let [r_lo, r_hi] = PROP_RATE_SELECT.to_le_bytes();
    let payload = [0xB1, 0x03, b_lo, b_hi, u_lo, u_hi, r_lo, r_hi];
    wrap_aa_frame(0x03, &payload, msg_id)
}

/// Parses a `0xB0` / `0xB1` `PropertiesResponse` frame into `state`.
pub fn parse_props_response(frame: &[u8], state: &mut AcState) -> bool {
    let Some(start) = frame.windows(2).position(|w| w[0] == 0xAA && w[1] >= 0x10) else {
        return false;
    };
    let p = &frame[start..];
    if p.len() < 13 || (p[10] != 0xB0 && p[10] != 0xB1) {
        return false;
    }
    let count = p[11] as usize;
    let mut props = &p[12..];
    let mut any = false;
    for _ in 0..count {
        if props.len() < 4 {
            break;
        }
        let size = props[3] as usize;
        if size == 0 {
            props = &props[4..];
            continue;
        }
        if props.len() < 4 + size {
            break;
        }
        let id = u16::from_le_bytes([props[0], props[1]]);
        let err = (props[2] & 0x10) != 0;
        if !err && size >= 1 {
            match id {
                PROP_BREEZE_AWAY => {
                    state.breeze_away = props[4] == 0x02;
                    any = true;
                }
                PROP_SWING_UD_ANGLE => {
                    state.vertical_swing_angle = props[4];
                    any = true;
                }
                PROP_RATE_SELECT => {
                    state.rate_select = props[4];
                    any = true;
                }
                _ => {}
            }
        }
        props = &props[4 + size..];
    }
    any
}
