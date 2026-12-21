# Ownership

This file owns the endpoints / access control module surface contract for Api Server `endpoints/access_control`. The planned target `src/endpoints/access_control/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 1260.

Exact planned placement: [pinned master](../../../API-SERVER-DESIGN.md) at source line 1260; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `access_review.rs`, `approvals.rs`, `assignments.rs`, `attributes.rs`, `delegations.rs`, `effective_access.rs`, `permissions.rs`, `policies.rs`, `roles.rs`, `routes.rs`. Imports perform no work and confer no authority.

Reconciliation rule: The module facade exposes only approved typed owner interfaces and keeps descriptor lookup and supplied decision outcomes separate. Direct child contracts: `access_review.rs`, `approvals.rs`, `assignments.rs`, `attributes.rs`, `delegations.rs`, `effective_access.rs`, `permissions.rs`, `policies.rs`, `roles.rs`, `routes.rs`.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
endpoints / access control module surface
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoints / access control module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic role descriptor present and independent review result pending; facade preserves both facts and reports no qualified permission.

Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
