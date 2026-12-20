<!-- Gaussian quadrature scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the gaussian quadrature contract for Statistics `numerical_analysis/integration`. The pinned owner design declares `src/numerical_analysis/integration/gaussian_quadrature.rs` at line 1314.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Use established rule and compatible integrand/support. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved continuous statistical densities
   ↓
Gaussian quadrature scoped evidence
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

**Proposed; NotRun.** Integrate a constant 2 over synthetic interval [0,3] using the supplied degree-appropriate quadrature, expecting 6 and declared approximation grade. Unsupported orientation or missing bounds remain explicit.
