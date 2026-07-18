//! Indexer side-effect hooks wired from MCP.

use crate::vector_service::VectorService;
use async_trait::async_trait;
use cortex_core::Result;
use cortex_indexer::DeletedPathsHook;
use std::sync::Arc;

/// Evicts vector chunks when the graph indexer tombstones deleted paths.
pub struct VectorDeletedPathsHook {
    service: Arc<VectorService>,
}

impl VectorDeletedPathsHook {
    pub fn new(service: Arc<VectorService>) -> Self {
        Self { service }
    }
}

#[async_trait]
impl DeletedPathsHook for VectorDeletedPathsHook {
    async fn on_deleted_paths(
        &self,
        repository_path: &str,
        branch: Option<&str>,
        paths: &[String],
    ) -> Result<usize> {
        if paths.is_empty() {
            return Ok(0);
        }
        self.service
            .evict_paths(repository_path, paths, branch)
            .await
            .map_err(cortex_core::CortexError::Io)
    }
}
