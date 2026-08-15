//! Closed-loop SDD workflow: stop rules, write scope, idempotent spawn.

use cortex_a2a::{
    A2aHub, A2aMessage, A2aPart, AgentRole, SendMessageConfigurationWire, SendMessageRequestWire,
    SpawnSessionRequest, WORKFLOW_CLOSED_LOOP_SDD,
};
use cortex_core::{A2aConfig, A2aTaskStoreKind};
use serde_json::json;
use std::path::Path;
use uuid::Uuid;

fn enabled_hub() -> A2aHub {
    A2aHub::new(A2aConfig {
        enabled: true,
        force_in_process: true,
        ..A2aConfig::default()
    })
}

fn sled_hub(dir: &Path) -> A2aHub {
    A2aHub::new(A2aConfig {
        enabled: true,
        force_in_process: true,
        task_store: A2aTaskStoreKind::Sled,
        task_store_path: dir.join("tasks.db"),
        ..A2aConfig::default()
    })
}

fn closed_loop_req(cycle: &str, task: &str) -> SpawnSessionRequest {
    let mut req = SpawnSessionRequest::with_scope(
        "cycle",
        WORKFLOW_CLOSED_LOOP_SDD,
        vec!["crates/foo/src/".to_string()],
        2000,
    );
    req.cycle_id = Some(cycle.to_string());
    req.client_task_id = Some(task.to_string());
    req.attempt = Some(1);
    req
}

async fn wait_closed_loop(hub: &A2aHub, task_id: &str) {
    for _ in 0..50 {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        if hub
            .get_task_wire(task_id)
            .ok()
            .and_then(|w| w.metadata)
            .and_then(|m| m.get("closed_loop").cloned())
            .is_some()
        {
            return;
        }
    }
    panic!("closed_loop metadata missing for {task_id}");
}

fn advance(
    hub: &A2aHub,
    task_id: &str,
    context_id: &str,
    data: serde_json::Value,
) -> serde_json::Value {
    let send = SendMessageRequestWire {
        message: A2aMessage {
            message_id: Uuid::new_v4().to_string(),
            context_id: Some(context_id.to_string()),
            task_id: Some(task_id.to_string()),
            role: "user".to_string(),
            parts: vec![A2aPart {
                text: Some("advance".to_string()),
                data: Some(data),
                metadata: None,
                media_type: None,
            }],
            metadata: None,
            extensions: vec![],
        },
        configuration: Some(SendMessageConfigurationWire {
            return_immediately: true,
            history_length: None,
        }),
    };
    let resumed = hub
        .send_message_with_options(send, Some(WORKFLOW_CLOSED_LOOP_SDD), &[])
        .expect("resume");
    resumed
        .task
        .as_ref()
        .and_then(|t| t.metadata.as_ref())
        .and_then(|m| m.get("closed_loop"))
        .cloned()
        .unwrap_or(json!({}))
}

#[tokio::test]
async fn closed_loop_spawn_waits_for_external_and_stops_on_exhausted_attempts() {
    let hub = enabled_hub();
    let resp = hub
        .spawn_session(closed_loop_req("cycle-stop", "task-stop"))
        .expect("spawn");
    wait_closed_loop(&hub, &resp.task_id).await;
    let closed = advance(
        &hub,
        &resp.task_id,
        &resp.context_id,
        json!({
            "implementer_attempts": 3,
            "regression_improved": false,
            "symbol_refs": ["handle_create_session"],
            "include_paths": ["crates/foo/src/"]
        }),
    );
    assert_eq!(
        closed.get("stage").and_then(|v| v.as_str()),
        Some("stopped"),
        "exhausted implementer attempts must stop the cycle: {closed}"
    );
    assert_eq!(
        closed.get("stop_reason").and_then(|v| v.as_str()),
        Some("max_implementer_attempts")
    );
}

#[tokio::test]
async fn closed_loop_hub_stops_when_index_stays_unfresh_after_repairs() {
    let hub = enabled_hub();
    let resp = hub
        .spawn_session(closed_loop_req("cycle-unfresh", "task-unfresh"))
        .expect("spawn");
    wait_closed_loop(&hub, &resp.task_id).await;
    let closed = advance(
        &hub,
        &resp.task_id,
        &resp.context_id,
        json!({
            "index_repair_attempts": 2,
            "freshness": "stale",
            "symbol_refs": ["handle_create_session"]
        }),
    );
    assert_eq!(
        closed.get("stage").and_then(|v| v.as_str()),
        Some("stopped")
    );
    assert_eq!(
        closed.get("stop_reason").and_then(|v| v.as_str()),
        Some("index_unfresh_after_repairs")
    );
}

#[tokio::test]
async fn closed_loop_hub_stops_on_clock_model_suspicion() {
    let hub = enabled_hub();
    let resp = hub
        .spawn_session(closed_loop_req("cycle-clock", "task-clock"))
        .expect("spawn");
    wait_closed_loop(&hub, &resp.task_id).await;
    let closed = advance(
        &hub,
        &resp.task_id,
        &resp.context_id,
        json!({
            "regression_detected": true,
            "health_score_changed": false,
            "symbol_refs": ["handle_create_session"]
        }),
    );
    assert_eq!(
        closed.get("stage").and_then(|v| v.as_str()),
        Some("stopped")
    );
    assert_eq!(
        closed.get("stop_reason").and_then(|v| v.as_str()),
        Some("clock_model_suspicion")
    );
}

#[tokio::test]
async fn idempotent_spawn_reattaches_instead_of_resetting() {
    let hub = enabled_hub();
    let req = closed_loop_req("cycle-idemp", "task-idemp");
    let first = hub.spawn_session(req.clone()).expect("spawn1");
    wait_closed_loop(&hub, &first.task_id).await;
    let second = hub.spawn_session(req).expect("spawn2");
    assert_eq!(second.task_id, first.task_id);
    assert_eq!(second.warnings, vec!["idempotent_in_progress".to_string()]);
}

#[tokio::test]
async fn restart_replays_cached_result_and_keeps_attempt_counter() {
    let dir = tempfile::tempdir().unwrap();
    let req = closed_loop_req("cycle-restart", "task-restart");
    let first_id;
    {
        let hub = sled_hub(dir.path());
        let resp = hub.spawn_session(req.clone()).expect("spawn1");
        wait_closed_loop(&hub, &resp.task_id).await;
        first_id = resp.task_id.clone();
        let closed = advance(
            &hub,
            &resp.task_id,
            &resp.context_id,
            json!({
                "implementer_attempts": 3,
                "regression_improved": false,
                "symbol_refs": ["handle_create_session"],
                "include_paths": ["crates/foo/src/"]
            }),
        );
        assert_eq!(
            closed.get("stage").and_then(|v| v.as_str()),
            Some("stopped")
        );
        assert_eq!(
            closed.get("stop_reason").and_then(|v| v.as_str()),
            Some("max_implementer_attempts")
        );
        assert_eq!(
            closed.get("implementer_attempts").and_then(|v| v.as_u64()),
            Some(3)
        );
    }

    let hub2 = sled_hub(dir.path());
    let second = hub2.spawn_session(req).expect("spawn after restart");
    assert_eq!(second.task_id, first_id, "task UUID must be deterministic");
    assert_eq!(second.warnings, vec!["idempotent_replay".to_string()]);
    assert_eq!(
        second
            .result
            .as_ref()
            .and_then(|r| r.get("stop_reason"))
            .and_then(|v| v.as_str()),
        Some("max_implementer_attempts")
    );
    let meta = hub2
        .get_task_wire(&second.task_id)
        .expect("task survives restart")
        .metadata
        .expect("metadata");
    let closed = meta.get("closed_loop").cloned().unwrap_or(json!({}));
    assert_eq!(
        closed.get("stage").and_then(|v| v.as_str()),
        Some("stopped")
    );
    assert_eq!(
        closed.get("implementer_attempts").and_then(|v| v.as_u64()),
        Some(3),
        "attempt counter must survive restart: {closed}"
    );
    assert_eq!(
        closed.get("stop_reason").and_then(|v| v.as_str()),
        Some("max_implementer_attempts")
    );
}

#[test]
fn implementer_is_only_writer() {
    for role in AgentRole::all() {
        assert_eq!(role.may_write(), *role == AgentRole::Implementer);
    }
}
