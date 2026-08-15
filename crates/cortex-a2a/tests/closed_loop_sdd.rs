//! Closed-loop SDD workflow: stop rules, write scope, idempotent spawn.

use cortex_a2a::{
    A2aHub, A2aMessage, A2aPart, AgentRole, SendMessageConfigurationWire, SendMessageRequestWire,
    SpawnSessionRequest, WORKFLOW_CLOSED_LOOP_SDD,
};
use cortex_core::A2aConfig;
use serde_json::json;
use uuid::Uuid;

fn enabled_hub() -> A2aHub {
    A2aHub::new(A2aConfig {
        enabled: true,
        force_in_process: true,
        ..A2aConfig::default()
    })
}

#[tokio::test]
async fn closed_loop_spawn_waits_for_external_and_stops_on_exhausted_attempts() {
    let hub = enabled_hub();
    let mut req = SpawnSessionRequest::with_scope(
        "cycle",
        WORKFLOW_CLOSED_LOOP_SDD,
        vec!["crates/foo/src/".to_string()],
        2000,
    );
    req.cycle_id = Some("cycle-stop".to_string());
    req.client_task_id = Some("task-stop".to_string());
    req.attempt = Some(1);
    let resp = hub.spawn_session(req).expect("spawn");
    for _ in 0..50 {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        if hub
            .get_task_wire(&resp.task_id)
            .ok()
            .and_then(|w| w.metadata)
            .and_then(|m| m.get("closed_loop").cloned())
            .is_some()
        {
            break;
        }
    }

    let data = json!({
        "implementer_attempts": 3,
        "regression_improved": false,
        "symbol_refs": ["handle_create_session"],
        "include_paths": ["crates/foo/src/"]
    });
    let send = SendMessageRequestWire {
        message: A2aMessage {
            message_id: Uuid::new_v4().to_string(),
            context_id: Some(resp.context_id.clone()),
            task_id: Some(resp.task_id.clone()),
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
    let closed = resumed
        .task
        .as_ref()
        .and_then(|t| t.metadata.as_ref())
        .and_then(|m| m.get("closed_loop"))
        .cloned()
        .unwrap_or(json!({}));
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
async fn idempotent_spawn_returns_cached_result() {
    let hub = enabled_hub();
    let mut req = SpawnSessionRequest::with_scope(
        "cycle",
        WORKFLOW_CLOSED_LOOP_SDD,
        vec!["crates/foo/src/".to_string()],
        2000,
    );
    req.cycle_id = Some("cycle-idemp".to_string());
    req.client_task_id = Some("task-idemp".to_string());
    req.attempt = Some(1);
    let first = hub.spawn_session(req.clone()).expect("spawn1");
    tokio::time::sleep(std::time::Duration::from_millis(80)).await;
    let second = hub.spawn_session(req).expect("spawn2");
    assert_eq!(second.warnings, vec!["idempotent_replay".to_string()]);
    assert!(second.result.is_some());
    let _ = first;
}

#[test]
fn implementer_is_only_writer() {
    for role in AgentRole::all() {
        assert_eq!(role.may_write(), *role == AgentRole::Implementer);
    }
}
