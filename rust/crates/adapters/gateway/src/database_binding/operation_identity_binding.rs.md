<!-- Operation identity binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the operation identity binding contract for Gateway `database_binding`. The pinned owner design declares `src/database_binding/operation_identity_binding.rs` at line 2369.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Original operation identity survives timeout and connection replacement; a later lookup does not allocate a new owner operation. Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. For operation identity binding, use current scoped owner evidence. Input-provided labels are not verified claims, and health, commercial access and technical visibility cannot create grants.

# Integration

~~~text
original scoped operation and verified effect status
   ↓
Operation identity binding
   ↓
read-only outcome lookup and restart
~~~

# Scalability

No semantic limit is imposed on eligible operation identity binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: Drop a response after durable journal commit. Original operation lookup returns the receipt, and the gateway does not submit a second financial write. Isolated module check: After losing a synthetic readback response for operation O74, observe the same original O74 on lookup and no new work item.
