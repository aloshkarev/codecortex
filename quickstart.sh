#!/usr/bin/env bash
#
# CodeCortex Quickstart Script
# One-command setup for development and testing
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/aloshkarev/codecortex/main/quickstart.sh | bash
#
# For non-interactive setup (uses defaults):
#   curl -fsSL https://raw.githubusercontent.com/aloshkarev/codecortex/main/quickstart.sh | bash -s -- --non-interactive
#

set -euo pipefail

REPO_URL="https://github.com/aloshkarev/codecortex"
INSTALL_DIR="${HOME}/.cortex"
REPO_DIR=""
NON_INTERACTIVE=false
PREFER_NIX=true

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m'

log_info() { echo -e "${BLUE}[INFO]${NC} $1"; }
log_success() { echo -e "${GREEN}[OK]${NC} $1"; }
log_warning() { echo -e "${YELLOW}[WARN]${NC} $1"; }
log_error() { echo -e "${RED}[ERR]${NC} $1"; }

command_exists() { command -v "$1" &>/dev/null; }

run_with_retry() {
    local retries=${1:-3}
    shift
    local attempt=1
    local delay=2
    while true; do
        if "$@"; then
            return 0
        fi
        if [ "$attempt" -ge "$retries" ]; then
            return 1
        fi
        log_warning "Command failed (attempt ${attempt}/${retries}), retrying in ${delay}s: $*"
        sleep "$delay"
        attempt=$((attempt + 1))
        delay=$((delay * 2))
    done
}

detect_package_manager() {
    if command_exists brew; then
        echo "brew"
    elif command_exists apt-get; then
        echo "apt"
    elif command_exists dnf; then
        echo "dnf"
    elif command_exists yum; then
        echo "yum"
    else
        echo "unknown"
    fi
}

install_build_dependencies() {
    local pm
    pm=$(detect_package_manager)
    case "$pm" in
        brew)
            run_with_retry 3 brew update
            run_with_retry 3 brew install protobuf openssl@3 pkg-config cmake llvm
            ;;
        apt)
            run_with_retry 3 sudo apt-get update
            run_with_retry 3 sudo apt-get install -y \
                protobuf-compiler libssl-dev pkg-config build-essential cmake clang libclang-dev
            ;;
        dnf)
            run_with_retry 3 sudo dnf install -y \
                protobuf-compiler openssl-devel pkgconf-pkg-config gcc gcc-c++ make cmake clang clang-devel
            ;;
        yum)
            run_with_retry 3 sudo yum install -y \
                protobuf-compiler openssl-devel pkgconfig gcc gcc-c++ make cmake clang
            ;;
        *)
            return 1
            ;;
    esac
}

confirm_or_default_yes() {
    local prompt="$1"
    if [ "$NON_INTERACTIVE" = true ] || [ ! -t 0 ]; then
        return 0
    fi
    read -rp "$prompt [Y/n]: " response
    response=${response:-Y}
    [[ "$response" =~ ^[Yy]$ ]]
}

verify_build_prereqs() {
    local missing=()
    for dep in git curl tar cargo rustc protoc pkg-config cmake make; do
        if ! command_exists "$dep"; then
            missing+=("$dep")
        fi
    done
    if ! command_exists cc && ! command_exists gcc && ! command_exists clang; then
        missing+=("cc")
    fi
    if ! command_exists c++ && ! command_exists g++ && ! command_exists clang++; then
        missing+=("c++")
    fi
    if ! command_exists clang; then
        missing+=("clang")
    fi
    if command_exists pkg-config && ! pkg-config --exists openssl 2>/dev/null; then
        missing+=("openssl")
    fi

    if [ ${#missing[@]} -eq 0 ]; then
        log_success "Build preflight passed (toolchain + native deps)"
        return 0
    fi

    log_warning "Missing build dependencies: ${missing[*]}"
    local pm
    pm=$(detect_package_manager)
    if [ "$pm" = "unknown" ]; then
        log_error "Unsupported package manager; install missing deps manually and re-run."
        return 1
    fi

    if confirm_or_default_yes "Install missing build dependencies automatically?"; then
        install_build_dependencies
    else
        log_error "Cannot continue without required build dependencies"
        return 1
    fi

    # Re-verify
    verify_build_prereqs_final
}

verify_build_prereqs_final() {
    for dep in cargo rustc protoc pkg-config cmake make; do
        if ! command_exists "$dep"; then
            log_error "Missing dependency after attempted installation: ${dep}"
            return 1
        fi
    done
    if command_exists pkg-config && ! pkg-config --exists openssl 2>/dev/null; then
        log_error "OpenSSL development package not detected via pkg-config"
        return 1
    fi
    return 0
}

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --non-interactive|-y)
            NON_INTERACTIVE=true
            shift
            ;;
        --no-nix)
            PREFER_NIX=false
            shift
            ;;
        *)
            log_warning "Unknown argument: $1"
            shift
            ;;
    esac
done

get_os() {
    case "$(uname -s)" in
        Darwin*) echo "macos" ;;
        Linux*)  echo "linux" ;;
        *)       echo "unknown" ;;
    esac
}

check_port() {
    local port=$1
    if command_exists lsof; then
        lsof -i :$port &>/dev/null
    elif command_exists ss; then
        ss -ln | grep -q ":$port "
    elif command_exists netstat; then
        netstat -an | grep -q ":$port "
    else
        return 1  # Can't check, assume available
    fi
}

find_available_port() {
    local start_port=$1
    local max_attempts=${2:-10}

    for port in $(seq $start_port $((start_port + max_attempts - 1))); do
        if ! check_port $port; then
            echo $port
            return 0
        fi
    done
    echo $start_port
}

echo ""
echo -e "${CYAN}╔════════════════════════════════════════════════════════════════════════╗${NC}"
echo -e "${CYAN}║                     CodeCortex Quickstart                              ║${NC}"
echo -e "${CYAN}╚════════════════════════════════════════════════════════════════════════╝${NC}"
echo ""

# Step 1: Clone repository if needed
if [ ! -f "Cargo.toml" ]; then
    log_info "Cloning CodeCortex repository..."
    REPO_DIR="${INSTALL_DIR}/repo"
    mkdir -p "$INSTALL_DIR"

    if [ -d "$REPO_DIR" ]; then
        log_info "Updating existing repository..."
        cd "$REPO_DIR"
        run_with_retry 3 git pull --ff-only
    else
        log_info "Cloning fresh repository..."
        run_with_retry 3 git clone "$REPO_URL" "$REPO_DIR"
        cd "$REPO_DIR"
    fi
else
    REPO_DIR="$(pwd)"
    log_info "Running from existing repository: $REPO_DIR"
fi

# Step 2: Check dependencies
log_info "Checking dependencies..."

USE_NIX=false
if [ "$PREFER_NIX" = true ] && command_exists nix; then
    USE_NIX=true
    log_success "Nix found - will use flake build path"
fi

if [ "$USE_NIX" = false ]; then
    # Check Rust
    if ! command_exists cargo; then
        log_info "Installing Rust..."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        source "${HOME}/.cargo/env" 2>/dev/null || true
        export PATH="${HOME}/.cargo/bin:${PATH}"
    fi
    log_success "Rust: $(rustc --version)"
    verify_build_prereqs
fi

# Check Docker (optional but recommended)
if command_exists docker; then
    if docker info &>/dev/null; then
        log_success "Docker: available and running"
    else
        log_warning "Docker: installed but not running"
    fi
else
    log_warning "Docker: not installed (required for FalkorDB)"
fi

# Check Ollama (optional)
if command_exists ollama; then
    if curl -s http://127.0.0.1:11434/api/tags &>/dev/null; then
        log_success "Ollama: available and running"
    else
        log_info "Ollama: installed but not running"
    fi
else
    log_info "Ollama: not installed (optional, for local embeddings)"
fi

# Step 3: Build
if [ "$USE_NIX" = true ]; then
    log_info "Building CodeCortex with Nix (this may take a few minutes)..."
    run_with_retry 2 nix build .#cortex
else
    log_info "Building CodeCortex (CLI only, non-incremental, temp target to avoid >20GB bloat)..."
    # Use throwaway CARGO_TARGET_DIR so installer/quickstart never leaves huge target/ in the tree
    QS_TARGET_DIR="${TMPDIR:-/tmp}/cortex-quickstart-build-$$"
    mkdir -p "$QS_TARGET_DIR"
    if ! CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$QS_TARGET_DIR" run_with_retry 2 cargo build -p cortex-cli --release --locked; then
        log_warning "Locked build failed; retrying without --locked"
        CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$QS_TARGET_DIR" run_with_retry 2 cargo build -p cortex-cli --release
    fi
fi
log_success "Build complete"

# Step 4: Install binary
BIN_DIR="${HOME}/.local/bin"
mkdir -p "$BIN_DIR"

if [ "$USE_NIX" = true ]; then
    if [ ! -f result/bin/cortex ]; then
        log_error "Build completed but result/bin/cortex is missing"
        exit 1
    fi
    cp result/bin/cortex "${BIN_DIR}/cortex"
else
    QS_TARGET_DIR="${TMPDIR:-/tmp}/cortex-quickstart-build-$$"
    built_bin="$QS_TARGET_DIR/release/cortex-cli"
    if [ ! -f "$built_bin" ]; then
        # Fallback if the temp dir var was reset; try the repo-local (should be empty for clean runs)
        built_bin="target/release/cortex-cli"
    fi
    if [ ! -f "$built_bin" ]; then
        log_error "Build completed but cortex-cli not found at expected temp or target location"
        exit 1
    fi
    cp "$built_bin" "${BIN_DIR}/cortex"
    # Clean the temp build dir immediately (smart hygiene)
    rm -rf "$QS_TARGET_DIR" 2>/dev/null || true
fi
chmod +x "${BIN_DIR}/cortex"

if [[ "$(uname -s)" == "Darwin" ]]; then
    log_info "Applying macOS ad-hoc code signature to cortex binary..."
    codesign --force --sign - "${BIN_DIR}/cortex"
    codesign --verify --verbose=4 "${BIN_DIR}/cortex"
    PATH="${BIN_DIR}:${PATH}" cortex --version
fi

# Add to PATH
ORIGINAL_PATH="${PATH}"
export PATH="${BIN_DIR}:${PATH}"

SHELL_RC=""
case "${SHELL:-/bin/bash}" in
    */zsh)  SHELL_RC="${HOME}/.zshrc" ;;
    */bash) SHELL_RC="${HOME}/.bashrc" ;;
    *)      SHELL_RC="${HOME}/.profile" ;;
esac

if [[ ":$ORIGINAL_PATH:" != *":${BIN_DIR}:"* ]]; then
    echo "export PATH=\"\${PATH}:${BIN_DIR}\"" >> "$SHELL_RC"
    log_info "Added ${BIN_DIR} to PATH in ${SHELL_RC}"
fi

log_success "Binary installed: ${BIN_DIR}/cortex"

# Step 5: Setup FalkorDB (Docker)
CONTAINER_NAME="codecortex-falkordb"
FALKORDB_PORT=6379

log_info "Setting up FalkorDB..."

if command_exists docker; then
    if ! docker info &>/dev/null; then
        log_warning "Docker not running. Please start Docker and run:"
        echo "  docker run -d --name ${CONTAINER_NAME} -p ${FALKORDB_PORT}:6379 falkordb/falkordb:latest"
    else
        EXISTING_CONTAINER=""
        if docker ps -a --format '{{.Names}}' | grep -q "^${CONTAINER_NAME}$"; then
            EXISTING_CONTAINER="${CONTAINER_NAME}"
        fi

        if [ -n "$EXISTING_CONTAINER" ]; then
            FALKORDB_PORT=$(docker port "$EXISTING_CONTAINER" 6379 2>/dev/null | cut -d: -f2 || echo "6379")

            if ! docker ps --format '{{.Names}}' | grep -q "^${EXISTING_CONTAINER}$"; then
                docker start "$EXISTING_CONTAINER"
                sleep 2
            fi
            log_success "FalkorDB container running on port ${FALKORDB_PORT}"
        else
            if check_port 6379; then
                log_info "Port 6379 is in use, finding available port..."
                FALKORDB_PORT=$(find_available_port 6380 10)
            fi

            run_with_retry 3 docker pull falkordb/falkordb:latest
            run_with_retry 2 docker run -d \
                --name "${CONTAINER_NAME}" \
                -p "${FALKORDB_PORT}:6379" \
                -v codecortex-falkordb:/data \
                falkordb/falkordb:latest
            sleep 2
            log_success "FalkorDB container started on port ${FALKORDB_PORT}"
        fi
    fi
else
    log_warning "Docker not found. Install Docker to use FalkorDB, or connect to an existing instance."
    log_info "You will need to configure FalkorDB manually."
fi

# Step 6: Create configuration
mkdir -p "${HOME}/.cortex"

# Determine vector store path
VECTOR_PATH="${HOME}/.cortex/vectors"

# Determine LLM settings based on available services
if curl -s http://127.0.0.1:11434/api/tags &>/dev/null; then
    LLM_PROVIDER="ollama"
    EMBEDDING_MODEL="nomic-embed-text"
    log_info "Detected Ollama - will use for embeddings"
elif [ -n "$OPENAI_API_KEY" ]; then
    LLM_PROVIDER="openai"
    EMBEDDING_MODEL="text-embedding-3-small"
    log_info "Detected OPENAI_API_KEY - will use OpenAI for embeddings"
else
    LLM_PROVIDER="none"
    EMBEDDING_MODEL=""
    log_warning "No LLM provider detected - embeddings disabled"
fi

# Create TOML config
if [ ! -f "${HOME}/.cortex/config.toml" ]; then
    cat > "${HOME}/.cortex/config.toml" <<EOF
# CodeCortex Configuration (v1.2+)
# Generated by quickstart.sh
# FalkorDB is the graph backend (no backend_type needed).
# Run: cortex doctor   after setup.

# Graph Database (FalkorDB)
falkordb_uri = "falkor://127.0.0.1:${FALKORDB_PORT}"
falkordb_graph = "codecortex"
falkordb_password = ""
indexing_profile = "highspeed"
max_batch_size = 4096
falkordb_unwind_batch_max = 4096
falkordb_write_pool_size = 4

# Vector Store Configuration
[vector]
store_type = "lancedb"
store_path = "${VECTOR_PATH}"
qdrant_uri = "http://127.0.0.1:6333"
qdrant_api_key = ""
embedding_dim = 1536

# LLM/Embedding Provider Configuration
[llm]
provider = "${LLM_PROVIDER}"
openai_api_key = ""
openai_embedding_model = "text-embedding-3-small"
ollama_base_url = "http://127.0.0.1:11434"
ollama_embedding_model = "${EMBEDDING_MODEL}"

# Indexer / Analyzer / etc (match current defaults)
indexer_timeout_secs = 7200
indexer_max_files = 0
analyzer_query_limit = 1000
analyzer_cache_ttl_secs = 300
watcher_debounce_secs = 2
watcher_max_events = 128
pool_max_connections = 10
pool_min_idle = 2
pool_connection_timeout_secs = 30

# Watched Paths (add repositories to watch)
watched_paths = []
EOF
    log_success "Config created: ${HOME}/.cortex/config.toml"
else
    log_info "Config already exists: ${HOME}/.cortex/config.toml"
fi

# Step 7: Pull Ollama model if needed
if [ "$LLM_PROVIDER" = "ollama" ] && [ -n "$EMBEDDING_MODEL" ]; then
    if ! ollama list 2>/dev/null | grep -q "$EMBEDDING_MODEL"; then
        log_info "Pulling Ollama embedding model: ${EMBEDDING_MODEL}..."
        ollama pull "$EMBEDDING_MODEL" || log_warning "Failed to pull model - run manually: ollama pull ${EMBEDDING_MODEL}"
    fi
fi

# Step 8: Offer interactive setup
if [ "$NON_INTERACTIVE" = false ] && [ -t 0 ]; then
    echo ""
    read -p "$(echo -e ${CYAN}Run interactive setup wizard? [Y/n]: ${NC})" -n 1 -r || true
    echo
    if [[ ! $REPLY =~ ^[Nn]$ ]]; then
        cortex setup
    fi
elif [ "$NON_INTERACTIVE" = false ]; then
    log_info "Skipping interactive setup wizard (no TTY detected)"
fi

# Step 9: Verify
log_info "Verifying installation..."

# Verify binary
if cortex --version &>/dev/null; then
    VERSION=$(cortex --version 2>&1 | head -1)
    log_success "Binary: ${VERSION}"
else
    log_error "Binary verification failed"
fi

# Run cortex doctor (current canonical health + smart routing + FalkorDB checks)
if command_exists cortex; then
    echo ""
    log_info "Running: cortex doctor"
    cortex doctor || log_warning "doctor reported issues (see output above)"
fi

# Verify configuration
if [ -f "${HOME}/.cortex/config.toml" ]; then
    log_success "Config: ${HOME}/.cortex/config.toml"
else
    log_warning "Config file not found"
fi

# Verify database container
if command_exists docker && docker ps --format '{{.Names}}' 2>/dev/null | grep -q "${CONTAINER_NAME}"; then
    log_success "Database: Container running"
else
    log_info "Database: Container not running (start with: docker start ${CONTAINER_NAME})"
fi

# Verify MCP tools
TOOL_COUNT=$(cortex mcp tools 2>/dev/null | wc -l | tr -d ' ')
if [ -n "$TOOL_COUNT" ] && [ "$TOOL_COUNT" -gt 0 ]; then
    log_success "MCP tools: ${TOOL_COUNT} available"
else
    log_info "MCP tools: Available after installation"
fi

echo ""
echo -e "${GREEN}╔════════════════════════════════════════════════════════════════════════╗${NC}"
echo -e "${GREEN}║                    Quickstart Complete!                                ║${NC}"
echo -e "${GREEN}╚════════════════════════════════════════════════════════════════════════╝${NC}"
echo ""
echo -e "  ${YELLOW}Installation Summary:${NC}"
echo ""
echo "    Binary:     ${BIN_DIR}/cortex"
echo "    Config:     ${HOME}/.cortex/config.toml"
echo "    Vectors:    ${VECTOR_PATH}"
echo "    Database:   falkor://127.0.0.1:${FALKORDB_PORT}"
echo "    Embeddings: ${LLM_PROVIDER}"
echo ""
echo -e "  ${YELLOW}Next Steps:${NC}"
echo ""
echo "    1. Restart your shell or run: source ${SHELL_RC}"
echo "    2. Verify installation: cortex doctor"
echo "    3. Index a repository: cortex index /path/to/code"
echo "    4. Start MCP server: cortex mcp start"
echo ""
if [ "$LLM_PROVIDER" = "none" ]; then
    echo -e "  ${YELLOW}Note:${NC} No LLM provider configured."
    echo "  For local embeddings, install Ollama: https://ollama.ai"
    echo "  Then run: ollama pull nomic-embed-text"
    echo ""
fi
echo -e "  ${YELLOW}Documentation:${NC} ${REPO_URL}/blob/main/docs/INSTALL.md"
echo ""
