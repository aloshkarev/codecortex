SHELL := /bin/bash

.PHONY: help check test sync-plan sync-apply sync-agent lock export-json bootstrap doctor install-shell status completions tools-doctor policy-validate policy-enforce impact-symbol drift-scan drift-fix migrate-plan migrate-apply migrate-status audit-trail audit-snapshot mcp-ensure mcp-doctor cli-smoke

help:
	@echo "Targets:"
	@echo "  check       - fmt + clippy + tests"
	@echo "  sync-plan   - render and preview managed config changes"
	@echo "  sync-apply  - apply managed config changes"
	@echo "  lock        - refresh instructionkit lock file"
	@echo "  export-json - export lock file for CI policy checks"
	@echo "  bootstrap   - init + apply for local project"
	@echo "  doctor      - validate synchronized files"
	@echo "  sync-agent  - sync MCP + CLI agent files only"
	@echo "  status      - show instructionkit config/lock state"
	@echo "  install-shell - install terminal auto-import for bash/zsh/fish"
	@echo "  completions - print where completions are generated from each CLI"
	@echo "  tools-doctor - validate shell access to AI tools"
	@echo "  policy-validate - validate governance policy"
	@echo "  policy-enforce - validate policy and fail on drift"
	@echo "  impact-symbol  - impact analysis by symbol query"
	@echo "  drift-scan/fix - scan or fix managed config drift"
	@echo "  migrate-*      - plan/apply/status for migrations"
	@echo "  audit-trail/snapshot - governance audit helpers"
	@echo "  mcp-ensure/doctor - enforce and inspect required MCP setup"
	@echo "  cli-smoke      - run smoke tests for all CLI tools"

check:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets -- -D warnings
	cargo test --workspace

sync-plan:
	cargo run -p rulesync -- --project-root . --global-root . plan

sync-apply:
	cargo run -p rulesync -- --project-root . --global-root . apply

sync-agent:
	cargo run -p agentsync -- --project-root . --global-root . sync

lock:
	cargo run -p instructionkit -- --project-root . lock

export-json:
	cargo run -p instructionkit -- --project-root . export-json

status:
	cargo run -p instructionkit -- --project-root . status

doctor:
	cargo run -p rulesync -- --project-root . --global-root . doctor

bootstrap:
	cargo run -p rulesync -- --project-root . --global-root . bootstrap --project-name ai-workspace
	cargo run -p instructionkit -- --project-root . lock
	cargo run -p instructionkit -- --project-root . export-json

install-shell:
	./scripts/install-shell-integration.sh --workspace="$(HOME)/.ai-workspace"

completions:
	@echo "Use one of:"
	@echo "  rulesync completions bash|zsh|fish"
	@echo "  agentsync completions bash|zsh|fish"
	@echo "  instructionkit completions bash|zsh|fish"

tools-doctor:
	tools doctor

policy-validate:
	cargo run -p policyctl -- --project-root . --global-root . validate

policy-enforce:
	cargo run -p policyctl -- --project-root . --global-root . enforce

impact-symbol:
	@echo "Usage: make impact-symbol QUERY=<symbol>"
	@[ -n "$(QUERY)" ] && cargo run -p impactctl -- --project-root . symbol "$(QUERY)" || true

drift-scan:
	cargo run -p driftctl -- --project-root . --global-root . scan

drift-fix:
	cargo run -p driftctl -- --project-root . --global-root . fix

migrate-plan:
	cargo run -p migrationctl -- --project-root . --global-root . plan --migration-id current

migrate-apply:
	cargo run -p migrationctl -- --project-root . --global-root . apply --migration-id current

migrate-status:
	cargo run -p migrationctl -- --project-root . --global-root . status

audit-trail:
	cargo run -p auditctl -- --project-root . trail --limit 30

audit-snapshot:
	cargo run -p auditctl -- --project-root . snapshot

mcp-ensure:
	cargo run -p agentsync -- --project-root . --global-root . mcp ensure

mcp-doctor:
	cargo run -p agentsync -- --project-root . --global-root . mcp doctor

cli-smoke:
	cargo run -p rulesync -- --help
	cargo run -p agentsync -- --help
	cargo run -p instructionkit -- --help
	cargo run -p policyctl -- --help
	cargo run -p impactctl -- --help
	cargo run -p driftctl -- --help
	cargo run -p migrationctl -- --help
	cargo run -p auditctl -- --help
	cargo run -p sync-mcp -- --help

setup:
	cargo build
	make lock
	@echo "Setup complete. Use 'make help' for available commands."
