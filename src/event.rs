//! Event system — multiplexes terminal, filesystem, and background task events.

use std::time::Duration;

use crossterm::event::{Event as CrosstermEvent, EventStream, KeyEvent, MouseEvent};
use tokio::sync::mpsc;

/// Application-level events.
#[derive(Debug)]
pub enum AppEvent {
    /// A key was pressed.
    Key(KeyEvent),
    /// A mouse event occurred.
    Mouse(MouseEvent),
    /// The terminal was resized.
    Resize(u16, u16),
    /// A file system change was detected.
    FsChange(Vec<notify::Event>),
    /// A periodic tick for animations/updates.
    Tick,
    /// A background task completed.
    TaskComplete(TaskResult),
}

/// Result from a completed background task.
#[derive(Debug)]
pub struct TaskResult {
    /// Identifier for the task.
    pub id: String,
    /// Whether the task succeeded.
    pub success: bool,
    /// Optional message.
    pub message: Option<String>,
}

/// Handles event collection from multiple sources using tokio::select!.
#[derive(Debug)]
pub struct EventHandler {
    /// Channel receiver for app events.
    rx: mpsc::UnboundedReceiver<AppEvent>,
}

impl EventHandler {
    /// Create a new event handler that listens to all event sources.
    pub fn new(tick_rate: Duration) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();

        // Spawn terminal event reader
        let tx_keys = tx.clone();
        tokio::spawn(async move {
            use futures_lite::StreamExt;
            let mut reader = EventStream::new();
            loop {
                if let Some(Ok(event)) = reader.next().await {
                    let app_event = match event {
                        CrosstermEvent::Key(key) => AppEvent::Key(key),
                        CrosstermEvent::Mouse(mouse) => AppEvent::Mouse(mouse),
                        CrosstermEvent::Resize(w, h) => AppEvent::Resize(w, h),
                        _ => continue,
                    };
                    if tx_keys.send(app_event).is_err() {
                        break;
                    }
                }
            }
        });

        // Spawn tick timer
        let tx_tick = tx.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(tick_rate);
            loop {
                interval.tick().await;
                if tx_tick.send(AppEvent::Tick).is_err() {
                    break;
                }
            }
        });

        Self { rx }
    }

    /// Wait for the next event.
    pub async fn next(&mut self) -> anyhow::Result<AppEvent> {
        self.rx
            .recv()
            .await
            .ok_or_else(|| anyhow::anyhow!("Event channel closed"))
    }
}
