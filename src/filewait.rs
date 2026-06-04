use notify::ErrorKind::Generic;
use notify::{RecursiveMode, Watcher};
use std::path::Path;
use tokio::sync::mpsc;
use tracing::{info, warn};

pub(crate) async fn wait_for_file(path: &Path) -> Result<(), notify::Error> {
    if path.exists() { return Ok(()); }
    info!("Device {:?} doesn't exist. Waiting for device creation.", path);

    let parent: &Path = match path.parent() {
        Some(p) => p,
        None => Err(notify::Error { kind: Generic("Path has no parent.".to_string()), paths: vec![] })?
    };

    let (tx, mut rx) = mpsc::channel(64);
    let mut watcher = notify::recommended_watcher(move |result| match tx.blocking_send(result) {
        Ok(_) => {}
        Err(err) => warn!("Failed process file watcher event: {:?}", err)
    })?;

    watcher.watch(parent, RecursiveMode::NonRecursive)?;

    while let Some(res) = rx.recv().await {
        res?;
        if path.exists() { break }
    }

    watcher.unwatch(parent)?;
    Ok(())
}
