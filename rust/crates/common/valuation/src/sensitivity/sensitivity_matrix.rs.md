<!-- Sensitivity matrix scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the sensitivity matrix contract for Valuation `sensitivity`. The pinned owner design declares `src/sensitivity/sensitivity_matrix.rs` at line 991.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Job completion indicates computation, not adoption, recognition, posting or settlement. Bounds and risk assumptions retain their sources; unsupported overrides cannot change a published edition. For sensitivity matrix, pin the explicit method edition, assumptions, cutoff and numeric context, and tag model output separately from verified observations. Reject unsupported model inputs.

# Integration

~~~text
approved valuation request and isolated model providers
   ↓
Sensitivity matrix scoped evidence
   ↓
reviewable valuation evidence and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible sensitivity matrix work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `ModelIncomplete`, `UnqualifiedOutput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `input_snapshot`, `output_revision`, `review_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two input variables and three simulations form a typed matrix tied to column parameter identities. Missing a cell preserves incomplete coverage rather than compressing row/column alignment.
