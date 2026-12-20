<!-- Maintenance schedule compliance contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the schedule compliance contract for Maintenance `metrics`. The planned target `src/metrics/schedule_compliance.rs` appears in the pinned master at source line 2819.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Work marked complete does not clear inspection or release equipment. Distinguish reported activity, accepted repair and authorized return to service; no technical control procedures. For schedule compliance, carry metrics data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
verified maintenance records and documented business cutoffs
   ↓
Maintenance schedule compliance contract
   ↓
maintenance review and qualified performance reporting
~~~

# Scalability

No semantic limit is imposed on eligible schedule compliance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InspectionUnverified`, `ReleasePending`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_order_id`, `asset_ref`, `reported_cutoff`, `state_kind`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Work order closes but inspection fails. Availability remains blocked, and no posting or automatic return to service occurs. Verify the schedule compliance result tracks its own scoped evidence; an unavailable owner result stays unresolved.
