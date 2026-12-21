# Ownership

This file owns the reconciliation contract for Api Server `endpoints/banking/bank_feed`. The planned target `src/endpoints/banking/bank_feed/reconciliation.rs` appears in the [pinned master](../../../../API-SERVER-DESIGN.md) at pinned source line 1570.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. For reconciliation, maintain exact currency and amount, original record and scoped receipt kind; only the owner confirms settlement, applied allocation or posting. Delegation boundary: verified statement observation and explicit reconciliation, not custody.

Keep feed matching proposals distinct from independently qualified reconciliation and preserve unmatched items across retries.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
reconciliation
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two equal amount rows with distinct stable IDs are ambiguous absent matching evidence. A qualified owner match of one preserves the other unmatched; rerun only refers to the same result.

Shared acceptance context: Apply [A08](../../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
