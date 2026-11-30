use crate::{
    api::{self, AppState},
    models::*,
    store::{self, Store},
};
use fs2::FileExt;
use std::{
    fs::{File, OpenOptions},
    sync::{Arc, Mutex},
};
use tokio::sync::watch;
use uuid::Uuid;

/// Delay before the first retention sweep after the daemon starts.
const SWEEP_DELAY: u64 = 60;
/// Interval between retention sweeps.
const SWEEP_INTERVAL: u64 = 6 * 60 * 60;

/// Returns the sweep delay and interval in seconds. Debug builds accept
/// `TALA_TEST_RETENTION_SECONDS` so tests need not wait.
fn sweep_timing() -> (u64, u64) {
    #[cfg(debug_assertions)]
    if let Some(seconds) = std::env::var("TALA_TEST_RETENTION_SECONDS")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        return (seconds, seconds);
    }
    (SWEEP_DELAY, SWEEP_INTERVAL)
}

/// Runs the retention sweep periodically until the daemon stops. Failures are
/// logged and retried at the next interval; client requests are unaffected
/// because each step holds the store only for one bounded transaction.
async fn sweep_loop(store: Arc<Mutex<Option<Store>>>) {
    let (delay, interval) = sweep_timing();
    tokio::time::sleep(std::time::Duration::from_secs(delay)).await;
    loop {
        let shared = store.clone();
        match tokio::task::spawn_blocking(move || sweep(&shared)).await {
            Ok(Ok(Some(counts))) => eprintln!(
                "Retention sweep deleted {} thread(s), {} message(s), {} project(s), {} agent(s), {} request result(s) and {} wait event(s)",
                counts.threads,
                counts.messages,
                counts.projects,
                counts.agents,
                counts.request_results,
                counts.wait_events
            ),
            Ok(Ok(None)) => return,
            Ok(Err(e)) => eprintln!("Retention sweep failed: {e}"),
            Err(e) => eprintln!("Retention sweep failed: {e}"),
        }
        tokio::time::sleep(std::time::Duration::from_secs(interval)).await;
    }
}

/// Runs bounded retention steps until nothing expired remains. Returns `None`
/// once the daemon has closed the store.
fn sweep(store: &Mutex<Option<Store>>) -> Result<Option<store::RetentionCounts>> {
    #[cfg(debug_assertions)]
    if std::env::var_os("TALA_TEST_RETENTION_FAIL").is_some() {
        return Err(Failure::new(
            "STORAGE_ERROR",
            "Injected retention failure",
            "Inspect daemon.log.",
        ));
    }
    let mut totals = store::RetentionCounts::default();
    let at = store::now();
    loop {
        let mut guard = store.lock().unwrap_or_else(|p| p.into_inner());
        let Some(db) = guard.as_mut() else {
            return Ok(None);
        };
        let (counts, more) = db.retention_step()?;
        totals.add(&counts);
        if !more {
            db.record_sweep(at, &totals)?;
            return Ok(Some(totals));
        }
        drop(guard);
        std::thread::yield_now();
    }
}

/// Lock generation for current clients. Older releases used `startup.lock`.
pub const STARTUP_LOCK_FILE: &str = "startup-v2.lock";

pub fn lock_file(name: &str) -> std::io::Result<File> {
    store::private_dir(&store::home())?;
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(store::home().join(name))
}
pub fn daemon_lock_available() -> std::io::Result<bool> {
    let lock = lock_file("daemon.lock")?;
    match lock.try_lock_exclusive() {
        Ok(()) => {
            let _ = lock.unlock();
            Ok(true)
        }
        Err(error) if crate::client::startup_lock_contended(&error) => Ok(false),
        Err(error) => Err(error),
    }
}
pub fn read_info() -> Option<DaemonInfo> {
    serde_json::from_slice(&std::fs::read(store::home().join("daemon.json")).ok()?).ok()
}

#[cfg(debug_assertions)]
async fn test_startup_gate(name: &str) -> Result<()> {
    let Ok(path) = std::env::var(name) else {
        return Ok(());
    };
    let path = std::path::PathBuf::from(path);
    std::fs::create_dir_all(&path)?;
    store::private_write(&path.join("ready"), b"ready")?;
    while !path.join("release").exists() {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    Ok(())
}

pub async fn run() -> Result<()> {
    let generation = std::env::var("TALA_START_GENERATION")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or_else(|| {
            Failure::new(
                "INVALID_OPERATION",
                "The daemon process must be started by a Tala client",
                "Run a normal Tala command to start the daemon safely.",
            )
        })?;
    if !crate::lifecycle::can_publish(generation)? {
        return Err(crate::lifecycle::stopped());
    }
    #[cfg(debug_assertions)]
    test_startup_gate("TALA_TEST_STARTUP_GATE").await?;
    if let Some(info) = read_info() {
        if info.protocol_version != PROTOCOL_VERSION && crate::client::live(&info).await {
            return Err(Failure::new(
                "PROTOCOL_MISMATCH",
                "An incompatible daemon already owns this Tala home",
                "Stop it with its matching binary before upgrading.",
            ));
        }
    }
    let lock = lock_file("daemon.lock")?;
    lock.try_lock_exclusive().map_err(|_| {
        Failure::new(
            "DAEMON_ALREADY_RUNNING",
            "A daemon already owns this Tala home",
            "Use tala status or stop.",
        )
    })?;
    let store = Store::open(&store::home().join("tala.sqlite3"))?;
    if !crate::lifecycle::can_publish(generation)? {
        return Err(crate::lifecycle::stopped());
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let info = DaemonInfo {
        pid: std::process::id(),
        port: listener.local_addr()?.port(),
        protocol_version: PROTOCOL_VERSION,
        instance: Uuid::new_v4().to_string(),
    };
    if !crate::lifecycle::publish(generation, &info.instance)? {
        return Err(crate::lifecycle::stopped());
    }
    #[cfg(debug_assertions)]
    test_startup_gate("TALA_TEST_METADATA_GATE").await?;
    store::private_write(
        &store::home().join("daemon.json"),
        &serde_json::to_vec(&info).expect("daemon metadata serializes"),
    )?;
    let (stop, mut rx) = watch::channel(false);
    let state = AppState {
        store: Arc::new(Mutex::new(Some(store))),
        info: info.clone(),
        stop,
        network: crate::listener::Manager::default(),
    };
    // Restores an unexpired network window; loopback service never depends on it.
    state.network.start(&state).await;
    let storage = state.store.clone();
    let sweeper = tokio::spawn(sweep_loop(state.store.clone()));
    let app = api::router(state);
    eprintln!(
        "Tala daemon {} started on localhost:{}",
        info.instance, info.port
    );
    let result=axum::serve(listener,app).with_graceful_shutdown(async move{
        #[cfg(unix)] {
            match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
                Ok(mut sig)=>{tokio::select!{_ = rx.changed()=>{}, _ = tokio::signal::ctrl_c()=>{}, _ = sig.recv()=>{}}}
                Err(_)=>{tokio::select!{_ = rx.changed()=>{}, _ = tokio::signal::ctrl_c()=>{}}}
            }
        }
        #[cfg(not(unix))]{tokio::select!{_ = rx.changed()=>{}, _ = tokio::signal::ctrl_c()=>{}}}
    }).await;
    sweeper.abort();
    // Stop treats the lifetime lock as proof that this instance has exited, so
    // close SQLite before releasing it. Windows keeps a file in use while any
    // handle is open, and background tasks may still hold the shared state.
    match storage.lock() {
        Ok(mut store) => drop(store.take()),
        Err(poisoned) => drop(poisoned.into_inner().take()),
    }
    if read_info().is_some_and(|i| i.instance == info.instance) {
        let _ = std::fs::remove_file(store::home().join("daemon.json"));
    }
    drop(lock);
    result.map_err(Into::into)
}
