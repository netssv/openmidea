use crate::gdrive::{parse_err_response, SCOPE, TOKEN_URL};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn random_token(len: usize) -> String {
    const ALPHA: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_";
    let mut buf = vec![0u8; len];
    let ok = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut buf)).is_ok();
    if !ok {
        let mut seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
        for b in &mut buf {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *b = (seed >> 32) as u8;
        }
    }
    buf.into_iter().map(|b| ALPHA[(b as usize) % ALPHA.len()] as char).collect()
}

fn query_param(req: &str, key: &str) -> Option<String> {
    let line = req.lines().next()?;
    let path = line.split_whitespace().nth(1)?;
    let query = path.split_once('?')?.1;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=')?;
        if k == key { return Some(percent_decode(v)); }
    }
    None
}

fn send_html(mut stream: TcpStream, title: &str, msg: &str) {
    let body = format!(
        "<!doctype html><html lang='es'><head><meta charset='utf-8'><title>{title}</title>\
        <style>body{{background:#1e1f1c;color:#e8e6df;font-family:sans-serif;display:flex;\
        align-items:center;justify-content:center;height:100vh;margin:0}}\
        .card{{background:#262824;border:1px solid #3a3d37;border-radius:12px;padding:28px 32px;max-width:420px;text-align:center}}\
        h1{{font-size:18px;margin:0 0 10px;color:#5d9c92}}p{{font-size:14px;opacity:.9;margin:0}}</style></head>\
        <body><div class='card'><h1>{title}</h1><p>{msg}</p></div></body></html>"
    );
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

pub fn run_browser_oauth(client_id: &str, client_secret: &str) -> Result<String, String> {
    let cid = client_id.trim();
    if cid.is_empty() { return Err("Falta Client ID de Google OAuth (tipo Desktop app).".into()); }
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("No se pudo abrir puerto local: {e}"))?;
    let port = listener.local_addr().map_err(|e| format!("Error de socket local: {e}"))?.port();
    listener.set_nonblocking(true).map_err(|e| format!("Error de socket: {e}"))?;

    let redirect_uri = format!("http://127.0.0.1:{port}/callback");
    let state = random_token(24);
    let verifier = random_token(48);
    let url = format!(
        "{AUTH_URL}?client_id={}&redirect_uri={}&response_type=code&scope={}&access_type=offline&prompt=consent&state={}&code_challenge={}&code_challenge_method=plain",
        percent_encode(cid), percent_encode(&redirect_uri), percent_encode(SCOPE),
        percent_encode(&state), percent_encode(&verifier)
    );
    Command::new("xdg-open").arg(&url).spawn()
        .map_err(|e| format!("No se pudo abrir el navegador (xdg-open): {e}"))?;

    let deadline = Instant::now() + Duration::from_secs(180);
    let code = loop {
        if Instant::now() >= deadline {
            return Err("Tiempo agotado esperando autorización en el navegador.".into());
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                if req.starts_with("GET /favicon") {
                    let _ = stream.write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n");
                    continue;
                }
                if let Some(err) = query_param(&req, "error") {
                    send_html(stream, "Autorización cancelada", "Puedes cerrar esta pestaña y volver a openmidea.");
                    return Err(format!("Google rechazó el acceso: {err}"));
                }
                let got_state = query_param(&req, "state").unwrap_or_default();
                if got_state != state {
                    send_html(stream, "Error de seguridad", "El parámetro state no coincide. Intenta de nuevo.");
                    return Err("Estado OAuth inválido.".into());
                }
                if let Some(code) = query_param(&req, "code") {
                    send_html(stream, "openmidea conectado", "Autorización completada. Ya puedes cerrar esta pestaña.");
                    break code;
                }
                send_html(stream, "Respuesta incompleta", "No se recibió el código de Google. Intenta de nuevo.");
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(format!("Error esperando navegador: {e}")),
        }
    };

    let mut form = vec![
        ("client_id", cid),
        ("code", code.as_str()),
        ("code_verifier", verifier.as_str()),
        ("redirect_uri", redirect_uri.as_str()),
        ("grant_type", "authorization_code"),
    ];
    let sec = client_secret.trim();
    if !sec.is_empty() { form.push(("client_secret", sec)); }
    let v: Value = ureq::post(TOKEN_URL)
        .send_form(&form).map_err(parse_err_response)?
        .into_json().map_err(|e| format!("JSON inválido: {e}"))?;
    v["refresh_token"].as_str().map(str::to_string)
        .ok_or_else(|| "Google no devolvió refresh_token. Intenta revocar el acceso y volver a conectar.".into())
}
