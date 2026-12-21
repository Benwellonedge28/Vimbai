<!-- Runtime binding / resource budget binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource budget binding contract for Gateway `runtime_binding`. The planned target `src/runtime_binding/resource_budget_binding.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2394.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution. No protected effect is executed here.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. For resource budget binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied. The record describes supported shape or a qualified result only. It cannot forward a request, change access, or infer a downstream write.

# Integration

~~~text
original scoped operation and verified effect status
   ↓
Runtime binding / resource budget binding
   ↓
read-only outcome lookup and restart
~~~

# Scalability

No semantic limit is imposed on eligible resource budget binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/runtime_binding/resource_budget_binding.rs, use an isolated fixture for this contract: For resource budget binding, resolve an approved registered route, contract version and authorized owner only. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
