
use builtin;
use str;

set edit:completion:arg-completer[cortex] = {|@words|
    fn spaces {|n|
        builtin:repeat $n ' ' | str:join ''
    }
    fn cand {|text desc|
        edit:complex-candidate $text &display=$text' '(spaces (- 14 (wcswidth $text)))$desc
    }
    var command = 'cortex'
    for word $words[1..-1] {
        if (str:has-prefix $word '-') {
            break
        }
        set command = $command';'$word
    }
    var completions = [
        &'cortex'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand -V 'Print version'
            cand --version 'Print version'
            cand setup 'Run the interactive setup wizard'
            cand doctor 'Check system configuration and dependencies'
            cand daemon 'Manage the background daemon'
            cand mcp 'Manage the Model Context Protocol (MCP) server'
            cand index 'Index source code into the graph (and optional vector) stores'
            cand watch 'Watch a directory for changes and update the index (daemon or process)'
            cand unwatch 'Stop watching a directory'
            cand find 'Find code entities by name, pattern, type, content, decorator, or argument'
            cand analyze 'Analyze structure: callers, deps, dead code, smells, architecture, review, …'
            cand bundle 'Export or import graph context bundles for offline LLM use'
            cand config 'Show, set, migrate, or reset `~/.cortex/config.toml`'
            cand clean 'Clean caches and temporary files under the CodeCortex data dir'
            cand list 'List indexed repositories or other graph resources'
            cand delete 'Delete a repository''s nodes from the graph index'
            cand stats 'Show indexing and graph statistics for the current scope'
            cand index-report 'Analyze index run performance reports (phase timings, KPIs)'
            cand query 'Execute a raw Cypher query against FalkorDB (prefer typed analyze/find when possible)'
            cand jobs 'Manage background index/daemon jobs'
            cand debug 'Internal debugging commands (capsule, cache, trace, validate)'
            cand completion 'Generate shell completion scripts'
            cand interactive 'Start interactive REPL mode'
            cand capsule 'Get context capsule for a symbol'
            cand impact 'Get impact graph for a symbol'
            cand refactor 'Analyze refactoring suggestions for a symbol'
            cand patterns 'Find design patterns in codebase'
            cand test 'Find tests for a symbol'
            cand diagnose 'Run diagnostic checks'
            cand memory 'Memory operations'
            cand project 'Project management operations'
            cand skeleton 'Get skeleton (compressed view) of a file'
            cand signature 'Get signature of a symbol'
            cand goto 'Go to definition of a symbol'
            cand usages 'Find all usages of a symbol across the project'
            cand info 'Get quick info about a symbol'
            cand search 'Semantic code search using vector embeddings'
            cand vector-index 'Index code for vector search'
            cand savings 'Show token savings from bounded MCP tools'
            cand workspace 'Install agent pack (skills, subagents, hooks, rules, MCP config)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;setup'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;doctor'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;daemon'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand start 'Start daemon in background'
            cand stop 'Stop daemon process'
            cand status 'Show daemon runtime status'
            cand clear-queue 'Remove all pending index jobs from the daemon queue'
            cand run 'Run daemon foreground loop (internal)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;daemon;start'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;daemon;stop'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;daemon;status'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;daemon;clear-queue'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;daemon;run'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;daemon;help'= {
            cand start 'Start daemon in background'
            cand stop 'Stop daemon process'
            cand status 'Show daemon runtime status'
            cand clear-queue 'Remove all pending index jobs from the daemon queue'
            cand run 'Run daemon foreground loop (internal)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;daemon;help;start'= {
        }
        &'cortex;daemon;help;stop'= {
        }
        &'cortex;daemon;help;status'= {
        }
        &'cortex;daemon;help;clear-queue'= {
        }
        &'cortex;daemon;help;run'= {
        }
        &'cortex;daemon;help;help'= {
        }
        &'cortex;mcp'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand start 'Start the MCP server (stdio by default; HTTP/WS with --transport)'
            cand tools 'List MCP tools exposed by this build (names and optional metadata)'
            cand config 'Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;mcp;start'= {
            cand --transport 'MCP transport mode (stdio, http-sse, websocket, multi)'
            cand --listen 'Listen address for network transports (loopback by default)'
            cand --token 'Optional bearer token for HTTP/WS auth'
            cand --token-env 'Read bearer token from an environment variable'
            cand --max-clients 'Maximum concurrent network clients'
            cand --idle-timeout-secs 'Idle timeout for websocket clients (seconds)'
            cand --enable 'Enable optional MCP tools or tool groups (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --allow-remote 'Allow non-loopback listen addresses (requires conscious remote bind)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;mcp;tools'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --metadata 'Include cost, timeout, token, index, and privacy metadata'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;mcp;config'= {
            cand --for 'Target editor/CLI (cursor, zed, hermes, codex, claude, gemini, grok). Workspace bootstrap + .ai-sync also supports these via [targets]'
            cand --output-format 'Output format for the generated config'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --with-a2a 'Also emit A2A subagent orchestration config (spawn, blackboard, roles)'
            cand -w 'Write/apply the generated config to the editor''s conventional location. Hermes: ~/.hermes/config.yaml mcp_servers (not Codex JSON). Cursor: merge .cursor/mcp.json mcpServers without wiping siblings'
            cand --write 'Write/apply the generated config to the editor''s conventional location. Hermes: ~/.hermes/config.yaml mcp_servers (not Codex JSON). Cursor: merge .cursor/mcp.json mcpServers without wiping siblings'
            cand --update 'Refresh existing MCP entry (command/args) using non-destructive merge'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;mcp;help'= {
            cand start 'Start the MCP server (stdio by default; HTTP/WS with --transport)'
            cand tools 'List MCP tools exposed by this build (names and optional metadata)'
            cand config 'Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;mcp;help;start'= {
        }
        &'cortex;mcp;help;tools'= {
        }
        &'cortex;mcp;help;config'= {
        }
        &'cortex;mcp;help;help'= {
        }
        &'cortex;index'= {
            cand --mode 'Indexing mode (full vs git incremental-diff)'
            cand --base-branch 'Base branch to use for incremental-diff mode'
            cand --include-file 'Restrict indexing to these files (repeatable); merges with `index_include_files` in config'
            cand --exclude-pattern 'Extra exclude pattern (repeatable); merges with `index_exclude_patterns` in config and project policy'
            cand --graph-repository-path 'Override the graph `repository_path` scope string (git-aware runs). Use a distinct value per shard so branch deletes and sled cache keys stay isolated'
            cand --profile 'Indexing throughput profile for this run (`highspeed` default, `conservative` for low-RAM hosts)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --force 'Force full re-index even when content hashes match'
            cand --wipe-branch-first 'With `--force` on a git branch: delete branch graph before parse and write nodes inline (skips deferred replay)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;watch'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;unwatch'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;find'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand name 'Find entities by exact or substring name'
            cand pattern 'Find entities matching a name glob/pattern'
            cand type 'Find entities of a given kind (function, class, method, struct, …)'
            cand content 'Search entity source/content text'
            cand decorator 'Find entities with a given decorator/annotation name'
            cand argument 'Find functions/methods taking a parameter with this name'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;find;name'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;find;pattern'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;find;type'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;find;content'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;find;decorator'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;find;argument'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;find;help'= {
            cand name 'Find entities by exact or substring name'
            cand pattern 'Find entities matching a name glob/pattern'
            cand type 'Find entities of a given kind (function, class, method, struct, …)'
            cand content 'Search entity source/content text'
            cand decorator 'Find entities with a given decorator/annotation name'
            cand argument 'Find functions/methods taking a parameter with this name'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;find;help;name'= {
        }
        &'cortex;find;help;pattern'= {
        }
        &'cortex;find;help;type'= {
        }
        &'cortex;find;help;content'= {
        }
        &'cortex;find;help;decorator'= {
        }
        &'cortex;find;help;argument'= {
        }
        &'cortex;find;help;help'= {
        }
        &'cortex;analyze'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand callers 'List functions that call the target symbol'
            cand callees 'List functions called by the target symbol'
            cand chain 'Find call-chain paths between two functions'
            cand hierarchy 'Show type hierarchy (inherits / implements) for a class, struct, or trait'
            cand deps 'Module/crate dependency importers (IMPORTS or call-path fallback)'
            cand dead-code 'List functions with no inbound callers (heuristic dead code)'
            cand complexity 'Rank functions by cyclomatic complexity'
            cand overrides 'Find methods with the same name on different owners (MEMBER_OF / overrides)'
            cand smells 'Detect code smells from source files'
            cand refactoring 'Recommend refactoring techniques based on detected smells'
            cand branch-diff 'Compare two git branches for a project/repository'
            cand review 'Run diff-aware code review automation (local or GitLab MR)'
            cand architecture 'Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)'
            cand similar 'Find symbols/functions appearing across multiple repositories'
            cand shared-deps 'Find shared dependencies across repositories'
            cand compare-api 'Compare public API surfaces between two repositories'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;analyze;callers'= {
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;callees'= {
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;chain'= {
            cand --depth 'Maximum call-chain depth (default from analyzer)'
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;hierarchy'= {
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;deps'= {
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;dead-code'= {
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;complexity'= {
            cand --top 'Number of top results'
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;overrides'= {
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;smells'= {
            cand --min-severity 'Minimum severity to report (info, warning, error, critical)'
            cand --max-files 'Maximum number of files to scan'
            cand --limit 'Maximum number of findings to return'
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --no-graph 'Disable graph-backed project context (per-file only)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;refactoring'= {
            cand --min-severity 'Minimum smell severity to consider (info, warning, error, critical)'
            cand --max-files 'Maximum number of files to scan'
            cand --limit 'Maximum number of recommendations to return'
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;branch-diff'= {
            cand --path 'Repository path (optional, uses current project or cwd)'
            cand --commit-limit 'Maximum number of ahead/behind commits returned per side'
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --structural 'Include symbol-level structural diff (requires indexed branches)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;review'= {
            cand --base 'Base ref for local mode (for example main)'
            cand --head 'Head ref for local mode (for example HEAD or feature branch)'
            cand --path 'Repository path (optional, uses current project or cwd)'
            cand --gitlab-project 'GitLab project ID or URL-encoded path (for example group%2Frepo)'
            cand --mr-iid 'GitLab merge request IID'
            cand --gitlab-token 'GitLab API token (defaults to GITLAB_TOKEN env)'
            cand --api-base 'GitLab API base URL'
            cand --min-severity 'Minimum severity to report (info, warning, error, critical)'
            cand --max-findings 'Maximum findings in each section'
            cand --fail-on 'Exit non-zero if finding severity >= threshold'
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;architecture'= {
            cand --top-n 'Maximum module rows (`0` = unlimited only if budget_tokens is also 0)'
            cand --budget-tokens 'Soft token budget (`0` with top_n=0 = full project; if top_n>0 still caps rows)'
            cand --min-instability 'Minimum instability to highlight unstable modules (informational filter on hotspot list)'
            cand --granularity 'Module grouping: directory (default), crate (Cargo/package root), or file'
            cand --file 'Scope analysis to these file paths or file names (repeatable)'
            cand --folder 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --dir 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --directory 'Scope analysis to these folder/path prefixes (repeatable)'
            cand --include-path 'Include only paths with this prefix (repeatable)'
            cand --include-file 'Include only these file paths or file names (repeatable)'
            cand --include-glob 'Include only paths matching these glob patterns (repeatable)'
            cand --exclude-path 'Exclude paths with this prefix (repeatable)'
            cand --exclude-file 'Exclude these file paths or file names (repeatable)'
            cand --exclude-glob 'Exclude paths matching these glob patterns (repeatable)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;similar'= {
            cand --min-repos 'Minimum number of repositories the symbol must appear in'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;shared-deps'= {
            cand --repos 'Optional: compare only these repositories'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;compare-api'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;analyze;help'= {
            cand callers 'List functions that call the target symbol'
            cand callees 'List functions called by the target symbol'
            cand chain 'Find call-chain paths between two functions'
            cand hierarchy 'Show type hierarchy (inherits / implements) for a class, struct, or trait'
            cand deps 'Module/crate dependency importers (IMPORTS or call-path fallback)'
            cand dead-code 'List functions with no inbound callers (heuristic dead code)'
            cand complexity 'Rank functions by cyclomatic complexity'
            cand overrides 'Find methods with the same name on different owners (MEMBER_OF / overrides)'
            cand smells 'Detect code smells from source files'
            cand refactoring 'Recommend refactoring techniques based on detected smells'
            cand branch-diff 'Compare two git branches for a project/repository'
            cand review 'Run diff-aware code review automation (local or GitLab MR)'
            cand architecture 'Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)'
            cand similar 'Find symbols/functions appearing across multiple repositories'
            cand shared-deps 'Find shared dependencies across repositories'
            cand compare-api 'Compare public API surfaces between two repositories'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;analyze;help;callers'= {
        }
        &'cortex;analyze;help;callees'= {
        }
        &'cortex;analyze;help;chain'= {
        }
        &'cortex;analyze;help;hierarchy'= {
        }
        &'cortex;analyze;help;deps'= {
        }
        &'cortex;analyze;help;dead-code'= {
        }
        &'cortex;analyze;help;complexity'= {
        }
        &'cortex;analyze;help;overrides'= {
        }
        &'cortex;analyze;help;smells'= {
        }
        &'cortex;analyze;help;refactoring'= {
        }
        &'cortex;analyze;help;branch-diff'= {
        }
        &'cortex;analyze;help;review'= {
        }
        &'cortex;analyze;help;architecture'= {
        }
        &'cortex;analyze;help;similar'= {
        }
        &'cortex;analyze;help;shared-deps'= {
        }
        &'cortex;analyze;help;compare-api'= {
        }
        &'cortex;analyze;help;help'= {
        }
        &'cortex;bundle'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand export 'Export a repository subgraph to a portable bundle file'
            cand import 'Import a previously exported bundle into the graph'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;bundle;export'= {
            cand --repo 'Repository path to export (default: current project scope)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;bundle;import'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;bundle;help'= {
            cand export 'Export a repository subgraph to a portable bundle file'
            cand import 'Import a previously exported bundle into the graph'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;bundle;help;export'= {
        }
        &'cortex;bundle;help;import'= {
        }
        &'cortex;bundle;help;help'= {
        }
        &'cortex;config'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand show 'Print the effective configuration (resolved paths and defaults)'
            cand set 'Set a configuration key in ~/.cortex/config.toml'
            cand migrate 'Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml'
            cand reset 'Reset configuration to defaults (destructive to local config file)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;config;show'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;config;set'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;config;migrate'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;config;reset'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;config;help'= {
            cand show 'Print the effective configuration (resolved paths and defaults)'
            cand set 'Set a configuration key in ~/.cortex/config.toml'
            cand migrate 'Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml'
            cand reset 'Reset configuration to defaults (destructive to local config file)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;config;help;show'= {
        }
        &'cortex;config;help;set'= {
        }
        &'cortex;config;help;migrate'= {
        }
        &'cortex;config;help;reset'= {
        }
        &'cortex;config;help;help'= {
        }
        &'cortex;clean'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;list'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;delete'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;stats'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;index-report'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand analyze 'Load an index JSON report and print phase breakdown + derived KPIs'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;index-report;analyze'= {
            cand --file 'Path to JSON from `cortex index` (same shape as IndexReport)'
            cand --max-batch-size 'Batch size used for bolt_multiplier KPI (match config max_batch_size)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;index-report;help'= {
            cand analyze 'Load an index JSON report and print phase breakdown + derived KPIs'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;index-report;help;analyze'= {
        }
        &'cortex;index-report;help;help'= {
        }
        &'cortex;query'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;jobs'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand list 'List background jobs known to the daemon / job store'
            cand status 'Show status of a single job by id'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;jobs;list'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;jobs;status'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;jobs;help'= {
            cand list 'List background jobs known to the daemon / job store'
            cand status 'Show status of a single job by id'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;jobs;help;list'= {
        }
        &'cortex;jobs;help;status'= {
        }
        &'cortex;jobs;help;help'= {
        }
        &'cortex;debug'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand capsule 'Debug context capsule building for a symbol'
            cand cache 'Show cache statistics'
            cand trace 'Trace query execution'
            cand validate 'Validate index integrity'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;debug;capsule'= {
            cand --max-items 'Maximum items in capsule'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --explain 'Explain the capsule building process'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;debug;cache'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --clear 'Clear the cache'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;debug;trace'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Enable verbose output'
            cand --verbose 'Enable verbose output'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;debug;validate'= {
            cand --repo 'Repository path to validate'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --fix 'Fix issues automatically'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;debug;help'= {
            cand capsule 'Debug context capsule building for a symbol'
            cand cache 'Show cache statistics'
            cand trace 'Trace query execution'
            cand validate 'Validate index integrity'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;debug;help;capsule'= {
        }
        &'cortex;debug;help;cache'= {
        }
        &'cortex;debug;help;trace'= {
        }
        &'cortex;debug;help;validate'= {
        }
        &'cortex;debug;help;help'= {
        }
        &'cortex;completion'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;interactive'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;capsule'= {
            cand --max-items 'Maximum items in capsule'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;impact'= {
            cand --depth 'Maximum depth to traverse'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;refactor'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;patterns'= {
            cand --pattern-type 'Filter by pattern type (singleton, factory, observer, etc.)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;test'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;diagnose'= {
            cand --component 'Check specific component'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;memory'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand save 'Save an observation'
            cand search 'Search observations'
            cand context 'Get session context'
            cand list 'List all observations'
            cand clear 'Clear all observations'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;memory;save'= {
            cand --classification 'Classification (architecture, decision, pattern, issue, note)'
            cand --severity 'Severity (low, medium, high, critical)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;memory;search'= {
            cand --limit 'Maximum results'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;memory;context'= {
            cand --session 'Session ID (optional)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;memory;list'= {
            cand --classification 'Filter by classification'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;memory;clear'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;memory;help'= {
            cand save 'Save an observation'
            cand search 'Search observations'
            cand context 'Get session context'
            cand list 'List all observations'
            cand clear 'Clear all observations'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;memory;help;save'= {
        }
        &'cortex;memory;help;search'= {
        }
        &'cortex;memory;help;context'= {
        }
        &'cortex;memory;help;list'= {
        }
        &'cortex;memory;help;clear'= {
        }
        &'cortex;memory;help;help'= {
        }
        &'cortex;project'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand list 'List all registered projects'
            cand add 'Add a project to the registry'
            cand remove 'Remove a project from the registry'
            cand set 'Set the current active project'
            cand current 'Get the current active project'
            cand branches 'List branches for a project'
            cand refresh 'Refresh Git info for a project'
            cand status 'Show project indexing freshness/health status'
            cand sync 'Sync project state: refresh -> detect switch -> index/queue -> cleanup'
            cand policy 'Project branch/indexing policy controls'
            cand metrics 'Show daemon/project metrics snapshot'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;project;list'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;add'= {
            cand --track-branch 'Whether to track branch changes'
            cand --auto-index 'Automatically index checked-out branch after adding'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;remove'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;set'= {
            cand --branch 'Branch to use (optional, defaults to current)'
            cand --auto-index 'Automatically index checked-out branch after switching context'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;current'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;branches'= {
            cand --path 'Path to the project (optional, uses current)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;refresh'= {
            cand --path 'Path to the project (optional, uses current)'
            cand --auto-index 'Automatically index when a branch switch is detected'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;status'= {
            cand --path 'Path to the project (optional, uses current)'
            cand --include-queue 'Include daemon queue details for this project'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;sync'= {
            cand --path 'Path to the project (optional, uses current)'
            cand --cleanup-old-branches 'Cleanup old branch indexes after sync'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --force 'Force full indexing when syncing'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;policy'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand show 'Show current project policy'
            cand set 'Update project policy fields'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;project;policy;show'= {
            cand --path 'Path to the project (optional, uses current)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;policy;set'= {
            cand --path 'Path to the project (optional, uses current)'
            cand --index-only 'Branch allowlist for indexing (repeatable). Empty keeps current value'
            cand --exclude-pattern 'Exclude patterns for indexing (repeatable)'
            cand --max-parallel-index-jobs 'Maximum parallel daemon index jobs for this project'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;policy;help'= {
            cand show 'Show current project policy'
            cand set 'Update project policy fields'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;project;policy;help;show'= {
        }
        &'cortex;project;policy;help;set'= {
        }
        &'cortex;project;policy;help;help'= {
        }
        &'cortex;project;metrics'= {
            cand --path 'Path to the project (optional, uses current)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;project;help'= {
            cand list 'List all registered projects'
            cand add 'Add a project to the registry'
            cand remove 'Remove a project from the registry'
            cand set 'Set the current active project'
            cand current 'Get the current active project'
            cand branches 'List branches for a project'
            cand refresh 'Refresh Git info for a project'
            cand status 'Show project indexing freshness/health status'
            cand sync 'Sync project state: refresh -> detect switch -> index/queue -> cleanup'
            cand policy 'Project branch/indexing policy controls'
            cand metrics 'Show daemon/project metrics snapshot'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;project;help;list'= {
        }
        &'cortex;project;help;add'= {
        }
        &'cortex;project;help;remove'= {
        }
        &'cortex;project;help;set'= {
        }
        &'cortex;project;help;current'= {
        }
        &'cortex;project;help;branches'= {
        }
        &'cortex;project;help;refresh'= {
        }
        &'cortex;project;help;status'= {
        }
        &'cortex;project;help;sync'= {
        }
        &'cortex;project;help;policy'= {
            cand show 'Show current project policy'
            cand set 'Update project policy fields'
        }
        &'cortex;project;help;policy;show'= {
        }
        &'cortex;project;help;policy;set'= {
        }
        &'cortex;project;help;metrics'= {
        }
        &'cortex;project;help;help'= {
        }
        &'cortex;skeleton'= {
            cand --mode 'Skeleton mode (minimal, standard, full)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;signature'= {
            cand --repo 'Repository path filter'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --include-related 'Include related symbols'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;goto'= {
            cand --from-file 'Source file for import-context disambiguation'
            cand --from-line 'Source line number (reserved for richer disambiguation)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;usages'= {
            cand --kind 'Filter by usage kind'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;info'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;search'= {
            cand --limit 'Number of results to return'
            cand --search-type 'Search type (semantic, structural, hybrid)'
            cand --repo 'Filter by repository path'
            cand --path 'Filter by file path pattern'
            cand --kind 'Filter by symbol kind (function, class, method, etc.)'
            cand --language 'Filter by language'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;vector-index'= {
            cand --repo 'Repository path for metadata'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --force 'Force reindex'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;savings'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --json 'Emit JSON report'
            cand --verbose 'Show per-tool event details when available'
            cand --reset 'Reset persisted savings ledger'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;workspace'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand bootstrap 'Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc'
            cand update 'Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors'
            cand status 'Report detected editors and installed MCP/skills/rules surface'
            cand pack 'Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;workspace;bootstrap'= {
            cand --pack 'Agent pack root (default: CORTEX_AGENT_PACK or plugin/codecortex)'
            cand --targets 'Comma-separated editor targets (cursor,zed,grok,hermes,codex,gemini,claude,cli,all). Hermes is only auto-selected when detected (~/.hermes, HERMES_*, PATH) or listed explicitly'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --overwrite 'Overwrite existing files (requires non-interactive semantics)'
            cand --watch 'Start directory watch after install'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;workspace;update'= {
            cand --pack 'Agent pack root (default: CORTEX_AGENT_PACK or plugin/codecortex)'
            cand --targets 'Comma-separated targets (default: cursor,hermes — primary automated update surface)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --mcp-only 'Skip agent pack re-sync (MCP merge only)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;workspace;status'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;workspace;pack'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand status 'Show embedded pack version, hash, cache path, and resolved disk source'
            cand extract 'Extract embedded pack to XDG cache (or --dir); use --force to rewrite'
            cand path 'Print resolved pack root (materializes embedded pack if needed)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;workspace;pack;status'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;workspace;pack;extract'= {
            cand --dir 'Destination directory (default: ~/.local/share/codecortex/agent-pack)'
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --force 'Always rewrite even when cache already matches this binary'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;workspace;pack;path'= {
            cand --format 'Output format: json (default), json-pretty, yaml, or table'
            cand --project 'Explicitly scope to a specific project path (graph repository_path root)'
            cand --no-materialize 'Do not extract embedded pack; only print if already on disk'
            cand -v 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --verbose 'Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set'
            cand --all-projects 'Search/analyze across all indexed projects (overrides project detection)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'cortex;workspace;pack;help'= {
            cand status 'Show embedded pack version, hash, cache path, and resolved disk source'
            cand extract 'Extract embedded pack to XDG cache (or --dir); use --force to rewrite'
            cand path 'Print resolved pack root (materializes embedded pack if needed)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;workspace;pack;help;status'= {
        }
        &'cortex;workspace;pack;help;extract'= {
        }
        &'cortex;workspace;pack;help;path'= {
        }
        &'cortex;workspace;pack;help;help'= {
        }
        &'cortex;workspace;help'= {
            cand bootstrap 'Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc'
            cand update 'Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors'
            cand status 'Report detected editors and installed MCP/skills/rules surface'
            cand pack 'Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;workspace;help;bootstrap'= {
        }
        &'cortex;workspace;help;update'= {
        }
        &'cortex;workspace;help;status'= {
        }
        &'cortex;workspace;help;pack'= {
            cand status 'Show embedded pack version, hash, cache path, and resolved disk source'
            cand extract 'Extract embedded pack to XDG cache (or --dir); use --force to rewrite'
            cand path 'Print resolved pack root (materializes embedded pack if needed)'
        }
        &'cortex;workspace;help;pack;status'= {
        }
        &'cortex;workspace;help;pack;extract'= {
        }
        &'cortex;workspace;help;pack;path'= {
        }
        &'cortex;workspace;help;help'= {
        }
        &'cortex;help'= {
            cand setup 'Run the interactive setup wizard'
            cand doctor 'Check system configuration and dependencies'
            cand daemon 'Manage the background daemon'
            cand mcp 'Manage the Model Context Protocol (MCP) server'
            cand index 'Index source code into the graph (and optional vector) stores'
            cand watch 'Watch a directory for changes and update the index (daemon or process)'
            cand unwatch 'Stop watching a directory'
            cand find 'Find code entities by name, pattern, type, content, decorator, or argument'
            cand analyze 'Analyze structure: callers, deps, dead code, smells, architecture, review, …'
            cand bundle 'Export or import graph context bundles for offline LLM use'
            cand config 'Show, set, migrate, or reset `~/.cortex/config.toml`'
            cand clean 'Clean caches and temporary files under the CodeCortex data dir'
            cand list 'List indexed repositories or other graph resources'
            cand delete 'Delete a repository''s nodes from the graph index'
            cand stats 'Show indexing and graph statistics for the current scope'
            cand index-report 'Analyze index run performance reports (phase timings, KPIs)'
            cand query 'Execute a raw Cypher query against FalkorDB (prefer typed analyze/find when possible)'
            cand jobs 'Manage background index/daemon jobs'
            cand debug 'Internal debugging commands (capsule, cache, trace, validate)'
            cand completion 'Generate shell completion scripts'
            cand interactive 'Start interactive REPL mode'
            cand capsule 'Get context capsule for a symbol'
            cand impact 'Get impact graph for a symbol'
            cand refactor 'Analyze refactoring suggestions for a symbol'
            cand patterns 'Find design patterns in codebase'
            cand test 'Find tests for a symbol'
            cand diagnose 'Run diagnostic checks'
            cand memory 'Memory operations'
            cand project 'Project management operations'
            cand skeleton 'Get skeleton (compressed view) of a file'
            cand signature 'Get signature of a symbol'
            cand goto 'Go to definition of a symbol'
            cand usages 'Find all usages of a symbol across the project'
            cand info 'Get quick info about a symbol'
            cand search 'Semantic code search using vector embeddings'
            cand vector-index 'Index code for vector search'
            cand savings 'Show token savings from bounded MCP tools'
            cand workspace 'Install agent pack (skills, subagents, hooks, rules, MCP config)'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'cortex;help;setup'= {
        }
        &'cortex;help;doctor'= {
        }
        &'cortex;help;daemon'= {
            cand start 'Start daemon in background'
            cand stop 'Stop daemon process'
            cand status 'Show daemon runtime status'
            cand clear-queue 'Remove all pending index jobs from the daemon queue'
            cand run 'Run daemon foreground loop (internal)'
        }
        &'cortex;help;daemon;start'= {
        }
        &'cortex;help;daemon;stop'= {
        }
        &'cortex;help;daemon;status'= {
        }
        &'cortex;help;daemon;clear-queue'= {
        }
        &'cortex;help;daemon;run'= {
        }
        &'cortex;help;mcp'= {
            cand start 'Start the MCP server (stdio by default; HTTP/WS with --transport)'
            cand tools 'List MCP tools exposed by this build (names and optional metadata)'
            cand config 'Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs'
        }
        &'cortex;help;mcp;start'= {
        }
        &'cortex;help;mcp;tools'= {
        }
        &'cortex;help;mcp;config'= {
        }
        &'cortex;help;index'= {
        }
        &'cortex;help;watch'= {
        }
        &'cortex;help;unwatch'= {
        }
        &'cortex;help;find'= {
            cand name 'Find entities by exact or substring name'
            cand pattern 'Find entities matching a name glob/pattern'
            cand type 'Find entities of a given kind (function, class, method, struct, …)'
            cand content 'Search entity source/content text'
            cand decorator 'Find entities with a given decorator/annotation name'
            cand argument 'Find functions/methods taking a parameter with this name'
        }
        &'cortex;help;find;name'= {
        }
        &'cortex;help;find;pattern'= {
        }
        &'cortex;help;find;type'= {
        }
        &'cortex;help;find;content'= {
        }
        &'cortex;help;find;decorator'= {
        }
        &'cortex;help;find;argument'= {
        }
        &'cortex;help;analyze'= {
            cand callers 'List functions that call the target symbol'
            cand callees 'List functions called by the target symbol'
            cand chain 'Find call-chain paths between two functions'
            cand hierarchy 'Show type hierarchy (inherits / implements) for a class, struct, or trait'
            cand deps 'Module/crate dependency importers (IMPORTS or call-path fallback)'
            cand dead-code 'List functions with no inbound callers (heuristic dead code)'
            cand complexity 'Rank functions by cyclomatic complexity'
            cand overrides 'Find methods with the same name on different owners (MEMBER_OF / overrides)'
            cand smells 'Detect code smells from source files'
            cand refactoring 'Recommend refactoring techniques based on detected smells'
            cand branch-diff 'Compare two git branches for a project/repository'
            cand review 'Run diff-aware code review automation (local or GitLab MR)'
            cand architecture 'Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)'
            cand similar 'Find symbols/functions appearing across multiple repositories'
            cand shared-deps 'Find shared dependencies across repositories'
            cand compare-api 'Compare public API surfaces between two repositories'
        }
        &'cortex;help;analyze;callers'= {
        }
        &'cortex;help;analyze;callees'= {
        }
        &'cortex;help;analyze;chain'= {
        }
        &'cortex;help;analyze;hierarchy'= {
        }
        &'cortex;help;analyze;deps'= {
        }
        &'cortex;help;analyze;dead-code'= {
        }
        &'cortex;help;analyze;complexity'= {
        }
        &'cortex;help;analyze;overrides'= {
        }
        &'cortex;help;analyze;smells'= {
        }
        &'cortex;help;analyze;refactoring'= {
        }
        &'cortex;help;analyze;branch-diff'= {
        }
        &'cortex;help;analyze;review'= {
        }
        &'cortex;help;analyze;architecture'= {
        }
        &'cortex;help;analyze;similar'= {
        }
        &'cortex;help;analyze;shared-deps'= {
        }
        &'cortex;help;analyze;compare-api'= {
        }
        &'cortex;help;bundle'= {
            cand export 'Export a repository subgraph to a portable bundle file'
            cand import 'Import a previously exported bundle into the graph'
        }
        &'cortex;help;bundle;export'= {
        }
        &'cortex;help;bundle;import'= {
        }
        &'cortex;help;config'= {
            cand show 'Print the effective configuration (resolved paths and defaults)'
            cand set 'Set a configuration key in ~/.cortex/config.toml'
            cand migrate 'Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml'
            cand reset 'Reset configuration to defaults (destructive to local config file)'
        }
        &'cortex;help;config;show'= {
        }
        &'cortex;help;config;set'= {
        }
        &'cortex;help;config;migrate'= {
        }
        &'cortex;help;config;reset'= {
        }
        &'cortex;help;clean'= {
        }
        &'cortex;help;list'= {
        }
        &'cortex;help;delete'= {
        }
        &'cortex;help;stats'= {
        }
        &'cortex;help;index-report'= {
            cand analyze 'Load an index JSON report and print phase breakdown + derived KPIs'
        }
        &'cortex;help;index-report;analyze'= {
        }
        &'cortex;help;query'= {
        }
        &'cortex;help;jobs'= {
            cand list 'List background jobs known to the daemon / job store'
            cand status 'Show status of a single job by id'
        }
        &'cortex;help;jobs;list'= {
        }
        &'cortex;help;jobs;status'= {
        }
        &'cortex;help;debug'= {
            cand capsule 'Debug context capsule building for a symbol'
            cand cache 'Show cache statistics'
            cand trace 'Trace query execution'
            cand validate 'Validate index integrity'
        }
        &'cortex;help;debug;capsule'= {
        }
        &'cortex;help;debug;cache'= {
        }
        &'cortex;help;debug;trace'= {
        }
        &'cortex;help;debug;validate'= {
        }
        &'cortex;help;completion'= {
        }
        &'cortex;help;interactive'= {
        }
        &'cortex;help;capsule'= {
        }
        &'cortex;help;impact'= {
        }
        &'cortex;help;refactor'= {
        }
        &'cortex;help;patterns'= {
        }
        &'cortex;help;test'= {
        }
        &'cortex;help;diagnose'= {
        }
        &'cortex;help;memory'= {
            cand save 'Save an observation'
            cand search 'Search observations'
            cand context 'Get session context'
            cand list 'List all observations'
            cand clear 'Clear all observations'
        }
        &'cortex;help;memory;save'= {
        }
        &'cortex;help;memory;search'= {
        }
        &'cortex;help;memory;context'= {
        }
        &'cortex;help;memory;list'= {
        }
        &'cortex;help;memory;clear'= {
        }
        &'cortex;help;project'= {
            cand list 'List all registered projects'
            cand add 'Add a project to the registry'
            cand remove 'Remove a project from the registry'
            cand set 'Set the current active project'
            cand current 'Get the current active project'
            cand branches 'List branches for a project'
            cand refresh 'Refresh Git info for a project'
            cand status 'Show project indexing freshness/health status'
            cand sync 'Sync project state: refresh -> detect switch -> index/queue -> cleanup'
            cand policy 'Project branch/indexing policy controls'
            cand metrics 'Show daemon/project metrics snapshot'
        }
        &'cortex;help;project;list'= {
        }
        &'cortex;help;project;add'= {
        }
        &'cortex;help;project;remove'= {
        }
        &'cortex;help;project;set'= {
        }
        &'cortex;help;project;current'= {
        }
        &'cortex;help;project;branches'= {
        }
        &'cortex;help;project;refresh'= {
        }
        &'cortex;help;project;status'= {
        }
        &'cortex;help;project;sync'= {
        }
        &'cortex;help;project;policy'= {
            cand show 'Show current project policy'
            cand set 'Update project policy fields'
        }
        &'cortex;help;project;policy;show'= {
        }
        &'cortex;help;project;policy;set'= {
        }
        &'cortex;help;project;metrics'= {
        }
        &'cortex;help;skeleton'= {
        }
        &'cortex;help;signature'= {
        }
        &'cortex;help;goto'= {
        }
        &'cortex;help;usages'= {
        }
        &'cortex;help;info'= {
        }
        &'cortex;help;search'= {
        }
        &'cortex;help;vector-index'= {
        }
        &'cortex;help;savings'= {
        }
        &'cortex;help;workspace'= {
            cand bootstrap 'Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc'
            cand update 'Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors'
            cand status 'Report detected editors and installed MCP/skills/rules surface'
            cand pack 'Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)'
        }
        &'cortex;help;workspace;bootstrap'= {
        }
        &'cortex;help;workspace;update'= {
        }
        &'cortex;help;workspace;status'= {
        }
        &'cortex;help;workspace;pack'= {
            cand status 'Show embedded pack version, hash, cache path, and resolved disk source'
            cand extract 'Extract embedded pack to XDG cache (or --dir); use --force to rewrite'
            cand path 'Print resolved pack root (materializes embedded pack if needed)'
        }
        &'cortex;help;workspace;pack;status'= {
        }
        &'cortex;help;workspace;pack;extract'= {
        }
        &'cortex;help;workspace;pack;path'= {
        }
        &'cortex;help;help'= {
        }
    ]
    $completions[$command]
}
