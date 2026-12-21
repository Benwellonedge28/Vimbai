<!-- Valuation probability weighted value contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the probability weighted value contract for Valuation `scenarios`. The planned target `src/scenarios/probability_weighted_value.rs` appears in the pinned master at source line 981.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Job completion indicates computation, not adoption, recognition, posting or settlement. Bounds and risk assumptions retain their sources; unsupported overrides cannot change a published edition. For probability weighted value, bind the scenarios record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

# Integration

~~~text
approved valuation request and isolated model providers
   ↓
Valuation probability weighted value contract
   ↓
reviewable valuation evidence and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible probability weighted value work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `ModelIncomplete`, `UnqualifiedOutput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `input_snapshot`, `output_revision`, `review_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A downside scenario produces USD80 versus base USD100; both remain estimates, and neither creates a journal without a separately recognized event and receipt. Verify the probability weighted value result tracks its own scoped evidence; an unavailable owner result stays unresolved.
