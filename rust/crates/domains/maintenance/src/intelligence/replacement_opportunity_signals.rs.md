<!-- Replacement Opportunity Signals evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the replacement opportunity signals contract for Maintenance `intelligence`. The pinned owner design declares `src/intelligence/replacement_opportunity_signals.rs` at line 2870.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Work marked complete does not clear inspection or release equipment. Distinguish reported activity, accepted repair and authorized return to service; no technical control procedures. For replacement opportunity signals, carry intelligence data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
verified maintenance records and documented business cutoffs
   ↓
Replacement Opportunity Signals evidence boundary
   ↓
maintenance review and qualified performance reporting
~~~

# Scalability

No semantic limit is imposed on eligible replacement opportunity signals work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InspectionUnverified`, `ReleasePending`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_order_id`, `asset_ref`, `reported_cutoff`, `state_kind`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Work order closes but inspection fails. Availability remains blocked, and no posting or automatic return to service occurs. At the replacement opportunity signals boundary, make the original observation incomplete while retaining the prior qualified record. Verify: For replacement opportunity signals, carry intelligence data with immutable identity, effective scope and version. Compare source result, not an inferred write.
