# Ownership

This file owns the endpoints / calculations module surface contract for Api Server `endpoints/calculations`. The planned target `src/endpoints/calculations/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at pinned source line 3169.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `batch_calculation.rs`, `calculation_request.rs`, `calculation_result.rs`, `calculation_stream.rs`, `calculator_catalogue.rs`, `calculator_descriptor.rs`, `calculator_schema.rs`, `legacy_calculation.rs`, `routes.rs`. Imports perform no work and confer no authority.

Retain per-item and aggregate calculation statuses separately; only completed requested scope earns a complete result.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
endpoints / calculations module surface
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoints / calculations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A streamed calculation with missing last partition returns incomplete even when first items are numeric. A legacy fallback result never upgrades modern qualification.

Shared acceptance context: Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
