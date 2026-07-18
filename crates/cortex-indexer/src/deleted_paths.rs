//! Optional hooks invoked when incremental indexing removes files from the graph.

use async_trait::async_trait;
use cortex_core::Result;
use std::sync::Arc;

/// Side-effect hook for deleted (or renamed-away) file paths after graph tombstones are written.
#[async_trait]
pub trait DeletedPathsHook: Send + Sync {
    /// Evict auxiliary indexes (vector chunks, etc.) for `paths` under `repository_path`.
    async fn on_deleted_paths(
        &self,
        repository_path: &str,
        branch: Option<&str>,
        paths: &[String],
    ) -> Result<usize>;
}

/// No-op hook for tests and graph-only indexing.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoopDeletedPathsHook;

#[async_trait]
impl DeletedPathsHook for NoopDeletedPathsHook {
    async fn on_deleted_paths(
        &self,
        _repository_path: &str,
        _branch: Option<&str>,
        _paths: &[String],
    ) -> Result<usize> {
        Ok(0)
    }
}

/// Shared hook handle stored on [`crate::IndexConfig`].
pub type DeletedPathsHookHandle = Arc<dyn DeletedPathsHook>;
