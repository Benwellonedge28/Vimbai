# Ownership

This file owns the endpoints / transport / operations module surface contract for Api Server `endpoints/transport/operations`. The planned target `src/endpoints/transport/operations/mod.rs` appears in the [pinned master](../../../../API-SERVER-DESIGN.md) at source line 2088.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:2088](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L2088).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `dispatch.rs`, `disruptions.rs`, `trip_completion.rs`, `trip_progress.rs`, `trips.rs`. Imports perform no work and confer no authority.

**File-specific invariant:** Expose exactly trips.rs, dispatch.rs, trip_progress.rs, trip_completion.rs, disruptions.rs child descriptors; transport work-order request and owner execution/receipt observations are separate; catalogue never dispatches equipment or determines movement. Direct owner-local child contracts: `dispatch.rs.md`, `disruptions.rs.md`, `trip_completion.rs.md`, `trip_progress.rs.md`, `trips.rs.md`.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
endpoints / transport / operations module surface
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoints / transport / operations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A08](../../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect toy transport catalogue with requested dispatch Pending and owner completion Unknown, preserve entries without operating equipment or sending anything.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a08`. This is design qualification only; execution and owner acceptance remain NotRun.
