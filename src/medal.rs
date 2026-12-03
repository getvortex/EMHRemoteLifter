//! Runs `medal serve` as a child process and sends it bytecode over
//! localhost HTTP. If medal dies, the next request starts a new one.

use std::net::TcpListener;
use std::path::PathBuf;
use std::time::Duration;

use reqwest::header::CONTENT_TYPE;
use tokio::process::{Child, Command};
use tokio::sync::Mutex;
use tokio::time::{Instant, sleep};

const READY_TIMEOUT: Duration = Duration::from_secs(15);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);
const ATTEMPTS: u64 = 5;

pub struct Medal {
    exe: PathBuf,
    encode_key: u8,
    http: reqwest::Client,
    process: Mutex<Process>,
}

struct Process {
    child: Child,
    port: u16,
}

impl Medal {
    /// Starts medal and waits until it answers.
    pub async fn start(exe: PathBuf, encode_key: u8) -> Result<Self, String> {
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|e| e.to_string())?;
        let process = spawn(&exe, &http).await?;
        Ok(Self { exe, encode_key, http, process: Mutex::new(process) })
    }

    /// The port of a running medal, restarting it if it has exited.
    async fn port(&self) -> Result<u16, String> {
        let mut process = self.process.lock().await;
        match process.child.try_wait() {
            Ok(None) => Ok(process.port),
            Ok(Some(status)) => {
                log::error!("medal exited ({status}), restarting");
                *process = spawn(&self.exe, &self.http).await?;
                Ok(process.port)
            }
            Err(e) => Err(format!("cannot check medal process: {e}")),
        }
    }

    /// Decompiles raw Luau bytecode, retrying up to 5 times.
    pub async fn decompile(&self, bytecode: Vec<u8>) -> Result<String, String> {
        let mut last_error = String::new();
        for attempt in 1..=ATTEMPTS {
            match self.try_decompile(&bytecode).await {
                Ok(text) => return Ok(text),
                Err(e) => last_error = e,
            }
            if attempt < ATTEMPTS {
                sleep(Duration::from_millis(250 * attempt)).await;
            }
        }
        Err(last_error)
    }

    async fn try_decompile(&self, bytecode: &[u8]) -> Result<String, String> {
        let port = self.port().await?;
        let url = format!("http://127.0.0.1:{port}/luau/decompile?encode_key={}", self.encode_key);
        self.http
            .post(url)
            .header(CONTENT_TYPE, "application/octet-stream")
            .body(bytecode.to_vec())
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.without_url().to_string())?
            .text()
            .await
            .map_err(|e| e.without_url().to_string())
    }

    pub async fn shutdown(&self) {
        let _ = self.process.lock().await.child.kill().await;
    }
}

fn free_port() -> Result<u16, String> {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .map_err(|e| format!("cannot find a free port: {e}"))
}

async fn spawn(exe: &PathBuf, http: &reqwest::Client) -> Result<Process, String> {
    let port = free_port()?;
    let mut child = Command::new(exe)
        .args(["serve", "-p", &port.to_string()])
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("cannot start {}: {e}", exe.display()))?;

    let deadline = Instant::now() + READY_TIMEOUT;
    loop {
        if let Ok(resp) = http.get(format!("http://127.0.0.1:{port}/")).send().await {
            if resp.status().as_u16() < 500 {
                log::info!("medal ready on port {port}");
                return Ok(Process { child, port });
            }
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!("medal exited during startup ({status})"));
        }
        if Instant::now() >= deadline {
            let _ = child.kill().await;
            return Err("medal server did not become ready in time".to_owned());
        }
        sleep(Duration::from_millis(250)).await;
    }
}
