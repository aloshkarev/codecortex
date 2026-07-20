# cortex-watcher

File system watching, project registry, and the SQLite-backed index daemon.

## Overview

- **Recursive watching** via `notify` / `notify-debouncer-mini`
- **Smart debouncing** — adaptive delay, path coalesce, rate limit, drop counters
- **Project registry** — multi-repo state under `~/.cortex/project_registry.json`
- **Daemon** — git HEAD poll → enqueue `cortex index` jobs with dedupe/retry/throttle
- **Event filters** — extensions, dirs, globs, optional `.cortexignore` walker
- **Performance** — backpressure and adaptive poll interval

## Integration status

- `ProjectRegistry` is used by CLI scope resolution (current project / all-projects fallback).
- Daemon watches and jobs use `canonical_display_path` (same key as FalkorDB `repository_path`).
- Live file-level reindex: `SmartWatchSession` → `Indexer` change plans.
- Commit-level reindex: `register_watch` + `run_daemon` poll.

## Daemon parallel cap

`max_parallel_index_jobs` (project config, default **1**) limits concurrent runners **per repository**. The claim path counts the just-claimed job as running and throttles only when that count **exceeds** the cap (so a solo job with max=1 runs).

## Usage

### Watch Session

```rust
use cortex_watcher::WatchSession;
use cortex_core::CortexConfig;
use std::path::Path;

let config = CortexConfig::default();
let session = WatchSession::new(&config);
session.watch(Path::new("/path/to/repo"))?;
let paths = session.list();
```

### Smart Watch Session (recommended)

```rust
use cortex_watcher::{SmartWatchSession, FileEventKind};
use std::path::Path;

let session = SmartWatchSession::with_defaults();
session.watch(Path::new("/path/to/repo"))?;
session.record_event(Path::new("/src/main.rs"), FileEventKind::Modified);
let ready = session.get_ready_events();
```

`SmartWatchSession::run` flushes debounced events on an adaptive ticker (not only when the next FS event arrives).

### Project Registry

```rust
use cortex_watcher::ProjectRegistry;

let mut registry = ProjectRegistry::new()?;
let project = registry.add_project("/path/to/repo")?;
registry.set_current_project(Some("/path/to/repo"))?;
```

### Daemon enqueue

```rust
use cortex_watcher::{DaemonPaths, IndexJobRequest, JobMode, enqueue_index_job, register_watch};

let paths = DaemonPaths::default_paths();
register_watch(&paths, "/path/to/repo")?;
// Jobs are usually produced by poll_watches inside run_daemon.
```

### Event Filtering

```rust
use cortex_watcher::{EventFilterBuilder, WatchEventKind};
use std::path::Path;

let filter = EventFilterBuilder::new()
    .include_ext("rs")
    .exclude_dir("target")
    .build();
assert!(filter.should_process(Path::new("src/main.rs"), WatchEventKind::Modified));
```

## Drop visibility

- **Backpressure / rate limit** — `PerfStats.events_dropped`
- **Smart debouncer** — `SmartDebouncer::dropped_count()`
- **Notify channel** — full mpsc logs `warn` (no silent drop)

## Tests

```bash
cargo test -p cortex-watcher -- --test-threads=1
```

Current: **105** unit tests + **3** doctests.

See also: [AGENTS.md](./AGENTS.md).
