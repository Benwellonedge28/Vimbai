<!-- Adapters/Gateway downstream availability contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the downstream availability contract for Gateway `reliability`. The planned target `src/reliability/downstream_availability.rs` appears in the pinned master at source line 1754.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution; no external dispatch, authority change, or financial effect.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. For downstream availability, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Missing evidence keeps status explicit and cannot change access.

# Integration

~~~text
original scoped operation and verified effect status
   ↓
Adapters/Gateway downstream availability contract
   ↓
read-only outcome lookup and restart
~~~

# Scalability

No semantic limit is imposed on eligible downstream availability work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Drop a response after durable journal commit. Original operation lookup returns the receipt, and the gateway does not submit a second financial write. Verify the downstream availability result tracks its own scoped evidence; an unavailable owner result stays unresolved.
