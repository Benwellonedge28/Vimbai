# Ownership

This file owns the local dependencies contract for Local Runtime `application_binding`. The planned target `src/application_binding/local_dependencies.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1219.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Scheduling and local completion labels are not owner application. No arbitrary commands or remote workflows; use registered internal typed operations and preserve outcome uncertainty. For local dependencies, carry application binding data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

Dependency inventory identifies individually known, unavailable and unknown sources before reporting aggregate readiness.

# Integration

```text
approved typed internal work and owner services
   ↓
local dependencies
   ↓
local scheduling and scoped outcomes
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible local dependencies work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `WorkerUnavailable`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `service_id`, `contract_edition`, `scope_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two required descriptors are present and one is unknown; aggregate readiness is incomplete and names the missing item.

Apply [L04](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
