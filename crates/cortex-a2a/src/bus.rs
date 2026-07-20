use crate::envelope::A2aEnvelope;
use crate::roles::AgentRole;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::{broadcast, mpsc};

const BUS_CAPACITY: usize = 1024;

/// In-process message bus for agent envelopes.
#[derive(Clone)]
pub struct A2aBus {
    tx: broadcast::Sender<Arc<A2aEnvelope>>,
    role_inboxes: Arc<dashmap::DashMap<AgentRole, mpsc::Sender<Arc<A2aEnvelope>>>>,
    /// Role-inbox deliveries dropped because the channel was closed (not backpressure waits).
    inbox_drops: Arc<AtomicU64>,
    /// Broadcast publishes with zero active firehose subscribers (informational).
    broadcast_no_subscribers: Arc<AtomicU64>,
}

impl A2aBus {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(BUS_CAPACITY);
        Self {
            tx,
            role_inboxes: Arc::new(dashmap::DashMap::new()),
            inbox_drops: Arc::new(AtomicU64::new(0)),
            broadcast_no_subscribers: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn register_role(
        &self,
        role: AgentRole,
        buffer: usize,
    ) -> mpsc::Receiver<Arc<A2aEnvelope>> {
        // Default buffer raised for bursty multi-role workflows.
        let (role_tx, role_rx) = mpsc::channel(buffer.max(64));
        self.role_inboxes.insert(role, role_tx);
        role_rx
    }

    pub async fn publish(&self, envelope: A2aEnvelope) {
        let arc = Arc::new(envelope);
        match self.tx.send(arc.clone()) {
            Ok(_) => {}
            Err(_) => {
                // No broadcast subscribers — common when only role inboxes are used.
                self.broadcast_no_subscribers
                    .fetch_add(1, Ordering::Relaxed);
            }
        }
        if let Some(inbox) = self.role_inboxes.get(&arc.receiver) {
            let role = arc.receiver;
            // Prefer try_send so a stalled role cannot block the publisher forever.
            match inbox.try_send(arc.clone()) {
                Ok(()) => {}
                Err(mpsc::error::TrySendError::Full(returned)) => {
                    // Slow consumer: await with backpressure.
                    if inbox.send(returned).await.is_err() {
                        self.inbox_drops.fetch_add(1, Ordering::Relaxed);
                        tracing::warn!(?role, "a2a bus: role inbox closed; envelope dropped");
                    }
                }
                Err(mpsc::error::TrySendError::Closed(_)) => {
                    self.inbox_drops.fetch_add(1, Ordering::Relaxed);
                    tracing::warn!(?role, "a2a bus: role inbox closed; envelope dropped");
                }
            }
        }
    }

    pub fn subscribe_all(&self) -> broadcast::Receiver<Arc<A2aEnvelope>> {
        self.tx.subscribe()
    }

    /// Cumulative role-inbox drop count (closed channel).
    pub fn inbox_drop_count(&self) -> u64 {
        self.inbox_drops.load(Ordering::Relaxed)
    }
}

impl Default for A2aBus {
    fn default() -> Self {
        Self::new()
    }
}
