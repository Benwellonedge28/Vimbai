<!-- Concurrency / service concurrency budget; planned design only, no implementation claimed. -->

# Ownership

This file owns the service concurrency budget contract for Gateway `concurrency`. The planned target `src/concurrency/service_concurrency_budget.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1810.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution. No protected effect is executed here.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. For service concurrency budget, carry the same scoped original operation and durable checkpoint. Refuse altered revision, stale authority or unsafe replay, and distinguish timeout from known failure. The record describes supported shape or a qualified result only. It cannot forward a request, change access, or infer a downstream write.

# Integration

~~~text
original scoped operation and verified effect status
   ↓
Concurrency / service concurrency budget
   ↓
read-only outcome lookup and restart
~~~

# Scalability

No semantic limit is imposed on eligible service concurrency budget work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/concurrency/service_concurrency_budget.rs, use an isolated fixture for this contract: For service concurrency budget, carry the same scoped original operation and durable checkpoint. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
