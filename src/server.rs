//! The `/process` endpoint.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::Instant;

use axum::body::Bytes;
use axum::extract::{ConnectInfo, DefaultBodyLimit, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use base64::Engine;
use base64::alphabet;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use regex::Regex;
use serde_json::{Map, Value, json};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::archive::{Archive, is_valid_version};
use crate::medal::Medal;
use crate::remotes;

const MAX_BODY_BYTES: usize = 64 * 1024 * 1024;

/// The weather path must look like what `getinstancepath` in client.lua
/// builds. It goes into the table as raw Lua, so anything else is rejected.
static WEATHER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^game:GetService\("ReplicatedStorage"\)(\["[^"\\\r\n]*"\])*$"#).unwrap());

/// Accepts what Python's base64.b64decode accepts: characters outside the
/// alphabet are skipped.
const LENIENT_BASE64: GeneralPurpose = GeneralPurpose::new(
    &alphabet::STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_padding_mode(DecodePaddingMode::Indifferent)
        .with_decode_allow_trailing_bits(true),
);

pub struct Config {
    pub version_cache: bool,
    pub max_concurrent_decompiles: usize,
}

pub struct AppState {
    config: Config,
    medal: Medal,
    archive: Archive,
    decompile_slots: Semaphore,
    /// base64 bytecode -> decompiled source
    decompile_cache: Mutex<HashMap<String, Arc<str>>>,
    weather_by_version: Mutex<HashMap<String, String>>,
}

impl AppState {
    pub fn new(config: Config, medal: Medal, archive: Archive) -> Self {
        Self {
            decompile_slots: Semaphore::new(config.max_concurrent_decompiles),
            config,
            medal,
            archive,
            decompile_cache: Mutex::default(),
            weather_by_version: Mutex::default(),
        }
    }

    pub fn medal(&self) -> &Medal {
        &self.medal
    }
}

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/process", post(process))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(state)
}

/// An error response shaped like FastAPI's: `{"detail": "..."}`.
pub struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "detail": self.1 }))).into_response()
    }
}

fn bad_request(message: impl Into<String>) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, message.into())
}

fn success(output: String) -> Json<Value> {
    Json(json!({ "success": "200", "output": output }))
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

fn client_ip(headers: &HeaderMap, peer: SocketAddr) -> String {
    let header = |name: &str| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .filter(|v| !v.is_empty())
    };
    if let Some(xff) = header("x-forwarded-for") {
        return xff.split(',').next().unwrap_or_default().trim().to_owned();
    }
    header("x-real-ip")
        .map(str::to_owned)
        .unwrap_or_else(|| peer.ip().to_string())
}

async fn process(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let started = Instant::now();
    // escaped so a crafted header or version can't forge log lines
    let ip = client_ip(&headers, peer).escape_debug().to_string();

    let Ok(Value::Object(mut data)) = serde_json::from_slice(&body) else {
        log::warn!("ip={ip} invalid JSON body");
        return Err(bad_request("invalid JSON body"));
    };
    let version = match data.remove("version") {
        Some(Value::String(v)) if !v.is_empty() => v,
        _ => {
            log::warn!("ip={ip} missing version");
            return Err(bad_request("version is required"));
        }
    };
    let v = version.escape_debug().to_string();
    let weather = match data.remove("weather") {
        None | Some(Value::Null) => None,
        Some(Value::String(w)) if WEATHER_RE.is_match(&w) => Some(w),
        Some(_) => {
            log::warn!("ip={ip} version={v} invalid weather path");
            return Err(bad_request("invalid weather path"));
        }
    };

    log::info!(
        "ip={ip} version={v} weather={} scripts={} request received",
        if weather.is_some() { "True" } else { "False" },
        data.len()
    );

    if state.config.version_cache {
        if !is_valid_version(&version) {
            log::warn!("ip={ip} version={v} invalid version");
            return Err(bad_request(format!("invalid version: '{version}'")));
        }
        match state.archive.load(&version) {
            Ok(Some(output)) => {
                log::info!("ip={ip} version={v}, returning cached output");
                return Ok(success(output));
            }
            Ok(None) => {}
            Err(e) => {
                log::error!("ip={ip} version={v} cannot read archive: {e}");
                return Err(ApiError(StatusCode::INTERNAL_SERVER_ERROR, "cannot read version archive".into()));
            }
        }
    }

    let scripts = decompile_all(&state, data).await?;

    let resolved_weather = weather
        .clone()
        .or_else(|| lock(&state.weather_by_version).get(&version).cloned());
    let output = remotes::build(&scripts, &version, resolved_weather.as_deref()).map_err(|e| {
        log::warn!("ip={ip} version={v} extraction failed: {e}");
        ApiError(StatusCode::UNPROCESSABLE_ENTITY, format!("failed to extract remotes: {e}"))
    })?;
    if let Some(weather) = weather {
        lock(&state.weather_by_version).insert(version.clone(), weather);
    }

    let elapsed = started.elapsed().as_secs_f64();
    if resolved_weather.is_none() {
        log::info!("ip={ip} version={v} weather unresolved, returning best-effort output without saving");
        return Ok(success(output));
    }
    if state.config.version_cache {
        if let Err(e) = state.archive.save(&version, &output) {
            log::error!("ip={ip} version={v} cannot save output: {e}");
        }
    }

    log::info!("ip={ip} version={v} processed successfully {elapsed:.2}s");
    Ok(success(output))
}

/// Decompiles every script in the request concurrently. Dropping the
/// returned future (e.g. when the client disconnects) cancels the rest.
async fn decompile_all(
    state: &Arc<AppState>,
    data: Map<String, Value>,
) -> Result<HashMap<String, Arc<str>>, ApiError> {
    let mut tasks = JoinSet::new();
    for (name, value) in data {
        let Value::String(b64) = value else {
            return Err(bad_request(format!("script '{name}' must be a base64 string")));
        };
        let state = state.clone();
        tasks.spawn(async move { decompile_script(&state, &name, b64).await.map(|text| (name, text)) });
    }

    let mut scripts = HashMap::new();
    while let Some(joined) = tasks.join_next().await {
        let (name, text) = joined.map_err(|e| {
            ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("decompile task failed: {e}"))
        })??;
        scripts.insert(name, text);
    }
    Ok(scripts)
}

async fn decompile_script(state: &AppState, name: &str, b64: String) -> Result<Arc<str>, ApiError> {
    if let Some(text) = lock(&state.decompile_cache).get(&b64) {
        return Ok(text.clone());
    }

    let cleaned: String = b64
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='))
        .collect();
    let bytecode = LENIENT_BASE64
        .decode(cleaned)
        .ok()
        .filter(|b| !b.is_empty()) // medal panics on empty input
        .ok_or_else(|| bad_request(format!("script '{name}' is not valid base64")))?;

    let _slot = state.decompile_slots.acquire().await.expect("semaphore is never closed");
    let started = Instant::now();
    match state.medal.decompile(bytecode).await {
        Ok(text) => {
            let text: Arc<str> = text.into();
            lock(&state.decompile_cache).insert(b64, text.clone());
            Ok(text)
        }
        Err(e) => {
            let message = format!(
                "Failed to decompile {name} after {:.2}s: {e}",
                started.elapsed().as_secs_f64()
            );
            log::warn!("{message}");
            Err(ApiError(StatusCode::BAD_GATEWAY, message))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weather_paths() {
        for ok in [
            r#"game:GetService("ReplicatedStorage")"#,
            r#"game:GetService("ReplicatedStorage")["Code"]["assets"]["Weather Value"]"#,
        ] {
            assert!(WEATHER_RE.is_match(ok), "{ok}");
        }
        for bad in [
            r#"game:GetService("ReplicatedStorage")["a"] or loadstring("x")()"#,
            r#"game:GetService("ReplicatedStorage")["a"]"]"#,
            "game:GetService(\"ReplicatedStorage\")[\"a\"]\n",
            "game",
            "abc",
        ] {
            assert!(!WEATHER_RE.is_match(bad), "{bad}");
        }
    }

    #[test]
    fn client_ip_prefers_forwarded_headers() {
        let peer: SocketAddr = "10.0.0.9:1234".parse().unwrap();
        let mut headers = HeaderMap::new();
        assert_eq!(client_ip(&headers, peer), "10.0.0.9");
        headers.insert("x-real-ip", "2.2.2.2".parse().unwrap());
        assert_eq!(client_ip(&headers, peer), "2.2.2.2");
        headers.insert("x-forwarded-for", " 1.1.1.1 , 3.3.3.3".parse().unwrap());
        assert_eq!(client_ip(&headers, peer), "1.1.1.1");
    }
}
