# Findings — cortex-a2a

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline tests: **pass** (18 unit after fix; integration suite green)  
Host e2e: `a2a_workflows_e2e` **pass** (3; 1 ignored graph-gated)

---

## [Important] External poll path hard-coded `/a2a/v1` while fire-and-forget used config base_path

**Evidence:**

- `runtime/external.rs` `send_and_collect_replies` (pre-fix): `{base}/a2a/v1/message:send` and tasks URL
- `runtime/gateway.rs` `dispatch_external`: used `config.server.base_path`

Workflows use `dispatch_sync` → `send_and_collect_replies`. Custom `server.base_path` would break external role polling while async dispatch still used the config path.

**Status:** addressed — shared `a2a_message_send_url` / `a2a_task_url` / `normalize_a2a_base_path`; both paths pass `config.server.base_path`.

---

## [Verified OK] primary_workflow_artifact host contract

**Evidence:** `cooperation.rs:363+`, hub tests, README host section, e2e uses helper.

Skips planning / intelligence_pack / tool_delegation; prefers `workflow_result` → patch → terminal status.

**Status:** no fix needed

---

## [Verified OK] Bus drops only on closed inboxes

**Evidence:** `bus.rs` try_send → on Full awaits `send` (backpressure); Closed increments `inbox_drop_count`.

Comment previously said “full / closed” for drop counter — misleading (Minor wording fix applied).

**Status:** addressed (docs/comment)

---

## [Minor] Async `dispatch` for External is fire-and-forget (no poll)

`dispatch_external` only POSTs message:send; does not collect replies. Workflows correctly use `dispatch_sync`. Bus supervisor force_in_process=true so external roles never run on inbox path.

**Status:** open (document: use dispatch_sync for external)

---

## [Minor] Hub event log ring 10k hard-coded

**Status:** open

---

## [Nit] Timeout on external poll is role `reply_timeout_secs` only (no shared default surface in send_and_collect)

**Status:** open
