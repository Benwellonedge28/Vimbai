# Ownership

This file owns the endpoints / synchronization module surface contract for Api Server `endpoints/synchronization`. The planned target `src/endpoints/synchronization/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 3935.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:3935](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L3935).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `capabilities.rs`, `checkpoints.rs`, `conflict_review.rs`, `delta_retrieval.rs`, `delta_submission.rs`, `device_registration.rs`, `reconciliation.rs`, `routes.rs`, `synchronization_status.rs`. Imports perform no work and confer no authority.

**File-specific invariant:** Expose exactly routes.rs, capabilities.rs, device_registration.rs, synchronization_status.rs, checkpoints.rs, delta_submission.rs, delta_retrieval.rs, conflict_review.rs, reconciliation.rs child descriptors; device registration, delta submission and scope/readiness observations remain independently supplied; catalogue cannot submit work. Direct owner-local child contracts: `capabilities.rs.md`, `checkpoints.rs.md`, `conflict_review.rs.md`, `delta_retrieval.rs.md`, `delta_submission.rs.md`, `device_registration.rs.md`, `reconciliation.rs.md`, `routes.rs.md`, `synchronization_status.rs.md`.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
endpoints / synchronization module surface
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoints / synchronization module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect toy sync catalogue with delta Received and owner application Unknown; preserve entries and no applied result or reconnect.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a08`. This is design qualification only; execution and owner acceptance remain NotRun.
