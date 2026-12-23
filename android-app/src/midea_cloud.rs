use crate::config::LanCredentials;
use crate::midea_cloud_http::{
    api_post, base_body, encrypt_iam_password, encrypt_password, random_hex, timestamp, APP_ID,
};
use crate::midea_discover::discover_lan_devices;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
pub struct CloudDevice {
    pub device_id: String,
    pub name: String,
    pub ip: Option<String>,
    pub online: bool,
}

#[derive(Debug, Clone)]
pub struct CloudSession {
    pub client_dev_id: String,
    pub access_token: String,
    pub devices: Vec<CloudDevice>,
}

pub enum LoginResult {
    Linked { creds: LanCredentials },
    ChooseDevice(CloudSession),
}

fn parse_device(item: &Value) -> Option<CloudDevice> {
    let id = item.get("applianceCode").or_else(|| item.get("id"))
        .and_then(|v| v.as_str().map(str::to_string).or_else(|| v.as_u64().map(|n| n.to_string())))?;
    let t = item.get("type").and_then(|v| v.as_str()).unwrap_or("").to_ascii_lowercase();
    if !t.is_empty() && !t.contains("ac") && !t.contains("cc") {
        return None;
    }
    let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("Aire acondicionado").to_string();
    let online = item.get("onlineStatus").and_then(|v| v.as_str().or_else(|| v.as_i64().map(|n| if n == 1 { "1" } else { "0" })))
        .map(|s| s == "1").unwrap_or(false);
    Some(CloudDevice { device_id: id, name, ip: None, online })
}

fn fetch_appliances(client_dev_id: &str, token: &str) -> Vec<CloudDevice> {
    let mut devices = Vec::new();
    let body = base_body(client_dev_id, json!({}));
    if let Ok(data) = api_post("/v1/appliance/user/list/get", &body, token) {
        if let Some(arr) = data.get("list").and_then(|v| v.as_array()) {
            for item in arr { if let Some(d) = parse_device(item) { devices.push(d); } }
        }
    }
    if !devices.is_empty() { return devices; }
    if let Ok(homes) = api_post("/v1/homegroup/list/get", &body, token) {
        if let Some(list) = homes.get("homeList").and_then(|v| v.as_array()) {
            for h in list {
                let hid = h.get("homegroupId").and_then(|v| v.as_str().map(str::to_string).or_else(|| v.as_u64().map(|n| n.to_string())));
                let Some(home_id) = hid else { continue };
                let hb = base_body(client_dev_id, json!({ "homegroupId": home_id }));
                if let Ok(hd) = api_post("/v1/appliance/home/list/get", &hb, token) {
                    if let Some(hlist) = hd.get("homeList").and_then(|v| v.as_array()) {
                        for home in hlist {
                            if let Some(rooms) = home.get("roomList").and_then(|v| v.as_array()) {
                                for r in rooms {
                                    if let Some(apps) = r.get("applianceList").and_then(|v| v.as_array()) {
                                        for a in apps { if let Some(d) = parse_device(a) { devices.push(d); } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    devices
}

fn compute_udpid(appliance_id: u64, big_endian: bool) -> String {
    let bytes = if big_endian {
        appliance_id.to_be_bytes()[2..8].to_vec()
    } else {
        appliance_id.to_le_bytes()[0..6].to_vec()
    };
    let hash = Sha256::digest(&bytes);
    let mut xored = [0u8; 16];
    for i in 0..16 {
        xored[i] = hash[i] ^ hash[i + 16];
    }
    hex::encode(xored)
}

fn fetch_token(client_dev_id: &str, token: &str, appliance_id: u64, big_endian: bool) -> Result<(String, String), String> {
    let udpid = compute_udpid(appliance_id, big_endian);
    let body = base_body(client_dev_id, json!({ "udpid": udpid, "applianceCodes": appliance_id.to_string() }));
    let data = api_post("/v1/iot/secure/getToken", &body, token)?;
    let list = data.get("tokenlist").and_then(|v| v.as_array()).ok_or("La cuenta no devolvió tokens")?;
    for item in list {
        let item_id = item.get("udpId").and_then(|u| u.as_str()).unwrap_or("");
        if item_id.eq_ignore_ascii_case(&udpid) {
            let tok = item.get("token").and_then(|t| t.as_str()).unwrap_or("").to_string();
            let key = item.get("key").and_then(|k| k.as_str()).unwrap_or("").to_string();
            if !tok.is_empty() && !key.is_empty() { return Ok((tok, key)); }
        }
    }
    Err(format!("Sin token para udpid {} ({})", udpid, if big_endian { "big" } else { "little" }))
}

pub fn fetch_lan_for_device(session: &CloudSession, device: &CloudDevice, ip: &str) -> Result<LanCredentials, String> {
    let id_num: u64 = device.device_id.parse().map_err(|_| "ID de equipo inválido".to_string())?;
    let ip_trim = ip.trim();
    let mut last_err = String::from("No se pudo obtener un token válido");
    let mut fallback: Option<(String, String)> = None;
    for big_endian in [true, false] {
        match fetch_token(&session.client_dev_id, &session.access_token, id_num, big_endian) {
            Ok((token_hex, key_hex)) => {
                if !ip_trim.is_empty() {
                    if crate::midea_lan::verify_handshake(ip_trim, 6444, &token_hex, &key_hex).is_ok() {
                        return Ok(LanCredentials {
                            ip: ip_trim.to_string(),
                            port: 6444,
                            device_id: device.device_id.clone(),
                            token_hex,
                            key_hex,
                        });
                    }
                    last_err = format!(
                        "El equipo rechazó el token ({})",
                        if big_endian { "big" } else { "little" }
                    );
                }
                if fallback.is_none() {
                    fallback = Some((token_hex, key_hex));
                }
            }
            Err(e) => last_err = e,
        }
    }
    if let Some((token_hex, key_hex)) = fallback {
        return Ok(LanCredentials {
            ip: ip_trim.to_string(),
            port: 6444,
            device_id: device.device_id.clone(),
            token_hex,
            key_hex,
        });
    }
    Err(last_err)
}

pub fn login_and_discover(account: &str, password: &str) -> Result<LoginResult, String> {
    let account = account.trim();
    if account.is_empty() || password.is_empty() {
        return Err("Ingresa tu correo y contraseña.".into());
    }
    let client_dev_id = random_hex(8);
    let id_data = api_post("/v1/user/login/id/get", &base_body(&client_dev_id, json!({ "loginAccount": account })), "")?;
    let login_id = id_data.get("loginId").and_then(|v| v.as_str()).ok_or("No se obtuvo loginId.")?;
    let login_body = json!({
        "data": { "platform": 2, "deviceId": client_dev_id },
        "iotData": {
            "appId": APP_ID, "src": APP_ID, "clientType": 1, "loginAccount": account,
            "iampwd": encrypt_iam_password(login_id, password),
            "password": encrypt_password(login_id, password),
            "pushToken": random_hex(48), "stamp": timestamp(), "reqId": random_hex(16),
        }
    });
    let session_json = api_post("/mj/user/login", &login_body, "")?;
    let access_token = session_json.pointer("/mdata/accessToken").and_then(|v| v.as_str())
        .ok_or("Credenciales incorrectas o sin token.")?.to_string();

    let mut devices = fetch_appliances(&client_dev_id, &access_token);
    if devices.is_empty() { return Err("No se encontraron aires acondicionados en tu cuenta.".into()); }
    let lan_map = discover_lan_devices(1200);
    for d in &mut devices {
        if let Some(ip) = lan_map.get(&d.device_id) { d.ip = Some(ip.clone()); }
    }
    let session = CloudSession { client_dev_id, access_token, devices };
    if session.devices.len() == 1 {
        if let Some(ip) = session.devices[0].ip.clone() {
            let creds = fetch_lan_for_device(&session, &session.devices[0], &ip)?;
            return Ok(LoginResult::Linked { creds });
        }
    }
    Ok(LoginResult::ChooseDevice(session))
}
