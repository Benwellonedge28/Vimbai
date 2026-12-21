<!-- Dispatch Error typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the dispatch error contract for Webhooks `diagnostics`. The pinned owner design declares `src/diagnostics/dispatch_error.rs` at line 1939.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Preserve redacted access-controlled evidence without retaining unnecessary private payloads. Reject invalid migration links; distinct unknown/failed/skipped fixture results never become pass. For dispatch error, record transport, receiver processing and owner effect separately, using the same scoped original operation. No independent effect can be inferred from status labels.

# Integration

~~~text
sanitized operational data and bounded queue state
   ↓
Dispatch Error typed evidence
   ↓
webhook operators and verification consumers
~~~

# Scalability

No semantic limit is imposed on eligible dispatch error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QueueBudgetExceeded`, `MigrationMismatch`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `queue_scope`, `retention_class`, `provider_status`, `fixture_edition`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fill one tenant queue with synthetic messages. Record a scoped pressure outcome without erasing durable records or blocking another tenant; do not contact live recipients. For this typed boundary: Use three eligible synthetic rows in two pages for `queue_scope` A. Query the second page using the original `checkpoint`; with explicitly different scope B, return a typed mismatch with no rows. Use a local synthetic fixture; observe no source writes.
