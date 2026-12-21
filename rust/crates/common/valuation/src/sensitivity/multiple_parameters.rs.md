<!-- Multiple parameters scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the multiple parameters contract for Valuation `sensitivity`. The pinned owner design declares `src/sensitivity/multiple_parameters.rs` at line 990.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Job completion indicates computation, not adoption, recognition, posting or settlement. Bounds and risk assumptions retain their sources; unsupported overrides cannot change a published edition. For multiple parameters, bind the sensitivity record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

# Integration

~~~text
approved valuation request and isolated model providers
   ↓
Multiple parameters scoped evidence
   ↓
reviewable valuation evidence and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible multiple parameters work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `ModelIncomplete`, `UnqualifiedOutput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `input_snapshot`, `output_revision`, `review_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two named perturbations use rate +0.01 and quantity -2 in separate dimensions. Return labelled comparison with both dimensions preserved; missing one perturbation does not become a zero shift.
