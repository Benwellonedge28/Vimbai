<!-- Maintenance abnormal repair cost signals contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the abnormal repair cost signals contract for Maintenance `intelligence`. The planned target `src/intelligence/abnormal_repair_cost_signals.rs` appears in the pinned master at source line 2866.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Work marked complete does not clear inspection or release equipment. Distinguish reported activity, accepted repair and authorized return to service; no technical control procedures. For abnormal repair cost signals, retain exact amount and unit, original transaction ID and owner evidence. Match only independently supported quantities/amounts and do not infer commitment from transport.

# Integration

~~~text
verified maintenance records and documented business cutoffs
   ↓
Maintenance abnormal repair cost signals contract
   ↓
maintenance review and qualified performance reporting
~~~

# Scalability

No semantic limit is imposed on eligible abnormal repair cost signals work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InspectionUnverified`, `ReleasePending`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_order_id`, `asset_ref`, `reported_cutoff`, `state_kind`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Work order closes but inspection fails. Availability remains blocked, and no posting or automatic return to service occurs. Verify the abnormal repair cost signals result tracks its own scoped evidence; an unavailable owner result stays unresolved.
