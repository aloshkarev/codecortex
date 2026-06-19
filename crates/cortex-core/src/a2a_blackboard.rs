//! Shared A2A blackboard types and trait for cross-crate insight persistence.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::Result;

/// Agent insight posted to the shared graph blackboard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInsightRecord {
    pub id: String,
    pub session_id: String,
    pub conversation_id: String,
    pub role: String,
    pub summary: String,
    pub target_qualified_name: String,
    pub risk_level: String,
    pub suggested_action: String,
    pub created_at: DateTime<Utc>,
}

/// Compute stable insight id for idempotent writes.
pub fn insight_id(session_id: &str, role: &str, target: &str, summary: &str) -> String {
    let mut h = DefaultHasher::new();
    session_id.hash(&mut h);
    role.hash(&mut h);
    target.hash(&mut h);
    summary.hash(&mut h);
    format!("insight:{:016x}", h.finish())
}

/// Optional graph-backed blackboard for cross-agent insight sharing.
#[async_trait]
pub trait A2aBlackboard: Send + Sync {
    async fn upsert_session(
        &self,
        session_id: &str,
        conversation_id: &str,
        state: &str,
    ) -> Result<()>;

    async fn write_insight(&self, insight: &AgentInsightRecord) -> Result<()>;

    async fn write_mutation_hint(
        &self,
        session_id: &str,
        conversation_id: &str,
        file_path: &str,
        event_type: &str,
    ) -> Result<()>;

    async fn prune_session_insights(&self, session_id: &str, ttl_secs: u64) -> Result<usize>;

    async fn list_insights(&self, session_id: &str) -> Result<Vec<AgentInsightRecord>>;
}
