# Installation

This guide covers a practical FalkorDB-first setup for CodeCortex on macOS and Ubuntu/Debian.

## Requirements

- Nix (flakes enabled, preferred) or Rust stable (Cargo fallback)
- Git
- Docker (recommended for FalkorDB)

Optional:

- Ollama or OpenAI API key for vector embeddings

## Build and install

```bash
git clone https://github.com/aloshkarev/codecortex.git
cd codecortex
nix build .#cortex
```

For a guided install with dependency checks and retries:

```bash
./install.sh
```

For local development bootstrap:

```bash
./quickstart.sh
```

Binary:

- Nix build output: `result/bin/cortex`
- Cargo fallback output: `target/release/cortex-cli`

Install as `cortex`:

```bash
mkdir -p ~/.local/bin
cp result/bin/cortex ~/.local/bin/cortex
chmod +x ~/.local/bin/cortex
```

Cargo fallback:

```bash
cargo build --release -p cortex-cli
cp target/release/cortex-cli ~/.local/bin/cortex
chmod +x ~/.local/bin/cortex
```

Add to `PATH`:

```bash
# zsh
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc

# bash
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

## Start FalkorDB

Docker (recommended):

```bash
docker run -d --name codecortex-falkordb -p 6379:6379 falkordb/falkordb:latest
```

Or use the repo compose file:

```bash
docker compose up -d falkordb
```

## Configure CodeCortex

```bash
mkdir -p ~/.cortex
cat > ~/.cortex/config.toml <<'CFG'
# FalkorDB (no backend_type key)
falkordb_uri = "falkor://127.0.0.1:6379"
falkordb_graph = "codecortex"
falkordb_password = ""
indexing_profile = "highspeed"
max_batch_size = 4096
falkordb_unwind_batch_max = 4096
falkordb_write_pool_size = 4
CFG
```

See [FALKORDB.md](FALKORDB.md) for tuning (`falkordb_write_pool_size`, `falkordb_unwind_batch_max`, indexing profiles).

## Verify

```bash
cortex --version
cortex doctor
cortex mcp tools
```

## Agent pack (skills, agents, hooks, rules)

The `cortex` binary **embeds** the CodeCortex agent pack at compile time
(`share/codecortex-agent-pack`). On first bootstrap it extracts to
`~/.local/share/codecortex/agent-pack` (or `$XDG_DATA_HOME/codecortex/agent-pack`).

No source checkout or `CORTEX_AGENT_PACK` is required for a normal install.

```bash
# Inspect embedded pack / cache
cortex workspace pack status
cortex workspace pack extract   # optional force materialize

# Install skills, subagents, hooks, rules + MCP into a project
cd /path/to/repo
cortex workspace bootstrap --targets cursor,grok,hermes,codex,gemini,claude
```

Resolution order when installing:

1. `--pack` / `CORTEX_AGENT_PACK`
2. Walk-up `plugin/codecortex` (dev checkout)
3. Share tree next to the binary (optional packaging layout)
4. XDG cache if it matches this binary
5. Extract embedded pack into the XDG cache

See [INTEGRATION.md](INTEGRATION.md) for editor-specific details and MCP tools
(`manage_codecortex`, `workspace_setup`).

## First run

```bash
cortex index /path/to/repo --force
cortex find name main
cortex analyze callers authenticate
cortex workspace bootstrap --targets cursor,grok
```

## Integration clients

MCP client setup examples:

- `docs/INTEGRATION.md`

## Troubleshooting

### `cortex: command not found`

- confirm `~/.local/bin` is on `PATH`
- restart shell or source shell profile

### cannot connect to FalkorDB

- check container is up: `docker ps`
- confirm port `6379` is reachable
- run `cortex doctor`

### parser/toolchain build errors

```bash
# macOS
xcode-select --install

# Ubuntu/Debian
sudo apt update && sudo apt install -y build-essential
```

## Update

```bash
git pull
nix build .#cortex
cp result/bin/cortex ~/.local/bin/cortex
```

## Uninstall

```bash
rm -f ~/.local/bin/cortex
rm -rf ~/.cortex
docker rm -f codecortex-falkordb
```
