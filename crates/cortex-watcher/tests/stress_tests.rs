use cortex_watcher::{DebounceConfig, FileEventKind, SmartDebouncer};
use std::path::PathBuf;

#[test]
fn test_smart_debouncer_zero_queue_size_and_bursts() {
    let config = DebounceConfig {
        min_delay_ms: 50,
        max_delay_ms: 200,
        coalesce_window_ms: 100,
        max_queue_size: 0,
        rate_limit: false,
        max_events_per_sec: 100,
    };

    let mut debouncer = SmartDebouncer::new(config);
    debouncer.add_event(PathBuf::from("foo.rs"), FileEventKind::Modified);

    // Queue size capped to max(1) internally for queue, but max_queue_size=0 forces immediate trim
    assert_eq!(debouncer.pending_count(), 0);
    assert_eq!(debouncer.dropped_count(), 1);
}

#[test]
fn test_smart_debouncer_high_throughput_burst() {
    let mut debouncer = SmartDebouncer::new(DebounceConfig {
        max_queue_size: 100,
        rate_limit: true,
        max_events_per_sec: 50,
        ..Default::default()
    });

    for i in 0..500 {
        debouncer.add_event(
            PathBuf::from(format!("file_{i}.rs")),
            FileEventKind::Modified,
        );
    }

    assert!(debouncer.pending_count() <= 100);
    assert!(debouncer.dropped_count() > 0);
}
