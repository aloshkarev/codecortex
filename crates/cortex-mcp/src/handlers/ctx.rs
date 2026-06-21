//! ctx_* tools: re-cutting of previously captured large responses via the ResponseBuffer.
//! Extracted from handler.rs god object to tool-group module.

use crate::contracts::EnvelopeBuilder;
use crate::handler::CortexHandler;
use crate::requests::{CtxGrepReq, CtxPeekReq, CtxSliceReq, CtxStatsReq};
use rmcp::ErrorData as McpError;
use rmcp::model::CallToolResult;
use serde_json::json;

pub(crate) async fn ctx_stats(
    h: &CortexHandler,
    req: CtxStatsReq,
) -> Result<CallToolResult, McpError> {
    let started = std::time::Instant::now();
    let buffer = h.lock_response_buffer().await;
    let data = if let Some(response_id) = req.response_id.as_deref() {
        let entry = match buffer.entry_detail(Some(response_id)) {
            Ok(entry) => entry,
            Err(e) => return Ok(EnvelopeBuilder::new(started).error("NOT_FOUND", e, None)),
        };
        json!({ "entry": entry })
    } else {
        json!({
            "buffer": buffer.stats(),
            "latest_response_id": buffer.latest_id(),
        })
    };
    Ok(EnvelopeBuilder::new(started).success(data))
}

pub(crate) async fn ctx_grep(
    h: &CortexHandler,
    req: CtxGrepReq,
) -> Result<CallToolResult, McpError> {
    let started = std::time::Instant::now();
    let before = req.before.unwrap_or(0);
    let after = req.after.unwrap_or(0);
    let buffer = h.lock_response_buffer().await;
    // Improve standalone usability for "broken" audit case: nice empty + hint instead of raw NOT_FOUND
    if buffer.is_empty() && req.response_id.is_none() {
        let mut b = EnvelopeBuilder::new(started);
        b = b.warning("no_buffer".to_string());
        b = b.partial(true);
        return Ok(b.success(json!({
            "response_id": "",
            "pattern": req.pattern,
            "match_count": 0,
            "matches": [],
            "note": "No buffered responses. Call a large-output tool first (recommend_tools, get_patch_context, get_impact_graph, etc.) then use the returned response_id (or omit for latest)."
        })));
    }
    let matches = match buffer.grep(req.response_id.as_deref(), &req.pattern, before, after) {
        Ok(matches) => matches,
        Err(e) => return Ok(EnvelopeBuilder::new(started).error("NOT_FOUND", e, None)),
    };
    Ok(EnvelopeBuilder::new(started).success(json!({
        "response_id": req
            .response_id
            .or_else(|| buffer.latest_id())
            .unwrap_or_default(),
        "pattern": req.pattern,
        "match_count": matches.len(),
        "matches": matches,
    })))
}

pub(crate) async fn ctx_slice(
    h: &CortexHandler,
    req: CtxSliceReq,
) -> Result<CallToolResult, McpError> {
    let started = std::time::Instant::now();
    let buffer = h.lock_response_buffer().await;
    if buffer.is_empty() && req.response_id.is_none() {
        let mut b = EnvelopeBuilder::new(started);
        b = b.warning("no_buffer".to_string());
        b = b.partial(true);
        return Ok(b.success(json!({
            "response_id": "",
            "from": req.from,
            "to": req.to,
            "slice": "",
            "note": "No buffered responses. Call a large-output tool first (recommend_tools, get_patch_context, etc.)."
        })));
    }
    let slice = match buffer.slice(req.response_id.as_deref(), req.from, req.to) {
        Ok(slice) => slice,
        Err(e) => return Ok(EnvelopeBuilder::new(started).error("INVALID_ARGUMENT", e, None)),
    };
    Ok(EnvelopeBuilder::new(started).success(json!({
        "response_id": req
            .response_id
            .or_else(|| buffer.latest_id())
            .unwrap_or_default(),
        "from": req.from,
        "to": req.to,
        "slice": slice,
    })))
}

pub(crate) async fn ctx_peek(
    h: &CortexHandler,
    req: CtxPeekReq,
) -> Result<CallToolResult, McpError> {
    let started = std::time::Instant::now();
    let lines = req.lines.unwrap_or(20);
    let buffer = h.lock_response_buffer().await;
    if buffer.is_empty() && req.response_id.is_none() {
        let mut b = EnvelopeBuilder::new(started);
        b = b.warning("no_buffer".to_string());
        b = b.partial(true);
        return Ok(b.success(json!({
            "response_id": "",
            "lines": lines,
            "preview": "",
            "note": "No buffered responses. Call a large-output tool first (recommend_tools, get_patch_context, etc.)."
        })));
    }
    let preview = match buffer.peek(req.response_id.as_deref(), lines) {
        Ok(preview) => preview,
        Err(e) => return Ok(EnvelopeBuilder::new(started).error("NOT_FOUND", e, None)),
    };
    Ok(EnvelopeBuilder::new(started).success(json!({
        "response_id": req
            .response_id
            .or_else(|| buffer.latest_id())
            .unwrap_or_default(),
        "lines": lines,
        "preview": preview,
    })))
}
