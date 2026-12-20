<!-- Connection concurrency; planned design only, no implementation claimed. -->

# Ownership

This file owns the connection concurrency contract for Gateway `concurrency`. The pinned owner design declares `src/concurrency/connection_concurrency.rs` at line 1807.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Concurrent connections account for independently scoped capacity without erasing accepted observations or promoting owner commitment. Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. For connection concurrency, carry the same scoped original operation and durable checkpoint. Refuse altered revision, stale authority or unsafe replay, and distinguish timeout from known failure.

# Integration

~~~text
original scoped operation and verified effect status
   ↓
Connection concurrency
   ↓
read-only outcome lookup and restart
~~~

# Scalability

No semantic limit is imposed on eligible connection concurrency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. Drop a response after durable journal commit. Original operation lookup returns the receipt, and the gateway does not submit a second financial write. Isolated module check: Use two isolated dummy scopes, exhaust configured A capacity, and inspect that B's valid queued or accepted result remains structurally unchanged.
