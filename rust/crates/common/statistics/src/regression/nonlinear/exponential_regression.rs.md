<!-- Exponential regression scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the exponential regression contract for Statistics `regression/nonlinear`. The pinned owner design declares `src/regression/nonlinear/exponential_regression.rs` at line 872.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Distinguish log fit versus original-scale objective. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified regression inputs
   ↓
Exponential regression scoped evidence
   ↓
Bounded model fits
~~~

# Scalability

No semantic limit is imposed on legitimate regression/nonlinear data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `fit_ref`, `method`, `domain`, `parameters`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** For synthetic rows (0,1), (1,2), (2,4), compare a model exhibiting doubling to a constant response under explicit same-unit basis. A nonpositive observation is invalid only for selected log-fit convention, not discarded quietly.
