# Ownership

This file owns the resource requirements contract for Maintenance `queries`. The planned target `src/queries/resource_requirements.rs` appears in the [pinned master](../../MAINTENANCE-DESIGN.md) at source line 2774.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Work marked complete does not clear inspection or release equipment. Distinguish reported activity, accepted repair and authorized return to service; no technical control procedures. For resource requirements, carry queries data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

A resource requirements projection binds plan edition and requested coverage; actual approvals and requirements must remain separate.

# Integration

```text
verified maintenance records and documented business cutoffs
   ↓
resource requirements
   ↓
maintenance review and qualified performance reporting
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible resource requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InspectionUnverified`, `ReleasePending`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_order_id`, `asset_ref`, `reported_cutoff`, `state_kind`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Office service plan requests 4 labels with no accepted resource response. Query returns requirement 4, approved amount absent, and coverage pending rather than complete.

Apply [M01](../../MAINTENANCE-ACCEPTANCE-176.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
