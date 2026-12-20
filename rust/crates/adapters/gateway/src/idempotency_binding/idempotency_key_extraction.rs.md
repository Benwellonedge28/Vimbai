<!-- Idempotency key extraction; planned design only, no implementation claimed. -->

# Ownership

This file owns the idempotency key extraction contract for Gateway `idempotency_binding`. The pinned owner design declares `src/idempotency_binding/idempotency_key_extraction.rs` at line 1581.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Idempotency extraction carries an explicit original operation identity, not one derived from matching payload presentation fields. Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. For idempotency key extraction, carry the same scoped original operation and durable checkpoint. Refuse altered revision, stale authority or unsafe replay, and distinguish timeout from known failure.

# Integration

~~~text
original scoped operation and verified effect status
   ↓
Idempotency key extraction
   ↓
read-only outcome lookup and restart
~~~

# Scalability

No semantic limit is imposed on eligible idempotency key extraction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. Drop a response after durable journal commit. Original operation lookup returns the receipt, and the gateway does not submit a second financial write. Isolated module check: Supply two synthetic operations with equal displayed data and distinct original references. Extract each matching key and do not merge operations.
