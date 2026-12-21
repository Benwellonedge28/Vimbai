# Ownership

This file owns the delta retrieval contract for Api Server `endpoints/synchronization`. The planned target `src/endpoints/synchronization/delta_retrieval.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 3942.

Exact planned placement: [pinned master](../../../API-SERVER-DESIGN.md) at source line 3942; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. For delta retrieval, validate the applicable endpoints / synchronization interface against its edition and scope. Separate requests, qualified outcomes and unknown response states. Delegation boundary: provisional sync state and authorized reconnection, not commitment.

Reconciliation rule: A retrieved delta envelope is a read observation of owner-supplied revisions; retrieval alone changes neither applied state nor financial commitment.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
delta retrieval
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible delta retrieval work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fake delta list contains revision R2 while R1 remains applied; assert retrieval returns R2 without advancing the applied marker or adding a receipt.

Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
