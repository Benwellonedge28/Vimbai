# Ownership

This file owns the purchases journal contract for Api Server `endpoints/accounting/subsidiary_journals`. The planned target `src/endpoints/accounting/subsidiary_journals/purchases_journal.rs` appears in the [pinned master](../../../../API-SERVER-DESIGN.md) at pinned source line 1342.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. For purchases journal, maintain exact currency and amount, original record and scoped receipt kind; only the owner confirms settlement, applied allocation or posting. Delegation boundary: Accounting recognition and rule edition; durable journal effects are independently confirmed by Ledger Services.

Keep supplier bill evidence and committed journal references distinct; no projections in actual postings list.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
purchases journal
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible purchases journal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A draft supplier bill USD20 is excluded from qualified postings until exact posting receipt is available. A receipt for another supplier cannot substitute.

Shared acceptance context: Apply [A08](../../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
