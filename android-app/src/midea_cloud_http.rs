use chrono::Utc;
use hmac::{Hmac, Mac};
use md5::{Digest as Md5Digest, Md5};
use serde_json::{json, Value};
use sha2::Sha256;
use std::time::Duration;

pub const APP_ID: &str = "1010";
const BASE_URL: &str = "https://mp-prod.appsmb.com";
const HMAC_KEY: &str = "PROD_VnoClJI9aikS8dyy";
const IOT_KEY: &str = "meicloud";
const LOGIN_KEY: &str = "ac21b9f9cbfe4ca5a88562ef25e2b768";

type HmacSha256 = Hmac<Sha256>;

pub fn random_hex(bytes: usize) -> String {
    use rand::RngCore;
    let mut out = vec![0u8; bytes];
    rand::thread_rng().fill_bytes(&mut out);
    hex::encode(out)
}

pub fn timestamp() -> String {
    Utc::now().format("%Y%m%d%H%M%S").to_string()
}

fn sign(data: &str, random: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(HMAC_KEY.as_bytes()).expect("hmac key");
    mac.update(IOT_KEY.as_bytes());
    mac.update(data.as_bytes());
    mac.update(random.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

pub fn encrypt_password(login_id: &str, password: &str) -> String {
    let p1 = hex::encode(Sha256::digest(password.as_bytes()));
    hex::encode(Sha256::digest(format!("{login_id}{p1}{LOGIN_KEY}").as_bytes()))
}

pub fn encrypt_iam_password(login_id: &str, password: &str) -> String {
    let m1 = hex::encode(Md5::digest(password.as_bytes()));
    let m2 = hex::encode(Md5::digest(m1.as_bytes()));
    hex::encode(Sha256::digest(format!("{login_id}{m2}{LOGIN_KEY}").as_bytes()))
}

pub fn base_body(device_id: &str, extra: Value) -> Value {
    let mut body = json!({
        "appId": APP_ID, "src": APP_ID, "format": 2, "clientType": 1,
        "language": "en_US", "deviceId": device_id, "stamp": timestamp(), "reqId": random_hex(16),
    });
    if let (Some(dst), Some(src)) = (body.as_object_mut(), extra.as_object()) {
        for (k, v) in src { dst.insert(k.clone(), v.clone()); }
    }
    body
}

pub fn api_post(endpoint: &str, body: &Value, access_token: &str) -> Result<Value, String> {
    let payload = serde_json::to_string(body).map_err(|e| e.to_string())?;
    let rnd = random_hex(16);
    let url = format!("{BASE_URL}/mas/v5/app/proxy?alias={endpoint}");
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(12)).build();
    let resp = agent.post(&url)
        .set("Content-Type", "application/json")
        .set("secretVersion", "1")
        .set("sign", &sign(&payload, &rnd))
        .set("random", &rnd)
        .set("accessToken", access_token)
        .send_string(&payload)
        .map_err(|e| format!("Error de red: {e}"))?;
    let v: Value = resp.into_json().map_err(|e| format!("Respuesta inválida: {e}"))?;
    let code = v.get("code").and_then(|c| c.as_i64().or_else(|| c.as_str().and_then(|s| s.parse().ok()))).unwrap_or(-1);
    if code == 0 {
        return Ok(v.get("data").cloned().unwrap_or(Value::Null));
    }
    let msg = v.get("msg").and_then(|m| m.as_str()).unwrap_or("Error");
    Err(format!("Midea ({code}): {msg}"))
}
