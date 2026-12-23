use crate::midea_packet::wrap_aa_frame;
use crate::models::AcState;

/// Builds a Midea `GetGroupDataCommand` (groups 1=compressor, 2=indoor fan, 5=outdoor fan).
pub fn build_group_query_packet(group: u8, msg_id: u8) -> Vec<u8> {
    let mut payload = [0u8; 20];
    payload[0] = 0x41;
    payload[1] = 0x21;
    payload[2] = 0x01;
    payload[3] = 0x40 | (group & 0x0F);
    wrap_aa_frame(0x03, &payload, msg_id)
}

fn find_c1_payload(frame: &[u8], expected_group: u8) -> Option<&[u8]> {
    let start = frame.windows(2).position(|w| w[0] == 0xAA && w[1] >= 0x18)?;
    let p = &frame[start..];
    if p.len() < 25 || p[10] != 0xC1 || p[11] != 0x21 || (p[13] & 0x0F) != expected_group {
        return None;
    }
    Some(&p[10..])
}

/// Parses Group 1 response (compressor Hz, current, voltage, coil/discharge temps).
pub fn parse_group1_response(frame: &[u8], st: &mut AcState) -> bool {
    let Some(p) = find_c1_payload(frame, 1) else {
        return false;
    };
    st.compressor_freq_hz = Some(p[4]);
    st.compressor_current_a = Some(p[7]);
    if p[8] > 50 {
        st.compressor_voltage_v = Some(p[8]);
    }
    // Keep C0's 0.1 °C precision when already present; only fill from Group 1 as fallback.
    if st.indoor_temperature.is_none() && p[10] != 0 && p[10] != 0xFF {
        st.indoor_temperature = Some(((p[10] as f64) - 30.0) / 2.0);
    }
    if p[11] != 0 && p[11] != 0xFF {
        st.indoor_coil_temp = Some(((p[11] as f64) - 30.0) / 2.0);
    }
    if p[12] != 0 && p[12] != 0xFF {
        st.outdoor_coil_temp = Some(((p[12] as f64) - 50.0) / 2.0);
    }
    if st.outdoor_temperature.is_none() && p[13] != 0 && p[13] != 0xFF {
        st.outdoor_temperature = Some(((p[13] as f64) - 50.0) / 2.0);
    }
    if p[14] != 0 && p[14] != 0xFF {
        st.discharge_temp = Some(p[14]);
    }
    true
}

/// Parses Group 2 response (indoor fan RPM).
pub fn parse_group2_response(frame: &[u8], st: &mut AcState) -> bool {
    let Some(p) = find_c1_payload(frame, 2) else {
        return false;
    };
    st.indoor_fan_rpm = Some((p[5] as u16) * 8);
    true
}

/// Parses Group 5 response (outdoor fan RPM).
pub fn parse_group5_response(frame: &[u8], st: &mut AcState) -> bool {
    let Some(p) = find_c1_payload(frame, 5) else {
        return false;
    };
    st.outdoor_fan_rpm = Some((p[8] as u16) * 8);
    true
}
