.PHONY: all build install clean clean-all prune test release run-mcp run-falkordb stop-falkordb status help mcp-bootstrap mcp-smoke mcp-semantic-audit mcp-semantic-pr mcp-vector-semantic-pr retrieval-eval retrieval-eval-strict perf-regression mcp-audit-all cortexignore-git-oracle measure-init measure-session-start measure-session-end measure-report measure-mcp-capture measure-bootstrap fmt lint check cortex-cli-minimal nix-build nix-check completions

# Directories
BIN_DIR := $(HOME)/.local/bin
CONFIG_DIR := $(HOME)/.cortex

# Binary
CORTEX_BIN := $(BIN_DIR)/cortex
NIX_BIN := $(shell command -v nix 2>/dev/null)

# Default target
all: build

# Build debug binary (only the CLI crate, no full workspace bloat)
build:
	@if [ -n "$(NIX_BIN)" ]; then \
		nix build .#cortex; \
	else \
		CARGO_INCREMENTAL=0 cargo build -p cortex-cli; \
	fi

# Build release binary
release:
	@if [ -n "$(NIX_BIN)" ]; then \
		nix build .#cortex; \
	else \
		CARGO_INCREMENTAL=0 cargo build -p cortex-cli --release; \
	fi

# Run tests (clean nix store/generations before testing nix build options)
test:
	@if [ -n "$(NIX_BIN)" ]; then \
		echo "Clearing old Nix generations before test build (to keep store small)..."; \
		nix-collect-garbage -d 2>/dev/null || sudo nix-collect-garbage -d 2>/dev/null || true; \
		nix flake check --print-build-logs; \
	else \
		CARGO_INCREMENTAL=0 cargo test -p cortex-cli -p cortex-mcp -p cortex-core --lib; \
	fi

# Install binary to local bin
install: release
	@mkdir -p $(BIN_DIR)
	@if [ -n "$(NIX_BIN)" ]; then \
		cp result/bin/cortex $(CORTEX_BIN); \
	else \
		cp target/release/cortex-cli $(CORTEX_BIN); \
	fi
	@chmod +x $(CORTEX_BIN)
	@echo "Installed to $(CORTEX_BIN)"

# Regenerate shell completions from cortex-cli (covers mcp/workspace CLI surface)
# Output: completions/{cortex.bash,cortex.zsh,_cortex,cortex.fish,cortex.elv,cortex.ps1}
completions: release
	@mkdir -p completions
	@CORTEX_GEN=target/release/cortex-cli; \
	if [ -n "$(NIX_BIN)" ] && [ -x result/bin/cortex ]; then CORTEX_GEN=result/bin/cortex; fi; \
	"$$CORTEX_GEN" completion bash > completions/cortex.bash; \
	"$$CORTEX_GEN" completion zsh > completions/cortex.zsh; \
	cp completions/cortex.zsh completions/_cortex; \
	"$$CORTEX_GEN" completion fish > completions/cortex.fish; \
	"$$CORTEX_GEN" completion elvish > completions/cortex.elv; \
	"$$CORTEX_GEN" completion powershell > completions/cortex.ps1; \
	echo "Wrote completions for cortex (cortex-cli + mcp surface) to completions/"

# Uninstall binary
uninstall:
	@rm -f $(CORTEX_BIN)
	@echo "Removed $(CORTEX_BIN)"

# Clean build artifacts (aggressive: also removes result/ and suggests nix gc)
clean:
	cargo clean
	rm -rf result result-* 2>/dev/null || true

# Clear Nix store before experimenting with build options (keeps /nix/store sane)
nix-gc:
	@echo "Running nix-collect-garbage -d (may require sudo for older generations)..."
	nix-collect-garbage -d || sudo nix-collect-garbage -d || true
	nix-store --optimise || true
	@echo "Nix store cleaned and optimised."

# Very aggressive clean (use when target/ >10-20GB)
clean-all: clean
	rm -rf target/ 2>/dev/null || true
	@echo "All target/ removed. Next build will be from scratch (slower but smallest)."

# Smart prune: remove stray temp build dirs (used by install/quickstart) + old nix gens + optimise
prune:
	@echo "Pruning temp cortex build dirs from /tmp..."
	rm -rf /tmp/cortex-*-build-* /tmp/cortex-quickstart-* /tmp/cortex-install-* 2>/dev/null || true
	$(MAKE) nix-gc
	@echo "Prune complete. Current target size:"
	@du -sh target 2>/dev/null || echo "(no target/)"

# Start MCP server
run-mcp:
	cargo run -p cortex-cli -- mcp start

# Sync docs → plugin → share (source of truth for the binary-embedded agent pack)
agent-pack:
	@./plugin/codecortex/scripts/sync-from-docs.sh

# Verify share layout used by rust-embed in cortex-mcp
verify-agent-pack:
	@test -d share/codecortex-agent-pack/skills || (echo "missing share/codecortex-agent-pack/skills — run make agent-pack"; exit 1)
	@test -d share/codecortex-agent-pack/cursor || (echo "missing share/codecortex-agent-pack/cursor — run make agent-pack"; exit 1)
	@test -d share/codecortex-agent-pack/agents || (echo "missing share/codecortex-agent-pack/agents — run make agent-pack"; exit 1)
	@echo "OK agent pack layout at share/codecortex-agent-pack"

mcp-bootstrap:
	@if [ -z "$(REPO)" ]; then \
		echo "Usage: make mcp-bootstrap REPO=/path/to/repo"; \
		exit 1; \
	fi
	@./scripts/bootstrap-codecortex-mcp.sh "$(REPO)"

# Live MCP tool audit (77 tools); requires graph + Ollama; skips destructive tools by default
CORTEX_AUDIT_BIN ?= $(CURDIR)/target/release/cortex-cli
mcp-tool-audit:
	@if [ -z "$(REPO)" ]; then \
		echo "Usage: make mcp-tool-audit REPO=/path/to/repo"; \
		exit 1; \
	fi
	@CORTEX_TEST_EMBEDDER=1 CORTEX_TEST_GRAPH=1 CORTEX_AUDIT_REPO="$(REPO)" CORTEX_BIN="$(CORTEX_AUDIT_BIN)" python3 scripts/mcp_tool_audit.py

# Optional A2A chain audit (spawn + task-dependent tools)
mcp-tool-audit-a2a:
	@if [ -z "$(REPO)" ]; then \
		echo "Usage: make mcp-tool-audit-a2a REPO=/path/to/repo"; \
		exit 1; \
	fi
	@CORTEX_AUDIT_REPO="$(REPO)" CORTEX_BIN="$(CORTEX_AUDIT_BIN)" python3 scripts/mcp_tool_audit.py --a2a-chain

# Semantic MCP audit (oracles.json); PROFILE=pr (~21 tools) or nightly (77).
# PR gate is 0 BROKEN. Point CORTEX_AUDIT_BIN at a freshly built cortex-cli.
# Missing FalkorDB / stale index → FRESHNESS_BLOCK (exit 2), never a silent pass.
CORTEX_SEMANTIC_PROFILE ?= pr
mcp-semantic-audit:
	@if [ -z "$(REPO)" ]; then \
		echo "Usage: make mcp-semantic-audit REPO=/path/to/repo [PROFILE=pr|nightly]"; \
		exit 1; \
	fi
	@CORTEX_SEMANTIC_REPO="$(REPO)" CORTEX_SEMANTIC_PROFILE="$(CORTEX_SEMANTIC_PROFILE)" CORTEX_BIN="$(CORTEX_AUDIT_BIN)" python3 scripts/mcp_semantic_audit.py --profile "$(CORTEX_SEMANTIC_PROFILE)" --repo "$(REPO)"

mcp-semantic-pr:
	@$(MAKE) mcp-semantic-audit REPO="$(REPO)" PROFILE=pr CORTEX_AUDIT_BIN="$(CORTEX_AUDIT_BIN)"

# Vector semantic PR gate (fixture + HashEmbedder)
CORTEX_SEMANTIC_FIXTURE ?= $(CURDIR)/tests/fixtures/vector_semantic
mcp-vector-semantic-pr:
	@CORTEX_TEST_EMBEDDER=1 CORTEX_TEST_GRAPH=1 \
		CORTEX_SEMANTIC_FIXTURE="$(CORTEX_SEMANTIC_FIXTURE)" \
		CORTEX_BIN="$(CORTEX_AUDIT_BIN)" \
		python3 scripts/mcp_semantic_audit.py \
		--profile vector_pr \
		--fixture "$(CORTEX_SEMANTIC_FIXTURE)" \
		--bootstrap-fixture

# Retrieval-quality eval (curated cases in tests/retrieval/retrieval.yaml)
CORTEX_RETRIEVAL_REPO ?= $(CURDIR)
retrieval-eval:
	@CORTEX_RETRIEVAL_REPO="$(CORTEX_RETRIEVAL_REPO)" CORTEX_BIN="$(CORTEX_AUDIT_BIN)" \
		python3 scripts/retrieval_eval.py --repo "$(CORTEX_RETRIEVAL_REPO)" --token-efficiency

retrieval-eval-strict:
	@CORTEX_TEST_GRAPH=1 CORTEX_TEST_EMBEDDER=1 \
		CORTEX_RETRIEVAL_REPO="$(CORTEX_RETRIEVAL_REPO)" CORTEX_BIN="$(CORTEX_AUDIT_BIN)" \
		python3 scripts/retrieval_eval.py \
		--repo "$(CORTEX_RETRIEVAL_REPO)" \
		--token-efficiency \
		--strict

# Performance regression gate (Criterion scenarios + budget checker)
perf-regression:
	@cargo bench -p cortex-benches --bench performance_scenarios -- --sample-size 10
	@python3 scripts/measurement/check_perf_regression.py --strict

# Full PR audit gate: smoke + graph semantic + vector semantic
mcp-audit-all:
	@if [ -z "$(REPO)" ]; then \
		echo "Usage: make mcp-audit-all REPO=/path/to/repo"; \
		exit 1; \
	fi
	@$(MAKE) mcp-tool-audit REPO="$(REPO)" CORTEX_AUDIT_BIN="$(CORTEX_AUDIT_BIN)"
	@$(MAKE) mcp-semantic-pr REPO="$(REPO)" CORTEX_AUDIT_BIN="$(CORTEX_AUDIT_BIN)"
	@CORTEX_TEST_EMBEDDER=1 $(MAKE) mcp-vector-semantic-pr CORTEX_AUDIT_BIN="$(CORTEX_AUDIT_BIN)"

# Local/CI: git check-ignore oracle for cortexignore hierarchical tests
cortexignore-git-oracle:
	cargo test -p cortex-core gitignore_oracle -- --ignored

# Nightly: 77/77 on disposable fixture (long + destructive dry-run + A2A chain)
mcp-nightly-audit:
	@chmod +x scripts/nightly-mcp-audit.sh
	@CORTEX_BIN="$(CORTEX_AUDIT_BIN)" ./scripts/nightly-mcp-audit.sh

# Quick local MCP readiness check
mcp-smoke:
	@echo "Checking CLI health..."
	@$(CORTEX_BIN) doctor >/dev/null || (echo "doctor failed" && exit 1)
	@echo "Checking tools list..."
	@$(CORTEX_BIN) mcp tools >/dev/null || (echo "mcp tools failed" && exit 1)
	@echo "MCP smoke check passed"

# Initialize measurement kit database
measure-init:
	@python3 scripts/measurement/codecortex_measure.py $(if $(DB),--db "$(DB)",) init

# Start measurement session (MODE=baseline|cortex [SESSION=<id>])
measure-session-start:
	@if [ -z "$(MODE)" ]; then \
		echo "Usage: make measure-session-start MODE=baseline|cortex [SESSION=<id>]"; \
		exit 1; \
	fi
	@python3 scripts/measurement/codecortex_measure.py $(if $(DB),--db "$(DB)",) session-start \
		--mode "$(MODE)" \
		--repo-path "$(PWD)" \
		$(if $(SESSION),--session-id "$(SESSION)",)

# End measurement session (SESSION=<id>)
measure-session-end:
	@if [ -z "$(SESSION)" ]; then \
		echo "Usage: make measure-session-end SESSION=<id>"; \
		exit 1; \
	fi
	@python3 scripts/measurement/codecortex_measure.py $(if $(DB),--db "$(DB)",) session-end --session-id "$(SESSION)"

# Report measurement KPIs
measure-report:
	@python3 scripts/measurement/codecortex_measure.py $(if $(DB),--db "$(DB)",) report

# Start MCP server with capture logging (SESSION=<id>)
measure-mcp-capture:
	@if [ -z "$(SESSION)" ]; then \
		echo "Usage: make measure-mcp-capture SESSION=<id>"; \
		exit 1; \
	fi
	@./scripts/measurement/start_mcp_capture.sh "$(SESSION)"

# Bootstrap measurement flow in one command (MODE=baseline|cortex)
measure-bootstrap:
	@MODE_VAL="$(if $(MODE),$(MODE),cortex)"; \
	if [ "$$MODE_VAL" != "baseline" ] && [ "$$MODE_VAL" != "cortex" ]; then \
		echo "Usage: make measure-bootstrap [MODE=baseline|cortex] [DB=/path/to.db]"; \
		exit 1; \
	fi; \
	python3 scripts/measurement/codecortex_measure.py $(if $(DB),--db "$(DB)",) init >/dev/null; \
	SESSION_ID=$$(python3 scripts/measurement/codecortex_measure.py $(if $(DB),--db "$(DB)",) session-start --mode "$$MODE_VAL" --repo-path "$(PWD)" --assistant cursor); \
	echo "Measurement bootstrap complete"; \
	echo "  mode: $$MODE_VAL"; \
	echo "  session_id: $$SESSION_ID"; \
	echo ""; \
	echo "Next steps:"; \
	echo "  make measure-mcp-capture SESSION=$$SESSION_ID$(if $(DB), DB=$(DB),)"; \
	echo "  python3 scripts/measurement/codecortex_measure.py $(if $(DB),--db \"$(DB)\",) task-log --session-id $$SESSION_ID --task-key TASK-001 --category bugfix --minutes 20 --success true --rework false"; \
	echo "  python3 scripts/measurement/codecortex_measure.py $(if $(DB),--db \"$(DB)\",) tokens-import --session-id $$SESSION_ID --csv-path ./token-usage.csv --provider cursor"; \
	echo "  make measure-session-end SESSION=$$SESSION_ID$(if $(DB), DB=$(DB),)"; \
	echo "  make measure-report$(if $(DB), DB=$(DB),)"

# Start FalkorDB with Docker
run-falkordb:
	@docker ps --format '{{.Names}}' | grep -q '^codecortex-falkordb$$' && echo "FalkorDB already running" || \
		docker run -d --name codecortex-falkordb -p 6379:6379 falkordb/falkordb:latest

# Stop FalkorDB
stop-falkordb:
	@docker stop codecortex-falkordb 2>/dev/null || echo "FalkorDB not running"

# Show status
status:
	@echo "=== CodeCortex Status ==="
	@echo ""
	@echo "Binary:"
	@$(CORTEX_BIN) --version 2>/dev/null || echo "  Not installed"
	@echo ""
	@echo "Configuration:"
	@$(CORTEX_BIN) config show 2>/dev/null || echo "  Not configured"
	@echo ""
	@echo "FalkorDB (Docker):"
	@docker ps --filter name=codecortex-falkordb --format '  Status: {{.Status}}' 2>/dev/null || echo "  Not running"
	@echo ""
	@echo "MCP Tools: $$( $(CORTEX_BIN) mcp tools 2>/dev/null | wc -l | tr -d ' ' ) available"

# Format code
fmt:
	@if [ -n "$(NIX_BIN)" ]; then \
		nix develop -c cargo fmt --all; \
	else \
		cargo fmt --all; \
	fi

# Run linter
lint:
	@if [ -n "$(NIX_BIN)" ]; then \
		nix develop -c cargo clippy --all-targets --all-features -- -D warnings; \
	else \
		cargo clippy --all-targets --all-features -- -D warnings; \
	fi

# Run all checks (fmt, lint, test)
check: fmt lint test cortex-cli-minimal

# Ensure cortex-cli builds without optional features
cortex-cli-minimal:
	cargo check -p cortex-cli --no-default-features

# Explicit Nix build/check helpers
# Always clear old Nix generations before exercising build options (keeps store small)
nix-build:
	@echo "Clearing old Nix generations before build..."
	nix-collect-garbage -d 2>/dev/null || true
	nix build .#cortex

nix-check:
	@echo "Clearing old Nix generations before flake check..."
	nix-collect-garbage -d 2>/dev/null || true
	nix flake check --print-build-logs

# Development setup
setup: install run-falkordb
	@mkdir -p $(CONFIG_DIR)
	@if [ ! -f $(CONFIG_DIR)/config.toml ]; then \
		printf '%s\n' \
			'# FalkorDB (backend_type removed in current realization)' \
			'falkordb_uri = "falkor://127.0.0.1:6379"' \
			'falkordb_graph = "codecortex"' \
			'falkordb_password = ""' \
			'indexing_profile = "highspeed"' \
			'max_batch_size = 4096' \
			'falkordb_unwind_batch_max = 4096' \
			> $(CONFIG_DIR)/config.toml; \
		echo "Created $(CONFIG_DIR)/config.toml"; \
	fi
	@echo ""
	@echo "Setup complete! Run 'cortex doctor' to verify."

# Help
help:
	@echo "CodeCortex Makefile"
	@echo ""
	@echo "Usage: make [target]"
	@echo ""
	@echo "Targets:"
	@echo "  build        Build debug binary"
	@echo "  release      Build release binary"
	@echo "  test         Run tests"
	@echo "  install      Install binary to ~/.local/bin"
	@echo "  completions  Regenerate shell completions into completions/"
	@echo "  uninstall    Remove installed binary"
	@echo "  clean        Remove build artifacts"
	@echo "  clean-all    Nuke target/ (use when >10-20GB)"
	@echo "  prune        Prune temp build dirs + nix gc (smart size hygiene)"
	@echo "  run-mcp      Start MCP server"
	@echo "  mcp-bootstrap Bootstrap index/vector/MCP (REPO=/path)"
	@echo "  mcp-smoke    Run quick MCP readiness checks"
	@echo "  measure-init Initialize measurement DB"
	@echo "  measure-session-start Start baseline/cortex measurement session"
	@echo "  measure-session-end Close measurement session (SESSION=<id>)"
	@echo "  measure-mcp-capture Start MCP with log capture (SESSION=<id>)"
	@echo "  measure-report Show token/time/quality KPI report"
	@echo "  measure-bootstrap One-shot measurement session bootstrap"
	@echo "  run-falkordb   Start FalkorDB with Docker"
	@echo "  stop-falkordb  Stop FalkorDB container"
	@echo "  status       Show installation status"
	@echo "  fmt          Format code"
	@echo "  lint         Run clippy linter"
	@echo "  check        Run fmt, lint, test, and cortex-cli minimal check"
	@echo "  setup        Full development setup"
