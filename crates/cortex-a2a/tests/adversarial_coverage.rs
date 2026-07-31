use chrono::Utc;
use cortex_a2a::bus::A2aBus;
use cortex_a2a::cooperation::CooperationArtifact;
use cortex_a2a::envelope::A2aEnvelope;
use cortex_a2a::payload::A2aPayload;
use cortex_a2a::roles::AgentRole;
use cortex_a2a::session::{A2aTaskRecord, TaskState};
use cortex_a2a::task_store::SledTaskStore;
use serde_json::json;
use tempfile::tempdir;
use uuid::Uuid;

#[tokio::test]
async fn test_a2a_bus_adversarial_subscriber_lifecycle() {
    let bus = A2aBus::new();
    let mut rx = bus.subscribe_all();

    let envelope = A2aEnvelope::new(
        Uuid::new_v4(),
        AgentRole::Gateway,
        AgentRole::Indexer,
        A2aPayload::TaskDelegation {
            task_description: "Run adversarial test".to_string(),
            context_capsule_uri: "codecortex://capsule/1".to_string(),
        },
    );

    // Send envelope
    bus.publish(envelope.clone()).await;

    // rx should receive it
    let received = rx.recv().await;
    assert!(received.is_ok());
    let arc_envelope = received.unwrap();
    assert_eq!(arc_envelope.sender, AgentRole::Gateway);
    assert_eq!(arc_envelope.receiver, AgentRole::Indexer);
}

#[tokio::test]
async fn test_sled_task_store_adversarial_operations() {
    let dir = tempdir().unwrap();
    let store_path = dir.path().join("test_sled_db");

    let store = SledTaskStore::open(&store_path).expect("open sled store");

    let task_id = Uuid::new_v4();
    let task = A2aTaskRecord {
        id: task_id,
        context_id: Uuid::new_v4(),
        state: TaskState::Working,
        workflow: "refactor".to_string(),
        goal: "Adversarial test".to_string(),
        artifacts: Vec::new(),
        metadata: None,
        created_at: Utc::now(),
        updated_at: Utc::now(),
        result: None,
        error: None,
    };
    store.insert(task).expect("save task");

    let loaded = store.task_store().get(&task_id).expect("found task");
    assert_eq!(loaded.id, task_id);

    let missing = store.task_store().get(&Uuid::new_v4());
    assert!(missing.is_none());
}

#[test]
fn test_cooperation_artifact_adversarial_codecs() {
    let artifact = CooperationArtifact::from_intelligence_pack(
        "task-999",
        "get_patch_context",
        json!({"nodes": 5}),
        "fresh",
        vec!["get_patch_context".to_string()],
        3000,
        100,
        Some("codecortex://capsule/999".to_string()),
    );

    let wire = artifact.to_wire();
    assert_eq!(wire.artifact_id, "task-999/intelligence_pack/get_patch_context");
    assert!(wire.metadata.is_some());

    let meta = wire.metadata.as_ref().unwrap();
    assert_eq!(meta["mcpToolId"], "get_patch_context");
    assert_eq!(meta["freshness"], "fresh");
}
