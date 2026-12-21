<!-- Breakdown point scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the breakdown point contract for Statistics `robust`. The pinned owner design declares `src/robust/breakdown_point.rs` at line 1137.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Declare estimator/version and applicable sample assumptions. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified data and estimator tuning
   ↓
Breakdown point scoped evidence
   ↓
Robust statistics
~~~

# Scalability

No semantic limit is imposed on legitimate robust data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `method_ref`, `contamination`, `basis`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** For five observations with a median-type declared estimator, replace zero through five rows in explicitly staged contamination fixtures. Retain each count and setting; do not extrapolate resistance from one perturbed sample.
