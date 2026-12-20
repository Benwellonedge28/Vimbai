<!-- Budgeting interaction effect contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the interaction effect contract for Budgeting `variance/decomposition`. The planned target `src/variance/decomposition/interaction_effect.rs` appears in the pinned master at source line 1667.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Align source editions, scope, periods and basis before comparing. Unknown actual is not zero, percentage with zero denominator is undefined, and unexplained residual is retained. Alerts cannot correct authority or post. Keep interaction effect attached to the named variance / decomposition record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
qualified budget and actual snapshots
   ↓
Budgeting interaction effect contract
   ↓
performance reporting and owner review
~~~

# Scalability

No semantic limit is imposed on eligible interaction effect work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `VarianceUndefined`, `ActualMissing`, `BasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MetricId`, `BudgetEdition`, `ActualSnapshot`, `Scope`, `Currency`, `VarianceSign`, `Residual`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A USD 0 budget with USD 15 verified actual gives an absolute difference of USD 15 under the fixture convention and an undefined relative percentage, never 0%. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped interaction effect evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
