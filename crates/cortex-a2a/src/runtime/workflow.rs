//! Async workflow orchestration: send → await replies → blackboard merge.

use crate::envelope::A2aEnvelope;
use crate::runtime::{RoleContext, RoleGateway};
use crate::services::blackboard_from_envelope;
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct WorkflowEngine;

impl WorkflowEngine {
    /// Record envelope, dispatch synchronously, record replies and blackboard writes.
    pub async fn send_and_collect<F>(
        gateway: &RoleGateway,
        record: &mut F,
        envelope: A2aEnvelope,
        ctx: &RoleContext,
    ) -> Result<Vec<A2aEnvelope>>
    where
        F: FnMut(A2aEnvelope),
    {
        record(envelope.clone());
        let replies = gateway.dispatch_sync(envelope, ctx).await?;
        Self::record_replies(record, ctx, &replies).await;
        Ok(replies)
    }

    /// Dispatch multiple envelopes **concurrently** (JoinSet).
    ///
    /// Returns one reply batch per input envelope, in **input order** (not completion order).
    /// Role concurrency is still gated by `RoleGateway`'s `max_parallel_roles` semaphore.
    pub async fn send_parallel<F>(
        gateway: RoleGateway,
        record: F,
        envelopes: Vec<A2aEnvelope>,
        ctx: RoleContext,
    ) -> Result<Vec<Vec<A2aEnvelope>>>
    where
        F: FnMut(A2aEnvelope) + Send + 'static,
    {
        if envelopes.is_empty() {
            return Ok(Vec::new());
        }
        let record = Arc::new(Mutex::new(record));
        let n = envelopes.len();
        let mut set = tokio::task::JoinSet::new();
        for (idx, envelope) in envelopes.into_iter().enumerate() {
            let gateway = gateway.clone();
            let ctx = ctx.clone();
            let record = record.clone();
            set.spawn(async move {
                {
                    let mut rec = record.lock().await;
                    rec(envelope.clone());
                }
                let replies = gateway.dispatch_sync(envelope, &ctx).await?;
                {
                    let mut rec = record.lock().await;
                    for reply in &replies {
                        rec(reply.clone());
                    }
                }
                for reply in &replies {
                    if let Some(w) = ctx.blackboard.as_deref() {
                        let _ = blackboard_from_envelope(Some(w), &ctx.session_id, reply).await;
                    }
                }
                Ok::<(usize, Vec<A2aEnvelope>), anyhow::Error>((idx, replies))
            });
        }
        let mut slots: Vec<Option<Vec<A2aEnvelope>>> = (0..n).map(|_| None).collect();
        while let Some(joined) = set.join_next().await {
            let (idx, replies) = joined??;
            slots[idx] = Some(replies);
        }
        let mut results = Vec::with_capacity(slots.len());
        for slot in slots {
            let replies = slot.ok_or_else(|| {
                cortex_core::CortexError::Runtime(
                    "incomplete parallel workflow execution: missing index slot".to_string(),
                )
            })?;
            results.push(replies);
        }
        Ok(results)
    }

    async fn record_replies<F>(record: &mut F, ctx: &RoleContext, replies: &[A2aEnvelope])
    where
        F: FnMut(A2aEnvelope),
    {
        for reply in replies {
            record(reply.clone());
            if let Some(w) = ctx.blackboard.as_deref() {
                let _ = blackboard_from_envelope(Some(w), &ctx.session_id, reply).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::A2aBus;
    use crate::payload::A2aPayload;
    use crate::roles::AgentRole;
    use crate::runtime::build_runners;
    use crate::services::NullA2aServices;
    use cortex_core::A2aConfig;
    use std::sync::Arc;
    use uuid::Uuid;

    #[tokio::test]
    async fn send_and_collect_records_replies() {
        let config = A2aConfig {
            enabled: true,
            force_in_process: true,
            ..Default::default()
        };
        let bus = A2aBus::new();
        let gateway = RoleGateway::new(config, bus, build_runners());
        let ctx = RoleContext {
            config: A2aConfig::default(),
            services: Arc::new(NullA2aServices),
            manifests: Arc::new(crate::manifest::RoleManifestRegistry::load(
                &A2aConfig::default(),
                None,
            )),
            session_id: "test".to_string(),
            conversation_id: Uuid::new_v4(),
            task_id: Uuid::new_v4(),
            task: "fix transport".to_string(),
            budget_tokens: 4000,
            include_paths: vec!["src/transport.rs".to_string()],
            exclude_paths: Vec::new(),
            target_symbol: None,
            source_branch: None,
            target_branch: None,
            mode: None,
            repo_root: None,
            blackboard: None,
            force_in_process: true,
        };
        let mut recorded = Vec::new();
        let env = A2aEnvelope::new(
            ctx.conversation_id,
            AgentRole::Gateway,
            AgentRole::PatchPlanner,
            A2aPayload::TaskDelegation {
                task_description: "fix".to_string(),
                context_capsule_uri: "codecortex://test".to_string(),
            },
        )
        .with_task_id(ctx.task_id);
        let replies =
            WorkflowEngine::send_and_collect(&gateway, &mut |e| recorded.push(e), env, &ctx)
                .await
                .expect("dispatch");
        assert!(!replies.is_empty());
        assert!(recorded.len() > 1);
    }

    #[tokio::test]
    async fn send_parallel_dispatches_in_order() {
        let config = A2aConfig {
            enabled: true,
            force_in_process: true,
            ..Default::default()
        };
        let bus = A2aBus::new();
        let gateway = RoleGateway::new(config, bus, build_runners());
        let ctx = RoleContext {
            config: A2aConfig::default(),
            services: Arc::new(NullA2aServices),
            manifests: Arc::new(crate::manifest::RoleManifestRegistry::load(
                &A2aConfig::default(),
                None,
            )),
            session_id: "test_parallel".to_string(),
            conversation_id: Uuid::new_v4(),
            task_id: Uuid::new_v4(),
            task: "fix parallel".to_string(),
            budget_tokens: 4000,
            include_paths: vec!["src/transport.rs".to_string()],
            exclude_paths: Vec::new(),
            target_symbol: None,
            source_branch: None,
            target_branch: None,
            mode: None,
            repo_root: None,
            blackboard: None,
            force_in_process: true,
        };
        let env1 = A2aEnvelope::new(
            ctx.conversation_id,
            AgentRole::Gateway,
            AgentRole::PatchPlanner,
            A2aPayload::TaskDelegation {
                task_description: "task 1".to_string(),
                context_capsule_uri: "codecortex://test1".to_string(),
            },
        )
        .with_task_id(ctx.task_id);
        let env2 = A2aEnvelope::new(
            ctx.conversation_id,
            AgentRole::Gateway,
            AgentRole::Analyzer,
            A2aPayload::TaskDelegation {
                task_description: "task 2".to_string(),
                context_capsule_uri: "codecortex://test2".to_string(),
            },
        )
        .with_task_id(ctx.task_id);

        let results = WorkflowEngine::send_parallel(gateway, |_| {}, vec![env1, env2], ctx)
            .await
            .expect("parallel dispatch");
        assert_eq!(results.len(), 2);
    }
}
