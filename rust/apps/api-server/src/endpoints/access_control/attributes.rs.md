# Ownership

This file owns the attributes contract for Api Server `endpoints/access_control`. The planned target `src/endpoints/access_control/attributes.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 1264.

Exact planned placement: [pinned master](../../../API-SERVER-DESIGN.md) at source line 1264; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. For attributes, validate the applicable endpoints / access control interface against its edition and scope. Separate requests, qualified outcomes and unknown response states. Delegation boundary: Access Control grants plus independent Tenancy and Security evidence where applicable.

Reconciliation rule: Attribute descriptors preserve declared types, source revisions and missing/known status, without evaluating a permission.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
attributes
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible attributes work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic descriptors Region revision 2 and Region revision 3 have different source observations; present both, no implied grant.

Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
