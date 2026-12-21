<!-- Maintenance Interval Review evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the maintenance interval review contract for Maintenance `intelligence`. The pinned owner design declares `src/intelligence/maintenance_interval_review.rs` at line 2869.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Work marked complete does not clear inspection or release equipment. Distinguish reported activity, accepted repair and authorized return to service; no technical control procedures. For maintenance interval review, preserve exact asset or work-order scope and evidence edition. Administrative records do not control equipment; an unresolved inspection or quality finding remains open.

# Integration

~~~text
verified maintenance records and documented business cutoffs
   ↓
Maintenance Interval Review evidence boundary
   ↓
maintenance review and qualified performance reporting
~~~

# Scalability

No semantic limit is imposed on eligible maintenance interval review work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InspectionUnverified`, `ReleasePending`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_order_id`, `asset_ref`, `reported_cutoff`, `state_kind`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Work order closes but inspection fails. Availability remains blocked, and no posting or automatic return to service occurs. At the maintenance interval review boundary, make the original observation incomplete while retaining the prior qualified record. Verify: For maintenance interval review, preserve exact asset or work-order scope and evidence edition. Compare source result, not an inferred write.
