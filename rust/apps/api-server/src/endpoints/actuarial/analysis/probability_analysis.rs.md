# Ownership

This file owns the probability analysis contract for Api Server `endpoints/actuarial/analysis`. The planned target `src/endpoints/actuarial/analysis/probability_analysis.rs` appears in the [pinned master](../../../../API-SERVER-DESIGN.md) at pinned source line 1764.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. For probability analysis, validate the applicable endpoints / actuarial / analysis interface against its edition and scope. Separate requests, qualified outcomes and unknown response states. Delegation boundary: Actuarial owns semantic rules and independent result evidence.

Republish only approved aggregate financial state probabilities and accepted coverage metadata; do not estimate individual or biological outcomes.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
probability analysis
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible probability analysis work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Three qualified administrative financial states carry 0.7, 0.2 and 0.1; return exact total 1.0. Omit the third input and return incomplete rather than normalized two-state output.

Shared acceptance context: Apply [A08](../../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
