# Ownership

This file owns the settlement evidence contract for Api Server `endpoints/insurance`. The planned target `src/endpoints/insurance/settlement_evidence.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at pinned source line 1727.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. For settlement evidence, maintain exact currency and amount, original record and scoped receipt kind; only the owner confirms settlement, applied allocation or posting. Delegation boundary: policy edition, adjudication and settlement as independently evidenced states.

Settlement evidence must match exact claim scope and application and cannot be reused for another nominally equal claim.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
settlement evidence
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible settlement evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A USD22.50 receipt and application for A cannot settle claim B at the same amount. B remains unresolved and A retains the qualified reference.

Shared acceptance context: Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
