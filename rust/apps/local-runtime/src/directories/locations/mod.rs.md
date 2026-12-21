# Ownership

This file owns the directories / locations module surface contract for Local Runtime `directories/locations`. The planned target `src/directories/locations/mod.rs` appears in the [pinned master](../../../LOCAL-RUNTIME-DESIGN.md) at source line 827.

Exact repository placement verified against pinned master line 827; planned design only, not implementation evidence.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Node start, ready dependencies and current writer authority are separate. First run cannot silently initialize over an existing Book or assume a full runtime profile. Expose the mapped local interfaces: `backups.rs`, `cache.rs`, `configuration.rs`, `data.rs`, `logs.rs`, `protected_data.rs`, `recovery.rs`, `temporary.rs`. Loading a module does not activate permissions or change durable state.

Reconciliation rule: Expose eight separate location descriptor interfaces without creating directories or writing data on import.

# Integration

```text
approved profile configuration and local runtime context
   ↓
directories / locations module surface
   ↓
scoped ready state and API composition
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible directories / locations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnsupported`, `StoreUnavailable`, `AuthorityUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instance_id`, `profile_edition`, `activated_store_id`, `capability_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Configuration, backup and recovery location labels all exist in a sample profile while recovery readiness is unknown; preserve each purpose and unknown readiness.

Apply [L01](../../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
