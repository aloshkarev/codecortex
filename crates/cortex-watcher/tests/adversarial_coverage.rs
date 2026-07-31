use cortex_core::config::CortexConfig;
use cortex_watcher::{
    clear_pending_index_jobs, enqueue_index_job, list_index_jobs, register_watch, unregister_watch,
    DaemonPaths, DebounceConfig, EventFilter, FileEventKind, IndexJobRequest, JobMode,
    SmartDebouncer, WatchEventKind,
};
use std::fs;
use std::path::PathBuf;
use tempfile::tempdir;

#[test]
fn test_cortexignore_adversarial_paths_and_patterns() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();

    let ignore_content = "skip.rs\nignored/\n".to_string();

    fs::write(root.join(".cortexignore"), ignore_content).unwrap();

    let ignored_file = root.join("skip.rs");
    fs::write(&ignored_file, "fn skip() {}").unwrap();
    let keep = root.join("keep.rs");
    fs::write(&keep, "fn keep() {}").unwrap();

    let filter = EventFilter::new().with_cortex_ignore(root, &CortexConfig::default(), &[]);
    assert!(!filter.should_process(&ignored_file, WatchEventKind::Modified));
    assert!(filter.should_process(&keep, WatchEventKind::Modified));

    // Path traversal outside repository root should be rejected by event filter
    assert!(!filter.should_process(&PathBuf::from("../../outside.rs"), WatchEventKind::Modified));
}

#[test]
fn test_smart_debouncer_concurrency_and_extreme_bursts() {
    let config = DebounceConfig {
        min_delay_ms: 10,
        max_delay_ms: 50,
        coalesce_window_ms: 20,
        max_queue_size: 50,
        rate_limit: true,
        max_events_per_sec: 100,
    };

    let mut debouncer = SmartDebouncer::new(config);

    // Rapid burst of 1000 events for same path
    let test_path = PathBuf::from("src/hot_file.rs");
    for _ in 0..1000 {
        debouncer.add_event(test_path.clone(), FileEventKind::Modified);
    }

    // Coalescing and queue size cap should keep queue <= max_queue_size
    assert!(debouncer.pending_count() <= 50);
    assert!(debouncer.dropped_count() > 0);
}

#[test]
fn test_daemon_db_job_queue_adversarial_operations() {
    let tmp = tempdir().unwrap();
    let paths = DaemonPaths::from_root(tmp.path());

    // Register & unregister watches with unicode paths
    let watch_path = tmp.path().join("sub_dir_🚀");
    fs::create_dir_all(&watch_path).unwrap();

    let reg = register_watch(&paths, &watch_path).unwrap();
    assert!(reg.enabled);

    let unreg = unregister_watch(&paths, &watch_path).unwrap();
    assert!(unreg);

    // Enqueue job request
    let req = IndexJobRequest {
        repository_path: tmp.path().to_string_lossy().to_string(),
        branch: "main".to_string(),
        commit_hash: "abcdef1234567890".to_string(),
        mode: JobMode::Full,
    };

    let enqueue_res = enqueue_index_job(&paths, &req).unwrap();
    assert!(!enqueue_res.job.id.is_empty());

    let jobs = list_index_jobs(&paths, 10).unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].id, enqueue_res.job.id);

    let cleared = clear_pending_index_jobs(&paths).unwrap();
    assert_eq!(cleared, 1);
}
