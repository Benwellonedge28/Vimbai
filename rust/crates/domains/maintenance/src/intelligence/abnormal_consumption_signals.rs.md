# Ownership

This file owns the abnormal consumption signals contract for Maintenance `intelligence`. The planned target `src/intelligence/abnormal_consumption_signals.rs` appears in the [pinned master](../../MAINTENANCE-DESIGN.md) at source line 2864.

Exact repository placement verified against [pinned master](../../MAINTENANCE-DESIGN.md) line 2864 for `rust/crates/domains/maintenance/src/intelligence/abnormal_consumption_signals.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Work marked complete does not clear inspection or release equipment. Distinguish reported activity, accepted repair and authorized return to service; no technical control procedures. For abnormal consumption signals, carry intelligence data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

Reconciliation rule: An ordinary office expense-consumption discrepancy report is a separately sourced observation, not a confirmed fault, allegation or physical diagnosis.

# Integration

```text
verified maintenance records and documented business cutoffs
   ↓
abnormal consumption signals
   ↓
maintenance review and qualified performance reporting
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible abnormal consumption signals work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InspectionUnverified`, `ReleasePending`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_order_id`, `asset_ref`, `reported_cutoff`, `state_kind`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two office supply notes disagree on expense allocation; show discrepancy record pending independent review, without assumed equipment condition.

Case trace: [m01](../../MAINTENANCE-ACCEPTANCE-176.md#m01).

Apply [M01](../../MAINTENANCE-ACCEPTANCE-176.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
