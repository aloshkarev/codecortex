# 7. Deployment View

The Deployment View describes the physical and logical infrastructure environment of CodeCortex. It specifies how software building blocks (crates, binaries, databases, process boundaries) map onto physical/virtual host environments, container setups, Nix flakes, binary packaging channels, and configuration environments.

---

## 7.1 Section 7.1: Infrastructure & Topology

### 7.1.1 Overview & System Deployment Diagram
CodeCortex supports a hybrid deployment model ranging from lightweight local CLI/MCP developer environments to headless, containerized production agent runners. The platform decouples persistent graph and vector database backends from transient CLI and daemon execution processes.

The following Mermaid `graph TD` diagram illustrates the Level 1 Infrastructure & Deployment Topology across client hosts, execution nodes, embedded storage engines, containerized databases, and external API providers:

```mermaid
graph TD
    subgraph Client Application Hosts
        IDE[IDE Extensions / AI Assistant UI<br/>Cursor, Grok, ZED, Claude Desktop]
        AGY[Antigravity / AGY Multi-Agent Host]
    end

    subgraph Host Workstation / Production Agent Node
        subgraph CodeCortex Process Runtime
            CLI[cortex-cli Binary Executable<br/>cortex]
            MCP[cortex-mcp Server Process<br/>stdio / HTTP / SSE]
            A2A[cortex-a2a Multi-Agent Hub<br/>HTTP:8080 / gRPC:9090]
        end

        subgraph Embedded Storage Engines
            LANCE[LanceDB Vector Engine<br/>CORTEX_VECTOR_STORE_PATH: ./.cortex/vectors.lance]
            SLED[Sled KV Hash & Task Store<br/>Hashes: ./.cortex/hashes.db<br/>Tasks: ./.cortex/a2a_tasks.db]
        end

        subgraph Docker Containerized Services
            FALKOR[FalkorDB / Redis Graph Container<br/>codecortex-falkordb<br/>CORTEX_FALKORDB_URI: redis://127.0.0.1:6380]
        end
    end

    subgraph External Cloud & Local Model Services
        OAI[OpenAI Embeddings API<br/>OPENAI_API_KEY]
        OLLAMA[Ollama Local Embedding Host<br/>CORTEX_OLLAMA_BASE_URL: http://127.0.0.1:11434]
    end

    %% Client Communication
    IDE -->|MCP JSON-RPC over stdio / HTTP| MCP
    AGY -->|A2A Protocol / HTTP SSE| A2A

    %% Process Internal Execution
    CLI -->|In-Process Execution| MCP
    CLI -->|In-Process Execution| A2A
    MCP -->|Columnar Vector Queries| LANCE
    MCP -->|Sled Key-Value Lookups| SLED
    A2A -->|Task State Persistence| SLED

    %% Database & External Service Connections
    MCP -->|Cypher over RESP Socket<br/>redis://127.0.0.1:6380| FALKOR
    CLI -->|Cypher over RESP Socket<br/>redis://127.0.0.1:6380| FALKOR
    MCP -->|HTTPS REST Embeddings| OAI
    MCP -->|Local HTTP Embeddings| OLLAMA
```

### 7.1.2 Binary Components & Storage Tier
- **Binary Components**:
  - `cortex-cli` (`cortex`): Umbrella CLI binary supporting subcommands `index`, `search`, `mcp`, and `daemon`.
  - `cortex-mcp`: Embedded MCP server process providing stdio and HTTP streamable JSON-RPC transports.
  - `a2a-role-client`: Standalone binary for A2A multi-agent role execution (`crates/cortex-a2a/src/bin/a2a-role-client.rs`).
- **Backend Storage Engines**:
  - **FalkorDB Graph Store**: Containerized Redis module exposing port `6380:6379` for Cypher graph queries.
  - **LanceDB Vector Store**: Embedded columnar Apache Arrow vector database stored at `.cortex/vectors.lance`.
  - **Sled DB Key-Value Store**: Embedded lock-free B+ tree storing file hash watermarks (`hashes.db`) and A2A task records (`a2a_tasks.db`).

### 7.1.3 Environment Variables Configuration Matrix
Runtime parameters are configured via environment variables or loaded from configuration manifests ([`CortexConfig`](../../crates/cortex-core/src/config.rs)):

| Environment Variable | Default Value | Description / Scope |
|----------------------|---------------|---------------------|
| `CORTEX_FALKORDB_URI` | `redis://127.0.0.1:6380` | Network URI for FalkorDB Redis graph engine connection. |
| `CORTEX_VECTOR_STORE_PATH` | `./.cortex/vectors.lance` | File system path for embedded LanceDB vector store tables. |
| `CORTEX_OLLAMA_BASE_URL` | `http://127.0.0.1:11434` | Base URL endpoint for local Ollama vector embedding service. |
| `CORTEX_INDEX_PROFILE` | `highspeed` | Active indexer profile (`highspeed` or `conservative`). |
| `CORTEX_LOG` / `RUST_LOG` | `info` | Controls log verbosity filter (`trace`, `debug`, `info`, `warn`, `error`). |
| `OPENAI_API_KEY` | *None* | API key for OpenAI text vector embedding services. |
| `CORTEX_AGENT_PACK` | *None* | Path override for agent pack directory (`plugin/codecortex` or share layout). |
| `CORTEX_MCP_AUDIT_LOG` | *None* | Path for newline-delimited JSON MCP tool invocation audit log file. |

### 7.1.4 Level 2 Component Deployment Mapping

```mermaid
graph TD
    subgraph Host File System Directory Layout
        BIN["/usr/local/bin/cortex (or ~/.cargo/bin/cortex)"]
        SHARE["$PREFIX/share/codecortex-agent-pack/"]
        CONFIG["~/.cortex/config.toml"]
        WORKSPACE["$WORKSPACE_ROOT/.cortex/"]
        
        subgraph Workspace Storage Artifacts
            HASHES["$WORKSPACE_ROOT/.cortex/hashes.db (Sled DB)"]
            VECTORS["$WORKSPACE_ROOT/.cortex/vectors.lance (LanceDB)"]
            A2ADB["$WORKSPACE_ROOT/.cortex/a2a_tasks.db (Sled DB)"]
        end
    end

    subgraph "Binary Distribution Artifact (cortex-cli)"
        CORE_LIB[cortex-core]
        PARSE_LIB[cortex-parser]
        GRAPH_LIB[cortex-graph]
        VEC_LIB[cortex-vector]
        IDX_LIB[cortex-indexer]
        ANZ_LIB[cortex-analyzer]
        MCP_LIB[cortex-mcp]
        A2A_LIB[cortex-a2a]
        CLI_MAIN[cortex-cli main.rs]
        
        CLI_MAIN --> CORE_LIB
        CLI_MAIN --> PARSE_LIB
        CLI_MAIN --> GRAPH_LIB
        CLI_MAIN --> VEC_LIB
        CLI_MAIN --> IDX_LIB
        CLI_MAIN --> ANZ_LIB
        CLI_MAIN --> MCP_LIB
        CLI_MAIN --> A2A_LIB
    end

    subgraph "Container Runtime Environment (Docker Compose)"
        DOCKER_CONTAINER["codecortex-falkordb"]
        REDIS_MODULE["falkordb.so Redis Module"]
        DOCKER_CONTAINER --> REDIS_MODULE
    end

    BIN --- CLI_MAIN
    CLI_MAIN -->|Embeds via rust-embed| SHARE
    CLI_MAIN -->|Reads Configuration| CONFIG
    CLI_MAIN -->|Manages Workspace Data| WORKSPACE
    GRAPH_LIB -->|RESP Protocol / Port 6380| DOCKER_CONTAINER
    VEC_LIB -->|Arrow Columnar Files| VECTORS
    IDX_LIB -->|Sled Key-Value I/O| HASHES
    A2A_LIB -->|Sled Key-Value I/O| A2ADB
```

---

## 7.2 Section 7.2: Binary Distribution & Compilation

### 7.2.1 Workspace Crate Build Targets
CodeCortex compiles down to a single monolithic executable binary target [`cortex-cli`](../../crates/cortex-cli) (installed as `cortex`), along with secondary binary [`a2a-role-client`](../../crates/cortex-a2a/src/bin/a2a-role-client.rs) and 12 workspace library crates:

- **Primary Binary Target**: `cortex-cli` -> output executable `cortex` (installed to `$out/bin/cortex` with symlink `$out/bin/cortex-cli`).
- **Role Client Binary Target**: `a2a-role-client` -> output executable `a2a-role-client` (`crates/cortex-a2a/src/bin/a2a-role-client.rs`).
- **Embedded Agent Pack**: Prompts, skills, and sitemaps in `share/codecortex-agent-pack` are embedded into the binary at compile time via `rust-embed`.
- **Shell Completions**: Automated generation script outputs completion definitions under [`completions/`](../../completions):
  - Bash: `completions/cortex.bash`
  - Zsh: `completions/cortex.zsh`
  - Fish: `completions/cortex.fish`
  - Elvish: `completions/cortex.elv`
  - PowerShell: `completions/cortex.ps1`

### 7.2.2 Cargo Profile Optimizations (`release`)
The workspace root [`Cargo.toml`](../../Cargo.toml) configures production build optimizations:

```toml
[profile.dev]
incremental = false

[profile.release]
incremental = false
opt-level = 3
lto = "thin"
codegen-units = 1
strip = "symbols"
```

- **`incremental = false`**: Disables incremental compilation for reproducible release builds.
- **`opt-level = 3`**: Activates maximum LLVM optimization passes across all workspace crates.
- **`lto = "thin"`**: Enables Thin Link-Time Optimization (LTO) for cross-crate optimization with balanced compile times.
- **`codegen-units = 1`**: Eliminates parallel codegen boundaries to maximize global optimization quality.
- **`strip = "symbols"`**: Strips symbol table information from the compiled binary executables to reduce binary footprint.

---

## 7.3 Section 7.3: Docker Containerization

### 7.3.1 Multi-Container Architecture & `docker-compose.yml`
CodeCortex orchestrates FalkorDB graph storage using [`docker-compose.yml`](../../docker-compose.yml) in the repository root:

```yaml
services:
  falkordb:
    image: falkordb/falkordb:latest
    container_name: codecortex-falkordb
    ports:
      - "6380:6379"
```

- **Image**: `falkordb/falkordb:latest` (provides Redis graph module with Cypher execution).
- **Container Name**: `codecortex-falkordb`.
- **Port Mapping**: `6380:6379` exposes host port 6380 to avoid conflicts with default Redis instances running on 6379.
- **Storage Tier Integration**:
  - **FalkorDB**: Graph nodes and edges stored in Redis memory and persisted to disk.
  - **LanceDB**: Local embedded vector store (`.cortex/vectors.lance`).
  - **CodeCortex Daemon**: Background watcher and worker daemon started via `cortex daemon start`.

### 7.3.2 Reference Multi-Stage Dockerfile Spec
While FalkorDB service orchestration relies on [`docker-compose.yml`](../../docker-compose.yml) (mapping host port 6380 to container port 6379), headless agent runner deployments can utilize the following reference multi-stage Docker container specification:

```dockerfile
# Stage 1: Build Environment using Nix
FROM nixos/nix:latest AS builder
WORKDIR /app
COPY . .
RUN nix build .#default --extra-experimental-features "nix-command flakes"

# Stage 2: Production Minimal Runtime
FROM debian:bookworm-slim AS runner
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    libclang1 \
    curl \
    docker-compose \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/result/bin/cortex /usr/local/bin/cortex
COPY --from=builder /app/docker-compose.yml /etc/codecortex/docker-compose.yml

EXPOSE 8080 9090
ENTRYPOINT ["/usr/local/bin/cortex"]
CMD ["mcp", "serve"]
```

---

## 7.4 Section 7.4: Nix Flake Reproducible Environment

### 7.4.1 Flake Architecture & Derivation Specifications
The repository provides reproducible builds and development environments via [`flake.nix`](../../flake.nix):

- **Inputs**:
  - `nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable"`
  - `flake-utils.url = "github:numtide/flake-utils"`
- **Toolchain Derivation**: `rustPlatform.buildRustPackage` building `cortex-cli` (v1.2.0, Rust edition 2024).
- **Native Build Inputs** (`commonNativeBuildInputs`):
  - `pkgs.pkg-config`: Library detection.
  - `pkgs.cmake`: Native C++ build dependency.
  - `pkgs.protobuf`: Protocol Buffer compiler (`protoc`) for gRPC schemas.
  - `pkgs.clang`: Compiler infrastructure for `cortex-clang`.
- **Build Inputs** (`commonBuildInputs`):
  - `pkgs.openssl`: OpenSSL 3.0 runtime dynamic libraries.
  - `pkgs.libiconv`: Character conversion library (Darwin/macOS requirement).

### 7.4.2 Darwin macOS Sandbox Workaround
During pure Nix sandbox builds on macOS, build scripts in `rsmgclient` attempt to locate MacPorts (`port`) or Homebrew (`brew`). [`flake.nix`](../../flake.nix) injects a mock `.nix-fake-port` executable into `PATH` during `preConfigure`:

```bash
mkdir -p .nix-fake-port/bin
cat > .nix-fake-port/bin/port <<'EOF'
#!/usr/bin/env sh
if [ "$1" = "installed" ] && [ "$2" = "openssl" ]; then
  echo "  openssl @3.0.0_0 (active)"
  exit 0
fi
exit 0
EOF
chmod +x .nix-fake-port/bin/port
```

### 7.4.3 Automated Nix Flake Quality Check Suite
[`flake.nix`](../../flake.nix) defines six automated quality checks runnable via `nix flake check`:

| Check Name | Execution Command | Validation Objective |
|------------|-------------------|----------------------|
| `format` | `cargo fmt --all -- --check` | Enforces workspace formatting standards. |
| `lint` | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Zero-warning static lint gate across all crates. |
| `tests` | `cargo test --workspace --locked` | Workspace unit, integration, and doc test verification. |
| `mcpToolSurfaceGuard` | `cargo test -p cortex-mcp --test tool_surface_matrix -- --nocapture` | Validates MCP tool parameter schemas and contract envelopes. |
| `integrationFixtureGuard` | `cargo test -p cortex-cli --test language_matrix_integration fixtures_are_complete_and_pinned -- --nocapture` | Verifies polyglot integration fixtures are complete and pinned. |
| `cortexCliMinimal` | `cargo check -p cortex-cli --no-default-features --locked` | Verifies minimal feature compilation without default flags. |

---

## 7.5 Section 7.5: Resource Requirements & Quality Attributes

### 7.5.1 Codebase Sizing & Resource Footprint Scale Matrix
Resource requirements scale based on repository size, file count, and line count:

| Codebase Sizing | Lines of Code (LOC) | CPU Cores | System RAM (RSS) | Disk Storage (FalkorDB + LanceDB + Sled) |
|-----------------|---------------------|-----------|------------------|-----------------------------------------|
| **Small** | < 10,000 LOC | 2 Physical Cores | 256 MB – 512 MB | ~ 50 MB – 100 MB |
| **Medium** | 10,000 – 100,000 LOC | 4 Physical Cores | 1 GB – 2 GB | ~ 200 MB – 1 GB |
| **Large** | 100,000 – 1,000,000 LOC | 8 – 16 Physical Cores | 4 GB – 8 GB | ~ 2 GB – 10 GB (NVMe SSD recommended) |
| **Massive** | > 1,000,000 LOC | 16 – 32+ Cores | 16 GB – 32 GB | ~ 20 GB – 50+ GB (NVMe SSD required) |

### 7.5.2 Operating System & Hardware Specifications
- **Supported Operating Systems**:
  - Linux: Ubuntu 22.04+, Debian 12+, RHEL 9+, Arch Linux, NixOS (x86_64, aarch64).
  - macOS: macOS 12 (Monterey) or newer (x86_64, Apple Silicon M1/M2/M3/M4).
- **Hardware Footprint**:
  - **CPU**: Multi-core x86_64 or ARM64. Rayon thread pool utilizes available cores (`default_indexer_parse_threads`).
  - **RAM**: 256 MB baseline; 1–4 GB peak during parallel parsing and UNWIND graph batching.
  - **Disk**: NVMe SSD storage recommended for LanceDB vector I/O and Sled hash cache writes.

### 7.5.3 Operational Quality Matrix across Deployment Tiers

| Quality Attribute | Local Developer Environment | CI/CD Pipeline Environment | Production Server / Agent Runner |
|-------------------|----------------------------|----------------------------|---------------------------------|
| **Deployment Mode** | Interactive CLI / Local MCP Server | Non-interactive runner (`nix check`) | Continuous Daemon (`mcp serve` / `a2a hub`) |
| **Indexing Strategy** | Incremental (`skip_if_current=true`) | Ephemeral full index, locked hash check | Continuous watcher daemon (`cortex-watcher`) |
| **Concurrency** | Rayon pool bounded to CPU count | Bounded CI worker thread allocation | Max hardware parallelization |
| **Database Lifecycle** | Local FalkorDB container | Ephemeral Docker container | Dedicated persistent FalkorDB instance |
| **Embedding Host** | Ollama local embeddings or OpenAI API | Mock static embedder (`StaticEmbedder`) | High-throughput OpenAI batch embedding pipeline |
| **Observability** | Terminal formatting (`RUST_LOG=info`) | Structured JSON logs | OpenTelemetry tracing and structured logs |
| **Security Isolation** | User filesystem permissions | Strict Nix sandbox isolation | Isolated Docker container with read-only root |
