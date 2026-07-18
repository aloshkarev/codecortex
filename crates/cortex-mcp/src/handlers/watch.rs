//! Watch directory tools group.

use crate::contracts::EnvelopeBuilder;
use crate::handler::CortexHandler;
use crate::index_hooks::VectorDeletedPathsHook;
use crate::requests::PathReq;
use crate::vector_service::VectorService;
use cortex_graph::GraphClient;
use cortex_indexer::Indexer;
use cortex_watcher::WatchSession;
use rmcp::ErrorData as McpError;
use rmcp::model::CallToolResult;
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;

use crate::handler::now_millis; // reexported helper

pub(crate) async fn watch_directory(
    h: &CortexHandler,
    req: PathReq,
) -> Result<CallToolResult, McpError> {
    let started = std::time::Instant::now();
    let mut cfg = h.current_watch_config();
    let session = WatchSession::new(&cfg);
    session
        .watch(PathBuf::from(&req.path).as_path())
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    session
        .persist_to_config(&mut cfg)
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;

    let job_id = format!("watch-{}", now_millis());
    h.jobs()
        .mark_running(&job_id, format!("Watching {}", req.path));
    let jobs = h.jobs().clone();
    let cfg = cfg.clone();
    let watch_path = req.path.clone();
    let job_id_for_task = job_id.clone();
    tokio::spawn(async move {
        let watch_outcome = async {
            let client = GraphClient::connect(&cfg).await?;
            let mut indexer = Indexer::from_cortex_config(client, &cfg)?;
            if let Ok(service) = VectorService::from_config(&cfg).await {
                indexer = indexer.with_deleted_paths_hook(Arc::new(VectorDeletedPathsHook::new(
                    Arc::new(service),
                )));
            }
            let watcher = WatchSession::new(&cfg);
            watcher.watch(watch_path.as_ref())?;
            watcher.run(indexer).await?;
            anyhow::Ok(())
        }
        .await;
        if let Err(err) = watch_outcome {
            jobs.mark_failed(&job_id_for_task, err.to_string());
        }
    });

    Ok(EnvelopeBuilder::new(started).success(json!({
        "job_id": job_id,
        "state": "running",
        "path": req.path
    })))
}

pub(crate) async fn list_watched_paths(h: &CortexHandler) -> Result<CallToolResult, McpError> {
    let started = std::time::Instant::now();
    let cfg = h.current_watch_config();
    let paths = WatchSession::new(&cfg).list();
    Ok(EnvelopeBuilder::new(started).success(json!({ "paths": paths })))
}

pub(crate) async fn unwatch_directory(
    h: &CortexHandler,
    req: PathReq,
) -> Result<CallToolResult, McpError> {
    let started = std::time::Instant::now();
    let mut cfg = h.current_watch_config();
    let session = WatchSession::new(&cfg);
    let removed = session
        .unwatch(PathBuf::from(&req.path).as_path())
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    session
        .persist_to_config(&mut cfg)
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    Ok(EnvelopeBuilder::new(started).success(json!({ "path": req.path, "removed": removed })))
}
