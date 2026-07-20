//! Shared A2A blackboard types and trait for cross-crate insight persistence.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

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

/// FNV-1a 64-bit (fixed algorithm — not `std` DefaultHasher, which is unstable across rustc).
fn fnv1a64_parts(parts: &[&str]) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;
    let mut hash = FNV_OFFSET;
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            // Domain separator between fields so ("ab","c") ≠ ("a","bc").
            hash ^= 0xff;
            hash = hash.wrapping_mul(FNV_PRIME);
        }
        for byte in part.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(FNV_PRIME);
        }
    }
    hash
}

/// Compute stable insight id for idempotent writes.
///
/// Uses a fixed FNV-1a 64-bit mix so ids remain stable across Rust toolchain upgrades.
pub fn insight_id(session_id: &str, role: &str, target: &str, summary: &str) -> String {
    let h = fnv1a64_parts(&[session_id, role, target, summary]);
    format!("insight:{h:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insight_id_is_stable_and_domain_separated() {
        let a = insight_id("s1", "analyzer", "mod::Foo", "risk high");
        let b = insight_id("s1", "analyzer", "mod::Foo", "risk high");
        assert_eq!(a, b);
        assert!(a.starts_with("insight:"));
        assert_eq!(a.len(), "insight:".len() + 16);

        // Domain separation: different field boundaries must not collide.
        let c = insight_id("s1", "analyzer", "mod::Fo", "o risk high");
        assert_ne!(a, c);
    }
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
