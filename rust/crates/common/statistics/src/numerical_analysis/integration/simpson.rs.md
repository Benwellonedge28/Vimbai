<!-- Simpson scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the simpson contract for Statistics `numerical_analysis/integration`. The pinned owner design declares `src/numerical_analysis/integration/simpson.rs` at line 1313.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Require declared interval/point interpretation and precision. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved continuous statistical densities
   ↓
Simpson scoped evidence
   ↓
Bounded integration outputs
~~~

# Scalability

No semantic limit is imposed on legitimate numerical analysis/integration data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `method_ref`, `bounds`, `tolerance`, `budget`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** For x squared on [0,2] with equal sample spacing, apply the specified three-point rule and report 8/3 under declared precision. An incomplete final sample must not count as a completed interval.
