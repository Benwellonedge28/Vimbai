# Ownership

This file owns the platform / android module surface contract for Local Runtime `platform/android`. The planned target `src/platform/android/mod.rs` appears in the [pinned master](../../../LOCAL-RUNTIME-DESIGN.md) at source line 1699.

Exact repository placement verified against pinned master line 1699; planned design only, not implementation evidence.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Node start, ready dependencies and current writer authority are separate. First run cannot silently initialize over an existing Book or assume a full runtime profile. Expose the mapped local interfaces: `application_context.rs`, `background_execution.rs`, `directories.rs`, `document_provider_binding.rs`, `lifecycle.rs`, `protected_storage_binding.rs`. Loading a module does not activate permissions or change durable state.

Reconciliation rule: Expose Android app environment, directory, lifecycle, background, storage and document-provider descriptor interfaces without accessing files or initiating work.

# Integration

```text
approved profile configuration and local runtime context
   ↓
platform / android module surface
   ↓
scoped ready state and API composition
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible platform / android module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnsupported`, `StoreUnavailable`, `AuthorityUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instance_id`, `profile_edition`, `activated_store_id`, `capability_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic Android profile reports foreground state and a document provider listed with no availability receipt; preserve separate lifecycle and availability descriptors.

Apply [L01](../../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
