//! Static MCP / rmcp compatibility notes for the `codecortex://guide/mcp-protocol` resource.

/// Markdown body: supported surface, library version source, and known gaps.
pub fn mcp_protocol_guide() -> String {
    format!(
        "# CodeCortex MCP protocol notes\n\n\
## Stack\n\n\
- Rust MCP server uses the **rmcp** crate (workspace version; see root `Cargo.toml`).\n\
- Capabilities declared in `CortexHandler::get_info`: tools, resources, resource subscriptions, prompts.\n\
- Transports: stdio (default), streamable HTTP / WebSocket via `network_server` (see `cortex mcp start`).\n\n\
## Supported client flows\n\n\
| MCP area | Server behavior |\n\
| --- | --- |\n\
| `tools/list`, `tools/call` | All `#[tool]` methods on `CortexHandler` via `tool_router!` |\n\
| `resources/list`, `resources/read` | Static guides (`codecortex://guide/*`, `codecortex://tools/catalog`) |\n\
| `resources/subscribe` | Acknowledged as no-op for static resources (avoids client noise) |\n\
| `prompts/list`, `prompts/get` | `codecortex_*` workflow prompts |\n\n\
## Intentional limitations (not implemented)\n\n\
- **Roots / `roots/list`**: not implemented; repository scope is driven by CodeCortex projects, \
`repo_path` parameters, and indexer config—not MCP workspace roots.\n\
- **Sampling / `sampling/createMessage`**: not implemented; use your agent host for model sampling.\n\
- **Elicitation / `elicitation/create`**: not implemented; clients must gather missing parameters locally.\n\
- **Progress notifications for long `tools/call`**: not implemented; expensive work should use \
`cortex_a2a_spawn_session` and poll task status instead of blocking MCP.\n\
- **Resource templates (`resources/templates/list`)**: not implemented; guides are static URIs only.\n\
- **OAuth on MCP**: network mode uses optional static **Bearer** token (`--token-env`); \
full OAuth device flows belong at the reverse proxy / gateway.\n\
- **Path-scoped freshness watermarks**: repo-wide graph/vector freshness is tracked per branch; \
scoped `include_paths` compare per-file sled hash-cache entries under each prefix against the \
worktree (returns `stale` when content differs, `unknown` when no scoped cache entries exist).\n\n\
## Response trust metadata\n\n\
- Envelope tools expose `meta.freshness`, `meta.cost_class`, `meta.source_policy`, and `warnings`.\n\
- Tool response cache (when `mcp.cache.enabled`) invalidates on branch `file_hash_watermark` and \
graph/vector freshness labels—not merely on `repo_path`.\n\
- Expensive tools (`cost_class: expensive`) enforce row caps (e.g. raw Cypher, relationship scans) \
and emit `partial` + `truncated_to_N` when results are clipped.\n\n\
## Operational knobs\n\n\
- `CORTEX_MCP_PROFILE=strict`: tighter feature defaults (see `mcp_profile` module).\n\
- `CORTEX_MCP_AUDIT_LOG=/path/to/audit.jsonl`: one JSON line per audited tool response (envelope tools).\n\
- Per-tool feature flags: `CORTEX_FLAG_MCP_<NAME>_ENABLED` (see `FeatureFlags`).\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guide_documents_known_protocol_gaps() {
        let guide = mcp_protocol_guide();
        for gap in [
            "roots/list",
            "sampling/createMessage",
            "elicitation/create",
            "resources/templates/list",
            "file_hash_watermark",
            "cost_class: expensive",
        ] {
            assert!(guide.contains(gap), "guide should mention {gap}");
        }
    }
}
