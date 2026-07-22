# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_cortex_global_optspecs
	string join \n format= v/verbose all-projects project= h/help V/version
end

function __fish_cortex_needs_command
	# Figure out if the current invocation already has a command.
	set -l cmd (commandline -opc)
	set -e cmd[1]
	argparse -s (__fish_cortex_global_optspecs) -- $cmd 2>/dev/null
	or return
	if set -q argv[1]
		# Also print the command, so this can be used to figure out what it is.
		echo $argv[1]
		return 1
	end
	return 0
end

function __fish_cortex_using_subcommand
	set -l cmd (__fish_cortex_needs_command)
	test -z "$cmd"
	and return 1
	contains -- $cmd[1] $argv
end

complete -c cortex -n "__fish_cortex_needs_command" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_needs_command" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_needs_command" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_needs_command" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_needs_command" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_needs_command" -s V -l version -d 'Print version'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "setup" -d 'Run the interactive setup wizard'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "doctor" -d 'Check system configuration and dependencies'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "daemon" -d 'Manage the background daemon'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "mcp" -d 'Manage the Model Context Protocol (MCP) server'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "index" -d 'Index source code into the graph (and optional vector) stores'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "watch" -d 'Watch a directory for changes and update the index (daemon or process)'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "unwatch" -d 'Stop watching a directory'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "find" -d 'Find code entities by name, pattern, type, content, decorator, or argument'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "analyze" -d 'Analyze structure: callers, deps, dead code, smells, architecture, review, …'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "bundle" -d 'Export or import graph context bundles for offline LLM use'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "config" -d 'Show, set, migrate, or reset `~/.cortex/config.toml`'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "clean" -d 'Clean caches and temporary files under the CodeCortex data dir'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "list" -d 'List indexed repositories or other graph resources'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "delete" -d 'Delete a repository\'s nodes from the graph index'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "stats" -d 'Show indexing and graph statistics for the current scope'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "index-report" -d 'Analyze index run performance reports (phase timings, KPIs)'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "query" -d 'Execute a raw Cypher query against FalkorDB (prefer typed analyze/find when possible)'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "jobs" -d 'Manage background index/daemon jobs'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "debug" -d 'Internal debugging commands (capsule, cache, trace, validate)'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "completion" -d 'Generate shell completion scripts'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "interactive" -d 'Start interactive REPL mode'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "capsule" -d 'Get context capsule for a symbol'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "impact" -d 'Get impact graph for a symbol'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "refactor" -d 'Analyze refactoring suggestions for a symbol'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "patterns" -d 'Find design patterns in codebase'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "test" -d 'Find tests for a symbol'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "diagnose" -d 'Run diagnostic checks'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "memory" -d 'Memory operations'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "project" -d 'Project management operations'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "skeleton" -d 'Get skeleton (compressed view) of a file'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "signature" -d 'Get signature of a symbol'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "goto" -d 'Go to definition of a symbol'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "usages" -d 'Find all usages of a symbol across the project'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "info" -d 'Get quick info about a symbol'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "search" -d 'Semantic code search using vector embeddings'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "vector-index" -d 'Index code for vector search'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "savings" -d 'Show token savings from bounded MCP tools'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "workspace" -d 'Install agent pack (skills, subagents, hooks, rules, MCP config)'
complete -c cortex -n "__fish_cortex_needs_command" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand setup" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand setup" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand setup" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand setup" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand setup" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand doctor" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand doctor" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand doctor" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand doctor" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand doctor" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and not __fish_seen_subcommand_from start stop status clear-queue run help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and not __fish_seen_subcommand_from start stop status clear-queue run help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and not __fish_seen_subcommand_from start stop status clear-queue run help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and not __fish_seen_subcommand_from start stop status clear-queue run help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and not __fish_seen_subcommand_from start stop status clear-queue run help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and not __fish_seen_subcommand_from start stop status clear-queue run help" -f -a "start" -d 'Start daemon in background'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and not __fish_seen_subcommand_from start stop status clear-queue run help" -f -a "stop" -d 'Stop daemon process'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and not __fish_seen_subcommand_from start stop status clear-queue run help" -f -a "status" -d 'Show daemon runtime status'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and not __fish_seen_subcommand_from start stop status clear-queue run help" -f -a "clear-queue" -d 'Remove all pending index jobs from the daemon queue'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and not __fish_seen_subcommand_from start stop status clear-queue run help" -f -a "run" -d 'Run daemon foreground loop (internal)'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and not __fish_seen_subcommand_from start stop status clear-queue run help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from start" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from start" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from start" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from start" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from start" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from stop" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from stop" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from stop" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from stop" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from stop" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from status" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from status" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from status" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from status" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from clear-queue" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from clear-queue" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from clear-queue" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from clear-queue" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from clear-queue" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from run" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from run" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from run" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from run" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from run" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "start" -d 'Start daemon in background'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "stop" -d 'Stop daemon process'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "status" -d 'Show daemon runtime status'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "clear-queue" -d 'Remove all pending index jobs from the daemon queue'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "run" -d 'Run daemon foreground loop (internal)'
complete -c cortex -n "__fish_cortex_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and not __fish_seen_subcommand_from start tools config help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and not __fish_seen_subcommand_from start tools config help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and not __fish_seen_subcommand_from start tools config help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and not __fish_seen_subcommand_from start tools config help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and not __fish_seen_subcommand_from start tools config help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and not __fish_seen_subcommand_from start tools config help" -f -a "start" -d 'Start the MCP server (stdio by default; HTTP/WS with --transport)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and not __fish_seen_subcommand_from start tools config help" -f -a "tools" -d 'List MCP tools exposed by this build (names and optional metadata)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and not __fish_seen_subcommand_from start tools config help" -f -a "config" -d 'Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and not __fish_seen_subcommand_from start tools config help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -l transport -d 'MCP transport mode (stdio, http-sse, websocket, multi)' -r -f -a "stdio\t'Standard input/output (default for editors and Claude Desktop)'
http-sse\t'HTTP + Server-Sent Events'
websocket\t'WebSocket'
multi\t'Combined HTTP/SSE + WebSocket on one listen address'"
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -l listen -d 'Listen address for network transports (loopback by default)' -r
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -l token -d 'Optional bearer token for HTTP/WS auth' -r
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -l token-env -d 'Read bearer token from an environment variable' -r
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -l max-clients -d 'Maximum concurrent network clients' -r
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -l idle-timeout-secs -d 'Idle timeout for websocket clients (seconds)' -r
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -l enable -d 'Enable optional MCP tools or tool groups (repeatable)' -r -f -a "context-capsule\t'Context capsule tools (`get_context_capsule`, related pack tools)'
impact-graph\t'Impact graph tools (`get_impact_graph`, blast-radius helpers)'
logic-flow\t'Logic-flow / path search tools'
index-status\t'Index status / freshness tools'
skeleton\t'File skeleton tools'
workspace-setup\t'Workspace setup / bootstrap tools'
manage-codecortex\t'manage_codecortex multi-action tool'
lsp-ingest\t'LSP edge ingest tools'
memory\t'Full memory tool group (read + write)'
memory-read\t'Memory read tools only'
memory-write\t'Memory write tools only'
vector-read\t'Vector search read tools'
vector-write\t'Vector index / write tools'"
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -l allow-remote -d 'Allow non-loopback listen addresses (requires conscious remote bind)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from start" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from tools" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from tools" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from tools" -l metadata -d 'Include cost, timeout, token, index, and privacy metadata'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from tools" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from tools" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from tools" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from config" -l for -d 'Target editor/CLI (cursor, zed, hermes, codex, claude, gemini, grok). Workspace bootstrap + .ai-sync also supports these via [targets]' -r
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from config" -l output-format -d 'Output format for the generated config' -r -f -a "json\t'JSON (Cursor / many editors)'
toml\t'TOML snippet'
text\t'Plain text / comments-friendly dump'"
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from config" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from config" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from config" -l with-a2a -d 'Also emit A2A subagent orchestration config (spawn, blackboard, roles)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from config" -s w -l write -d 'Write/apply the generated config to the editor\'s conventional location. Hermes: ~/.hermes/config.yaml mcp_servers (not Codex JSON). Cursor: merge .cursor/mcp.json mcpServers without wiping siblings'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from config" -l update -d 'Refresh existing MCP entry (command/args) using non-destructive merge'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from config" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from config" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from config" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from help" -f -a "start" -d 'Start the MCP server (stdio by default; HTTP/WS with --transport)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from help" -f -a "tools" -d 'List MCP tools exposed by this build (names and optional metadata)'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from help" -f -a "config" -d 'Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs'
complete -c cortex -n "__fish_cortex_using_subcommand mcp; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand index" -l mode -d 'Indexing mode (full vs git incremental-diff)' -r -f -a "full\t'Parse and write the full project (or include set) into the graph'
incremental-diff\t'Index only files changed vs a base branch (requires git + `--base-branch`)'"
complete -c cortex -n "__fish_cortex_using_subcommand index" -l base-branch -d 'Base branch to use for incremental-diff mode' -r
complete -c cortex -n "__fish_cortex_using_subcommand index" -l include-file -d 'Restrict indexing to these files (repeatable); merges with `index_include_files` in config' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand index" -l exclude-pattern -d 'Extra exclude pattern (repeatable); merges with `index_exclude_patterns` in config and project policy' -r
complete -c cortex -n "__fish_cortex_using_subcommand index" -l graph-repository-path -d 'Override the graph `repository_path` scope string (git-aware runs). Use a distinct value per shard so branch deletes and sled cache keys stay isolated' -r
complete -c cortex -n "__fish_cortex_using_subcommand index" -l profile -d 'Indexing throughput profile for this run (`highspeed` default, `conservative` for low-RAM hosts)' -r
complete -c cortex -n "__fish_cortex_using_subcommand index" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand index" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand index" -l force -d 'Force full re-index even when content hashes match'
complete -c cortex -n "__fish_cortex_using_subcommand index" -l wipe-branch-first -d 'With `--force` on a git branch: delete branch graph before parse and write nodes inline (skips deferred replay)'
complete -c cortex -n "__fish_cortex_using_subcommand index" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand index" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand index" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand watch" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand watch" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand watch" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand watch" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand watch" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand unwatch" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand unwatch" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand unwatch" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand unwatch" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand unwatch" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -f -a "name" -d 'Find entities by exact or substring name'
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -f -a "pattern" -d 'Find entities matching a name glob/pattern'
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -f -a "type" -d 'Find entities of a given kind (function, class, method, struct, …)'
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -f -a "content" -d 'Search entity source/content text'
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -f -a "decorator" -d 'Find entities with a given decorator/annotation name'
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -f -a "argument" -d 'Find functions/methods taking a parameter with this name'
complete -c cortex -n "__fish_cortex_using_subcommand find; and not __fish_seen_subcommand_from name pattern type content decorator argument help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from name" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from name" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from name" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from name" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from name" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from pattern" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from pattern" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from pattern" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from pattern" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from pattern" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from type" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from type" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from type" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from type" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from type" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from content" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from content" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from content" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from content" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from content" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from decorator" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from decorator" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from decorator" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from decorator" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from decorator" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from argument" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from argument" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from argument" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from argument" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from argument" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from help" -f -a "name" -d 'Find entities by exact or substring name'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from help" -f -a "pattern" -d 'Find entities matching a name glob/pattern'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from help" -f -a "type" -d 'Find entities of a given kind (function, class, method, struct, …)'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from help" -f -a "content" -d 'Search entity source/content text'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from help" -f -a "decorator" -d 'Find entities with a given decorator/annotation name'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from help" -f -a "argument" -d 'Find functions/methods taking a parameter with this name'
complete -c cortex -n "__fish_cortex_using_subcommand find; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "callers" -d 'List functions that call the target symbol'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "callees" -d 'List functions called by the target symbol'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "chain" -d 'Find call-chain paths between two functions'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "hierarchy" -d 'Show type hierarchy (inherits / implements) for a class, struct, or trait'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "deps" -d 'Module/crate dependency importers (IMPORTS or call-path fallback)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "dead-code" -d 'List functions with no inbound callers (heuristic dead code)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "complexity" -d 'Rank functions by cyclomatic complexity'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "overrides" -d 'Find methods with the same name on different owners (MEMBER_OF / overrides)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "smells" -d 'Detect code smells from source files'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "refactoring" -d 'Recommend refactoring techniques based on detected smells'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "branch-diff" -d 'Compare two git branches for a project/repository'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "review" -d 'Run diff-aware code review automation (local or GitLab MR)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "architecture" -d 'Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "similar" -d 'Find symbols/functions appearing across multiple repositories'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "shared-deps" -d 'Find shared dependencies across repositories'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "compare-api" -d 'Compare public API surfaces between two repositories'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and not __fish_seen_subcommand_from callers callees chain hierarchy deps dead-code complexity overrides smells refactoring branch-diff review architecture similar shared-deps compare-api help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callers" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from callees" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l depth -d 'Maximum call-chain depth (default from analyzer)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from chain" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from hierarchy" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from deps" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from dead-code" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l top -d 'Number of top results' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from complexity" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from overrides" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l min-severity -d 'Minimum severity to report (info, warning, error, critical)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l max-files -d 'Maximum number of files to scan' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l limit -d 'Maximum number of findings to return' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l no-graph -d 'Disable graph-backed project context (per-file only)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from smells" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l min-severity -d 'Minimum smell severity to consider (info, warning, error, critical)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l max-files -d 'Maximum number of files to scan' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l limit -d 'Maximum number of recommendations to return' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from refactoring" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l path -d 'Repository path (optional, uses current project or cwd)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l commit-limit -d 'Maximum number of ahead/behind commits returned per side' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l structural -d 'Include symbol-level structural diff (requires indexed branches)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from branch-diff" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l base -d 'Base ref for local mode (for example main)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l head -d 'Head ref for local mode (for example HEAD or feature branch)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l path -d 'Repository path (optional, uses current project or cwd)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l gitlab-project -d 'GitLab project ID or URL-encoded path (for example group%2Frepo)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l mr-iid -d 'GitLab merge request IID' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l gitlab-token -d 'GitLab API token (defaults to GITLAB_TOKEN env)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l api-base -d 'GitLab API base URL' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l min-severity -d 'Minimum severity to report (info, warning, error, critical)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l max-findings -d 'Maximum findings in each section' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l fail-on -d 'Exit non-zero if finding severity >= threshold' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from review" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l top-n -d 'Maximum module rows (`0` = unlimited only if budget_tokens is also 0)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l budget-tokens -d 'Soft token budget (`0` with top_n=0 = full project; if top_n>0 still caps rows)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l min-instability -d 'Minimum instability to highlight unstable modules (informational filter on hotspot list)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l granularity -d 'Module grouping: directory (default), crate (Cargo/package root), or file' -r -f -a "directory\t''
crate\t''
file\t''"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l file -d 'Scope analysis to these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l folder -l dir -l directory -d 'Scope analysis to these folder/path prefixes (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l include-path -d 'Include only paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l include-file -d 'Include only these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l include-glob -d 'Include only paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l exclude-path -d 'Exclude paths with this prefix (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l exclude-file -d 'Exclude these file paths or file names (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l exclude-glob -d 'Exclude paths matching these glob patterns (repeatable)' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from architecture" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from similar" -l min-repos -d 'Minimum number of repositories the symbol must appear in' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from similar" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from similar" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from similar" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from similar" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from similar" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from shared-deps" -l repos -d 'Optional: compare only these repositories' -r
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from shared-deps" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from shared-deps" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from shared-deps" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from shared-deps" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from shared-deps" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from compare-api" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from compare-api" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from compare-api" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from compare-api" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from compare-api" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "callers" -d 'List functions that call the target symbol'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "callees" -d 'List functions called by the target symbol'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "chain" -d 'Find call-chain paths between two functions'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "hierarchy" -d 'Show type hierarchy (inherits / implements) for a class, struct, or trait'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "deps" -d 'Module/crate dependency importers (IMPORTS or call-path fallback)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "dead-code" -d 'List functions with no inbound callers (heuristic dead code)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "complexity" -d 'Rank functions by cyclomatic complexity'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "overrides" -d 'Find methods with the same name on different owners (MEMBER_OF / overrides)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "smells" -d 'Detect code smells from source files'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "refactoring" -d 'Recommend refactoring techniques based on detected smells'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "branch-diff" -d 'Compare two git branches for a project/repository'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "review" -d 'Run diff-aware code review automation (local or GitLab MR)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "architecture" -d 'Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "similar" -d 'Find symbols/functions appearing across multiple repositories'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "shared-deps" -d 'Find shared dependencies across repositories'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "compare-api" -d 'Compare public API surfaces between two repositories'
complete -c cortex -n "__fish_cortex_using_subcommand analyze; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and not __fish_seen_subcommand_from export import help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and not __fish_seen_subcommand_from export import help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and not __fish_seen_subcommand_from export import help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and not __fish_seen_subcommand_from export import help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and not __fish_seen_subcommand_from export import help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and not __fish_seen_subcommand_from export import help" -f -a "export" -d 'Export a repository subgraph to a portable bundle file'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and not __fish_seen_subcommand_from export import help" -f -a "import" -d 'Import a previously exported bundle into the graph'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and not __fish_seen_subcommand_from export import help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from export" -l repo -d 'Repository path to export (default: current project scope)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from export" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from export" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from export" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from export" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from export" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from import" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from import" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from import" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from import" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from import" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from help" -f -a "export" -d 'Export a repository subgraph to a portable bundle file'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from help" -f -a "import" -d 'Import a previously exported bundle into the graph'
complete -c cortex -n "__fish_cortex_using_subcommand bundle; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand config; and not __fish_seen_subcommand_from show set migrate reset help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand config; and not __fish_seen_subcommand_from show set migrate reset help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand config; and not __fish_seen_subcommand_from show set migrate reset help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand config; and not __fish_seen_subcommand_from show set migrate reset help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand config; and not __fish_seen_subcommand_from show set migrate reset help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand config; and not __fish_seen_subcommand_from show set migrate reset help" -f -a "show" -d 'Print the effective configuration (resolved paths and defaults)'
complete -c cortex -n "__fish_cortex_using_subcommand config; and not __fish_seen_subcommand_from show set migrate reset help" -f -a "set" -d 'Set a configuration key in ~/.cortex/config.toml'
complete -c cortex -n "__fish_cortex_using_subcommand config; and not __fish_seen_subcommand_from show set migrate reset help" -f -a "migrate" -d 'Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml'
complete -c cortex -n "__fish_cortex_using_subcommand config; and not __fish_seen_subcommand_from show set migrate reset help" -f -a "reset" -d 'Reset configuration to defaults (destructive to local config file)'
complete -c cortex -n "__fish_cortex_using_subcommand config; and not __fish_seen_subcommand_from show set migrate reset help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from show" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from show" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from show" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from show" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from show" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from set" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from set" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from set" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from set" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from set" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from migrate" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from migrate" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from migrate" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from migrate" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from migrate" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from reset" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from reset" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from reset" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from reset" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from reset" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from help" -f -a "show" -d 'Print the effective configuration (resolved paths and defaults)'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from help" -f -a "set" -d 'Set a configuration key in ~/.cortex/config.toml'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from help" -f -a "migrate" -d 'Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from help" -f -a "reset" -d 'Reset configuration to defaults (destructive to local config file)'
complete -c cortex -n "__fish_cortex_using_subcommand config; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand clean" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand clean" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand clean" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand clean" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand clean" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand list" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand list" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand list" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand list" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand list" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand delete" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand delete" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand delete" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand delete" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand delete" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand stats" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand stats" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand stats" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand stats" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand stats" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and not __fish_seen_subcommand_from analyze help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and not __fish_seen_subcommand_from analyze help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and not __fish_seen_subcommand_from analyze help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and not __fish_seen_subcommand_from analyze help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and not __fish_seen_subcommand_from analyze help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and not __fish_seen_subcommand_from analyze help" -f -a "analyze" -d 'Load an index JSON report and print phase breakdown + derived KPIs'
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and not __fish_seen_subcommand_from analyze help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and __fish_seen_subcommand_from analyze" -l file -d 'Path to JSON from `cortex index` (same shape as IndexReport)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and __fish_seen_subcommand_from analyze" -l max-batch-size -d 'Batch size used for bolt_multiplier KPI (match config max_batch_size)' -r
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and __fish_seen_subcommand_from analyze" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and __fish_seen_subcommand_from analyze" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and __fish_seen_subcommand_from analyze" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and __fish_seen_subcommand_from analyze" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and __fish_seen_subcommand_from analyze" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and __fish_seen_subcommand_from help" -f -a "analyze" -d 'Load an index JSON report and print phase breakdown + derived KPIs'
complete -c cortex -n "__fish_cortex_using_subcommand index-report; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand query" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand query" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand query" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand query" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand query" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and not __fish_seen_subcommand_from list status help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and not __fish_seen_subcommand_from list status help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and not __fish_seen_subcommand_from list status help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and not __fish_seen_subcommand_from list status help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and not __fish_seen_subcommand_from list status help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and not __fish_seen_subcommand_from list status help" -f -a "list" -d 'List background jobs known to the daemon / job store'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and not __fish_seen_subcommand_from list status help" -f -a "status" -d 'Show status of a single job by id'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and not __fish_seen_subcommand_from list status help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from list" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from list" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from list" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from list" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from status" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from status" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from status" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from status" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from help" -f -a "list" -d 'List background jobs known to the daemon / job store'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from help" -f -a "status" -d 'Show status of a single job by id'
complete -c cortex -n "__fish_cortex_using_subcommand jobs; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and not __fish_seen_subcommand_from capsule cache trace validate help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand debug; and not __fish_seen_subcommand_from capsule cache trace validate help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand debug; and not __fish_seen_subcommand_from capsule cache trace validate help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and not __fish_seen_subcommand_from capsule cache trace validate help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and not __fish_seen_subcommand_from capsule cache trace validate help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and not __fish_seen_subcommand_from capsule cache trace validate help" -f -a "capsule" -d 'Debug context capsule building for a symbol'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and not __fish_seen_subcommand_from capsule cache trace validate help" -f -a "cache" -d 'Show cache statistics'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and not __fish_seen_subcommand_from capsule cache trace validate help" -f -a "trace" -d 'Trace query execution'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and not __fish_seen_subcommand_from capsule cache trace validate help" -f -a "validate" -d 'Validate index integrity'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and not __fish_seen_subcommand_from capsule cache trace validate help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from capsule" -l max-items -d 'Maximum items in capsule' -r
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from capsule" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from capsule" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from capsule" -l explain -d 'Explain the capsule building process'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from capsule" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from capsule" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from capsule" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from cache" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from cache" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from cache" -l clear -d 'Clear the cache'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from cache" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from cache" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from cache" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from trace" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from trace" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from trace" -s v -l verbose -d 'Enable verbose output'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from trace" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from trace" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from validate" -l repo -d 'Repository path to validate' -r
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from validate" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from validate" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from validate" -l fix -d 'Fix issues automatically'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from validate" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from validate" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from validate" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from help" -f -a "capsule" -d 'Debug context capsule building for a symbol'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from help" -f -a "cache" -d 'Show cache statistics'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from help" -f -a "trace" -d 'Trace query execution'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from help" -f -a "validate" -d 'Validate index integrity'
complete -c cortex -n "__fish_cortex_using_subcommand debug; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand completion" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand completion" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand completion" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand completion" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand completion" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand interactive" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand interactive" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand interactive" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand interactive" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand interactive" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand capsule" -l max-items -d 'Maximum items in capsule' -r
complete -c cortex -n "__fish_cortex_using_subcommand capsule" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand capsule" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand capsule" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand capsule" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand capsule" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand impact" -l depth -d 'Maximum depth to traverse' -r
complete -c cortex -n "__fish_cortex_using_subcommand impact" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand impact" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand impact" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand impact" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand impact" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand refactor" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand refactor" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand refactor" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand refactor" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand refactor" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand patterns" -l pattern-type -d 'Filter by pattern type (singleton, factory, observer, etc.)' -r
complete -c cortex -n "__fish_cortex_using_subcommand patterns" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand patterns" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand patterns" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand patterns" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand patterns" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand test" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand test" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand test" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand test" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand test" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand diagnose" -l component -d 'Check specific component' -r
complete -c cortex -n "__fish_cortex_using_subcommand diagnose" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand diagnose" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand diagnose" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand diagnose" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand diagnose" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and not __fish_seen_subcommand_from save search context list clear help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand memory; and not __fish_seen_subcommand_from save search context list clear help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand memory; and not __fish_seen_subcommand_from save search context list clear help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and not __fish_seen_subcommand_from save search context list clear help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and not __fish_seen_subcommand_from save search context list clear help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and not __fish_seen_subcommand_from save search context list clear help" -f -a "save" -d 'Save an observation'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and not __fish_seen_subcommand_from save search context list clear help" -f -a "search" -d 'Search observations'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and not __fish_seen_subcommand_from save search context list clear help" -f -a "context" -d 'Get session context'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and not __fish_seen_subcommand_from save search context list clear help" -f -a "list" -d 'List all observations'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and not __fish_seen_subcommand_from save search context list clear help" -f -a "clear" -d 'Clear all observations'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and not __fish_seen_subcommand_from save search context list clear help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from save" -l classification -d 'Classification (architecture, decision, pattern, issue, note)' -r
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from save" -l severity -d 'Severity (low, medium, high, critical)' -r
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from save" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from save" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from save" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from save" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from save" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from search" -l limit -d 'Maximum results' -r
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from search" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from search" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from search" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from search" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from search" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from context" -l session -d 'Session ID (optional)' -r
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from context" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from context" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from context" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from context" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from context" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from list" -l classification -d 'Filter by classification' -r
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from list" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from list" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from list" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from list" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from clear" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from clear" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from clear" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from clear" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from clear" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from help" -f -a "save" -d 'Save an observation'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from help" -f -a "search" -d 'Search observations'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from help" -f -a "context" -d 'Get session context'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from help" -f -a "list" -d 'List all observations'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from help" -f -a "clear" -d 'Clear all observations'
complete -c cortex -n "__fish_cortex_using_subcommand memory; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "list" -d 'List all registered projects'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "add" -d 'Add a project to the registry'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "remove" -d 'Remove a project from the registry'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "set" -d 'Set the current active project'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "current" -d 'Get the current active project'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "branches" -d 'List branches for a project'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "refresh" -d 'Refresh Git info for a project'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "status" -d 'Show project indexing freshness/health status'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "sync" -d 'Sync project state: refresh -> detect switch -> index/queue -> cleanup'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "policy" -d 'Project branch/indexing policy controls'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "metrics" -d 'Show daemon/project metrics snapshot'
complete -c cortex -n "__fish_cortex_using_subcommand project; and not __fish_seen_subcommand_from list add remove set current branches refresh status sync policy metrics help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from list" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from list" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from list" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from list" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from add" -l track-branch -d 'Whether to track branch changes' -r -f -a "true\t''
false\t''"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from add" -l auto-index -d 'Automatically index checked-out branch after adding' -r -f -a "true\t''
false\t''"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from add" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from add" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from add" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from add" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from add" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from remove" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from remove" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from remove" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from remove" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from remove" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from set" -l branch -d 'Branch to use (optional, defaults to current)' -r
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from set" -l auto-index -d 'Automatically index checked-out branch after switching context' -r -f -a "true\t''
false\t''"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from set" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from set" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from set" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from set" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from set" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from current" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from current" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from current" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from current" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from current" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from branches" -l path -d 'Path to the project (optional, uses current)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from branches" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from branches" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from branches" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from branches" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from branches" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from refresh" -l path -d 'Path to the project (optional, uses current)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from refresh" -l auto-index -d 'Automatically index when a branch switch is detected' -r -f -a "true\t''
false\t''"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from refresh" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from refresh" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from refresh" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from refresh" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from refresh" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from status" -l path -d 'Path to the project (optional, uses current)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from status" -l include-queue -d 'Include daemon queue details for this project' -r -f -a "true\t''
false\t''"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from status" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from status" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from status" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from status" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from sync" -l path -d 'Path to the project (optional, uses current)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from sync" -l cleanup-old-branches -d 'Cleanup old branch indexes after sync' -r -f -a "true\t''
false\t''"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from sync" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from sync" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from sync" -l force -d 'Force full indexing when syncing'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from sync" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from sync" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from sync" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from policy" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from policy" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from policy" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from policy" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from policy" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from policy" -f -a "show" -d 'Show current project policy'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from policy" -f -a "set" -d 'Update project policy fields'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from policy" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from metrics" -l path -d 'Path to the project (optional, uses current)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from metrics" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from metrics" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from metrics" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from metrics" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from metrics" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "list" -d 'List all registered projects'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "add" -d 'Add a project to the registry'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "remove" -d 'Remove a project from the registry'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "set" -d 'Set the current active project'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "current" -d 'Get the current active project'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "branches" -d 'List branches for a project'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "refresh" -d 'Refresh Git info for a project'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "status" -d 'Show project indexing freshness/health status'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "sync" -d 'Sync project state: refresh -> detect switch -> index/queue -> cleanup'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "policy" -d 'Project branch/indexing policy controls'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "metrics" -d 'Show daemon/project metrics snapshot'
complete -c cortex -n "__fish_cortex_using_subcommand project; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand skeleton" -l mode -d 'Skeleton mode (minimal, standard, full)' -r
complete -c cortex -n "__fish_cortex_using_subcommand skeleton" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand skeleton" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand skeleton" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand skeleton" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand skeleton" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand signature" -l repo -d 'Repository path filter' -r
complete -c cortex -n "__fish_cortex_using_subcommand signature" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand signature" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand signature" -l include-related -d 'Include related symbols'
complete -c cortex -n "__fish_cortex_using_subcommand signature" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand signature" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand signature" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand goto" -l from-file -d 'Source file for import-context disambiguation' -r
complete -c cortex -n "__fish_cortex_using_subcommand goto" -l from-line -d 'Source line number (reserved for richer disambiguation)' -r
complete -c cortex -n "__fish_cortex_using_subcommand goto" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand goto" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand goto" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand goto" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand goto" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand usages" -l kind -d 'Filter by usage kind' -r
complete -c cortex -n "__fish_cortex_using_subcommand usages" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand usages" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand usages" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand usages" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand usages" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand info" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand info" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand info" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand info" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand info" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand search" -l limit -d 'Number of results to return' -r
complete -c cortex -n "__fish_cortex_using_subcommand search" -l search-type -d 'Search type (semantic, structural, hybrid)' -r
complete -c cortex -n "__fish_cortex_using_subcommand search" -l repo -d 'Filter by repository path' -r
complete -c cortex -n "__fish_cortex_using_subcommand search" -l path -d 'Filter by file path pattern' -r
complete -c cortex -n "__fish_cortex_using_subcommand search" -l kind -d 'Filter by symbol kind (function, class, method, etc.)' -r
complete -c cortex -n "__fish_cortex_using_subcommand search" -l language -d 'Filter by language' -r
complete -c cortex -n "__fish_cortex_using_subcommand search" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand search" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand search" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand search" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand search" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand vector-index" -l repo -d 'Repository path for metadata' -r
complete -c cortex -n "__fish_cortex_using_subcommand vector-index" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand vector-index" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand vector-index" -l force -d 'Force reindex'
complete -c cortex -n "__fish_cortex_using_subcommand vector-index" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand vector-index" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand vector-index" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand savings" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand savings" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand savings" -l json -d 'Emit JSON report'
complete -c cortex -n "__fish_cortex_using_subcommand savings" -l verbose -d 'Show per-tool event details when available'
complete -c cortex -n "__fish_cortex_using_subcommand savings" -l reset -d 'Reset persisted savings ledger'
complete -c cortex -n "__fish_cortex_using_subcommand savings" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand savings" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and not __fish_seen_subcommand_from bootstrap update status pack help" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and not __fish_seen_subcommand_from bootstrap update status pack help" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and not __fish_seen_subcommand_from bootstrap update status pack help" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and not __fish_seen_subcommand_from bootstrap update status pack help" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and not __fish_seen_subcommand_from bootstrap update status pack help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and not __fish_seen_subcommand_from bootstrap update status pack help" -f -a "bootstrap" -d 'Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and not __fish_seen_subcommand_from bootstrap update status pack help" -f -a "update" -d 'Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and not __fish_seen_subcommand_from bootstrap update status pack help" -f -a "status" -d 'Report detected editors and installed MCP/skills/rules surface'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and not __fish_seen_subcommand_from bootstrap update status pack help" -f -a "pack" -d 'Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and not __fish_seen_subcommand_from bootstrap update status pack help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from bootstrap" -l pack -d 'Agent pack root (default: CORTEX_AGENT_PACK or plugin/codecortex)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from bootstrap" -l targets -d 'Comma-separated editor targets (cursor,zed,grok,hermes,codex,gemini,claude,cli,all). Hermes is only auto-selected when detected (~/.hermes, HERMES_*, PATH) or listed explicitly' -r
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from bootstrap" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from bootstrap" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from bootstrap" -l overwrite -d 'Overwrite existing files (requires non-interactive semantics)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from bootstrap" -l watch -d 'Start directory watch after install'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from bootstrap" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from bootstrap" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from bootstrap" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from update" -l pack -d 'Agent pack root (default: CORTEX_AGENT_PACK or plugin/codecortex)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from update" -l targets -d 'Comma-separated targets (default: cursor,hermes — primary automated update surface)' -r
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from update" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from update" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from update" -l mcp-only -d 'Skip agent pack re-sync (MCP merge only)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from update" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from update" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from update" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from status" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from status" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from status" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from status" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from pack" -l format -d 'Output format: json (default), json-pretty, yaml, or table' -r -f -a "json\t'JSON output (default)'
json-pretty\t'Pretty JSON with indentation'
yaml\t'YAML output'
table\t'Table format for tabular data'"
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from pack" -l project -d 'Explicitly scope to a specific project path (graph repository_path root)' -r -F
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from pack" -s v -l verbose -d 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from pack" -l all-projects -d 'Search/analyze across all indexed projects (overrides project detection)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from pack" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from pack" -f -a "status" -d 'Show embedded pack version, hash, cache path, and resolved disk source'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from pack" -f -a "extract" -d 'Extract embedded pack to XDG cache (or --dir); use --force to rewrite'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from pack" -f -a "path" -d 'Print resolved pack root (materializes embedded pack if needed)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from pack" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from help" -f -a "bootstrap" -d 'Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from help" -f -a "update" -d 'Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from help" -f -a "status" -d 'Report detected editors and installed MCP/skills/rules surface'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from help" -f -a "pack" -d 'Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)'
complete -c cortex -n "__fish_cortex_using_subcommand workspace; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "setup" -d 'Run the interactive setup wizard'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "doctor" -d 'Check system configuration and dependencies'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "daemon" -d 'Manage the background daemon'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "mcp" -d 'Manage the Model Context Protocol (MCP) server'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "index" -d 'Index source code into the graph (and optional vector) stores'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "watch" -d 'Watch a directory for changes and update the index (daemon or process)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "unwatch" -d 'Stop watching a directory'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "find" -d 'Find code entities by name, pattern, type, content, decorator, or argument'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "analyze" -d 'Analyze structure: callers, deps, dead code, smells, architecture, review, …'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "bundle" -d 'Export or import graph context bundles for offline LLM use'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "config" -d 'Show, set, migrate, or reset `~/.cortex/config.toml`'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "clean" -d 'Clean caches and temporary files under the CodeCortex data dir'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "list" -d 'List indexed repositories or other graph resources'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "delete" -d 'Delete a repository\'s nodes from the graph index'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "stats" -d 'Show indexing and graph statistics for the current scope'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "index-report" -d 'Analyze index run performance reports (phase timings, KPIs)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "query" -d 'Execute a raw Cypher query against FalkorDB (prefer typed analyze/find when possible)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "jobs" -d 'Manage background index/daemon jobs'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "debug" -d 'Internal debugging commands (capsule, cache, trace, validate)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "completion" -d 'Generate shell completion scripts'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "interactive" -d 'Start interactive REPL mode'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "capsule" -d 'Get context capsule for a symbol'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "impact" -d 'Get impact graph for a symbol'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "refactor" -d 'Analyze refactoring suggestions for a symbol'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "patterns" -d 'Find design patterns in codebase'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "test" -d 'Find tests for a symbol'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "diagnose" -d 'Run diagnostic checks'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "memory" -d 'Memory operations'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "project" -d 'Project management operations'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "skeleton" -d 'Get skeleton (compressed view) of a file'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "signature" -d 'Get signature of a symbol'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "goto" -d 'Go to definition of a symbol'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "usages" -d 'Find all usages of a symbol across the project'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "info" -d 'Get quick info about a symbol'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "search" -d 'Semantic code search using vector embeddings'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "vector-index" -d 'Index code for vector search'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "savings" -d 'Show token savings from bounded MCP tools'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "workspace" -d 'Install agent pack (skills, subagents, hooks, rules, MCP config)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and not __fish_seen_subcommand_from setup doctor daemon mcp index watch unwatch find analyze bundle config clean list delete stats index-report query jobs debug completion interactive capsule impact refactor patterns test diagnose memory project skeleton signature goto usages info search vector-index savings workspace help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "start" -d 'Start daemon in background'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "stop" -d 'Stop daemon process'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "status" -d 'Show daemon runtime status'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "clear-queue" -d 'Remove all pending index jobs from the daemon queue'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "run" -d 'Run daemon foreground loop (internal)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from mcp" -f -a "start" -d 'Start the MCP server (stdio by default; HTTP/WS with --transport)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from mcp" -f -a "tools" -d 'List MCP tools exposed by this build (names and optional metadata)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from mcp" -f -a "config" -d 'Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from find" -f -a "name" -d 'Find entities by exact or substring name'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from find" -f -a "pattern" -d 'Find entities matching a name glob/pattern'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from find" -f -a "type" -d 'Find entities of a given kind (function, class, method, struct, …)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from find" -f -a "content" -d 'Search entity source/content text'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from find" -f -a "decorator" -d 'Find entities with a given decorator/annotation name'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from find" -f -a "argument" -d 'Find functions/methods taking a parameter with this name'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "callers" -d 'List functions that call the target symbol'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "callees" -d 'List functions called by the target symbol'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "chain" -d 'Find call-chain paths between two functions'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "hierarchy" -d 'Show type hierarchy (inherits / implements) for a class, struct, or trait'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "deps" -d 'Module/crate dependency importers (IMPORTS or call-path fallback)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "dead-code" -d 'List functions with no inbound callers (heuristic dead code)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "complexity" -d 'Rank functions by cyclomatic complexity'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "overrides" -d 'Find methods with the same name on different owners (MEMBER_OF / overrides)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "smells" -d 'Detect code smells from source files'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "refactoring" -d 'Recommend refactoring techniques based on detected smells'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "branch-diff" -d 'Compare two git branches for a project/repository'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "review" -d 'Run diff-aware code review automation (local or GitLab MR)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "architecture" -d 'Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "similar" -d 'Find symbols/functions appearing across multiple repositories'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "shared-deps" -d 'Find shared dependencies across repositories'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from analyze" -f -a "compare-api" -d 'Compare public API surfaces between two repositories'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from bundle" -f -a "export" -d 'Export a repository subgraph to a portable bundle file'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from bundle" -f -a "import" -d 'Import a previously exported bundle into the graph'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from config" -f -a "show" -d 'Print the effective configuration (resolved paths and defaults)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from config" -f -a "set" -d 'Set a configuration key in ~/.cortex/config.toml'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from config" -f -a "migrate" -d 'Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from config" -f -a "reset" -d 'Reset configuration to defaults (destructive to local config file)'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from index-report" -f -a "analyze" -d 'Load an index JSON report and print phase breakdown + derived KPIs'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from jobs" -f -a "list" -d 'List background jobs known to the daemon / job store'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from jobs" -f -a "status" -d 'Show status of a single job by id'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from debug" -f -a "capsule" -d 'Debug context capsule building for a symbol'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from debug" -f -a "cache" -d 'Show cache statistics'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from debug" -f -a "trace" -d 'Trace query execution'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from debug" -f -a "validate" -d 'Validate index integrity'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from memory" -f -a "save" -d 'Save an observation'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from memory" -f -a "search" -d 'Search observations'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from memory" -f -a "context" -d 'Get session context'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from memory" -f -a "list" -d 'List all observations'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from memory" -f -a "clear" -d 'Clear all observations'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "list" -d 'List all registered projects'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "add" -d 'Add a project to the registry'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "remove" -d 'Remove a project from the registry'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "set" -d 'Set the current active project'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "current" -d 'Get the current active project'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "branches" -d 'List branches for a project'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "refresh" -d 'Refresh Git info for a project'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "status" -d 'Show project indexing freshness/health status'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "sync" -d 'Sync project state: refresh -> detect switch -> index/queue -> cleanup'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "policy" -d 'Project branch/indexing policy controls'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from project" -f -a "metrics" -d 'Show daemon/project metrics snapshot'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from workspace" -f -a "bootstrap" -d 'Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from workspace" -f -a "update" -d 'Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from workspace" -f -a "status" -d 'Report detected editors and installed MCP/skills/rules surface'
complete -c cortex -n "__fish_cortex_using_subcommand help; and __fish_seen_subcommand_from workspace" -f -a "pack" -d 'Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)'
