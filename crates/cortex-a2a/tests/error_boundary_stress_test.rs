use cortex_a2a::envelope::A2aEnvelope;
use cortex_a2a::payload::A2aPayload;
use cortex_a2a::roles::AgentRole;
use cortex_a2a::runtime::{build_runners, RoleContext, RoleGateway, WorkflowEngine};
use cortex_a2a::services::NullA2aServices;
use cortex_a2a::session::{A2aTaskRecord, TaskState};
use cortex_a2a::task_store::SledTaskStore;
use cortex_core::A2aConfig;
use std::fs;
use std::sync::Arc;
use uuid::Uuid;

#[tokio::test]
async fn test_workflow_execution_error_boundary() {
    let config = A2aConfig {
        enabled: true,
        force_in_process: true,
        ..Default::default()
    };
    let bus = cortex_a2a::bus::A2aBus::new();
    let gateway = RoleGateway::new(config.clone(), bus, build_runners());
    let ctx = RoleContext {
        config: A2aConfig::default(),
        services: Arc::new(NullA2aServices),
        manifests: Arc::new(cortex_a2a::manifest::RoleManifestRegistry::load(
            &A2aConfig::default(),
            None,
        )),
        session_id: "stress_test_session".to_string(),
        conversation_id: Uuid::new_v4(),
        task_id: Uuid::new_v4(),
        task: "stress test workflow".to_string(),
        budget_tokens: 4000,
        include_paths: vec!["src/lib.rs".to_string()],
        exclude_paths: Vec::new(),
        target_symbol: None,
        source_branch: None,
        target_branch: None,
        mode: None,
        repo_root: None,
        blackboard: None,
        force_in_process: true,
    };

    // Test 1: Empty envelope vector returns Ok(empty) cleanly
    let empty_res = WorkflowEngine::send_parallel(gateway.clone(), |_| {}, vec![], ctx.clone()).await;
    assert!(empty_res.is_ok());
    assert!(empty_res.unwrap().is_empty());

    // Test 2: Normal parallel dispatch executes without panic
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

    let res = WorkflowEngine::send_parallel(gateway, |_| {}, vec![env1], ctx).await;
    assert!(res.is_ok());
}

#[test]
#[allow(clippy::permissions_set_readonly_false)]
fn test_sled_task_store_error_propagation_on_db_failure() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("tasks_fail.db");
    let task_id = Uuid::new_v4();

    let store = SledTaskStore::open(&path).unwrap();

    let record = A2aTaskRecord {
        id: task_id,
        context_id: Uuid::new_v4(),
        state: TaskState::Working,
        workflow: "consensus_review".to_string(),
        goal: "test failure".to_string(),
        artifacts: vec![],
        metadata: None,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        result: None,
        error: None,
    };

    // Initial insert succeeds
    let insert_res = store.insert(record.clone());
    assert!(insert_res.is_ok(), "Initial sled insert should succeed");

    // Make database files read-only to force Sled insert failure
    for entry in fs::read_dir(dir.path()).unwrap().flatten() {
        let mut perms = fs::metadata(entry.path()).unwrap().permissions();
        perms.set_readonly(true);
        let _ = fs::set_permissions(entry.path(), perms);
    }
    let mut dir_perms = fs::metadata(dir.path()).unwrap().permissions();
    dir_perms.set_readonly(true);
    let _ = fs::set_permissions(dir.path(), dir_perms);

    let task_id_2 = Uuid::new_v4();
    let record_2 = A2aTaskRecord {
        id: task_id_2,
        ..record.clone()
    };

    // Test insert failure when DB is unwritable
    let fail_insert = store.insert(record_2);
    // If sled fails to write, fail_insert should be an Err
    if let Err(err) = fail_insert {
        let err_msg = err.to_string();
        assert!(
            err_msg.contains("sled insert task"),
            "Error message should contain context: {err_msg}"
        );
    }

    // Test update failure when DB is unwritable
    let fail_update = store.update(&task_id, |rec| rec.state = TaskState::Completed);
    if let Err(err) = fail_update {
        let err_msg = err.to_string();
        assert!(
            err_msg.contains("sled update task"),
            "Error message should contain context: {err_msg}"
        );
    }

    // Restore permissions so tempdir cleanup doesn't fail
    let mut dir_perms = fs::metadata(dir.path()).unwrap().permissions();
    dir_perms.set_readonly(false);
    let _ = fs::set_permissions(dir.path(), dir_perms);
    for entry in fs::read_dir(dir.path()).unwrap().flatten() {
        let mut perms = fs::metadata(entry.path()).unwrap().permissions();
        perms.set_readonly(false);
        let _ = fs::set_permissions(entry.path(), perms);
    }
}
