# Ownership

This file owns the consolidated reports contract for Api Server `endpoints/consolidation`. The planned target `src/endpoints/consolidation/consolidated_reports.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at pinned source line 1899.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. For consolidated reports, pin permitted projection, revision and cursor or range. Transport and materialization statuses are not proof of receiver effect. Delegation boundary: Consolidation owns semantic rules and independent result evidence.

Tie generated report to exact group scope, cutoff and published edition independently; generation is not publication or member posting.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
consolidated reports
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible consolidated reports work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Build R1 for scope G1 at cutoff T. Return generated but not published until matching evidence arrives; a G2 file of identical totals cannot publish G1.

Shared acceptance context: Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
