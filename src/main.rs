use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;
use std::sync::Arc;

use auto_updater::archive::Archive;
use auto_updater::logger;
use auto_updater::medal::Medal;
use auto_updater::server::{self, AppState, Config};

fn env_or<T: FromStr>(name: &str, default: T) -> Result<T, String> {
    match env::var(name) {
        Ok(value) => value
            .trim()
            .parse()
            .map_err(|_| format!("{name} has an invalid value: {value:?}")),
        Err(_) => Ok(default),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let _ = dotenvy::dotenv();
    logger::init("requests.log");
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            log::error!("{e}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    let port: u16 = env_or("PORT", 4943)?;
    let max_concurrent_decompiles: usize = env_or("MAX_CONCURRENT_DECOMPILES", 8)?;
    if max_concurrent_decompiles == 0 {
        return Err("MAX_CONCURRENT_DECOMPILES must be at least 1".into());
    }
    let version_cache = env::var("VERSION_CACHE")
        .map(|v| v.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(true);
    let encode_key: u8 = env_or("MEDAL_ENCODE_KEY", 203)?;
    let medal_path = env::var_os("MEDAL_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(if cfg!(windows) { "medal.exe" } else { "medal" }));
    let medal_path = env::current_dir().map_err(|e| e.to_string())?.join(medal_path);

    let medal = Medal::start(medal_path, encode_key).await?;
    let config = Config { version_cache, max_concurrent_decompiles };
    let state = Arc::new(AppState::new(config, medal, Archive::new("decompiled")));

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .map_err(|e| format!("cannot listen on port {port}: {e}"))?;
    log::info!("listening on 0.0.0.0:{port} (version cache {})", if version_cache { "on" } else { "off" });

    let app = server::router(state.clone()).into_make_service_with_connect_info::<SocketAddr>();
    let result = axum::serve(listener, app).with_graceful_shutdown(shutdown_signal()).await;
    state.medal().shutdown().await;
    result.map_err(|e| e.to_string())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
    log::info!("shutting down");
}
