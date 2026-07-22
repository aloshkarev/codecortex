#compdef cortex

autoload -U is-at-least

_cortex() {
    typeset -A opt_args
    typeset -a _arguments_options
    local ret=1

    if is-at-least 5.2; then
        _arguments_options=(-s -S -C)
    else
        _arguments_options=(-s -C)
    fi

    local context curcontext="$curcontext" state line
    _arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
'-V[Print version]' \
'--version[Print version]' \
":: :_cortex_commands" \
"*::: :->cortex" \
&& ret=0
    case $state in
    (cortex)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-command-$line[1]:"
        case $line[1] in
            (setup)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(doctor)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(daemon)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__daemon_commands" \
"*::: :->daemon" \
&& ret=0

    case $state in
    (daemon)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-daemon-command-$line[1]:"
        case $line[1] in
            (start)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(stop)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(clear-queue)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(run)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__daemon__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-daemon-help-command-$line[1]:"
        case $line[1] in
            (start)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(stop)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(clear-queue)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(run)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(mcp)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__mcp_commands" \
"*::: :->mcp" \
&& ret=0

    case $state in
    (mcp)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-mcp-command-$line[1]:"
        case $line[1] in
            (start)
_arguments "${_arguments_options[@]}" : \
'--transport=[MCP transport mode (stdio, http-sse, websocket, multi)]:TRANSPORT:((stdio\:"Standard input/output (default for editors and Claude Desktop)"
http-sse\:"HTTP + Server-Sent Events"
websocket\:"WebSocket"
multi\:"Combined HTTP/SSE + WebSocket on one listen address"))' \
'--listen=[Listen address for network transports (loopback by default)]:LISTEN:_default' \
'--token=[Optional bearer token for HTTP/WS auth]:TOKEN:_default' \
'--token-env=[Read bearer token from an environment variable]:TOKEN_ENV:_default' \
'--max-clients=[Maximum concurrent network clients]:MAX_CLIENTS:_default' \
'--idle-timeout-secs=[Idle timeout for websocket clients (seconds)]:IDLE_TIMEOUT_SECS:_default' \
'*--enable=[Enable optional MCP tools or tool groups (repeatable)]:TOOL:((context-capsule\:"Context capsule tools (\`get_context_capsule\`, related pack tools)"
impact-graph\:"Impact graph tools (\`get_impact_graph\`, blast-radius helpers)"
logic-flow\:"Logic-flow / path search tools"
index-status\:"Index status / freshness tools"
skeleton\:"File skeleton tools"
workspace-setup\:"Workspace setup / bootstrap tools"
manage-codecortex\:"manage_codecortex multi-action tool"
lsp-ingest\:"LSP edge ingest tools"
memory\:"Full memory tool group (read + write)"
memory-read\:"Memory read tools only"
memory-write\:"Memory write tools only"
vector-read\:"Vector search read tools"
vector-write\:"Vector index / write tools"))' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--allow-remote[Allow non-loopback listen addresses (requires conscious remote bind)]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(tools)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--metadata[Include cost, timeout, token, index, and privacy metadata]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(config)
_arguments "${_arguments_options[@]}" : \
'--for=[Target editor/CLI (cursor, zed, hermes, codex, claude, gemini, grok). Workspace bootstrap + .ai-sync also supports these via \[targets\]]:EDITOR:_default' \
'--output-format=[Output format for the generated config]:OUTPUT_FORMAT:((json\:"JSON (Cursor / many editors)"
toml\:"TOML snippet"
text\:"Plain text / comments-friendly dump"))' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--with-a2a[Also emit A2A subagent orchestration config (spawn, blackboard, roles)]' \
'-w[Write/apply the generated config to the editor'\''s conventional location. Hermes\: ~/.hermes/config.yaml mcp_servers (not Codex JSON). Cursor\: merge .cursor/mcp.json mcpServers without wiping siblings]' \
'--write[Write/apply the generated config to the editor'\''s conventional location. Hermes\: ~/.hermes/config.yaml mcp_servers (not Codex JSON). Cursor\: merge .cursor/mcp.json mcpServers without wiping siblings]' \
'--update[Refresh existing MCP entry (command/args) using non-destructive merge]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__mcp__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-mcp-help-command-$line[1]:"
        case $line[1] in
            (start)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(tools)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(config)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(index)
_arguments "${_arguments_options[@]}" : \
'--mode=[Indexing mode (full vs git incremental-diff)]:MODE:((full\:"Parse and write the full project (or include set) into the graph"
incremental-diff\:"Index only files changed vs a base branch (requires git + \`--base-branch\`)"))' \
'--base-branch=[Base branch to use for incremental-diff mode]:BASE_BRANCH:_default' \
'*--include-file=[Restrict indexing to these files (repeatable); merges with \`index_include_files\` in config]:INCLUDE_FILE:_files' \
'*--exclude-pattern=[Extra exclude pattern (repeatable); merges with \`index_exclude_patterns\` in config and project policy]:EXCLUDE_PATTERN:_default' \
'--graph-repository-path=[Override the graph \`repository_path\` scope string (git-aware runs). Use a distinct value per shard so branch deletes and sled cache keys stay isolated]:GRAPH_REPOSITORY_PATH:_default' \
'--profile=[Indexing throughput profile for this run (\`highspeed\` default, \`conservative\` for low-RAM hosts)]:PROFILE:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--force[Force full re-index even when content hashes match]' \
'--wipe-branch-first[With \`--force\` on a git branch\: delete branch graph before parse and write nodes inline (skips deferred replay)]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':path -- File or directory to index (project root recommended for full branch index):_default' \
&& ret=0
;;
(watch)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':path -- Directory to watch (registered project path recommended):_default' \
&& ret=0
;;
(unwatch)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':path -- Directory previously passed to `watch`:_default' \
&& ret=0
;;
(find)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__find_commands" \
"*::: :->find" \
&& ret=0

    case $state in
    (find)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-find-command-$line[1]:"
        case $line[1] in
            (name)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':name -- Symbol or entity name:_default' \
&& ret=0
;;
(pattern)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':pattern -- Pattern (e.g. handle_*, *Service):_default' \
&& ret=0
;;
(type)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':kind -- Entity kind filter:_default' \
&& ret=0
;;
(content)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':query -- Free-text query:_default' \
&& ret=0
;;
(decorator)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':name -- Decorator name (language-specific):_default' \
&& ret=0
;;
(argument)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':name -- Parameter / argument name:_default' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__find__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-find-help-command-$line[1]:"
        case $line[1] in
            (name)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(pattern)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(type)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(content)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(decorator)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(argument)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(analyze)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__analyze_commands" \
"*::: :->analyze" \
&& ret=0

    case $state in
    (analyze)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-analyze-command-$line[1]:"
        case $line[1] in
            (callers)
_arguments "${_arguments_options[@]}" : \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':target -- Symbol name (function or method); use a real Function name, not a Struct type alone:_default' \
&& ret=0
;;
(callees)
_arguments "${_arguments_options[@]}" : \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':target -- Symbol name (function or method); use a real Function name, not a Struct type alone:_default' \
&& ret=0
;;
(chain)
_arguments "${_arguments_options[@]}" : \
'--depth=[Maximum call-chain depth (default from analyzer)]:DEPTH:_default' \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':from -- Source function name:_default' \
':to -- Destination function name:_default' \
&& ret=0
;;
(hierarchy)
_arguments "${_arguments_options[@]}" : \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':class -- Type name (class, struct, trait, interface):_default' \
&& ret=0
;;
(deps)
_arguments "${_arguments_options[@]}" : \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':module -- Module, crate, or path fragment (e.g. cortex-analyzer):_default' \
&& ret=0
;;
(dead-code)
_arguments "${_arguments_options[@]}" : \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(complexity)
_arguments "${_arguments_options[@]}" : \
'--top=[Number of top results]:TOP:_default' \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(overrides)
_arguments "${_arguments_options[@]}" : \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':method -- Method name (e.g. new, role):_default' \
&& ret=0
;;
(smells)
_arguments "${_arguments_options[@]}" : \
'--min-severity=[Minimum severity to report (info, warning, error, critical)]:MIN_SEVERITY:_default' \
'--max-files=[Maximum number of files to scan]:MAX_FILES:_default' \
'--limit=[Maximum number of findings to return]:LIMIT:_default' \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--no-graph[Disable graph-backed project context (per-file only)]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
'::path -- File or directory path to analyze:_default' \
&& ret=0
;;
(refactoring)
_arguments "${_arguments_options[@]}" : \
'--min-severity=[Minimum smell severity to consider (info, warning, error, critical)]:MIN_SEVERITY:_default' \
'--max-files=[Maximum number of files to scan]:MAX_FILES:_default' \
'--limit=[Maximum number of recommendations to return]:LIMIT:_default' \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
'::path -- File or directory path to analyze:_default' \
&& ret=0
;;
(branch-diff)
_arguments "${_arguments_options[@]}" : \
'--path=[Repository path (optional, uses current project or cwd)]:PATH:_files' \
'--commit-limit=[Maximum number of ahead/behind commits returned per side]:COMMIT_LIMIT:_default' \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--structural[Include symbol-level structural diff (requires indexed branches)]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':source -- Source branch (for example, feature/my-change):_default' \
':target -- Target branch (for example, main):_default' \
&& ret=0
;;
(review)
_arguments "${_arguments_options[@]}" : \
'--base=[Base ref for local mode (for example main)]:BASE:_default' \
'--head=[Head ref for local mode (for example HEAD or feature branch)]:HEAD:_default' \
'--path=[Repository path (optional, uses current project or cwd)]:PATH:_files' \
'--gitlab-project=[GitLab project ID or URL-encoded path (for example group%2Frepo)]:GITLAB_PROJECT:_default' \
'--mr-iid=[GitLab merge request IID]:MR_IID:_default' \
'--gitlab-token=[GitLab API token (defaults to GITLAB_TOKEN env)]:GITLAB_TOKEN:_default' \
'--api-base=[GitLab API base URL]:API_BASE:_default' \
'--min-severity=[Minimum severity to report (info, warning, error, critical)]:MIN_SEVERITY:_default' \
'--max-findings=[Maximum findings in each section]:MAX_FINDINGS:_default' \
'--fail-on=[Exit non-zero if finding severity >= threshold]:FAIL_ON:_default' \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(architecture)
_arguments "${_arguments_options[@]}" : \
'--top-n=[Maximum module rows (\`0\` = unlimited only if budget_tokens is also 0)]:TOP_N:_default' \
'--budget-tokens=[Soft token budget (\`0\` with top_n=0 = full project; if top_n>0 still caps rows)]:BUDGET_TOKENS:_default' \
'--min-instability=[Minimum instability to highlight unstable modules (informational filter on hotspot list)]:MIN_INSTABILITY:_default' \
'--granularity=[Module grouping\: directory (default), crate (Cargo/package root), or file]:GRANULARITY:(directory crate file)' \
'*--file=[Scope analysis to these file paths or file names (repeatable)]:SCOPE_FILES:_default' \
'*--folder=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--dir=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--directory=[Scope analysis to these folder/path prefixes (repeatable)]:SCOPE_FOLDERS:_default' \
'*--include-path=[Include only paths with this prefix (repeatable)]:INCLUDE_PATHS:_default' \
'*--include-file=[Include only these file paths or file names (repeatable)]:INCLUDE_FILES:_default' \
'*--include-glob=[Include only paths matching these glob patterns (repeatable)]:INCLUDE_GLOBS:_default' \
'*--exclude-path=[Exclude paths with this prefix (repeatable)]:EXCLUDE_PATHS:_default' \
'*--exclude-file=[Exclude these file paths or file names (repeatable)]:EXCLUDE_FILES:_default' \
'*--exclude-glob=[Exclude paths matching these glob patterns (repeatable)]:EXCLUDE_GLOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
'::path -- Repository subdirectory filter (default\: `.` = all modules under project scope):_default' \
&& ret=0
;;
(similar)
_arguments "${_arguments_options[@]}" : \
'--min-repos=[Minimum number of repositories the symbol must appear in]:MIN_REPOS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':symbol -- Symbol name hint (used for output context):_default' \
&& ret=0
;;
(shared-deps)
_arguments "${_arguments_options[@]}" : \
'*--repos=[Optional\: compare only these repositories]:REPOS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(compare-api)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':repo_a -- First repository path:_default' \
':repo_b -- Second repository path:_default' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__analyze__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-analyze-help-command-$line[1]:"
        case $line[1] in
            (callers)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(callees)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(chain)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(hierarchy)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(deps)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(dead-code)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(complexity)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(overrides)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(smells)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(refactoring)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(branch-diff)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(review)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(architecture)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(similar)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(shared-deps)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(compare-api)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(bundle)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__bundle_commands" \
"*::: :->bundle" \
&& ret=0

    case $state in
    (bundle)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-bundle-command-$line[1]:"
        case $line[1] in
            (export)
_arguments "${_arguments_options[@]}" : \
'--repo=[Repository path to export (default\: current project scope)]:REPO:_files' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':output -- Output path for the bundle:_files' \
&& ret=0
;;
(import)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':path -- Path to the bundle file:_files' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__bundle__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-bundle-help-command-$line[1]:"
        case $line[1] in
            (export)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(import)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(config)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__config_commands" \
"*::: :->config" \
&& ret=0

    case $state in
    (config)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-config-command-$line[1]:"
        case $line[1] in
            (show)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(set)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':key -- Config key (dot path where supported):_default' \
':value -- New value:_default' \
&& ret=0
;;
(migrate)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(reset)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__config__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-config-help-command-$line[1]:"
        case $line[1] in
            (show)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(set)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(migrate)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(reset)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(clean)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(list)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(delete)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':path -- Repository path (graph `repository_path` key):_default' \
&& ret=0
;;
(stats)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(index-report)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__index-report_commands" \
"*::: :->index-report" \
&& ret=0

    case $state in
    (index-report)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-index-report-command-$line[1]:"
        case $line[1] in
            (analyze)
_arguments "${_arguments_options[@]}" : \
'--file=[Path to JSON from \`cortex index\` (same shape as IndexReport)]:FILE:_files' \
'--max-batch-size=[Batch size used for bolt_multiplier KPI (match config max_batch_size)]:MAX_BATCH_SIZE:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__index-report__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-index-report-help-command-$line[1]:"
        case $line[1] in
            (analyze)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(query)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':cypher -- Cypher query text (use LIMIT; scope by repository_path when multi-repo):_default' \
&& ret=0
;;
(jobs)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__jobs_commands" \
"*::: :->jobs" \
&& ret=0

    case $state in
    (jobs)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-jobs-command-$line[1]:"
        case $line[1] in
            (list)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':id -- Job identifier:_default' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__jobs__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-jobs-help-command-$line[1]:"
        case $line[1] in
            (list)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(debug)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__debug_commands" \
"*::: :->debug" \
&& ret=0

    case $state in
    (debug)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-debug-command-$line[1]:"
        case $line[1] in
            (capsule)
_arguments "${_arguments_options[@]}" : \
'--max-items=[Maximum items in capsule]:MAX_ITEMS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--explain[Explain the capsule building process]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':symbol -- Symbol name to build capsule for:_default' \
&& ret=0
;;
(cache)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--clear[Clear the cache]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(trace)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'-v[Enable verbose output]' \
'--verbose[Enable verbose output]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':query -- Query to trace:_default' \
&& ret=0
;;
(validate)
_arguments "${_arguments_options[@]}" : \
'--repo=[Repository path to validate]:REPO:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--fix[Fix issues automatically]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__debug__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-debug-help-command-$line[1]:"
        case $line[1] in
            (capsule)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(cache)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(trace)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(validate)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(completion)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':shell -- Shell type (bash, zsh, fish, elvish, powershell):(bash elvish fish powershell zsh)' \
&& ret=0
;;
(interactive)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(capsule)
_arguments "${_arguments_options[@]}" : \
'--max-items=[Maximum items in capsule]:MAX_ITEMS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':symbol -- Symbol name to get context for:_default' \
&& ret=0
;;
(impact)
_arguments "${_arguments_options[@]}" : \
'--depth=[Maximum depth to traverse]:DEPTH:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':symbol -- Symbol name to analyze impact for:_default' \
&& ret=0
;;
(refactor)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':symbol -- Symbol name to analyze:_default' \
&& ret=0
;;
(patterns)
_arguments "${_arguments_options[@]}" : \
'--pattern-type=[Filter by pattern type (singleton, factory, observer, etc.)]:PATTERN_TYPE:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(test)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':symbol -- Symbol name to find tests for:_default' \
&& ret=0
;;
(diagnose)
_arguments "${_arguments_options[@]}" : \
'--component=[Check specific component]:COMPONENT:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(memory)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__memory_commands" \
"*::: :->memory" \
&& ret=0

    case $state in
    (memory)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-memory-command-$line[1]:"
        case $line[1] in
            (save)
_arguments "${_arguments_options[@]}" : \
'--classification=[Classification (architecture, decision, pattern, issue, note)]:CLASSIFICATION:_default' \
'--severity=[Severity (low, medium, high, critical)]:SEVERITY:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':content -- Observation content:_default' \
&& ret=0
;;
(search)
_arguments "${_arguments_options[@]}" : \
'--limit=[Maximum results]:LIMIT:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':query -- Search query:_default' \
&& ret=0
;;
(context)
_arguments "${_arguments_options[@]}" : \
'--session=[Session ID (optional)]:SESSION:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(list)
_arguments "${_arguments_options[@]}" : \
'--classification=[Filter by classification]:CLASSIFICATION:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(clear)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__memory__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-memory-help-command-$line[1]:"
        case $line[1] in
            (save)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(search)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(context)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(list)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(clear)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(project)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__project_commands" \
"*::: :->project" \
&& ret=0

    case $state in
    (project)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-project-command-$line[1]:"
        case $line[1] in
            (list)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(add)
_arguments "${_arguments_options[@]}" : \
'--track-branch=[Whether to track branch changes]:TRACK_BRANCH:(true false)' \
'--auto-index=[Automatically index checked-out branch after adding]:AUTO_INDEX:(true false)' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':path -- Path to the project:_files' \
&& ret=0
;;
(remove)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':path -- Path to the project:_files' \
&& ret=0
;;
(set)
_arguments "${_arguments_options[@]}" : \
'--branch=[Branch to use (optional, defaults to current)]:BRANCH:_default' \
'--auto-index=[Automatically index checked-out branch after switching context]:AUTO_INDEX:(true false)' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':path -- Path to the project:_files' \
&& ret=0
;;
(current)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(branches)
_arguments "${_arguments_options[@]}" : \
'--path=[Path to the project (optional, uses current)]:PATH:_files' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(refresh)
_arguments "${_arguments_options[@]}" : \
'--path=[Path to the project (optional, uses current)]:PATH:_files' \
'--auto-index=[Automatically index when a branch switch is detected]:AUTO_INDEX:(true false)' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
'--path=[Path to the project (optional, uses current)]:PATH:_files' \
'--include-queue=[Include daemon queue details for this project]:INCLUDE_QUEUE:(true false)' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(sync)
_arguments "${_arguments_options[@]}" : \
'--path=[Path to the project (optional, uses current)]:PATH:_files' \
'--cleanup-old-branches=[Cleanup old branch indexes after sync]:CLEANUP_OLD_BRANCHES:(true false)' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--force[Force full indexing when syncing]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(policy)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__project__subcmd__policy_commands" \
"*::: :->policy" \
&& ret=0

    case $state in
    (policy)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-project-policy-command-$line[1]:"
        case $line[1] in
            (show)
_arguments "${_arguments_options[@]}" : \
'--path=[Path to the project (optional, uses current)]:PATH:_files' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(set)
_arguments "${_arguments_options[@]}" : \
'--path=[Path to the project (optional, uses current)]:PATH:_files' \
'*--index-only=[Branch allowlist for indexing (repeatable). Empty keeps current value]:INDEX_ONLY:_default' \
'*--exclude-pattern=[Exclude patterns for indexing (repeatable)]:EXCLUDE_PATTERNS:_default' \
'--max-parallel-index-jobs=[Maximum parallel daemon index jobs for this project]:MAX_PARALLEL_INDEX_JOBS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__project__subcmd__policy__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-project-policy-help-command-$line[1]:"
        case $line[1] in
            (show)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(set)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(metrics)
_arguments "${_arguments_options[@]}" : \
'--path=[Path to the project (optional, uses current)]:PATH:_files' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__project__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-project-help-command-$line[1]:"
        case $line[1] in
            (list)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(add)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(remove)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(set)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(current)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(branches)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(refresh)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(sync)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(policy)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__project__subcmd__help__subcmd__policy_commands" \
"*::: :->policy" \
&& ret=0

    case $state in
    (policy)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-project-help-policy-command-$line[1]:"
        case $line[1] in
            (show)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(set)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(metrics)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(skeleton)
_arguments "${_arguments_options[@]}" : \
'--mode=[Skeleton mode (minimal, standard, full)]:MODE:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':path -- Path to the file:_files' \
&& ret=0
;;
(signature)
_arguments "${_arguments_options[@]}" : \
'--repo=[Repository path filter]:REPO:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--include-related[Include related symbols]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':symbol -- Symbol name to get signature for:_default' \
&& ret=0
;;
(goto)
_arguments "${_arguments_options[@]}" : \
'--from-file=[Source file for import-context disambiguation]:FROM_FILE:_default' \
'--from-line=[Source line number (reserved for richer disambiguation)]:FROM_LINE:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':symbol -- Symbol name to look up:_default' \
&& ret=0
;;
(usages)
_arguments "${_arguments_options[@]}" : \
'--kind=[Filter by usage kind]:KIND:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':symbol -- Symbol name to find usages for:_default' \
&& ret=0
;;
(info)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':symbol -- Symbol name:_default' \
&& ret=0
;;
(search)
_arguments "${_arguments_options[@]}" : \
'--limit=[Number of results to return]:LIMIT:_default' \
'--search-type=[Search type (semantic, structural, hybrid)]:SEARCH_TYPE:_default' \
'--repo=[Filter by repository path]:REPO:_default' \
'--path=[Filter by file path pattern]:PATH:_default' \
'--kind=[Filter by symbol kind (function, class, method, etc.)]:KIND:_default' \
'--language=[Filter by language]:LANGUAGE:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':query -- Search query (natural language description):_default' \
&& ret=0
;;
(vector-index)
_arguments "${_arguments_options[@]}" : \
'--repo=[Repository path for metadata]:REPO:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--force[Force reindex]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':path -- Path to index (file or directory):_default' \
&& ret=0
;;
(savings)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--json[Emit JSON report]' \
'--verbose[Show per-tool event details when available]' \
'--reset[Reset persisted savings ledger]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(workspace)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__workspace_commands" \
"*::: :->workspace" \
&& ret=0

    case $state in
    (workspace)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-workspace-command-$line[1]:"
        case $line[1] in
            (bootstrap)
_arguments "${_arguments_options[@]}" : \
'--pack=[Agent pack root (default\: CORTEX_AGENT_PACK or plugin/codecortex)]:PACK:_files' \
'*--targets=[Comma-separated editor targets (cursor,zed,grok,hermes,codex,gemini,claude,cli,all). Hermes is only auto-selected when detected (~/.hermes, HERMES_*, PATH) or listed explicitly]:TARGETS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--overwrite[Overwrite existing files (requires non-interactive semantics)]' \
'--watch[Start directory watch after install]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
'::path -- Project root (default\: current directory):_files' \
&& ret=0
;;
(update)
_arguments "${_arguments_options[@]}" : \
'--pack=[Agent pack root (default\: CORTEX_AGENT_PACK or plugin/codecortex)]:PACK:_files' \
'*--targets=[Comma-separated targets (default\: cursor,hermes — primary automated update surface)]:TARGETS:_default' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--mcp-only[Skip agent pack re-sync (MCP merge only)]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
'::path -- Project root (default\: current directory):_files' \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
'::path -- Project root (default\: current directory):_files' \
&& ret=0
;;
(pack)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_cortex__subcmd__workspace__subcmd__pack_commands" \
"*::: :->pack" \
&& ret=0

    case $state in
    (pack)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-workspace-pack-command-$line[1]:"
        case $line[1] in
            (status)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
'::path -- Project root used for on-disk resolve (default\: current directory):_files' \
&& ret=0
;;
(extract)
_arguments "${_arguments_options[@]}" : \
'--dir=[Destination directory (default\: ~/.local/share/codecortex/agent-pack)]:DIR:_files' \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--force[Always rewrite even when cache already matches this binary]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(path)
_arguments "${_arguments_options[@]}" : \
'--format=[Output format\: json (default), json-pretty, yaml, or table]:FORMAT:((json\:"JSON output (default)"
json-pretty\:"Pretty JSON with indentation"
yaml\:"YAML output"
table\:"Table format for tabular data"))' \
'--project=[Explicitly scope to a specific project path (graph repository_path root)]:PROJECT:_files' \
'--no-materialize[Do not extract embedded pack; only print if already on disk]' \
'*-v[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'*--verbose[Increase log verbosity (\`-v\`, \`-vv\`, …); uses RUST_LOG when set]' \
'--all-projects[Search/analyze across all indexed projects (overrides project detection)]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
'::path -- Project root used for on-disk resolve (default\: current directory):_files' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__workspace__subcmd__pack__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-workspace-pack-help-command-$line[1]:"
        case $line[1] in
            (status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(extract)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(path)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__workspace__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-workspace-help-command-$line[1]:"
        case $line[1] in
            (bootstrap)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(update)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(pack)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__workspace__subcmd__help__subcmd__pack_commands" \
"*::: :->pack" \
&& ret=0

    case $state in
    (pack)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-workspace-help-pack-command-$line[1]:"
        case $line[1] in
            (status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(extract)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(path)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-command-$line[1]:"
        case $line[1] in
            (setup)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(doctor)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(daemon)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__daemon_commands" \
"*::: :->daemon" \
&& ret=0

    case $state in
    (daemon)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-daemon-command-$line[1]:"
        case $line[1] in
            (start)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(stop)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(clear-queue)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(run)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(mcp)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__mcp_commands" \
"*::: :->mcp" \
&& ret=0

    case $state in
    (mcp)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-mcp-command-$line[1]:"
        case $line[1] in
            (start)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(tools)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(config)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(index)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(watch)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(unwatch)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(find)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__find_commands" \
"*::: :->find" \
&& ret=0

    case $state in
    (find)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-find-command-$line[1]:"
        case $line[1] in
            (name)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(pattern)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(type)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(content)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(decorator)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(argument)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(analyze)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__analyze_commands" \
"*::: :->analyze" \
&& ret=0

    case $state in
    (analyze)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-analyze-command-$line[1]:"
        case $line[1] in
            (callers)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(callees)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(chain)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(hierarchy)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(deps)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(dead-code)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(complexity)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(overrides)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(smells)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(refactoring)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(branch-diff)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(review)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(architecture)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(similar)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(shared-deps)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(compare-api)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(bundle)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__bundle_commands" \
"*::: :->bundle" \
&& ret=0

    case $state in
    (bundle)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-bundle-command-$line[1]:"
        case $line[1] in
            (export)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(import)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(config)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__config_commands" \
"*::: :->config" \
&& ret=0

    case $state in
    (config)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-config-command-$line[1]:"
        case $line[1] in
            (show)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(set)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(migrate)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(reset)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(clean)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(list)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(delete)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(stats)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(index-report)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__index-report_commands" \
"*::: :->index-report" \
&& ret=0

    case $state in
    (index-report)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-index-report-command-$line[1]:"
        case $line[1] in
            (analyze)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(query)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(jobs)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__jobs_commands" \
"*::: :->jobs" \
&& ret=0

    case $state in
    (jobs)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-jobs-command-$line[1]:"
        case $line[1] in
            (list)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(debug)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__debug_commands" \
"*::: :->debug" \
&& ret=0

    case $state in
    (debug)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-debug-command-$line[1]:"
        case $line[1] in
            (capsule)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(cache)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(trace)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(validate)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(completion)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(interactive)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(capsule)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(impact)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(refactor)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(patterns)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(test)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(diagnose)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(memory)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__memory_commands" \
"*::: :->memory" \
&& ret=0

    case $state in
    (memory)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-memory-command-$line[1]:"
        case $line[1] in
            (save)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(search)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(context)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(list)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(clear)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(project)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__project_commands" \
"*::: :->project" \
&& ret=0

    case $state in
    (project)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-project-command-$line[1]:"
        case $line[1] in
            (list)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(add)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(remove)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(set)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(current)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(branches)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(refresh)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(sync)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(policy)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__project__subcmd__policy_commands" \
"*::: :->policy" \
&& ret=0

    case $state in
    (policy)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-project-policy-command-$line[1]:"
        case $line[1] in
            (show)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(set)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(metrics)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(skeleton)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(signature)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(goto)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(usages)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(info)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(search)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(vector-index)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(savings)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(workspace)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__workspace_commands" \
"*::: :->workspace" \
&& ret=0

    case $state in
    (workspace)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-workspace-command-$line[1]:"
        case $line[1] in
            (bootstrap)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(update)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(pack)
_arguments "${_arguments_options[@]}" : \
":: :_cortex__subcmd__help__subcmd__workspace__subcmd__pack_commands" \
"*::: :->pack" \
&& ret=0

    case $state in
    (pack)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:cortex-help-workspace-pack-command-$line[1]:"
        case $line[1] in
            (status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(extract)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(path)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
}

(( $+functions[_cortex_commands] )) ||
_cortex_commands() {
    local commands; commands=(
'setup:Run the interactive setup wizard' \
'doctor:Check system configuration and dependencies' \
'daemon:Manage the background daemon' \
'mcp:Manage the Model Context Protocol (MCP) server' \
'index:Index source code into the graph (and optional vector) stores' \
'watch:Watch a directory for changes and update the index (daemon or process)' \
'unwatch:Stop watching a directory' \
'find:Find code entities by name, pattern, type, content, decorator, or argument' \
'analyze:Analyze structure\: callers, deps, dead code, smells, architecture, review, …' \
'bundle:Export or import graph context bundles for offline LLM use' \
'config:Show, set, migrate, or reset \`~/.cortex/config.toml\`' \
'clean:Clean caches and temporary files under the CodeCortex data dir' \
'list:List indexed repositories or other graph resources' \
'delete:Delete a repository'\''s nodes from the graph index' \
'stats:Show indexing and graph statistics for the current scope' \
'index-report:Analyze index run performance reports (phase timings, KPIs)' \
'query:Execute a raw Cypher query against FalkorDB (prefer typed analyze/find when possible)' \
'jobs:Manage background index/daemon jobs' \
'debug:Internal debugging commands (capsule, cache, trace, validate)' \
'completion:Generate shell completion scripts' \
'interactive:Start interactive REPL mode' \
'capsule:Get context capsule for a symbol' \
'impact:Get impact graph for a symbol' \
'refactor:Analyze refactoring suggestions for a symbol' \
'patterns:Find design patterns in codebase' \
'test:Find tests for a symbol' \
'diagnose:Run diagnostic checks' \
'memory:Memory operations' \
'project:Project management operations' \
'skeleton:Get skeleton (compressed view) of a file' \
'signature:Get signature of a symbol' \
'goto:Go to definition of a symbol' \
'usages:Find all usages of a symbol across the project' \
'info:Get quick info about a symbol' \
'search:Semantic code search using vector embeddings' \
'vector-index:Index code for vector search' \
'savings:Show token savings from bounded MCP tools' \
'workspace:Install agent pack (skills, subagents, hooks, rules, MCP config)' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze_commands] )) ||
_cortex__subcmd__analyze_commands() {
    local commands; commands=(
'callers:List functions that call the target symbol' \
'callees:List functions called by the target symbol' \
'chain:Find call-chain paths between two functions' \
'hierarchy:Show type hierarchy (inherits / implements) for a class, struct, or trait' \
'deps:Module/crate dependency importers (IMPORTS or call-path fallback)' \
'dead-code:List functions with no inbound callers (heuristic dead code)' \
'complexity:Rank functions by cyclomatic complexity' \
'overrides:Find methods with the same name on different owners (MEMBER_OF / overrides)' \
'smells:Detect code smells from source files' \
'refactoring:Recommend refactoring techniques based on detected smells' \
'branch-diff:Compare two git branches for a project/repository' \
'review:Run diff-aware code review automation (local or GitLab MR)' \
'architecture:Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)' \
'similar:Find symbols/functions appearing across multiple repositories' \
'shared-deps:Find shared dependencies across repositories' \
'compare-api:Compare public API surfaces between two repositories' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex analyze commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__architecture_commands] )) ||
_cortex__subcmd__analyze__subcmd__architecture_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze architecture commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__branch-diff_commands] )) ||
_cortex__subcmd__analyze__subcmd__branch-diff_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze branch-diff commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__callees_commands] )) ||
_cortex__subcmd__analyze__subcmd__callees_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze callees commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__callers_commands] )) ||
_cortex__subcmd__analyze__subcmd__callers_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze callers commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__chain_commands] )) ||
_cortex__subcmd__analyze__subcmd__chain_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze chain commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__compare-api_commands] )) ||
_cortex__subcmd__analyze__subcmd__compare-api_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze compare-api commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__complexity_commands] )) ||
_cortex__subcmd__analyze__subcmd__complexity_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze complexity commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__dead-code_commands] )) ||
_cortex__subcmd__analyze__subcmd__dead-code_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze dead-code commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__deps_commands] )) ||
_cortex__subcmd__analyze__subcmd__deps_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze deps commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help_commands] )) ||
_cortex__subcmd__analyze__subcmd__help_commands() {
    local commands; commands=(
'callers:List functions that call the target symbol' \
'callees:List functions called by the target symbol' \
'chain:Find call-chain paths between two functions' \
'hierarchy:Show type hierarchy (inherits / implements) for a class, struct, or trait' \
'deps:Module/crate dependency importers (IMPORTS or call-path fallback)' \
'dead-code:List functions with no inbound callers (heuristic dead code)' \
'complexity:Rank functions by cyclomatic complexity' \
'overrides:Find methods with the same name on different owners (MEMBER_OF / overrides)' \
'smells:Detect code smells from source files' \
'refactoring:Recommend refactoring techniques based on detected smells' \
'branch-diff:Compare two git branches for a project/repository' \
'review:Run diff-aware code review automation (local or GitLab MR)' \
'architecture:Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)' \
'similar:Find symbols/functions appearing across multiple repositories' \
'shared-deps:Find shared dependencies across repositories' \
'compare-api:Compare public API surfaces between two repositories' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex analyze help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__architecture_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__architecture_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help architecture commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__branch-diff_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__branch-diff_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help branch-diff commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__callees_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__callees_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help callees commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__callers_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__callers_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help callers commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__chain_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__chain_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help chain commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__compare-api_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__compare-api_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help compare-api commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__complexity_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__complexity_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help complexity commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__dead-code_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__dead-code_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help dead-code commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__deps_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__deps_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help deps commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__hierarchy_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__hierarchy_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help hierarchy commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__overrides_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__overrides_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help overrides commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__refactoring_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__refactoring_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help refactoring commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__review_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__review_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help review commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__shared-deps_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__shared-deps_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help shared-deps commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__similar_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__similar_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help similar commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__help__subcmd__smells_commands] )) ||
_cortex__subcmd__analyze__subcmd__help__subcmd__smells_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze help smells commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__hierarchy_commands] )) ||
_cortex__subcmd__analyze__subcmd__hierarchy_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze hierarchy commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__overrides_commands] )) ||
_cortex__subcmd__analyze__subcmd__overrides_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze overrides commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__refactoring_commands] )) ||
_cortex__subcmd__analyze__subcmd__refactoring_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze refactoring commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__review_commands] )) ||
_cortex__subcmd__analyze__subcmd__review_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze review commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__shared-deps_commands] )) ||
_cortex__subcmd__analyze__subcmd__shared-deps_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze shared-deps commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__similar_commands] )) ||
_cortex__subcmd__analyze__subcmd__similar_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze similar commands' commands "$@"
}
(( $+functions[_cortex__subcmd__analyze__subcmd__smells_commands] )) ||
_cortex__subcmd__analyze__subcmd__smells_commands() {
    local commands; commands=()
    _describe -t commands 'cortex analyze smells commands' commands "$@"
}
(( $+functions[_cortex__subcmd__bundle_commands] )) ||
_cortex__subcmd__bundle_commands() {
    local commands; commands=(
'export:Export a repository subgraph to a portable bundle file' \
'import:Import a previously exported bundle into the graph' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex bundle commands' commands "$@"
}
(( $+functions[_cortex__subcmd__bundle__subcmd__export_commands] )) ||
_cortex__subcmd__bundle__subcmd__export_commands() {
    local commands; commands=()
    _describe -t commands 'cortex bundle export commands' commands "$@"
}
(( $+functions[_cortex__subcmd__bundle__subcmd__help_commands] )) ||
_cortex__subcmd__bundle__subcmd__help_commands() {
    local commands; commands=(
'export:Export a repository subgraph to a portable bundle file' \
'import:Import a previously exported bundle into the graph' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex bundle help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__bundle__subcmd__help__subcmd__export_commands] )) ||
_cortex__subcmd__bundle__subcmd__help__subcmd__export_commands() {
    local commands; commands=()
    _describe -t commands 'cortex bundle help export commands' commands "$@"
}
(( $+functions[_cortex__subcmd__bundle__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__bundle__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex bundle help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__bundle__subcmd__help__subcmd__import_commands] )) ||
_cortex__subcmd__bundle__subcmd__help__subcmd__import_commands() {
    local commands; commands=()
    _describe -t commands 'cortex bundle help import commands' commands "$@"
}
(( $+functions[_cortex__subcmd__bundle__subcmd__import_commands] )) ||
_cortex__subcmd__bundle__subcmd__import_commands() {
    local commands; commands=()
    _describe -t commands 'cortex bundle import commands' commands "$@"
}
(( $+functions[_cortex__subcmd__capsule_commands] )) ||
_cortex__subcmd__capsule_commands() {
    local commands; commands=()
    _describe -t commands 'cortex capsule commands' commands "$@"
}
(( $+functions[_cortex__subcmd__clean_commands] )) ||
_cortex__subcmd__clean_commands() {
    local commands; commands=()
    _describe -t commands 'cortex clean commands' commands "$@"
}
(( $+functions[_cortex__subcmd__completion_commands] )) ||
_cortex__subcmd__completion_commands() {
    local commands; commands=()
    _describe -t commands 'cortex completion commands' commands "$@"
}
(( $+functions[_cortex__subcmd__config_commands] )) ||
_cortex__subcmd__config_commands() {
    local commands; commands=(
'show:Print the effective configuration (resolved paths and defaults)' \
'set:Set a configuration key in ~/.cortex/config.toml' \
'migrate:Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml' \
'reset:Reset configuration to defaults (destructive to local config file)' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex config commands' commands "$@"
}
(( $+functions[_cortex__subcmd__config__subcmd__help_commands] )) ||
_cortex__subcmd__config__subcmd__help_commands() {
    local commands; commands=(
'show:Print the effective configuration (resolved paths and defaults)' \
'set:Set a configuration key in ~/.cortex/config.toml' \
'migrate:Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml' \
'reset:Reset configuration to defaults (destructive to local config file)' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex config help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__config__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__config__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex config help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__config__subcmd__help__subcmd__migrate_commands] )) ||
_cortex__subcmd__config__subcmd__help__subcmd__migrate_commands() {
    local commands; commands=()
    _describe -t commands 'cortex config help migrate commands' commands "$@"
}
(( $+functions[_cortex__subcmd__config__subcmd__help__subcmd__reset_commands] )) ||
_cortex__subcmd__config__subcmd__help__subcmd__reset_commands() {
    local commands; commands=()
    _describe -t commands 'cortex config help reset commands' commands "$@"
}
(( $+functions[_cortex__subcmd__config__subcmd__help__subcmd__set_commands] )) ||
_cortex__subcmd__config__subcmd__help__subcmd__set_commands() {
    local commands; commands=()
    _describe -t commands 'cortex config help set commands' commands "$@"
}
(( $+functions[_cortex__subcmd__config__subcmd__help__subcmd__show_commands] )) ||
_cortex__subcmd__config__subcmd__help__subcmd__show_commands() {
    local commands; commands=()
    _describe -t commands 'cortex config help show commands' commands "$@"
}
(( $+functions[_cortex__subcmd__config__subcmd__migrate_commands] )) ||
_cortex__subcmd__config__subcmd__migrate_commands() {
    local commands; commands=()
    _describe -t commands 'cortex config migrate commands' commands "$@"
}
(( $+functions[_cortex__subcmd__config__subcmd__reset_commands] )) ||
_cortex__subcmd__config__subcmd__reset_commands() {
    local commands; commands=()
    _describe -t commands 'cortex config reset commands' commands "$@"
}
(( $+functions[_cortex__subcmd__config__subcmd__set_commands] )) ||
_cortex__subcmd__config__subcmd__set_commands() {
    local commands; commands=()
    _describe -t commands 'cortex config set commands' commands "$@"
}
(( $+functions[_cortex__subcmd__config__subcmd__show_commands] )) ||
_cortex__subcmd__config__subcmd__show_commands() {
    local commands; commands=()
    _describe -t commands 'cortex config show commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon_commands] )) ||
_cortex__subcmd__daemon_commands() {
    local commands; commands=(
'start:Start daemon in background' \
'stop:Stop daemon process' \
'status:Show daemon runtime status' \
'clear-queue:Remove all pending index jobs from the daemon queue' \
'run:Run daemon foreground loop (internal)' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex daemon commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__clear-queue_commands] )) ||
_cortex__subcmd__daemon__subcmd__clear-queue_commands() {
    local commands; commands=()
    _describe -t commands 'cortex daemon clear-queue commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__help_commands] )) ||
_cortex__subcmd__daemon__subcmd__help_commands() {
    local commands; commands=(
'start:Start daemon in background' \
'stop:Stop daemon process' \
'status:Show daemon runtime status' \
'clear-queue:Remove all pending index jobs from the daemon queue' \
'run:Run daemon foreground loop (internal)' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex daemon help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__help__subcmd__clear-queue_commands] )) ||
_cortex__subcmd__daemon__subcmd__help__subcmd__clear-queue_commands() {
    local commands; commands=()
    _describe -t commands 'cortex daemon help clear-queue commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__daemon__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex daemon help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__help__subcmd__run_commands] )) ||
_cortex__subcmd__daemon__subcmd__help__subcmd__run_commands() {
    local commands; commands=()
    _describe -t commands 'cortex daemon help run commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__help__subcmd__start_commands] )) ||
_cortex__subcmd__daemon__subcmd__help__subcmd__start_commands() {
    local commands; commands=()
    _describe -t commands 'cortex daemon help start commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__help__subcmd__status_commands] )) ||
_cortex__subcmd__daemon__subcmd__help__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex daemon help status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__help__subcmd__stop_commands] )) ||
_cortex__subcmd__daemon__subcmd__help__subcmd__stop_commands() {
    local commands; commands=()
    _describe -t commands 'cortex daemon help stop commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__run_commands] )) ||
_cortex__subcmd__daemon__subcmd__run_commands() {
    local commands; commands=()
    _describe -t commands 'cortex daemon run commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__start_commands] )) ||
_cortex__subcmd__daemon__subcmd__start_commands() {
    local commands; commands=()
    _describe -t commands 'cortex daemon start commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__status_commands] )) ||
_cortex__subcmd__daemon__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex daemon status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__daemon__subcmd__stop_commands] )) ||
_cortex__subcmd__daemon__subcmd__stop_commands() {
    local commands; commands=()
    _describe -t commands 'cortex daemon stop commands' commands "$@"
}
(( $+functions[_cortex__subcmd__debug_commands] )) ||
_cortex__subcmd__debug_commands() {
    local commands; commands=(
'capsule:Debug context capsule building for a symbol' \
'cache:Show cache statistics' \
'trace:Trace query execution' \
'validate:Validate index integrity' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex debug commands' commands "$@"
}
(( $+functions[_cortex__subcmd__debug__subcmd__cache_commands] )) ||
_cortex__subcmd__debug__subcmd__cache_commands() {
    local commands; commands=()
    _describe -t commands 'cortex debug cache commands' commands "$@"
}
(( $+functions[_cortex__subcmd__debug__subcmd__capsule_commands] )) ||
_cortex__subcmd__debug__subcmd__capsule_commands() {
    local commands; commands=()
    _describe -t commands 'cortex debug capsule commands' commands "$@"
}
(( $+functions[_cortex__subcmd__debug__subcmd__help_commands] )) ||
_cortex__subcmd__debug__subcmd__help_commands() {
    local commands; commands=(
'capsule:Debug context capsule building for a symbol' \
'cache:Show cache statistics' \
'trace:Trace query execution' \
'validate:Validate index integrity' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex debug help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__debug__subcmd__help__subcmd__cache_commands] )) ||
_cortex__subcmd__debug__subcmd__help__subcmd__cache_commands() {
    local commands; commands=()
    _describe -t commands 'cortex debug help cache commands' commands "$@"
}
(( $+functions[_cortex__subcmd__debug__subcmd__help__subcmd__capsule_commands] )) ||
_cortex__subcmd__debug__subcmd__help__subcmd__capsule_commands() {
    local commands; commands=()
    _describe -t commands 'cortex debug help capsule commands' commands "$@"
}
(( $+functions[_cortex__subcmd__debug__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__debug__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex debug help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__debug__subcmd__help__subcmd__trace_commands] )) ||
_cortex__subcmd__debug__subcmd__help__subcmd__trace_commands() {
    local commands; commands=()
    _describe -t commands 'cortex debug help trace commands' commands "$@"
}
(( $+functions[_cortex__subcmd__debug__subcmd__help__subcmd__validate_commands] )) ||
_cortex__subcmd__debug__subcmd__help__subcmd__validate_commands() {
    local commands; commands=()
    _describe -t commands 'cortex debug help validate commands' commands "$@"
}
(( $+functions[_cortex__subcmd__debug__subcmd__trace_commands] )) ||
_cortex__subcmd__debug__subcmd__trace_commands() {
    local commands; commands=()
    _describe -t commands 'cortex debug trace commands' commands "$@"
}
(( $+functions[_cortex__subcmd__debug__subcmd__validate_commands] )) ||
_cortex__subcmd__debug__subcmd__validate_commands() {
    local commands; commands=()
    _describe -t commands 'cortex debug validate commands' commands "$@"
}
(( $+functions[_cortex__subcmd__delete_commands] )) ||
_cortex__subcmd__delete_commands() {
    local commands; commands=()
    _describe -t commands 'cortex delete commands' commands "$@"
}
(( $+functions[_cortex__subcmd__diagnose_commands] )) ||
_cortex__subcmd__diagnose_commands() {
    local commands; commands=()
    _describe -t commands 'cortex diagnose commands' commands "$@"
}
(( $+functions[_cortex__subcmd__doctor_commands] )) ||
_cortex__subcmd__doctor_commands() {
    local commands; commands=()
    _describe -t commands 'cortex doctor commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find_commands] )) ||
_cortex__subcmd__find_commands() {
    local commands; commands=(
'name:Find entities by exact or substring name' \
'pattern:Find entities matching a name glob/pattern' \
'type:Find entities of a given kind (function, class, method, struct, …)' \
'content:Search entity source/content text' \
'decorator:Find entities with a given decorator/annotation name' \
'argument:Find functions/methods taking a parameter with this name' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex find commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__argument_commands] )) ||
_cortex__subcmd__find__subcmd__argument_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find argument commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__content_commands] )) ||
_cortex__subcmd__find__subcmd__content_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find content commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__decorator_commands] )) ||
_cortex__subcmd__find__subcmd__decorator_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find decorator commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__help_commands] )) ||
_cortex__subcmd__find__subcmd__help_commands() {
    local commands; commands=(
'name:Find entities by exact or substring name' \
'pattern:Find entities matching a name glob/pattern' \
'type:Find entities of a given kind (function, class, method, struct, …)' \
'content:Search entity source/content text' \
'decorator:Find entities with a given decorator/annotation name' \
'argument:Find functions/methods taking a parameter with this name' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex find help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__help__subcmd__argument_commands] )) ||
_cortex__subcmd__find__subcmd__help__subcmd__argument_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find help argument commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__help__subcmd__content_commands] )) ||
_cortex__subcmd__find__subcmd__help__subcmd__content_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find help content commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__help__subcmd__decorator_commands] )) ||
_cortex__subcmd__find__subcmd__help__subcmd__decorator_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find help decorator commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__find__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__help__subcmd__name_commands] )) ||
_cortex__subcmd__find__subcmd__help__subcmd__name_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find help name commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__help__subcmd__pattern_commands] )) ||
_cortex__subcmd__find__subcmd__help__subcmd__pattern_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find help pattern commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__help__subcmd__type_commands] )) ||
_cortex__subcmd__find__subcmd__help__subcmd__type_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find help type commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__name_commands] )) ||
_cortex__subcmd__find__subcmd__name_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find name commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__pattern_commands] )) ||
_cortex__subcmd__find__subcmd__pattern_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find pattern commands' commands "$@"
}
(( $+functions[_cortex__subcmd__find__subcmd__type_commands] )) ||
_cortex__subcmd__find__subcmd__type_commands() {
    local commands; commands=()
    _describe -t commands 'cortex find type commands' commands "$@"
}
(( $+functions[_cortex__subcmd__goto_commands] )) ||
_cortex__subcmd__goto_commands() {
    local commands; commands=()
    _describe -t commands 'cortex goto commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help_commands] )) ||
_cortex__subcmd__help_commands() {
    local commands; commands=(
'setup:Run the interactive setup wizard' \
'doctor:Check system configuration and dependencies' \
'daemon:Manage the background daemon' \
'mcp:Manage the Model Context Protocol (MCP) server' \
'index:Index source code into the graph (and optional vector) stores' \
'watch:Watch a directory for changes and update the index (daemon or process)' \
'unwatch:Stop watching a directory' \
'find:Find code entities by name, pattern, type, content, decorator, or argument' \
'analyze:Analyze structure\: callers, deps, dead code, smells, architecture, review, …' \
'bundle:Export or import graph context bundles for offline LLM use' \
'config:Show, set, migrate, or reset \`~/.cortex/config.toml\`' \
'clean:Clean caches and temporary files under the CodeCortex data dir' \
'list:List indexed repositories or other graph resources' \
'delete:Delete a repository'\''s nodes from the graph index' \
'stats:Show indexing and graph statistics for the current scope' \
'index-report:Analyze index run performance reports (phase timings, KPIs)' \
'query:Execute a raw Cypher query against FalkorDB (prefer typed analyze/find when possible)' \
'jobs:Manage background index/daemon jobs' \
'debug:Internal debugging commands (capsule, cache, trace, validate)' \
'completion:Generate shell completion scripts' \
'interactive:Start interactive REPL mode' \
'capsule:Get context capsule for a symbol' \
'impact:Get impact graph for a symbol' \
'refactor:Analyze refactoring suggestions for a symbol' \
'patterns:Find design patterns in codebase' \
'test:Find tests for a symbol' \
'diagnose:Run diagnostic checks' \
'memory:Memory operations' \
'project:Project management operations' \
'skeleton:Get skeleton (compressed view) of a file' \
'signature:Get signature of a symbol' \
'goto:Go to definition of a symbol' \
'usages:Find all usages of a symbol across the project' \
'info:Get quick info about a symbol' \
'search:Semantic code search using vector embeddings' \
'vector-index:Index code for vector search' \
'savings:Show token savings from bounded MCP tools' \
'workspace:Install agent pack (skills, subagents, hooks, rules, MCP config)' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze_commands] )) ||
_cortex__subcmd__help__subcmd__analyze_commands() {
    local commands; commands=(
'callers:List functions that call the target symbol' \
'callees:List functions called by the target symbol' \
'chain:Find call-chain paths between two functions' \
'hierarchy:Show type hierarchy (inherits / implements) for a class, struct, or trait' \
'deps:Module/crate dependency importers (IMPORTS or call-path fallback)' \
'dead-code:List functions with no inbound callers (heuristic dead code)' \
'complexity:Rank functions by cyclomatic complexity' \
'overrides:Find methods with the same name on different owners (MEMBER_OF / overrides)' \
'smells:Detect code smells from source files' \
'refactoring:Recommend refactoring techniques based on detected smells' \
'branch-diff:Compare two git branches for a project/repository' \
'review:Run diff-aware code review automation (local or GitLab MR)' \
'architecture:Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles)' \
'similar:Find symbols/functions appearing across multiple repositories' \
'shared-deps:Find shared dependencies across repositories' \
'compare-api:Compare public API surfaces between two repositories' \
    )
    _describe -t commands 'cortex help analyze commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__architecture_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__architecture_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze architecture commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__branch-diff_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__branch-diff_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze branch-diff commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__callees_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__callees_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze callees commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__callers_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__callers_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze callers commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__chain_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__chain_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze chain commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__compare-api_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__compare-api_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze compare-api commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__complexity_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__complexity_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze complexity commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__dead-code_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__dead-code_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze dead-code commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__deps_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__deps_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze deps commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__hierarchy_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__hierarchy_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze hierarchy commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__overrides_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__overrides_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze overrides commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__refactoring_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__refactoring_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze refactoring commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__review_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__review_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze review commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__shared-deps_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__shared-deps_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze shared-deps commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__similar_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__similar_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze similar commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__analyze__subcmd__smells_commands] )) ||
_cortex__subcmd__help__subcmd__analyze__subcmd__smells_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help analyze smells commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__bundle_commands] )) ||
_cortex__subcmd__help__subcmd__bundle_commands() {
    local commands; commands=(
'export:Export a repository subgraph to a portable bundle file' \
'import:Import a previously exported bundle into the graph' \
    )
    _describe -t commands 'cortex help bundle commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__bundle__subcmd__export_commands] )) ||
_cortex__subcmd__help__subcmd__bundle__subcmd__export_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help bundle export commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__bundle__subcmd__import_commands] )) ||
_cortex__subcmd__help__subcmd__bundle__subcmd__import_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help bundle import commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__capsule_commands] )) ||
_cortex__subcmd__help__subcmd__capsule_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help capsule commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__clean_commands] )) ||
_cortex__subcmd__help__subcmd__clean_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help clean commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__completion_commands] )) ||
_cortex__subcmd__help__subcmd__completion_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help completion commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__config_commands] )) ||
_cortex__subcmd__help__subcmd__config_commands() {
    local commands; commands=(
'show:Print the effective configuration (resolved paths and defaults)' \
'set:Set a configuration key in ~/.cortex/config.toml' \
'migrate:Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml' \
'reset:Reset configuration to defaults (destructive to local config file)' \
    )
    _describe -t commands 'cortex help config commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__config__subcmd__migrate_commands] )) ||
_cortex__subcmd__help__subcmd__config__subcmd__migrate_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help config migrate commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__config__subcmd__reset_commands] )) ||
_cortex__subcmd__help__subcmd__config__subcmd__reset_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help config reset commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__config__subcmd__set_commands] )) ||
_cortex__subcmd__help__subcmd__config__subcmd__set_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help config set commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__config__subcmd__show_commands] )) ||
_cortex__subcmd__help__subcmd__config__subcmd__show_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help config show commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__daemon_commands] )) ||
_cortex__subcmd__help__subcmd__daemon_commands() {
    local commands; commands=(
'start:Start daemon in background' \
'stop:Stop daemon process' \
'status:Show daemon runtime status' \
'clear-queue:Remove all pending index jobs from the daemon queue' \
'run:Run daemon foreground loop (internal)' \
    )
    _describe -t commands 'cortex help daemon commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__daemon__subcmd__clear-queue_commands] )) ||
_cortex__subcmd__help__subcmd__daemon__subcmd__clear-queue_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help daemon clear-queue commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__daemon__subcmd__run_commands] )) ||
_cortex__subcmd__help__subcmd__daemon__subcmd__run_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help daemon run commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__daemon__subcmd__start_commands] )) ||
_cortex__subcmd__help__subcmd__daemon__subcmd__start_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help daemon start commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__daemon__subcmd__status_commands] )) ||
_cortex__subcmd__help__subcmd__daemon__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help daemon status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__daemon__subcmd__stop_commands] )) ||
_cortex__subcmd__help__subcmd__daemon__subcmd__stop_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help daemon stop commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__debug_commands] )) ||
_cortex__subcmd__help__subcmd__debug_commands() {
    local commands; commands=(
'capsule:Debug context capsule building for a symbol' \
'cache:Show cache statistics' \
'trace:Trace query execution' \
'validate:Validate index integrity' \
    )
    _describe -t commands 'cortex help debug commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__debug__subcmd__cache_commands] )) ||
_cortex__subcmd__help__subcmd__debug__subcmd__cache_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help debug cache commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__debug__subcmd__capsule_commands] )) ||
_cortex__subcmd__help__subcmd__debug__subcmd__capsule_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help debug capsule commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__debug__subcmd__trace_commands] )) ||
_cortex__subcmd__help__subcmd__debug__subcmd__trace_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help debug trace commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__debug__subcmd__validate_commands] )) ||
_cortex__subcmd__help__subcmd__debug__subcmd__validate_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help debug validate commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__delete_commands] )) ||
_cortex__subcmd__help__subcmd__delete_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help delete commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__diagnose_commands] )) ||
_cortex__subcmd__help__subcmd__diagnose_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help diagnose commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__doctor_commands] )) ||
_cortex__subcmd__help__subcmd__doctor_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help doctor commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__find_commands] )) ||
_cortex__subcmd__help__subcmd__find_commands() {
    local commands; commands=(
'name:Find entities by exact or substring name' \
'pattern:Find entities matching a name glob/pattern' \
'type:Find entities of a given kind (function, class, method, struct, …)' \
'content:Search entity source/content text' \
'decorator:Find entities with a given decorator/annotation name' \
'argument:Find functions/methods taking a parameter with this name' \
    )
    _describe -t commands 'cortex help find commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__find__subcmd__argument_commands] )) ||
_cortex__subcmd__help__subcmd__find__subcmd__argument_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help find argument commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__find__subcmd__content_commands] )) ||
_cortex__subcmd__help__subcmd__find__subcmd__content_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help find content commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__find__subcmd__decorator_commands] )) ||
_cortex__subcmd__help__subcmd__find__subcmd__decorator_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help find decorator commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__find__subcmd__name_commands] )) ||
_cortex__subcmd__help__subcmd__find__subcmd__name_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help find name commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__find__subcmd__pattern_commands] )) ||
_cortex__subcmd__help__subcmd__find__subcmd__pattern_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help find pattern commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__find__subcmd__type_commands] )) ||
_cortex__subcmd__help__subcmd__find__subcmd__type_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help find type commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__goto_commands] )) ||
_cortex__subcmd__help__subcmd__goto_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help goto commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__impact_commands] )) ||
_cortex__subcmd__help__subcmd__impact_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help impact commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__index_commands] )) ||
_cortex__subcmd__help__subcmd__index_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help index commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__index-report_commands] )) ||
_cortex__subcmd__help__subcmd__index-report_commands() {
    local commands; commands=(
'analyze:Load an index JSON report and print phase breakdown + derived KPIs' \
    )
    _describe -t commands 'cortex help index-report commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__index-report__subcmd__analyze_commands] )) ||
_cortex__subcmd__help__subcmd__index-report__subcmd__analyze_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help index-report analyze commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__info_commands] )) ||
_cortex__subcmd__help__subcmd__info_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help info commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__interactive_commands] )) ||
_cortex__subcmd__help__subcmd__interactive_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help interactive commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__jobs_commands] )) ||
_cortex__subcmd__help__subcmd__jobs_commands() {
    local commands; commands=(
'list:List background jobs known to the daemon / job store' \
'status:Show status of a single job by id' \
    )
    _describe -t commands 'cortex help jobs commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__jobs__subcmd__list_commands] )) ||
_cortex__subcmd__help__subcmd__jobs__subcmd__list_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help jobs list commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__jobs__subcmd__status_commands] )) ||
_cortex__subcmd__help__subcmd__jobs__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help jobs status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__list_commands] )) ||
_cortex__subcmd__help__subcmd__list_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help list commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__mcp_commands] )) ||
_cortex__subcmd__help__subcmd__mcp_commands() {
    local commands; commands=(
'start:Start the MCP server (stdio by default; HTTP/WS with --transport)' \
'tools:List MCP tools exposed by this build (names and optional metadata)' \
'config:Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs' \
    )
    _describe -t commands 'cortex help mcp commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__mcp__subcmd__config_commands] )) ||
_cortex__subcmd__help__subcmd__mcp__subcmd__config_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help mcp config commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__mcp__subcmd__start_commands] )) ||
_cortex__subcmd__help__subcmd__mcp__subcmd__start_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help mcp start commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__mcp__subcmd__tools_commands] )) ||
_cortex__subcmd__help__subcmd__mcp__subcmd__tools_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help mcp tools commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__memory_commands] )) ||
_cortex__subcmd__help__subcmd__memory_commands() {
    local commands; commands=(
'save:Save an observation' \
'search:Search observations' \
'context:Get session context' \
'list:List all observations' \
'clear:Clear all observations' \
    )
    _describe -t commands 'cortex help memory commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__memory__subcmd__clear_commands] )) ||
_cortex__subcmd__help__subcmd__memory__subcmd__clear_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help memory clear commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__memory__subcmd__context_commands] )) ||
_cortex__subcmd__help__subcmd__memory__subcmd__context_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help memory context commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__memory__subcmd__list_commands] )) ||
_cortex__subcmd__help__subcmd__memory__subcmd__list_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help memory list commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__memory__subcmd__save_commands] )) ||
_cortex__subcmd__help__subcmd__memory__subcmd__save_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help memory save commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__memory__subcmd__search_commands] )) ||
_cortex__subcmd__help__subcmd__memory__subcmd__search_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help memory search commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__patterns_commands] )) ||
_cortex__subcmd__help__subcmd__patterns_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help patterns commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project_commands] )) ||
_cortex__subcmd__help__subcmd__project_commands() {
    local commands; commands=(
'list:List all registered projects' \
'add:Add a project to the registry' \
'remove:Remove a project from the registry' \
'set:Set the current active project' \
'current:Get the current active project' \
'branches:List branches for a project' \
'refresh:Refresh Git info for a project' \
'status:Show project indexing freshness/health status' \
'sync:Sync project state\: refresh -> detect switch -> index/queue -> cleanup' \
'policy:Project branch/indexing policy controls' \
'metrics:Show daemon/project metrics snapshot' \
    )
    _describe -t commands 'cortex help project commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__add_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__add_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project add commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__branches_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__branches_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project branches commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__current_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__current_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project current commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__list_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__list_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project list commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__metrics_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__metrics_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project metrics commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__policy_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__policy_commands() {
    local commands; commands=(
'show:Show current project policy' \
'set:Update project policy fields' \
    )
    _describe -t commands 'cortex help project policy commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__policy__subcmd__set_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__policy__subcmd__set_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project policy set commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__policy__subcmd__show_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__policy__subcmd__show_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project policy show commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__refresh_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__refresh_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project refresh commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__remove_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__remove_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project remove commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__set_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__set_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project set commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__status_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__project__subcmd__sync_commands] )) ||
_cortex__subcmd__help__subcmd__project__subcmd__sync_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help project sync commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__query_commands] )) ||
_cortex__subcmd__help__subcmd__query_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help query commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__refactor_commands] )) ||
_cortex__subcmd__help__subcmd__refactor_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help refactor commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__savings_commands] )) ||
_cortex__subcmd__help__subcmd__savings_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help savings commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__search_commands] )) ||
_cortex__subcmd__help__subcmd__search_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help search commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__setup_commands] )) ||
_cortex__subcmd__help__subcmd__setup_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help setup commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__signature_commands] )) ||
_cortex__subcmd__help__subcmd__signature_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help signature commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__skeleton_commands] )) ||
_cortex__subcmd__help__subcmd__skeleton_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help skeleton commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__stats_commands] )) ||
_cortex__subcmd__help__subcmd__stats_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help stats commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__test_commands] )) ||
_cortex__subcmd__help__subcmd__test_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help test commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__unwatch_commands] )) ||
_cortex__subcmd__help__subcmd__unwatch_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help unwatch commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__usages_commands] )) ||
_cortex__subcmd__help__subcmd__usages_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help usages commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__vector-index_commands] )) ||
_cortex__subcmd__help__subcmd__vector-index_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help vector-index commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__watch_commands] )) ||
_cortex__subcmd__help__subcmd__watch_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help watch commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__workspace_commands] )) ||
_cortex__subcmd__help__subcmd__workspace_commands() {
    local commands; commands=(
'bootstrap:Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc' \
'update:Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors' \
'status:Report detected editors and installed MCP/skills/rules surface' \
'pack:Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)' \
    )
    _describe -t commands 'cortex help workspace commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__workspace__subcmd__bootstrap_commands] )) ||
_cortex__subcmd__help__subcmd__workspace__subcmd__bootstrap_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help workspace bootstrap commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__workspace__subcmd__pack_commands] )) ||
_cortex__subcmd__help__subcmd__workspace__subcmd__pack_commands() {
    local commands; commands=(
'status:Show embedded pack version, hash, cache path, and resolved disk source' \
'extract:Extract embedded pack to XDG cache (or --dir); use --force to rewrite' \
'path:Print resolved pack root (materializes embedded pack if needed)' \
    )
    _describe -t commands 'cortex help workspace pack commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__workspace__subcmd__pack__subcmd__extract_commands] )) ||
_cortex__subcmd__help__subcmd__workspace__subcmd__pack__subcmd__extract_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help workspace pack extract commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__workspace__subcmd__pack__subcmd__path_commands] )) ||
_cortex__subcmd__help__subcmd__workspace__subcmd__pack__subcmd__path_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help workspace pack path commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__workspace__subcmd__pack__subcmd__status_commands] )) ||
_cortex__subcmd__help__subcmd__workspace__subcmd__pack__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help workspace pack status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__workspace__subcmd__status_commands] )) ||
_cortex__subcmd__help__subcmd__workspace__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help workspace status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__help__subcmd__workspace__subcmd__update_commands] )) ||
_cortex__subcmd__help__subcmd__workspace__subcmd__update_commands() {
    local commands; commands=()
    _describe -t commands 'cortex help workspace update commands' commands "$@"
}
(( $+functions[_cortex__subcmd__impact_commands] )) ||
_cortex__subcmd__impact_commands() {
    local commands; commands=()
    _describe -t commands 'cortex impact commands' commands "$@"
}
(( $+functions[_cortex__subcmd__index_commands] )) ||
_cortex__subcmd__index_commands() {
    local commands; commands=()
    _describe -t commands 'cortex index commands' commands "$@"
}
(( $+functions[_cortex__subcmd__index-report_commands] )) ||
_cortex__subcmd__index-report_commands() {
    local commands; commands=(
'analyze:Load an index JSON report and print phase breakdown + derived KPIs' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex index-report commands' commands "$@"
}
(( $+functions[_cortex__subcmd__index-report__subcmd__analyze_commands] )) ||
_cortex__subcmd__index-report__subcmd__analyze_commands() {
    local commands; commands=()
    _describe -t commands 'cortex index-report analyze commands' commands "$@"
}
(( $+functions[_cortex__subcmd__index-report__subcmd__help_commands] )) ||
_cortex__subcmd__index-report__subcmd__help_commands() {
    local commands; commands=(
'analyze:Load an index JSON report and print phase breakdown + derived KPIs' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex index-report help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__index-report__subcmd__help__subcmd__analyze_commands] )) ||
_cortex__subcmd__index-report__subcmd__help__subcmd__analyze_commands() {
    local commands; commands=()
    _describe -t commands 'cortex index-report help analyze commands' commands "$@"
}
(( $+functions[_cortex__subcmd__index-report__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__index-report__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex index-report help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__info_commands] )) ||
_cortex__subcmd__info_commands() {
    local commands; commands=()
    _describe -t commands 'cortex info commands' commands "$@"
}
(( $+functions[_cortex__subcmd__interactive_commands] )) ||
_cortex__subcmd__interactive_commands() {
    local commands; commands=()
    _describe -t commands 'cortex interactive commands' commands "$@"
}
(( $+functions[_cortex__subcmd__jobs_commands] )) ||
_cortex__subcmd__jobs_commands() {
    local commands; commands=(
'list:List background jobs known to the daemon / job store' \
'status:Show status of a single job by id' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex jobs commands' commands "$@"
}
(( $+functions[_cortex__subcmd__jobs__subcmd__help_commands] )) ||
_cortex__subcmd__jobs__subcmd__help_commands() {
    local commands; commands=(
'list:List background jobs known to the daemon / job store' \
'status:Show status of a single job by id' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex jobs help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__jobs__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__jobs__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex jobs help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__jobs__subcmd__help__subcmd__list_commands] )) ||
_cortex__subcmd__jobs__subcmd__help__subcmd__list_commands() {
    local commands; commands=()
    _describe -t commands 'cortex jobs help list commands' commands "$@"
}
(( $+functions[_cortex__subcmd__jobs__subcmd__help__subcmd__status_commands] )) ||
_cortex__subcmd__jobs__subcmd__help__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex jobs help status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__jobs__subcmd__list_commands] )) ||
_cortex__subcmd__jobs__subcmd__list_commands() {
    local commands; commands=()
    _describe -t commands 'cortex jobs list commands' commands "$@"
}
(( $+functions[_cortex__subcmd__jobs__subcmd__status_commands] )) ||
_cortex__subcmd__jobs__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex jobs status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__list_commands] )) ||
_cortex__subcmd__list_commands() {
    local commands; commands=()
    _describe -t commands 'cortex list commands' commands "$@"
}
(( $+functions[_cortex__subcmd__mcp_commands] )) ||
_cortex__subcmd__mcp_commands() {
    local commands; commands=(
'start:Start the MCP server (stdio by default; HTTP/WS with --transport)' \
'tools:List MCP tools exposed by this build (names and optional metadata)' \
'config:Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex mcp commands' commands "$@"
}
(( $+functions[_cortex__subcmd__mcp__subcmd__config_commands] )) ||
_cortex__subcmd__mcp__subcmd__config_commands() {
    local commands; commands=()
    _describe -t commands 'cortex mcp config commands' commands "$@"
}
(( $+functions[_cortex__subcmd__mcp__subcmd__help_commands] )) ||
_cortex__subcmd__mcp__subcmd__help_commands() {
    local commands; commands=(
'start:Start the MCP server (stdio by default; HTTP/WS with --transport)' \
'tools:List MCP tools exposed by this build (names and optional metadata)' \
'config:Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex mcp help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__mcp__subcmd__help__subcmd__config_commands] )) ||
_cortex__subcmd__mcp__subcmd__help__subcmd__config_commands() {
    local commands; commands=()
    _describe -t commands 'cortex mcp help config commands' commands "$@"
}
(( $+functions[_cortex__subcmd__mcp__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__mcp__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex mcp help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__mcp__subcmd__help__subcmd__start_commands] )) ||
_cortex__subcmd__mcp__subcmd__help__subcmd__start_commands() {
    local commands; commands=()
    _describe -t commands 'cortex mcp help start commands' commands "$@"
}
(( $+functions[_cortex__subcmd__mcp__subcmd__help__subcmd__tools_commands] )) ||
_cortex__subcmd__mcp__subcmd__help__subcmd__tools_commands() {
    local commands; commands=()
    _describe -t commands 'cortex mcp help tools commands' commands "$@"
}
(( $+functions[_cortex__subcmd__mcp__subcmd__start_commands] )) ||
_cortex__subcmd__mcp__subcmd__start_commands() {
    local commands; commands=()
    _describe -t commands 'cortex mcp start commands' commands "$@"
}
(( $+functions[_cortex__subcmd__mcp__subcmd__tools_commands] )) ||
_cortex__subcmd__mcp__subcmd__tools_commands() {
    local commands; commands=()
    _describe -t commands 'cortex mcp tools commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory_commands] )) ||
_cortex__subcmd__memory_commands() {
    local commands; commands=(
'save:Save an observation' \
'search:Search observations' \
'context:Get session context' \
'list:List all observations' \
'clear:Clear all observations' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex memory commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__clear_commands] )) ||
_cortex__subcmd__memory__subcmd__clear_commands() {
    local commands; commands=()
    _describe -t commands 'cortex memory clear commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__context_commands] )) ||
_cortex__subcmd__memory__subcmd__context_commands() {
    local commands; commands=()
    _describe -t commands 'cortex memory context commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__help_commands] )) ||
_cortex__subcmd__memory__subcmd__help_commands() {
    local commands; commands=(
'save:Save an observation' \
'search:Search observations' \
'context:Get session context' \
'list:List all observations' \
'clear:Clear all observations' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex memory help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__help__subcmd__clear_commands] )) ||
_cortex__subcmd__memory__subcmd__help__subcmd__clear_commands() {
    local commands; commands=()
    _describe -t commands 'cortex memory help clear commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__help__subcmd__context_commands] )) ||
_cortex__subcmd__memory__subcmd__help__subcmd__context_commands() {
    local commands; commands=()
    _describe -t commands 'cortex memory help context commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__memory__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex memory help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__help__subcmd__list_commands] )) ||
_cortex__subcmd__memory__subcmd__help__subcmd__list_commands() {
    local commands; commands=()
    _describe -t commands 'cortex memory help list commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__help__subcmd__save_commands] )) ||
_cortex__subcmd__memory__subcmd__help__subcmd__save_commands() {
    local commands; commands=()
    _describe -t commands 'cortex memory help save commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__help__subcmd__search_commands] )) ||
_cortex__subcmd__memory__subcmd__help__subcmd__search_commands() {
    local commands; commands=()
    _describe -t commands 'cortex memory help search commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__list_commands] )) ||
_cortex__subcmd__memory__subcmd__list_commands() {
    local commands; commands=()
    _describe -t commands 'cortex memory list commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__save_commands] )) ||
_cortex__subcmd__memory__subcmd__save_commands() {
    local commands; commands=()
    _describe -t commands 'cortex memory save commands' commands "$@"
}
(( $+functions[_cortex__subcmd__memory__subcmd__search_commands] )) ||
_cortex__subcmd__memory__subcmd__search_commands() {
    local commands; commands=()
    _describe -t commands 'cortex memory search commands' commands "$@"
}
(( $+functions[_cortex__subcmd__patterns_commands] )) ||
_cortex__subcmd__patterns_commands() {
    local commands; commands=()
    _describe -t commands 'cortex patterns commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project_commands] )) ||
_cortex__subcmd__project_commands() {
    local commands; commands=(
'list:List all registered projects' \
'add:Add a project to the registry' \
'remove:Remove a project from the registry' \
'set:Set the current active project' \
'current:Get the current active project' \
'branches:List branches for a project' \
'refresh:Refresh Git info for a project' \
'status:Show project indexing freshness/health status' \
'sync:Sync project state\: refresh -> detect switch -> index/queue -> cleanup' \
'policy:Project branch/indexing policy controls' \
'metrics:Show daemon/project metrics snapshot' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex project commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__add_commands] )) ||
_cortex__subcmd__project__subcmd__add_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project add commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__branches_commands] )) ||
_cortex__subcmd__project__subcmd__branches_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project branches commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__current_commands] )) ||
_cortex__subcmd__project__subcmd__current_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project current commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help_commands] )) ||
_cortex__subcmd__project__subcmd__help_commands() {
    local commands; commands=(
'list:List all registered projects' \
'add:Add a project to the registry' \
'remove:Remove a project from the registry' \
'set:Set the current active project' \
'current:Get the current active project' \
'branches:List branches for a project' \
'refresh:Refresh Git info for a project' \
'status:Show project indexing freshness/health status' \
'sync:Sync project state\: refresh -> detect switch -> index/queue -> cleanup' \
'policy:Project branch/indexing policy controls' \
'metrics:Show daemon/project metrics snapshot' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex project help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__add_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__add_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help add commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__branches_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__branches_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help branches commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__current_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__current_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help current commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__list_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__list_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help list commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__metrics_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__metrics_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help metrics commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__policy_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__policy_commands() {
    local commands; commands=(
'show:Show current project policy' \
'set:Update project policy fields' \
    )
    _describe -t commands 'cortex project help policy commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__policy__subcmd__set_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__policy__subcmd__set_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help policy set commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__policy__subcmd__show_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__policy__subcmd__show_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help policy show commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__refresh_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__refresh_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help refresh commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__remove_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__remove_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help remove commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__set_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__set_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help set commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__status_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__help__subcmd__sync_commands] )) ||
_cortex__subcmd__project__subcmd__help__subcmd__sync_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project help sync commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__list_commands] )) ||
_cortex__subcmd__project__subcmd__list_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project list commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__metrics_commands] )) ||
_cortex__subcmd__project__subcmd__metrics_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project metrics commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__policy_commands] )) ||
_cortex__subcmd__project__subcmd__policy_commands() {
    local commands; commands=(
'show:Show current project policy' \
'set:Update project policy fields' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex project policy commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__policy__subcmd__help_commands] )) ||
_cortex__subcmd__project__subcmd__policy__subcmd__help_commands() {
    local commands; commands=(
'show:Show current project policy' \
'set:Update project policy fields' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex project policy help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__policy__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__project__subcmd__policy__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project policy help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__policy__subcmd__help__subcmd__set_commands] )) ||
_cortex__subcmd__project__subcmd__policy__subcmd__help__subcmd__set_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project policy help set commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__policy__subcmd__help__subcmd__show_commands] )) ||
_cortex__subcmd__project__subcmd__policy__subcmd__help__subcmd__show_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project policy help show commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__policy__subcmd__set_commands] )) ||
_cortex__subcmd__project__subcmd__policy__subcmd__set_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project policy set commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__policy__subcmd__show_commands] )) ||
_cortex__subcmd__project__subcmd__policy__subcmd__show_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project policy show commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__refresh_commands] )) ||
_cortex__subcmd__project__subcmd__refresh_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project refresh commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__remove_commands] )) ||
_cortex__subcmd__project__subcmd__remove_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project remove commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__set_commands] )) ||
_cortex__subcmd__project__subcmd__set_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project set commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__status_commands] )) ||
_cortex__subcmd__project__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__project__subcmd__sync_commands] )) ||
_cortex__subcmd__project__subcmd__sync_commands() {
    local commands; commands=()
    _describe -t commands 'cortex project sync commands' commands "$@"
}
(( $+functions[_cortex__subcmd__query_commands] )) ||
_cortex__subcmd__query_commands() {
    local commands; commands=()
    _describe -t commands 'cortex query commands' commands "$@"
}
(( $+functions[_cortex__subcmd__refactor_commands] )) ||
_cortex__subcmd__refactor_commands() {
    local commands; commands=()
    _describe -t commands 'cortex refactor commands' commands "$@"
}
(( $+functions[_cortex__subcmd__savings_commands] )) ||
_cortex__subcmd__savings_commands() {
    local commands; commands=()
    _describe -t commands 'cortex savings commands' commands "$@"
}
(( $+functions[_cortex__subcmd__search_commands] )) ||
_cortex__subcmd__search_commands() {
    local commands; commands=()
    _describe -t commands 'cortex search commands' commands "$@"
}
(( $+functions[_cortex__subcmd__setup_commands] )) ||
_cortex__subcmd__setup_commands() {
    local commands; commands=()
    _describe -t commands 'cortex setup commands' commands "$@"
}
(( $+functions[_cortex__subcmd__signature_commands] )) ||
_cortex__subcmd__signature_commands() {
    local commands; commands=()
    _describe -t commands 'cortex signature commands' commands "$@"
}
(( $+functions[_cortex__subcmd__skeleton_commands] )) ||
_cortex__subcmd__skeleton_commands() {
    local commands; commands=()
    _describe -t commands 'cortex skeleton commands' commands "$@"
}
(( $+functions[_cortex__subcmd__stats_commands] )) ||
_cortex__subcmd__stats_commands() {
    local commands; commands=()
    _describe -t commands 'cortex stats commands' commands "$@"
}
(( $+functions[_cortex__subcmd__test_commands] )) ||
_cortex__subcmd__test_commands() {
    local commands; commands=()
    _describe -t commands 'cortex test commands' commands "$@"
}
(( $+functions[_cortex__subcmd__unwatch_commands] )) ||
_cortex__subcmd__unwatch_commands() {
    local commands; commands=()
    _describe -t commands 'cortex unwatch commands' commands "$@"
}
(( $+functions[_cortex__subcmd__usages_commands] )) ||
_cortex__subcmd__usages_commands() {
    local commands; commands=()
    _describe -t commands 'cortex usages commands' commands "$@"
}
(( $+functions[_cortex__subcmd__vector-index_commands] )) ||
_cortex__subcmd__vector-index_commands() {
    local commands; commands=()
    _describe -t commands 'cortex vector-index commands' commands "$@"
}
(( $+functions[_cortex__subcmd__watch_commands] )) ||
_cortex__subcmd__watch_commands() {
    local commands; commands=()
    _describe -t commands 'cortex watch commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace_commands] )) ||
_cortex__subcmd__workspace_commands() {
    local commands; commands=(
'bootstrap:Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc' \
'update:Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors' \
'status:Report detected editors and installed MCP/skills/rules surface' \
'pack:Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex workspace commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__bootstrap_commands] )) ||
_cortex__subcmd__workspace__subcmd__bootstrap_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace bootstrap commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__help_commands] )) ||
_cortex__subcmd__workspace__subcmd__help_commands() {
    local commands; commands=(
'bootstrap:Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc' \
'update:Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors' \
'status:Report detected editors and installed MCP/skills/rules surface' \
'pack:Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex workspace help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__help__subcmd__bootstrap_commands] )) ||
_cortex__subcmd__workspace__subcmd__help__subcmd__bootstrap_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace help bootstrap commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__workspace__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__help__subcmd__pack_commands] )) ||
_cortex__subcmd__workspace__subcmd__help__subcmd__pack_commands() {
    local commands; commands=(
'status:Show embedded pack version, hash, cache path, and resolved disk source' \
'extract:Extract embedded pack to XDG cache (or --dir); use --force to rewrite' \
'path:Print resolved pack root (materializes embedded pack if needed)' \
    )
    _describe -t commands 'cortex workspace help pack commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__help__subcmd__pack__subcmd__extract_commands] )) ||
_cortex__subcmd__workspace__subcmd__help__subcmd__pack__subcmd__extract_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace help pack extract commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__help__subcmd__pack__subcmd__path_commands] )) ||
_cortex__subcmd__workspace__subcmd__help__subcmd__pack__subcmd__path_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace help pack path commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__help__subcmd__pack__subcmd__status_commands] )) ||
_cortex__subcmd__workspace__subcmd__help__subcmd__pack__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace help pack status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__help__subcmd__status_commands] )) ||
_cortex__subcmd__workspace__subcmd__help__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace help status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__help__subcmd__update_commands] )) ||
_cortex__subcmd__workspace__subcmd__help__subcmd__update_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace help update commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__pack_commands] )) ||
_cortex__subcmd__workspace__subcmd__pack_commands() {
    local commands; commands=(
'status:Show embedded pack version, hash, cache path, and resolved disk source' \
'extract:Extract embedded pack to XDG cache (or --dir); use --force to rewrite' \
'path:Print resolved pack root (materializes embedded pack if needed)' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex workspace pack commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__pack__subcmd__extract_commands] )) ||
_cortex__subcmd__workspace__subcmd__pack__subcmd__extract_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace pack extract commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__pack__subcmd__help_commands] )) ||
_cortex__subcmd__workspace__subcmd__pack__subcmd__help_commands() {
    local commands; commands=(
'status:Show embedded pack version, hash, cache path, and resolved disk source' \
'extract:Extract embedded pack to XDG cache (or --dir); use --force to rewrite' \
'path:Print resolved pack root (materializes embedded pack if needed)' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'cortex workspace pack help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__pack__subcmd__help__subcmd__extract_commands] )) ||
_cortex__subcmd__workspace__subcmd__pack__subcmd__help__subcmd__extract_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace pack help extract commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__pack__subcmd__help__subcmd__help_commands] )) ||
_cortex__subcmd__workspace__subcmd__pack__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace pack help help commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__pack__subcmd__help__subcmd__path_commands] )) ||
_cortex__subcmd__workspace__subcmd__pack__subcmd__help__subcmd__path_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace pack help path commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__pack__subcmd__help__subcmd__status_commands] )) ||
_cortex__subcmd__workspace__subcmd__pack__subcmd__help__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace pack help status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__pack__subcmd__path_commands] )) ||
_cortex__subcmd__workspace__subcmd__pack__subcmd__path_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace pack path commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__pack__subcmd__status_commands] )) ||
_cortex__subcmd__workspace__subcmd__pack__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace pack status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__status_commands] )) ||
_cortex__subcmd__workspace__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace status commands' commands "$@"
}
(( $+functions[_cortex__subcmd__workspace__subcmd__update_commands] )) ||
_cortex__subcmd__workspace__subcmd__update_commands() {
    local commands; commands=()
    _describe -t commands 'cortex workspace update commands' commands "$@"
}

if [ "$funcstack[1]" = "_cortex" ]; then
    _cortex "$@"
else
    compdef _cortex cortex
fi
