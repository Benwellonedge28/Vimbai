<!-- Influence function scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the influence function contract for Statistics `robust`. The pinned owner design declares `src/robust/influence_function.rs` at line 1136.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Limit to supported fitted distribution and numeric point. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified data and estimator tuning
   ↓
Influence function scoped evidence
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

**Proposed; NotRun.** Synthetic location measure moves from 2 to 2.01 after a small declared change in empirical mass. Preserve stated perturbation weight and estimator edition; zero weight cannot produce a finite normalized influence.
