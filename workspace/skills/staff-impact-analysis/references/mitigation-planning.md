# Mitigation Planning

Once the blast radius is known, you must design a strategy to mitigate the risk of disruption during the change. Avoid "Big Bang" updates at all costs.

## 1. The Expand and Contract Pattern
Often used for database schema migrations or API changes.
- **Phase 1 (Expand):** Add the new schema/endpoint/field alongside the old one. Code continues to use the old one.
- **Phase 2 (Migrate):** Update the code to write to both (Dual Write) or read from the new while falling back to the old. Backfill historical data if necessary.
- **Phase 3 (Transition):** Shift all reads/writes to the new structure entirely.
- **Phase 4 (Contract):** Remove the old schema/endpoint/field.

## 2. Strangler Fig Pattern
For replacing large legacy systems or services.
- Intercept calls at the edge (API gateway or router).
- Gradually route specific endpoints or specific users/tenants to the new system while the rest hit the legacy system.
- Once the new system handles 100% of traffic, decommission the old.

## 3. Backward Compatibility
- **APIs:** Never remove fields or change types on existing endpoints. Always add new fields, or version the API (e.g., `/v2/resource`).
- **Events:** Event payloads must be backward-compatible so that old consumers processing new events (or new consumers processing old events in the queue) do not crash.

## 4. Shadow Traffic / Dark Launching
- Route production traffic to the new component in the background.
- Execute the new logic and the old logic in parallel. Return the result of the *old* logic to the user, but compare the results asynchronously.
- Alert on discrepancies. This proves correctness before taking over actual traffic.