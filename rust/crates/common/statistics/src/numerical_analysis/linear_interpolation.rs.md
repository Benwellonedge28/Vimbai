<!-- Linear interpolation scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the linear interpolation contract for Statistics `numerical_analysis`. The pinned owner design declares `src/numerical_analysis/linear_interpolation.rs` at line 1303.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Require sorted distinct coordinates and eligible interval. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified real statistical functions and data
   ↓
Linear interpolation scoped evidence
   ↓
Bounded numerical statistical results
~~~

# Scalability

No semantic limit is imposed on legitimate numerical analysis data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `method_ref`, `input`, `support`, `tolerance`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** For equal-unit endpoints (0,2) and (4,6), value at 1 is 3 under explicit linear interpolation. A query outside the interval is separately unsupported unless a selected extrapolation rule allows it.
