
using namespace System.Management.Automation
using namespace System.Management.Automation.Language

Register-ArgumentCompleter -Native -CommandName 'cortex' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $commandElements = $commandAst.CommandElements
    $command = @(
        'cortex'
        for ($i = 1; $i -lt $commandElements.Count; $i++) {
            $element = $commandElements[$i]
            if ($element -isnot [StringConstantExpressionAst] -or
                $element.StringConstantType -ne [StringConstantType]::BareWord -or
                $element.Value.StartsWith('-') -or
                $element.Value -eq $wordToComplete) {
                break
        }
        $element.Value
    }) -join ';'

    $completions = @(switch ($command) {
        'cortex' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('setup', 'setup', [CompletionResultType]::ParameterValue, 'Run the interactive setup wizard')
            [CompletionResult]::new('doctor', 'doctor', [CompletionResultType]::ParameterValue, 'Check system configuration and dependencies')
            [CompletionResult]::new('daemon', 'daemon', [CompletionResultType]::ParameterValue, 'Manage the background daemon')
            [CompletionResult]::new('mcp', 'mcp', [CompletionResultType]::ParameterValue, 'Manage the Model Context Protocol (MCP) server')
            [CompletionResult]::new('index', 'index', [CompletionResultType]::ParameterValue, 'Index source code into the graph (and optional vector) stores')
            [CompletionResult]::new('watch', 'watch', [CompletionResultType]::ParameterValue, 'Watch a directory for changes and update the index (daemon or process)')
            [CompletionResult]::new('unwatch', 'unwatch', [CompletionResultType]::ParameterValue, 'Stop watching a directory')
            [CompletionResult]::new('find', 'find', [CompletionResultType]::ParameterValue, 'Find code entities by name, pattern, type, content, decorator, or argument')
            [CompletionResult]::new('analyze', 'analyze', [CompletionResultType]::ParameterValue, 'Analyze structure: callers, deps, dead code, smells, architecture, review, …')
            [CompletionResult]::new('bundle', 'bundle', [CompletionResultType]::ParameterValue, 'Export or import graph context bundles for offline LLM use')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Show, set, migrate, or reset `~/.cortex/config.toml`')
            [CompletionResult]::new('clean', 'clean', [CompletionResultType]::ParameterValue, 'Clean caches and temporary files under the CodeCortex data dir')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List indexed repositories or other graph resources')
            [CompletionResult]::new('delete', 'delete', [CompletionResultType]::ParameterValue, 'Delete a repository''s nodes from the graph index')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show indexing and graph statistics for the current scope')
            [CompletionResult]::new('index-report', 'index-report', [CompletionResultType]::ParameterValue, 'Analyze index run performance reports (phase timings, KPIs)')
            [CompletionResult]::new('query', 'query', [CompletionResultType]::ParameterValue, 'Execute a raw Cypher query against FalkorDB (prefer typed analyze/find when possible)')
            [CompletionResult]::new('jobs', 'jobs', [CompletionResultType]::ParameterValue, 'Manage background index/daemon jobs')
            [CompletionResult]::new('debug', 'debug', [CompletionResultType]::ParameterValue, 'Internal debugging commands (capsule, cache, trace, validate)')
            [CompletionResult]::new('completion', 'completion', [CompletionResultType]::ParameterValue, 'Generate shell completion scripts')
            [CompletionResult]::new('interactive', 'interactive', [CompletionResultType]::ParameterValue, 'Start interactive REPL mode')
            [CompletionResult]::new('capsule', 'capsule', [CompletionResultType]::ParameterValue, 'Get context capsule for a symbol')
            [CompletionResult]::new('impact', 'impact', [CompletionResultType]::ParameterValue, 'Get impact graph for a symbol')
            [CompletionResult]::new('refactor', 'refactor', [CompletionResultType]::ParameterValue, 'Analyze refactoring suggestions for a symbol')
            [CompletionResult]::new('patterns', 'patterns', [CompletionResultType]::ParameterValue, 'Find design patterns in codebase')
            [CompletionResult]::new('test', 'test', [CompletionResultType]::ParameterValue, 'Find tests for a symbol')
            [CompletionResult]::new('diagnose', 'diagnose', [CompletionResultType]::ParameterValue, 'Run diagnostic checks')
            [CompletionResult]::new('memory', 'memory', [CompletionResultType]::ParameterValue, 'Memory operations')
            [CompletionResult]::new('project', 'project', [CompletionResultType]::ParameterValue, 'Project management operations')
            [CompletionResult]::new('skeleton', 'skeleton', [CompletionResultType]::ParameterValue, 'Get skeleton (compressed view) of a file')
            [CompletionResult]::new('signature', 'signature', [CompletionResultType]::ParameterValue, 'Get signature of a symbol')
            [CompletionResult]::new('goto', 'goto', [CompletionResultType]::ParameterValue, 'Go to definition of a symbol')
            [CompletionResult]::new('usages', 'usages', [CompletionResultType]::ParameterValue, 'Find all usages of a symbol across the project')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Get quick info about a symbol')
            [CompletionResult]::new('search', 'search', [CompletionResultType]::ParameterValue, 'Semantic code search using vector embeddings')
            [CompletionResult]::new('vector-index', 'vector-index', [CompletionResultType]::ParameterValue, 'Index code for vector search')
            [CompletionResult]::new('savings', 'savings', [CompletionResultType]::ParameterValue, 'Show token savings from bounded MCP tools')
            [CompletionResult]::new('workspace', 'workspace', [CompletionResultType]::ParameterValue, 'Install agent pack (skills, subagents, hooks, rules, MCP config)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;setup' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;doctor' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;daemon' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start daemon in background')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop daemon process')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show daemon runtime status')
            [CompletionResult]::new('clear-queue', 'clear-queue', [CompletionResultType]::ParameterValue, 'Remove all pending index jobs from the daemon queue')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Run daemon foreground loop (internal)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;daemon;start' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;daemon;stop' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;daemon;status' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;daemon;clear-queue' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;daemon;run' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;daemon;help' {
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start daemon in background')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop daemon process')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show daemon runtime status')
            [CompletionResult]::new('clear-queue', 'clear-queue', [CompletionResultType]::ParameterValue, 'Remove all pending index jobs from the daemon queue')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Run daemon foreground loop (internal)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;daemon;help;start' {
            break
        }
        'cortex;daemon;help;stop' {
            break
        }
        'cortex;daemon;help;status' {
            break
        }
        'cortex;daemon;help;clear-queue' {
            break
        }
        'cortex;daemon;help;run' {
            break
        }
        'cortex;daemon;help;help' {
            break
        }
        'cortex;mcp' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start the MCP server (stdio by default; HTTP/WS with --transport)')
            [CompletionResult]::new('tools', 'tools', [CompletionResultType]::ParameterValue, 'List MCP tools exposed by this build (names and optional metadata)')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;mcp;start' {
            [CompletionResult]::new('--transport', '--transport', [CompletionResultType]::ParameterName, 'MCP transport mode (stdio, http-sse, websocket, multi)')
            [CompletionResult]::new('--listen', '--listen', [CompletionResultType]::ParameterName, 'Listen address for network transports (loopback by default)')
            [CompletionResult]::new('--token', '--token', [CompletionResultType]::ParameterName, 'Optional bearer token for HTTP/WS auth')
            [CompletionResult]::new('--token-env', '--token-env', [CompletionResultType]::ParameterName, 'Read bearer token from an environment variable')
            [CompletionResult]::new('--max-clients', '--max-clients', [CompletionResultType]::ParameterName, 'Maximum concurrent network clients')
            [CompletionResult]::new('--idle-timeout-secs', '--idle-timeout-secs', [CompletionResultType]::ParameterName, 'Idle timeout for websocket clients (seconds)')
            [CompletionResult]::new('--enable', '--enable', [CompletionResultType]::ParameterName, 'Enable optional MCP tools or tool groups (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--allow-remote', '--allow-remote', [CompletionResultType]::ParameterName, 'Allow non-loopback listen addresses (requires conscious remote bind)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;mcp;tools' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--metadata', '--metadata', [CompletionResultType]::ParameterName, 'Include cost, timeout, token, index, and privacy metadata')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;mcp;config' {
            [CompletionResult]::new('--for', '--for', [CompletionResultType]::ParameterName, 'Target editor/CLI (cursor, zed, hermes, codex, claude, gemini, grok). Workspace bootstrap + .ai-sync also supports these via [targets]')
            [CompletionResult]::new('--output-format', '--output-format', [CompletionResultType]::ParameterName, 'Output format for the generated config')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--with-a2a', '--with-a2a', [CompletionResultType]::ParameterName, 'Also emit A2A subagent orchestration config (spawn, blackboard, roles)')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Write/apply the generated config to the editor''s conventional location. Hermes: ~/.hermes/config.yaml mcp_servers (not Codex JSON). Cursor: merge .cursor/mcp.json mcpServers without wiping siblings')
            [CompletionResult]::new('--write', '--write', [CompletionResultType]::ParameterName, 'Write/apply the generated config to the editor''s conventional location. Hermes: ~/.hermes/config.yaml mcp_servers (not Codex JSON). Cursor: merge .cursor/mcp.json mcpServers without wiping siblings')
            [CompletionResult]::new('--update', '--update', [CompletionResultType]::ParameterName, 'Refresh existing MCP entry (command/args) using non-destructive merge')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;mcp;help' {
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start the MCP server (stdio by default; HTTP/WS with --transport)')
            [CompletionResult]::new('tools', 'tools', [CompletionResultType]::ParameterValue, 'List MCP tools exposed by this build (names and optional metadata)')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;mcp;help;start' {
            break
        }
        'cortex;mcp;help;tools' {
            break
        }
        'cortex;mcp;help;config' {
            break
        }
        'cortex;mcp;help;help' {
            break
        }
        'cortex;index' {
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'Indexing mode (full vs git incremental-diff)')
            [CompletionResult]::new('--base-branch', '--base-branch', [CompletionResultType]::ParameterName, 'Base branch to use for incremental-diff mode')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Restrict indexing to these files (repeatable); merges with `index_include_files` in config')
            [CompletionResult]::new('--exclude-pattern', '--exclude-pattern', [CompletionResultType]::ParameterName, 'Extra exclude pattern (repeatable); merges with `index_exclude_patterns` in config and project policy')
            [CompletionResult]::new('--graph-repository-path', '--graph-repository-path', [CompletionResultType]::ParameterName, 'Override the graph `repository_path` scope string (git-aware runs). Use a distinct value per shard so branch deletes and sled cache keys stay isolated')
            [CompletionResult]::new('--profile', '--profile', [CompletionResultType]::ParameterName, 'Indexing throughput profile for this run (`highspeed` default, `conservative` for low-RAM hosts)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Force full re-index even when content hashes match')
            [CompletionResult]::new('--wipe-branch-first', '--wipe-branch-first', [CompletionResultType]::ParameterName, 'With `--force` on a git branch: delete branch graph before parse and write nodes inline (skips deferred replay)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;watch' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;unwatch' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;find' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('name', 'name', [CompletionResultType]::ParameterValue, 'Find entities by exact or substring name')
            [CompletionResult]::new('pattern', 'pattern', [CompletionResultType]::ParameterValue, 'Find entities matching a name glob/pattern')
            [CompletionResult]::new('type', 'type', [CompletionResultType]::ParameterValue, 'Find entities of a given kind (function, class, method, struct, …)')
            [CompletionResult]::new('content', 'content', [CompletionResultType]::ParameterValue, 'Search entity source/content text')
            [CompletionResult]::new('decorator', 'decorator', [CompletionResultType]::ParameterValue, 'Find entities with a given decorator/annotation name')
            [CompletionResult]::new('argument', 'argument', [CompletionResultType]::ParameterValue, 'Find functions/methods taking a parameter with this name')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;find;name' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;find;pattern' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;find;type' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;find;content' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;find;decorator' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;find;argument' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;find;help' {
            [CompletionResult]::new('name', 'name', [CompletionResultType]::ParameterValue, 'Find entities by exact or substring name')
            [CompletionResult]::new('pattern', 'pattern', [CompletionResultType]::ParameterValue, 'Find entities matching a name glob/pattern')
            [CompletionResult]::new('type', 'type', [CompletionResultType]::ParameterValue, 'Find entities of a given kind (function, class, method, struct, …)')
            [CompletionResult]::new('content', 'content', [CompletionResultType]::ParameterValue, 'Search entity source/content text')
            [CompletionResult]::new('decorator', 'decorator', [CompletionResultType]::ParameterValue, 'Find entities with a given decorator/annotation name')
            [CompletionResult]::new('argument', 'argument', [CompletionResultType]::ParameterValue, 'Find functions/methods taking a parameter with this name')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;find;help;name' {
            break
        }
        'cortex;find;help;pattern' {
            break
        }
        'cortex;find;help;type' {
            break
        }
        'cortex;find;help;content' {
            break
        }
        'cortex;find;help;decorator' {
            break
        }
        'cortex;find;help;argument' {
            break
        }
        'cortex;find;help;help' {
            break
        }
        'cortex;analyze' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('callers', 'callers', [CompletionResultType]::ParameterValue, 'List functions that call the target symbol')
            [CompletionResult]::new('callees', 'callees', [CompletionResultType]::ParameterValue, 'List functions called by the target symbol')
            [CompletionResult]::new('chain', 'chain', [CompletionResultType]::ParameterValue, 'Find call-chain paths between two functions')
            [CompletionResult]::new('hierarchy', 'hierarchy', [CompletionResultType]::ParameterValue, 'Show type hierarchy (inherits / implements) for a class, struct, or trait')
            [CompletionResult]::new('deps', 'deps', [CompletionResultType]::ParameterValue, 'Module/crate dependency importers (IMPORTS or call-path fallback)')
            [CompletionResult]::new('dead-code', 'dead-code', [CompletionResultType]::ParameterValue, 'List functions with no inbound callers (heuristic dead code)')
            [CompletionResult]::new('complexity', 'complexity', [CompletionResultType]::ParameterValue, 'Rank functions by cyclomatic complexity')
            [CompletionResult]::new('overrides', 'overrides', [CompletionResultType]::ParameterValue, 'Find methods with the same name on different owners (MEMBER_OF / overrides)')
            [CompletionResult]::new('smells', 'smells', [CompletionResultType]::ParameterValue, 'Detect code smells from source files')
            [CompletionResult]::new('refactoring', 'refactoring', [CompletionResultType]::ParameterValue, 'Recommend refactoring techniques based on detected smells')
            [CompletionResult]::new('branch-diff', 'branch-diff', [CompletionResultType]::ParameterValue, 'Compare two git branches for a project/repository')
            [CompletionResult]::new('review', 'review', [CompletionResultType]::ParameterValue, 'Run diff-aware code review automation (local or GitLab MR)')
            [CompletionResult]::new('architecture', 'architecture', [CompletionResultType]::ParameterValue, 'Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)')
            [CompletionResult]::new('similar', 'similar', [CompletionResultType]::ParameterValue, 'Find symbols/functions appearing across multiple repositories')
            [CompletionResult]::new('shared-deps', 'shared-deps', [CompletionResultType]::ParameterValue, 'Find shared dependencies across repositories')
            [CompletionResult]::new('compare-api', 'compare-api', [CompletionResultType]::ParameterValue, 'Compare public API surfaces between two repositories')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;analyze;callers' {
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;callees' {
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;chain' {
            [CompletionResult]::new('--depth', '--depth', [CompletionResultType]::ParameterName, 'Maximum call-chain depth (default from analyzer)')
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;hierarchy' {
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;deps' {
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;dead-code' {
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;complexity' {
            [CompletionResult]::new('--top', '--top', [CompletionResultType]::ParameterName, 'Number of top results')
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;overrides' {
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;smells' {
            [CompletionResult]::new('--min-severity', '--min-severity', [CompletionResultType]::ParameterName, 'Minimum severity to report (info, warning, error, critical)')
            [CompletionResult]::new('--max-files', '--max-files', [CompletionResultType]::ParameterName, 'Maximum number of files to scan')
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Maximum number of findings to return')
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--no-graph', '--no-graph', [CompletionResultType]::ParameterName, 'Disable graph-backed project context (per-file only)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;refactoring' {
            [CompletionResult]::new('--min-severity', '--min-severity', [CompletionResultType]::ParameterName, 'Minimum smell severity to consider (info, warning, error, critical)')
            [CompletionResult]::new('--max-files', '--max-files', [CompletionResultType]::ParameterName, 'Maximum number of files to scan')
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Maximum number of recommendations to return')
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;branch-diff' {
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Repository path (optional, uses current project or cwd)')
            [CompletionResult]::new('--commit-limit', '--commit-limit', [CompletionResultType]::ParameterName, 'Maximum number of ahead/behind commits returned per side')
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--structural', '--structural', [CompletionResultType]::ParameterName, 'Include symbol-level structural diff (requires indexed branches)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;review' {
            [CompletionResult]::new('--base', '--base', [CompletionResultType]::ParameterName, 'Base ref for local mode (for example main)')
            [CompletionResult]::new('--head', '--head', [CompletionResultType]::ParameterName, 'Head ref for local mode (for example HEAD or feature branch)')
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Repository path (optional, uses current project or cwd)')
            [CompletionResult]::new('--gitlab-project', '--gitlab-project', [CompletionResultType]::ParameterName, 'GitLab project ID or URL-encoded path (for example group%2Frepo)')
            [CompletionResult]::new('--mr-iid', '--mr-iid', [CompletionResultType]::ParameterName, 'GitLab merge request IID')
            [CompletionResult]::new('--gitlab-token', '--gitlab-token', [CompletionResultType]::ParameterName, 'GitLab API token (defaults to GITLAB_TOKEN env)')
            [CompletionResult]::new('--api-base', '--api-base', [CompletionResultType]::ParameterName, 'GitLab API base URL')
            [CompletionResult]::new('--min-severity', '--min-severity', [CompletionResultType]::ParameterName, 'Minimum severity to report (info, warning, error, critical)')
            [CompletionResult]::new('--max-findings', '--max-findings', [CompletionResultType]::ParameterName, 'Maximum findings in each section')
            [CompletionResult]::new('--fail-on', '--fail-on', [CompletionResultType]::ParameterName, 'Exit non-zero if finding severity >= threshold')
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;architecture' {
            [CompletionResult]::new('--top-n', '--top-n', [CompletionResultType]::ParameterName, 'Maximum module rows (`0` = unlimited only if budget_tokens is also 0)')
            [CompletionResult]::new('--budget-tokens', '--budget-tokens', [CompletionResultType]::ParameterName, 'Soft token budget (`0` with top_n=0 = full project; if top_n>0 still caps rows)')
            [CompletionResult]::new('--min-instability', '--min-instability', [CompletionResultType]::ParameterName, 'Minimum instability to highlight unstable modules (informational filter on hotspot list)')
            [CompletionResult]::new('--granularity', '--granularity', [CompletionResultType]::ParameterName, 'Module grouping: directory (default), crate (Cargo/package root), or file')
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Scope analysis to these file paths or file names (repeatable)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--directory', '--directory', [CompletionResultType]::ParameterName, 'Scope analysis to these folder/path prefixes (repeatable)')
            [CompletionResult]::new('--include-path', '--include-path', [CompletionResultType]::ParameterName, 'Include only paths with this prefix (repeatable)')
            [CompletionResult]::new('--include-file', '--include-file', [CompletionResultType]::ParameterName, 'Include only these file paths or file names (repeatable)')
            [CompletionResult]::new('--include-glob', '--include-glob', [CompletionResultType]::ParameterName, 'Include only paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--exclude-path', '--exclude-path', [CompletionResultType]::ParameterName, 'Exclude paths with this prefix (repeatable)')
            [CompletionResult]::new('--exclude-file', '--exclude-file', [CompletionResultType]::ParameterName, 'Exclude these file paths or file names (repeatable)')
            [CompletionResult]::new('--exclude-glob', '--exclude-glob', [CompletionResultType]::ParameterName, 'Exclude paths matching these glob patterns (repeatable)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;similar' {
            [CompletionResult]::new('--min-repos', '--min-repos', [CompletionResultType]::ParameterName, 'Minimum number of repositories the symbol must appear in')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;shared-deps' {
            [CompletionResult]::new('--repos', '--repos', [CompletionResultType]::ParameterName, 'Optional: compare only these repositories')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;compare-api' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;analyze;help' {
            [CompletionResult]::new('callers', 'callers', [CompletionResultType]::ParameterValue, 'List functions that call the target symbol')
            [CompletionResult]::new('callees', 'callees', [CompletionResultType]::ParameterValue, 'List functions called by the target symbol')
            [CompletionResult]::new('chain', 'chain', [CompletionResultType]::ParameterValue, 'Find call-chain paths between two functions')
            [CompletionResult]::new('hierarchy', 'hierarchy', [CompletionResultType]::ParameterValue, 'Show type hierarchy (inherits / implements) for a class, struct, or trait')
            [CompletionResult]::new('deps', 'deps', [CompletionResultType]::ParameterValue, 'Module/crate dependency importers (IMPORTS or call-path fallback)')
            [CompletionResult]::new('dead-code', 'dead-code', [CompletionResultType]::ParameterValue, 'List functions with no inbound callers (heuristic dead code)')
            [CompletionResult]::new('complexity', 'complexity', [CompletionResultType]::ParameterValue, 'Rank functions by cyclomatic complexity')
            [CompletionResult]::new('overrides', 'overrides', [CompletionResultType]::ParameterValue, 'Find methods with the same name on different owners (MEMBER_OF / overrides)')
            [CompletionResult]::new('smells', 'smells', [CompletionResultType]::ParameterValue, 'Detect code smells from source files')
            [CompletionResult]::new('refactoring', 'refactoring', [CompletionResultType]::ParameterValue, 'Recommend refactoring techniques based on detected smells')
            [CompletionResult]::new('branch-diff', 'branch-diff', [CompletionResultType]::ParameterValue, 'Compare two git branches for a project/repository')
            [CompletionResult]::new('review', 'review', [CompletionResultType]::ParameterValue, 'Run diff-aware code review automation (local or GitLab MR)')
            [CompletionResult]::new('architecture', 'architecture', [CompletionResultType]::ParameterValue, 'Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)')
            [CompletionResult]::new('similar', 'similar', [CompletionResultType]::ParameterValue, 'Find symbols/functions appearing across multiple repositories')
            [CompletionResult]::new('shared-deps', 'shared-deps', [CompletionResultType]::ParameterValue, 'Find shared dependencies across repositories')
            [CompletionResult]::new('compare-api', 'compare-api', [CompletionResultType]::ParameterValue, 'Compare public API surfaces between two repositories')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;analyze;help;callers' {
            break
        }
        'cortex;analyze;help;callees' {
            break
        }
        'cortex;analyze;help;chain' {
            break
        }
        'cortex;analyze;help;hierarchy' {
            break
        }
        'cortex;analyze;help;deps' {
            break
        }
        'cortex;analyze;help;dead-code' {
            break
        }
        'cortex;analyze;help;complexity' {
            break
        }
        'cortex;analyze;help;overrides' {
            break
        }
        'cortex;analyze;help;smells' {
            break
        }
        'cortex;analyze;help;refactoring' {
            break
        }
        'cortex;analyze;help;branch-diff' {
            break
        }
        'cortex;analyze;help;review' {
            break
        }
        'cortex;analyze;help;architecture' {
            break
        }
        'cortex;analyze;help;similar' {
            break
        }
        'cortex;analyze;help;shared-deps' {
            break
        }
        'cortex;analyze;help;compare-api' {
            break
        }
        'cortex;analyze;help;help' {
            break
        }
        'cortex;bundle' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export a repository subgraph to a portable bundle file')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Import a previously exported bundle into the graph')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;bundle;export' {
            [CompletionResult]::new('--repo', '--repo', [CompletionResultType]::ParameterName, 'Repository path to export (default: current project scope)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;bundle;import' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;bundle;help' {
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export a repository subgraph to a portable bundle file')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Import a previously exported bundle into the graph')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;bundle;help;export' {
            break
        }
        'cortex;bundle;help;import' {
            break
        }
        'cortex;bundle;help;help' {
            break
        }
        'cortex;config' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Print the effective configuration (resolved paths and defaults)')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set a configuration key in ~/.cortex/config.toml')
            [CompletionResult]::new('migrate', 'migrate', [CompletionResultType]::ParameterValue, 'Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Reset configuration to defaults (destructive to local config file)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;config;show' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;config;set' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;config;migrate' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;config;reset' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;config;help' {
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Print the effective configuration (resolved paths and defaults)')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set a configuration key in ~/.cortex/config.toml')
            [CompletionResult]::new('migrate', 'migrate', [CompletionResultType]::ParameterValue, 'Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Reset configuration to defaults (destructive to local config file)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;config;help;show' {
            break
        }
        'cortex;config;help;set' {
            break
        }
        'cortex;config;help;migrate' {
            break
        }
        'cortex;config;help;reset' {
            break
        }
        'cortex;config;help;help' {
            break
        }
        'cortex;clean' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;list' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;delete' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;stats' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;index-report' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('analyze', 'analyze', [CompletionResultType]::ParameterValue, 'Load an index JSON report and print phase breakdown + derived KPIs')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;index-report;analyze' {
            [CompletionResult]::new('--file', '--file', [CompletionResultType]::ParameterName, 'Path to JSON from `cortex index` (same shape as IndexReport)')
            [CompletionResult]::new('--max-batch-size', '--max-batch-size', [CompletionResultType]::ParameterName, 'Batch size used for bolt_multiplier KPI (match config max_batch_size)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;index-report;help' {
            [CompletionResult]::new('analyze', 'analyze', [CompletionResultType]::ParameterValue, 'Load an index JSON report and print phase breakdown + derived KPIs')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;index-report;help;analyze' {
            break
        }
        'cortex;index-report;help;help' {
            break
        }
        'cortex;query' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;jobs' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List background jobs known to the daemon / job store')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show status of a single job by id')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;jobs;list' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;jobs;status' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;jobs;help' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List background jobs known to the daemon / job store')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show status of a single job by id')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;jobs;help;list' {
            break
        }
        'cortex;jobs;help;status' {
            break
        }
        'cortex;jobs;help;help' {
            break
        }
        'cortex;debug' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('capsule', 'capsule', [CompletionResultType]::ParameterValue, 'Debug context capsule building for a symbol')
            [CompletionResult]::new('cache', 'cache', [CompletionResultType]::ParameterValue, 'Show cache statistics')
            [CompletionResult]::new('trace', 'trace', [CompletionResultType]::ParameterValue, 'Trace query execution')
            [CompletionResult]::new('validate', 'validate', [CompletionResultType]::ParameterValue, 'Validate index integrity')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;debug;capsule' {
            [CompletionResult]::new('--max-items', '--max-items', [CompletionResultType]::ParameterName, 'Maximum items in capsule')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--explain', '--explain', [CompletionResultType]::ParameterName, 'Explain the capsule building process')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;debug;cache' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--clear', '--clear', [CompletionResultType]::ParameterName, 'Clear the cache')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;debug;trace' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Enable verbose output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Enable verbose output')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;debug;validate' {
            [CompletionResult]::new('--repo', '--repo', [CompletionResultType]::ParameterName, 'Repository path to validate')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--fix', '--fix', [CompletionResultType]::ParameterName, 'Fix issues automatically')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;debug;help' {
            [CompletionResult]::new('capsule', 'capsule', [CompletionResultType]::ParameterValue, 'Debug context capsule building for a symbol')
            [CompletionResult]::new('cache', 'cache', [CompletionResultType]::ParameterValue, 'Show cache statistics')
            [CompletionResult]::new('trace', 'trace', [CompletionResultType]::ParameterValue, 'Trace query execution')
            [CompletionResult]::new('validate', 'validate', [CompletionResultType]::ParameterValue, 'Validate index integrity')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;debug;help;capsule' {
            break
        }
        'cortex;debug;help;cache' {
            break
        }
        'cortex;debug;help;trace' {
            break
        }
        'cortex;debug;help;validate' {
            break
        }
        'cortex;debug;help;help' {
            break
        }
        'cortex;completion' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;interactive' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;capsule' {
            [CompletionResult]::new('--max-items', '--max-items', [CompletionResultType]::ParameterName, 'Maximum items in capsule')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;impact' {
            [CompletionResult]::new('--depth', '--depth', [CompletionResultType]::ParameterName, 'Maximum depth to traverse')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;refactor' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;patterns' {
            [CompletionResult]::new('--pattern-type', '--pattern-type', [CompletionResultType]::ParameterName, 'Filter by pattern type (singleton, factory, observer, etc.)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;test' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;diagnose' {
            [CompletionResult]::new('--component', '--component', [CompletionResultType]::ParameterName, 'Check specific component')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;memory' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('save', 'save', [CompletionResultType]::ParameterValue, 'Save an observation')
            [CompletionResult]::new('search', 'search', [CompletionResultType]::ParameterValue, 'Search observations')
            [CompletionResult]::new('context', 'context', [CompletionResultType]::ParameterValue, 'Get session context')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List all observations')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Clear all observations')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;memory;save' {
            [CompletionResult]::new('--classification', '--classification', [CompletionResultType]::ParameterName, 'Classification (architecture, decision, pattern, issue, note)')
            [CompletionResult]::new('--severity', '--severity', [CompletionResultType]::ParameterName, 'Severity (low, medium, high, critical)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;memory;search' {
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Maximum results')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;memory;context' {
            [CompletionResult]::new('--session', '--session', [CompletionResultType]::ParameterName, 'Session ID (optional)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;memory;list' {
            [CompletionResult]::new('--classification', '--classification', [CompletionResultType]::ParameterName, 'Filter by classification')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;memory;clear' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;memory;help' {
            [CompletionResult]::new('save', 'save', [CompletionResultType]::ParameterValue, 'Save an observation')
            [CompletionResult]::new('search', 'search', [CompletionResultType]::ParameterValue, 'Search observations')
            [CompletionResult]::new('context', 'context', [CompletionResultType]::ParameterValue, 'Get session context')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List all observations')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Clear all observations')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;memory;help;save' {
            break
        }
        'cortex;memory;help;search' {
            break
        }
        'cortex;memory;help;context' {
            break
        }
        'cortex;memory;help;list' {
            break
        }
        'cortex;memory;help;clear' {
            break
        }
        'cortex;memory;help;help' {
            break
        }
        'cortex;project' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List all registered projects')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a project to the registry')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Remove a project from the registry')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set the current active project')
            [CompletionResult]::new('current', 'current', [CompletionResultType]::ParameterValue, 'Get the current active project')
            [CompletionResult]::new('branches', 'branches', [CompletionResultType]::ParameterValue, 'List branches for a project')
            [CompletionResult]::new('refresh', 'refresh', [CompletionResultType]::ParameterValue, 'Refresh Git info for a project')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show project indexing freshness/health status')
            [CompletionResult]::new('sync', 'sync', [CompletionResultType]::ParameterValue, 'Sync project state: refresh -> detect switch -> index/queue -> cleanup')
            [CompletionResult]::new('policy', 'policy', [CompletionResultType]::ParameterValue, 'Project branch/indexing policy controls')
            [CompletionResult]::new('metrics', 'metrics', [CompletionResultType]::ParameterValue, 'Show daemon/project metrics snapshot')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;project;list' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;add' {
            [CompletionResult]::new('--track-branch', '--track-branch', [CompletionResultType]::ParameterName, 'Whether to track branch changes')
            [CompletionResult]::new('--auto-index', '--auto-index', [CompletionResultType]::ParameterName, 'Automatically index checked-out branch after adding')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;remove' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;set' {
            [CompletionResult]::new('--branch', '--branch', [CompletionResultType]::ParameterName, 'Branch to use (optional, defaults to current)')
            [CompletionResult]::new('--auto-index', '--auto-index', [CompletionResultType]::ParameterName, 'Automatically index checked-out branch after switching context')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;current' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;branches' {
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Path to the project (optional, uses current)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;refresh' {
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Path to the project (optional, uses current)')
            [CompletionResult]::new('--auto-index', '--auto-index', [CompletionResultType]::ParameterName, 'Automatically index when a branch switch is detected')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;status' {
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Path to the project (optional, uses current)')
            [CompletionResult]::new('--include-queue', '--include-queue', [CompletionResultType]::ParameterName, 'Include daemon queue details for this project')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;sync' {
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Path to the project (optional, uses current)')
            [CompletionResult]::new('--cleanup-old-branches', '--cleanup-old-branches', [CompletionResultType]::ParameterName, 'Cleanup old branch indexes after sync')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Force full indexing when syncing')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;policy' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show current project policy')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update project policy fields')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;project;policy;show' {
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Path to the project (optional, uses current)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;policy;set' {
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Path to the project (optional, uses current)')
            [CompletionResult]::new('--index-only', '--index-only', [CompletionResultType]::ParameterName, 'Branch allowlist for indexing (repeatable). Empty keeps current value')
            [CompletionResult]::new('--exclude-pattern', '--exclude-pattern', [CompletionResultType]::ParameterName, 'Exclude patterns for indexing (repeatable)')
            [CompletionResult]::new('--max-parallel-index-jobs', '--max-parallel-index-jobs', [CompletionResultType]::ParameterName, 'Maximum parallel daemon index jobs for this project')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;policy;help' {
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show current project policy')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update project policy fields')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;project;policy;help;show' {
            break
        }
        'cortex;project;policy;help;set' {
            break
        }
        'cortex;project;policy;help;help' {
            break
        }
        'cortex;project;metrics' {
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Path to the project (optional, uses current)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;project;help' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List all registered projects')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a project to the registry')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Remove a project from the registry')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set the current active project')
            [CompletionResult]::new('current', 'current', [CompletionResultType]::ParameterValue, 'Get the current active project')
            [CompletionResult]::new('branches', 'branches', [CompletionResultType]::ParameterValue, 'List branches for a project')
            [CompletionResult]::new('refresh', 'refresh', [CompletionResultType]::ParameterValue, 'Refresh Git info for a project')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show project indexing freshness/health status')
            [CompletionResult]::new('sync', 'sync', [CompletionResultType]::ParameterValue, 'Sync project state: refresh -> detect switch -> index/queue -> cleanup')
            [CompletionResult]::new('policy', 'policy', [CompletionResultType]::ParameterValue, 'Project branch/indexing policy controls')
            [CompletionResult]::new('metrics', 'metrics', [CompletionResultType]::ParameterValue, 'Show daemon/project metrics snapshot')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;project;help;list' {
            break
        }
        'cortex;project;help;add' {
            break
        }
        'cortex;project;help;remove' {
            break
        }
        'cortex;project;help;set' {
            break
        }
        'cortex;project;help;current' {
            break
        }
        'cortex;project;help;branches' {
            break
        }
        'cortex;project;help;refresh' {
            break
        }
        'cortex;project;help;status' {
            break
        }
        'cortex;project;help;sync' {
            break
        }
        'cortex;project;help;policy' {
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show current project policy')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update project policy fields')
            break
        }
        'cortex;project;help;policy;show' {
            break
        }
        'cortex;project;help;policy;set' {
            break
        }
        'cortex;project;help;metrics' {
            break
        }
        'cortex;project;help;help' {
            break
        }
        'cortex;skeleton' {
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'Skeleton mode (minimal, standard, full)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;signature' {
            [CompletionResult]::new('--repo', '--repo', [CompletionResultType]::ParameterName, 'Repository path filter')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--include-related', '--include-related', [CompletionResultType]::ParameterName, 'Include related symbols')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;goto' {
            [CompletionResult]::new('--from-file', '--from-file', [CompletionResultType]::ParameterName, 'Source file for import-context disambiguation')
            [CompletionResult]::new('--from-line', '--from-line', [CompletionResultType]::ParameterName, 'Source line number (reserved for richer disambiguation)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;usages' {
            [CompletionResult]::new('--kind', '--kind', [CompletionResultType]::ParameterName, 'Filter by usage kind')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;info' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;search' {
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Number of results to return')
            [CompletionResult]::new('--search-type', '--search-type', [CompletionResultType]::ParameterName, 'Search type (semantic, structural, hybrid)')
            [CompletionResult]::new('--repo', '--repo', [CompletionResultType]::ParameterName, 'Filter by repository path')
            [CompletionResult]::new('--path', '--path', [CompletionResultType]::ParameterName, 'Filter by file path pattern')
            [CompletionResult]::new('--kind', '--kind', [CompletionResultType]::ParameterName, 'Filter by symbol kind (function, class, method, etc.)')
            [CompletionResult]::new('--language', '--language', [CompletionResultType]::ParameterName, 'Filter by language')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;vector-index' {
            [CompletionResult]::new('--repo', '--repo', [CompletionResultType]::ParameterName, 'Repository path for metadata')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Force reindex')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;savings' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Emit JSON report')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show per-tool event details when available')
            [CompletionResult]::new('--reset', '--reset', [CompletionResultType]::ParameterName, 'Reset persisted savings ledger')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;workspace' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('bootstrap', 'bootstrap', [CompletionResultType]::ParameterValue, 'Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Report detected editors and installed MCP/skills/rules surface')
            [CompletionResult]::new('pack', 'pack', [CompletionResultType]::ParameterValue, 'Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;workspace;bootstrap' {
            [CompletionResult]::new('--pack', '--pack', [CompletionResultType]::ParameterName, 'Agent pack root (default: CORTEX_AGENT_PACK or plugin/codecortex)')
            [CompletionResult]::new('--targets', '--targets', [CompletionResultType]::ParameterName, 'Comma-separated editor targets (cursor,zed,grok,hermes,codex,gemini,claude,cli,all). Hermes is only auto-selected when detected (~/.hermes, HERMES_*, PATH) or listed explicitly')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--overwrite', '--overwrite', [CompletionResultType]::ParameterName, 'Overwrite existing files (requires non-interactive semantics)')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Start directory watch after install')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;workspace;update' {
            [CompletionResult]::new('--pack', '--pack', [CompletionResultType]::ParameterName, 'Agent pack root (default: CORTEX_AGENT_PACK or plugin/codecortex)')
            [CompletionResult]::new('--targets', '--targets', [CompletionResultType]::ParameterName, 'Comma-separated targets (default: cursor,hermes — primary automated update surface)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--mcp-only', '--mcp-only', [CompletionResultType]::ParameterName, 'Skip agent pack re-sync (MCP merge only)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;workspace;status' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;workspace;pack' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show embedded pack version, hash, cache path, and resolved disk source')
            [CompletionResult]::new('extract', 'extract', [CompletionResultType]::ParameterValue, 'Extract embedded pack to XDG cache (or --dir); use --force to rewrite')
            [CompletionResult]::new('path', 'path', [CompletionResultType]::ParameterValue, 'Print resolved pack root (materializes embedded pack if needed)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;workspace;pack;status' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;workspace;pack;extract' {
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Destination directory (default: ~/.local/share/codecortex/agent-pack)')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Always rewrite even when cache already matches this binary')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;workspace;pack;path' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json (default), json-pretty, yaml, or table')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Explicitly scope to a specific project path (graph repository_path root)')
            [CompletionResult]::new('--no-materialize', '--no-materialize', [CompletionResultType]::ParameterName, 'Do not extract embedded pack; only print if already on disk')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set')
            [CompletionResult]::new('--all-projects', '--all-projects', [CompletionResultType]::ParameterName, 'Search/analyze across all indexed projects (overrides project detection)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'cortex;workspace;pack;help' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show embedded pack version, hash, cache path, and resolved disk source')
            [CompletionResult]::new('extract', 'extract', [CompletionResultType]::ParameterValue, 'Extract embedded pack to XDG cache (or --dir); use --force to rewrite')
            [CompletionResult]::new('path', 'path', [CompletionResultType]::ParameterValue, 'Print resolved pack root (materializes embedded pack if needed)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;workspace;pack;help;status' {
            break
        }
        'cortex;workspace;pack;help;extract' {
            break
        }
        'cortex;workspace;pack;help;path' {
            break
        }
        'cortex;workspace;pack;help;help' {
            break
        }
        'cortex;workspace;help' {
            [CompletionResult]::new('bootstrap', 'bootstrap', [CompletionResultType]::ParameterValue, 'Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Report detected editors and installed MCP/skills/rules surface')
            [CompletionResult]::new('pack', 'pack', [CompletionResultType]::ParameterValue, 'Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;workspace;help;bootstrap' {
            break
        }
        'cortex;workspace;help;update' {
            break
        }
        'cortex;workspace;help;status' {
            break
        }
        'cortex;workspace;help;pack' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show embedded pack version, hash, cache path, and resolved disk source')
            [CompletionResult]::new('extract', 'extract', [CompletionResultType]::ParameterValue, 'Extract embedded pack to XDG cache (or --dir); use --force to rewrite')
            [CompletionResult]::new('path', 'path', [CompletionResultType]::ParameterValue, 'Print resolved pack root (materializes embedded pack if needed)')
            break
        }
        'cortex;workspace;help;pack;status' {
            break
        }
        'cortex;workspace;help;pack;extract' {
            break
        }
        'cortex;workspace;help;pack;path' {
            break
        }
        'cortex;workspace;help;help' {
            break
        }
        'cortex;help' {
            [CompletionResult]::new('setup', 'setup', [CompletionResultType]::ParameterValue, 'Run the interactive setup wizard')
            [CompletionResult]::new('doctor', 'doctor', [CompletionResultType]::ParameterValue, 'Check system configuration and dependencies')
            [CompletionResult]::new('daemon', 'daemon', [CompletionResultType]::ParameterValue, 'Manage the background daemon')
            [CompletionResult]::new('mcp', 'mcp', [CompletionResultType]::ParameterValue, 'Manage the Model Context Protocol (MCP) server')
            [CompletionResult]::new('index', 'index', [CompletionResultType]::ParameterValue, 'Index source code into the graph (and optional vector) stores')
            [CompletionResult]::new('watch', 'watch', [CompletionResultType]::ParameterValue, 'Watch a directory for changes and update the index (daemon or process)')
            [CompletionResult]::new('unwatch', 'unwatch', [CompletionResultType]::ParameterValue, 'Stop watching a directory')
            [CompletionResult]::new('find', 'find', [CompletionResultType]::ParameterValue, 'Find code entities by name, pattern, type, content, decorator, or argument')
            [CompletionResult]::new('analyze', 'analyze', [CompletionResultType]::ParameterValue, 'Analyze structure: callers, deps, dead code, smells, architecture, review, …')
            [CompletionResult]::new('bundle', 'bundle', [CompletionResultType]::ParameterValue, 'Export or import graph context bundles for offline LLM use')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Show, set, migrate, or reset `~/.cortex/config.toml`')
            [CompletionResult]::new('clean', 'clean', [CompletionResultType]::ParameterValue, 'Clean caches and temporary files under the CodeCortex data dir')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List indexed repositories or other graph resources')
            [CompletionResult]::new('delete', 'delete', [CompletionResultType]::ParameterValue, 'Delete a repository''s nodes from the graph index')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Show indexing and graph statistics for the current scope')
            [CompletionResult]::new('index-report', 'index-report', [CompletionResultType]::ParameterValue, 'Analyze index run performance reports (phase timings, KPIs)')
            [CompletionResult]::new('query', 'query', [CompletionResultType]::ParameterValue, 'Execute a raw Cypher query against FalkorDB (prefer typed analyze/find when possible)')
            [CompletionResult]::new('jobs', 'jobs', [CompletionResultType]::ParameterValue, 'Manage background index/daemon jobs')
            [CompletionResult]::new('debug', 'debug', [CompletionResultType]::ParameterValue, 'Internal debugging commands (capsule, cache, trace, validate)')
            [CompletionResult]::new('completion', 'completion', [CompletionResultType]::ParameterValue, 'Generate shell completion scripts')
            [CompletionResult]::new('interactive', 'interactive', [CompletionResultType]::ParameterValue, 'Start interactive REPL mode')
            [CompletionResult]::new('capsule', 'capsule', [CompletionResultType]::ParameterValue, 'Get context capsule for a symbol')
            [CompletionResult]::new('impact', 'impact', [CompletionResultType]::ParameterValue, 'Get impact graph for a symbol')
            [CompletionResult]::new('refactor', 'refactor', [CompletionResultType]::ParameterValue, 'Analyze refactoring suggestions for a symbol')
            [CompletionResult]::new('patterns', 'patterns', [CompletionResultType]::ParameterValue, 'Find design patterns in codebase')
            [CompletionResult]::new('test', 'test', [CompletionResultType]::ParameterValue, 'Find tests for a symbol')
            [CompletionResult]::new('diagnose', 'diagnose', [CompletionResultType]::ParameterValue, 'Run diagnostic checks')
            [CompletionResult]::new('memory', 'memory', [CompletionResultType]::ParameterValue, 'Memory operations')
            [CompletionResult]::new('project', 'project', [CompletionResultType]::ParameterValue, 'Project management operations')
            [CompletionResult]::new('skeleton', 'skeleton', [CompletionResultType]::ParameterValue, 'Get skeleton (compressed view) of a file')
            [CompletionResult]::new('signature', 'signature', [CompletionResultType]::ParameterValue, 'Get signature of a symbol')
            [CompletionResult]::new('goto', 'goto', [CompletionResultType]::ParameterValue, 'Go to definition of a symbol')
            [CompletionResult]::new('usages', 'usages', [CompletionResultType]::ParameterValue, 'Find all usages of a symbol across the project')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Get quick info about a symbol')
            [CompletionResult]::new('search', 'search', [CompletionResultType]::ParameterValue, 'Semantic code search using vector embeddings')
            [CompletionResult]::new('vector-index', 'vector-index', [CompletionResultType]::ParameterValue, 'Index code for vector search')
            [CompletionResult]::new('savings', 'savings', [CompletionResultType]::ParameterValue, 'Show token savings from bounded MCP tools')
            [CompletionResult]::new('workspace', 'workspace', [CompletionResultType]::ParameterValue, 'Install agent pack (skills, subagents, hooks, rules, MCP config)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'cortex;help;setup' {
            break
        }
        'cortex;help;doctor' {
            break
        }
        'cortex;help;daemon' {
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start daemon in background')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop daemon process')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show daemon runtime status')
            [CompletionResult]::new('clear-queue', 'clear-queue', [CompletionResultType]::ParameterValue, 'Remove all pending index jobs from the daemon queue')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Run daemon foreground loop (internal)')
            break
        }
        'cortex;help;daemon;start' {
            break
        }
        'cortex;help;daemon;stop' {
            break
        }
        'cortex;help;daemon;status' {
            break
        }
        'cortex;help;daemon;clear-queue' {
            break
        }
        'cortex;help;daemon;run' {
            break
        }
        'cortex;help;mcp' {
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start the MCP server (stdio by default; HTTP/WS with --transport)')
            [CompletionResult]::new('tools', 'tools', [CompletionResultType]::ParameterValue, 'List MCP tools exposed by this build (names and optional metadata)')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs')
            break
        }
        'cortex;help;mcp;start' {
            break
        }
        'cortex;help;mcp;tools' {
            break
        }
        'cortex;help;mcp;config' {
            break
        }
        'cortex;help;index' {
            break
        }
        'cortex;help;watch' {
            break
        }
        'cortex;help;unwatch' {
            break
        }
        'cortex;help;find' {
            [CompletionResult]::new('name', 'name', [CompletionResultType]::ParameterValue, 'Find entities by exact or substring name')
            [CompletionResult]::new('pattern', 'pattern', [CompletionResultType]::ParameterValue, 'Find entities matching a name glob/pattern')
            [CompletionResult]::new('type', 'type', [CompletionResultType]::ParameterValue, 'Find entities of a given kind (function, class, method, struct, …)')
            [CompletionResult]::new('content', 'content', [CompletionResultType]::ParameterValue, 'Search entity source/content text')
            [CompletionResult]::new('decorator', 'decorator', [CompletionResultType]::ParameterValue, 'Find entities with a given decorator/annotation name')
            [CompletionResult]::new('argument', 'argument', [CompletionResultType]::ParameterValue, 'Find functions/methods taking a parameter with this name')
            break
        }
        'cortex;help;find;name' {
            break
        }
        'cortex;help;find;pattern' {
            break
        }
        'cortex;help;find;type' {
            break
        }
        'cortex;help;find;content' {
            break
        }
        'cortex;help;find;decorator' {
            break
        }
        'cortex;help;find;argument' {
            break
        }
        'cortex;help;analyze' {
            [CompletionResult]::new('callers', 'callers', [CompletionResultType]::ParameterValue, 'List functions that call the target symbol')
            [CompletionResult]::new('callees', 'callees', [CompletionResultType]::ParameterValue, 'List functions called by the target symbol')
            [CompletionResult]::new('chain', 'chain', [CompletionResultType]::ParameterValue, 'Find call-chain paths between two functions')
            [CompletionResult]::new('hierarchy', 'hierarchy', [CompletionResultType]::ParameterValue, 'Show type hierarchy (inherits / implements) for a class, struct, or trait')
            [CompletionResult]::new('deps', 'deps', [CompletionResultType]::ParameterValue, 'Module/crate dependency importers (IMPORTS or call-path fallback)')
            [CompletionResult]::new('dead-code', 'dead-code', [CompletionResultType]::ParameterValue, 'List functions with no inbound callers (heuristic dead code)')
            [CompletionResult]::new('complexity', 'complexity', [CompletionResultType]::ParameterValue, 'Rank functions by cyclomatic complexity')
            [CompletionResult]::new('overrides', 'overrides', [CompletionResultType]::ParameterValue, 'Find methods with the same name on different owners (MEMBER_OF / overrides)')
            [CompletionResult]::new('smells', 'smells', [CompletionResultType]::ParameterValue, 'Detect code smells from source files')
            [CompletionResult]::new('refactoring', 'refactoring', [CompletionResultType]::ParameterValue, 'Recommend refactoring techniques based on detected smells')
            [CompletionResult]::new('branch-diff', 'branch-diff', [CompletionResultType]::ParameterValue, 'Compare two git branches for a project/repository')
            [CompletionResult]::new('review', 'review', [CompletionResultType]::ParameterValue, 'Run diff-aware code review automation (local or GitLab MR)')
            [CompletionResult]::new('architecture', 'architecture', [CompletionResultType]::ParameterValue, 'Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)')
            [CompletionResult]::new('similar', 'similar', [CompletionResultType]::ParameterValue, 'Find symbols/functions appearing across multiple repositories')
            [CompletionResult]::new('shared-deps', 'shared-deps', [CompletionResultType]::ParameterValue, 'Find shared dependencies across repositories')
            [CompletionResult]::new('compare-api', 'compare-api', [CompletionResultType]::ParameterValue, 'Compare public API surfaces between two repositories')
            break
        }
        'cortex;help;analyze;callers' {
            break
        }
        'cortex;help;analyze;callees' {
            break
        }
        'cortex;help;analyze;chain' {
            break
        }
        'cortex;help;analyze;hierarchy' {
            break
        }
        'cortex;help;analyze;deps' {
            break
        }
        'cortex;help;analyze;dead-code' {
            break
        }
        'cortex;help;analyze;complexity' {
            break
        }
        'cortex;help;analyze;overrides' {
            break
        }
        'cortex;help;analyze;smells' {
            break
        }
        'cortex;help;analyze;refactoring' {
            break
        }
        'cortex;help;analyze;branch-diff' {
            break
        }
        'cortex;help;analyze;review' {
            break
        }
        'cortex;help;analyze;architecture' {
            break
        }
        'cortex;help;analyze;similar' {
            break
        }
        'cortex;help;analyze;shared-deps' {
            break
        }
        'cortex;help;analyze;compare-api' {
            break
        }
        'cortex;help;bundle' {
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export a repository subgraph to a portable bundle file')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Import a previously exported bundle into the graph')
            break
        }
        'cortex;help;bundle;export' {
            break
        }
        'cortex;help;bundle;import' {
            break
        }
        'cortex;help;config' {
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Print the effective configuration (resolved paths and defaults)')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set a configuration key in ~/.cortex/config.toml')
            [CompletionResult]::new('migrate', 'migrate', [CompletionResultType]::ParameterValue, 'Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Reset configuration to defaults (destructive to local config file)')
            break
        }
        'cortex;help;config;show' {
            break
        }
        'cortex;help;config;set' {
            break
        }
        'cortex;help;config;migrate' {
            break
        }
        'cortex;help;config;reset' {
            break
        }
        'cortex;help;clean' {
            break
        }
        'cortex;help;list' {
            break
        }
        'cortex;help;delete' {
            break
        }
        'cortex;help;stats' {
            break
        }
        'cortex;help;index-report' {
            [CompletionResult]::new('analyze', 'analyze', [CompletionResultType]::ParameterValue, 'Load an index JSON report and print phase breakdown + derived KPIs')
            break
        }
        'cortex;help;index-report;analyze' {
            break
        }
        'cortex;help;query' {
            break
        }
        'cortex;help;jobs' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List background jobs known to the daemon / job store')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show status of a single job by id')
            break
        }
        'cortex;help;jobs;list' {
            break
        }
        'cortex;help;jobs;status' {
            break
        }
        'cortex;help;debug' {
            [CompletionResult]::new('capsule', 'capsule', [CompletionResultType]::ParameterValue, 'Debug context capsule building for a symbol')
            [CompletionResult]::new('cache', 'cache', [CompletionResultType]::ParameterValue, 'Show cache statistics')
            [CompletionResult]::new('trace', 'trace', [CompletionResultType]::ParameterValue, 'Trace query execution')
            [CompletionResult]::new('validate', 'validate', [CompletionResultType]::ParameterValue, 'Validate index integrity')
            break
        }
        'cortex;help;debug;capsule' {
            break
        }
        'cortex;help;debug;cache' {
            break
        }
        'cortex;help;debug;trace' {
            break
        }
        'cortex;help;debug;validate' {
            break
        }
        'cortex;help;completion' {
            break
        }
        'cortex;help;interactive' {
            break
        }
        'cortex;help;capsule' {
            break
        }
        'cortex;help;impact' {
            break
        }
        'cortex;help;refactor' {
            break
        }
        'cortex;help;patterns' {
            break
        }
        'cortex;help;test' {
            break
        }
        'cortex;help;diagnose' {
            break
        }
        'cortex;help;memory' {
            [CompletionResult]::new('save', 'save', [CompletionResultType]::ParameterValue, 'Save an observation')
            [CompletionResult]::new('search', 'search', [CompletionResultType]::ParameterValue, 'Search observations')
            [CompletionResult]::new('context', 'context', [CompletionResultType]::ParameterValue, 'Get session context')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List all observations')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Clear all observations')
            break
        }
        'cortex;help;memory;save' {
            break
        }
        'cortex;help;memory;search' {
            break
        }
        'cortex;help;memory;context' {
            break
        }
        'cortex;help;memory;list' {
            break
        }
        'cortex;help;memory;clear' {
            break
        }
        'cortex;help;project' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List all registered projects')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a project to the registry')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Remove a project from the registry')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Set the current active project')
            [CompletionResult]::new('current', 'current', [CompletionResultType]::ParameterValue, 'Get the current active project')
            [CompletionResult]::new('branches', 'branches', [CompletionResultType]::ParameterValue, 'List branches for a project')
            [CompletionResult]::new('refresh', 'refresh', [CompletionResultType]::ParameterValue, 'Refresh Git info for a project')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show project indexing freshness/health status')
            [CompletionResult]::new('sync', 'sync', [CompletionResultType]::ParameterValue, 'Sync project state: refresh -> detect switch -> index/queue -> cleanup')
            [CompletionResult]::new('policy', 'policy', [CompletionResultType]::ParameterValue, 'Project branch/indexing policy controls')
            [CompletionResult]::new('metrics', 'metrics', [CompletionResultType]::ParameterValue, 'Show daemon/project metrics snapshot')
            break
        }
        'cortex;help;project;list' {
            break
        }
        'cortex;help;project;add' {
            break
        }
        'cortex;help;project;remove' {
            break
        }
        'cortex;help;project;set' {
            break
        }
        'cortex;help;project;current' {
            break
        }
        'cortex;help;project;branches' {
            break
        }
        'cortex;help;project;refresh' {
            break
        }
        'cortex;help;project;status' {
            break
        }
        'cortex;help;project;sync' {
            break
        }
        'cortex;help;project;policy' {
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show current project policy')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Update project policy fields')
            break
        }
        'cortex;help;project;policy;show' {
            break
        }
        'cortex;help;project;policy;set' {
            break
        }
        'cortex;help;project;metrics' {
            break
        }
        'cortex;help;skeleton' {
            break
        }
        'cortex;help;signature' {
            break
        }
        'cortex;help;goto' {
            break
        }
        'cortex;help;usages' {
            break
        }
        'cortex;help;info' {
            break
        }
        'cortex;help;search' {
            break
        }
        'cortex;help;vector-index' {
            break
        }
        'cortex;help;savings' {
            break
        }
        'cortex;help;workspace' {
            [CompletionResult]::new('bootstrap', 'bootstrap', [CompletionResultType]::ParameterValue, 'Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc')
            [CompletionResult]::new('update', 'update', [CompletionResultType]::ParameterValue, 'Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Report detected editors and installed MCP/skills/rules surface')
            [CompletionResult]::new('pack', 'pack', [CompletionResultType]::ParameterValue, 'Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)')
            break
        }
        'cortex;help;workspace;bootstrap' {
            break
        }
        'cortex;help;workspace;update' {
            break
        }
        'cortex;help;workspace;status' {
            break
        }
        'cortex;help;workspace;pack' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show embedded pack version, hash, cache path, and resolved disk source')
            [CompletionResult]::new('extract', 'extract', [CompletionResultType]::ParameterValue, 'Extract embedded pack to XDG cache (or --dir); use --force to rewrite')
            [CompletionResult]::new('path', 'path', [CompletionResultType]::ParameterValue, 'Print resolved pack root (materializes embedded pack if needed)')
            break
        }
        'cortex;help;workspace;pack;status' {
            break
        }
        'cortex;help;workspace;pack;extract' {
            break
        }
        'cortex;help;workspace;pack;path' {
            break
        }
        'cortex;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
