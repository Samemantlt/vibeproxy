use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

/// All events that flow through the application event bus.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum AppEvent {
    SessionStarted {
        session_id: String,
    },
    SessionStopped {
        session_id: String,
    },
    SessionCrashed {
        session_id: String,
        exit_code: Option<i32>,
    },
    LogLine {
        session_id: String,
        line: String,
        /// "stdout" or "stderr"
        stream: String,
    },
    SubscriptionRefreshed {
        subscription_id: String,
        profile_count: usize,
    },
}

/// Broadcast channel that distributes events to all WebSocket subscribers.
pub struct EventBus {
    tx: broadcast::Sender<AppEvent>,
}

impl EventBus {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(2048);
        Self { tx }
    }

    /// Subscribe to receive all future events.
    pub fn subscribe(&self) -> broadcast::Receiver<AppEvent> {
        self.tx.subscribe()
    }

    /// Publish an event to all current subscribers.
    pub fn publish(&self, event: AppEvent) {
        // A send error just means there are no receivers; that's fine.
        let _ = self.tx.send(event);
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}
