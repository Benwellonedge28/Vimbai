<!-- Interpolation scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the interpolation contract for Statistics `numerical_analysis`. The pinned owner design declares `src/numerical_analysis/interpolation.rs` at line 1302.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Pin approved interpolation, compatible units and no default extrapolation. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified real statistical functions and data
   ↓
Interpolation scoped evidence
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

**Proposed; NotRun.** For in-support query at stored knot 2 with observed value 7, preserve that observed value and provenance separately from a calculated interior point. Different extrapolation policy cannot silently change the exact observation.
