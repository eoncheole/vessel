//! File system watcher with debounce for auto-refreshing directory listings.

use std::path::{Path, PathBuf};
use std::time::Duration;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::mpsc;
use tokio::time;

/// Debounce interval for file system events.
const DEBOUNCE_MS: u64 = 100;

/// File system watcher that monitors a directory for changes.
pub struct FsWatcher {
    watcher: RecommendedWatcher,
    rx: mpsc::UnboundedReceiver<Vec<Event>>,
    _tx: mpsc::UnboundedSender<Event>,
    current_path: Option<PathBuf>,
}

impl std::fmt::Debug for FsWatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FsWatcher")
            .field("current_path", &self.current_path)
            .finish()
    }
}

impl FsWatcher {
    /// Create a new file system watcher.
    /// Returns the watcher and a receiver for debounced event batches.
    pub fn new() -> anyhow::Result<Self> {
        let (raw_tx, mut raw_rx) = mpsc::unbounded_channel::<Event>();
        let (batch_tx, batch_rx) = mpsc::unbounded_channel::<Vec<Event>>();

        // Create the notify watcher that sends raw events.
        let tx_clone = raw_tx.clone();
        let watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
            if let Ok(event) = res {
                let _ = tx_clone.send(event);
            }
        })?;

        // Spawn a debounce task that batches events.
        tokio::spawn(async move {
            let mut pending: Vec<Event> = Vec::new();

            loop {
                tokio::select! {
                    event = raw_rx.recv() => {
                        match event {
                            Some(ev) => pending.push(ev),
                            None => break, // Channel closed.
                        }
                    }
                    _ = time::sleep(Duration::from_millis(DEBOUNCE_MS)), if !pending.is_empty() => {
                        let batch = std::mem::take(&mut pending);
                        if batch_tx.send(batch).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        Ok(Self {
            watcher,
            rx: batch_rx,
            _tx: raw_tx,
            current_path: None,
        })
    }

    /// Start watching a directory (non-recursive).
    /// Stops watching the previous directory if any.
    pub fn watch(&mut self, path: &Path) -> anyhow::Result<()> {
        // Unwatch previous path if set.
        if let Some(ref prev) = self.current_path {
            let _ = self.watcher.unwatch(prev);
        }

        self.watcher.watch(path, RecursiveMode::NonRecursive)?;
        self.current_path = Some(path.to_path_buf());
        Ok(())
    }

    /// Stop watching the current directory.
    pub fn unwatch(&mut self) -> anyhow::Result<()> {
        if let Some(ref path) = self.current_path.take() {
            self.watcher.unwatch(path)?;
        }
        Ok(())
    }

    /// Receive the next batch of debounced file system events.
    pub async fn next_event(&mut self) -> Option<Vec<Event>> {
        self.rx.recv().await
    }

    /// The path currently being watched.
    pub fn current_path(&self) -> Option<&Path> {
        self.current_path.as_deref()
    }
}
