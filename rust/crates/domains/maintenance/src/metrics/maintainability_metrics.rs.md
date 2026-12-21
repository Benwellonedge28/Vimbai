<!-- Maintenance maintainability metrics contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the maintainability metrics contract for Maintenance `metrics`. The planned target `src/metrics/maintainability_metrics.rs` appears in the pinned master at source line 2817.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Work marked complete does not clear inspection or release equipment. Distinguish reported activity, accepted repair and authorized return to service; no technical control procedures. For maintainability metrics, distinguish not-run, incomplete, verified empty and observed result. Pin original inputs and disclose only authorized evidence

# Integration

~~~text
verified maintenance records and documented business cutoffs
   ↓
Maintenance maintainability metrics contract
   ↓
maintenance review and qualified performance reporting
~~~

# Scalability

No semantic limit is imposed on eligible maintainability metrics work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `InspectionUnverified`, `ReleasePending`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `work_order_id`, `asset_ref`, `reported_cutoff`, `state_kind`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Work order closes but inspection fails. Availability remains blocked, and no posting or automatic return to service occurs. Check the maintainability metrics boundary against the named owner proof.
