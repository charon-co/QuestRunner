use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const DEVTOOLS_KEY: &str = "DANGEROUS_ENABLE_DEVTOOLS_ONLY_ENABLE_IF_YOU_KNOW_WHAT_YOU_ARE_DOING";
pub const OAUTH_RELAY_PORT: u16 = 43210;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordDevtoolsStatus {
    pub found_files: Vec<String>,
    pub enabled: bool,
    pub updated_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthRelayStatus {
    pub running: bool,
    pub port: u16,
    pub url: String,
}

static OAUTH_RELAY_HANDLE: once_cell::sync::Lazy<Mutex<Option<tokio::task::JoinHandle<()>>>> =
    once_cell::sync::Lazy::new(|| Mutex::new(None));

fn discord_settings_candidates() -> Vec<PathBuf> {
    let channels = ["discord", "discordptb", "discordcanary"];
    let mut paths = Vec::new();

    #[cfg(target_os = "windows")]
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let base = PathBuf::from(appdata);
        for channel in channels {
            paths.push(base.join(channel).join("settings.json"));
        }
    }

    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        let base = PathBuf::from(home)
            .join("Library")
            .join("Application Support");
        for channel in channels {
            paths.push(base.join(channel).join("settings.json"));
        }
    }

    #[cfg(target_os = "linux")]
    if let Some(config_home) = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    {
        for channel in channels {
            paths.push(config_home.join(channel).join("settings.json"));
        }
    }

    paths
}

fn patch_settings_file(path: &Path) -> Result<bool, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    let mut doc: Value = if raw.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(&raw)
            .map_err(|e| format!("Invalid JSON in {}: {e}", path.display()))?
    };

    let obj = doc
        .as_object_mut()
        .ok_or_else(|| format!("Expected JSON object in {}", path.display()))?;

    let already_enabled = obj
        .get(DEVTOOLS_KEY)
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if already_enabled {
        return Ok(false);
    }

    obj.insert(DEVTOOLS_KEY.to_string(), Value::Bool(true));
    let formatted = serde_json::to_string_pretty(&doc)
        .map_err(|e| format!("Failed to serialize {}: {e}", path.display()))?;
    std::fs::write(path, format!("{formatted}\n"))
        .map_err(|e| format!("Failed to write {}: {e}", path.display()))?;
    Ok(true)
}

fn is_devtools_enabled_in_file(path: &Path) -> bool {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return false;
    };
    let Ok(doc) = serde_json::from_str::<Value>(&raw) else {
        return false;
    };
    doc.get(DEVTOOLS_KEY)
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

#[tauri::command]
pub fn get_discord_devtools_status() -> DiscordDevtoolsStatus {
    let candidates: Vec<PathBuf> = discord_settings_candidates()
        .into_iter()
        .filter(|p| p.exists())
        .collect();
    let found_files: Vec<String> = candidates
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let enabled =
        !candidates.is_empty() && candidates.iter().all(|p| is_devtools_enabled_in_file(p));

    DiscordDevtoolsStatus {
        found_files,
        enabled,
        updated_files: Vec::new(),
    }
}

#[tauri::command]
pub fn enable_discord_devtools() -> Result<DiscordDevtoolsStatus, String> {
    let candidates: Vec<PathBuf> = discord_settings_candidates()
        .into_iter()
        .filter(|p| p.exists())
        .collect();
    if candidates.is_empty() {
        return Err("No Discord settings.json found in standard application folders.".into());
    }

    let mut updated_files = Vec::new();
    for path in &candidates {
        if patch_settings_file(path)? {
            updated_files.push(path.to_string_lossy().into_owned());
        }
    }

    Ok(DiscordDevtoolsStatus {
        found_files: candidates
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect(),
        enabled: true,
        updated_files,
    })
}

fn is_allowed_discord_relay_url(raw: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(raw) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    host == "discord.com" || host.ends_with(".discord.com")
}

#[derive(Deserialize)]
struct RelayRequest {
    url: String,
    method: Option<String>,
    headers: Option<HashMap<String, String>>,
    body: Option<String>,
}

async fn write_http_response(
    stream: &mut tokio::net::TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
) {
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type, Authorization\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes()).await;
    let _ = stream.write_all(body).await;
    let _ = stream.flush().await;
}

async fn handle_relay_connection(mut stream: tokio::net::TcpStream, client: reqwest::Client) {
    let mut buf = vec![0u8; 65536];
    let Ok(n) = stream.read(&mut buf).await else {
        return;
    };
    if n == 0 {
        return;
    }
    let raw = String::from_utf8_lossy(&buf[..n]);
    let mut lines = raw.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");

    if method == "OPTIONS" {
        write_http_response(&mut stream, 204, "No Content", "text/plain", b"").await;
        return;
    }

    if method == "GET" && (path == "/" || path == "/health") {
        let payload = br#"{"ok":true,"service":"questrunner-oauth-relay"}"#;
        write_http_response(&mut stream, 200, "OK", "application/json", payload).await;
        return;
    }

    if method != "POST" {
        write_http_response(
            &mut stream,
            405,
            "Method Not Allowed",
            "application/json",
            br#"{"error":"Method not allowed"}"#,
        )
        .await;
        return;
    }

    let body_str = raw.split("\r\n\r\n").nth(1).unwrap_or("");
    let Ok(req) = serde_json::from_str::<RelayRequest>(body_str) else {
        write_http_response(
            &mut stream,
            400,
            "Bad Request",
            "application/json",
            br#"{"error":"Invalid relay payload"}"#,
        )
        .await;
        return;
    };

    if !is_allowed_discord_relay_url(&req.url) {
        write_http_response(
            &mut stream,
            403,
            "Forbidden",
            "application/json",
            br#"{"error":"Only https://discord.com URLs are allowed"}"#,
        )
        .await;
        return;
    }

    let req_method = req
        .method
        .as_deref()
        .and_then(|m| reqwest::Method::from_bytes(m.as_bytes()).ok())
        .unwrap_or(reqwest::Method::POST);

    let mut builder = client.request(req_method, &req.url);
    if let Some(headers) = req.headers {
        for (k, v) in headers {
            if k.eq_ignore_ascii_case("host") || k.eq_ignore_ascii_case("content-length") {
                continue;
            }
            builder = builder.header(k, v);
        }
    }
    if let Some(body) = req.body {
        builder = builder.body(body);
    }

    match builder.send().await {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let reason = resp.status().canonical_reason().unwrap_or("OK");
            let ct = resp
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("application/json")
                .to_string();
            let bytes = resp.bytes().await.unwrap_or_default();
            write_http_response(&mut stream, status, reason, &ct, &bytes).await;
        }
        Err(e) => {
            let msg = format!(r#"{{"error":{}}}"#, json!(e.to_string()));
            write_http_response(
                &mut stream,
                502,
                "Bad Gateway",
                "application/json",
                msg.as_bytes(),
            )
            .await;
        }
    }
}

fn current_relay_status() -> OAuthRelayStatus {
    let mut guard = OAUTH_RELAY_HANDLE.lock().unwrap();
    let running = match guard.as_ref() {
        Some(handle) if !handle.is_finished() => true,
        Some(_) => {
            *guard = None;
            false
        }
        None => false,
    };
    OAuthRelayStatus {
        running,
        port: OAUTH_RELAY_PORT,
        url: format!("http://127.0.0.1:{OAUTH_RELAY_PORT}"),
    }
}

#[tauri::command]
pub fn get_oauth_relay_status() -> OAuthRelayStatus {
    current_relay_status()
}

#[tauri::command]
pub async fn start_oauth_relay() -> Result<OAuthRelayStatus, String> {
    if current_relay_status().running {
        return Ok(current_relay_status());
    }

    let listener = TcpListener::bind(("127.0.0.1", OAUTH_RELAY_PORT))
        .await
        .map_err(|e| format!("Failed to bind OAuth relay on 127.0.0.1:{OAUTH_RELAY_PORT}: {e}"))?;
    let client = reqwest::Client::new();

    let handle = tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let c = client.clone();
                    tokio::spawn(handle_relay_connection(stream, c));
                }
                Err(_) => break,
            }
        }
    });

    *OAUTH_RELAY_HANDLE.lock().unwrap() = Some(handle);
    Ok(current_relay_status())
}

#[tauri::command]
pub fn stop_oauth_relay() -> OAuthRelayStatus {
    if let Some(handle) = OAUTH_RELAY_HANDLE.lock().unwrap().take() {
        handle.abort();
    }
    current_relay_status()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_settings_file_enables_devtools_and_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        std::fs::write(&file, r#"{"IS_MINIMIZED": false}"#).unwrap();

        assert_eq!(patch_settings_file(&file).unwrap(), true);
        assert!(is_devtools_enabled_in_file(&file));
        assert_eq!(patch_settings_file(&file).unwrap(), false);
    }

    #[test]
    fn relay_allows_only_https_discord_urls() {
        assert!(is_allowed_discord_relay_url(
            "https://discord.com/api/v9/oauth2/authorize"
        ));
        assert!(is_allowed_discord_relay_url(
            "https://canary.discord.com/api/v9/users/@me"
        ));
        assert!(!is_allowed_discord_relay_url(
            "http://discord.com/api/v9/users/@me"
        ));
        assert!(!is_allowed_discord_relay_url(
            "https://evil.example.com/steal"
        ));
        assert!(!is_allowed_discord_relay_url(
            "http://127.0.0.1:8080/internal"
        ));
    }
}
