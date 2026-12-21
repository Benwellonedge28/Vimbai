<!-- Cooks distance scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the cooks distance contract for Statistics `regression/diagnostics`. The pinned owner design declares `src/regression/diagnostics/cooks_distance.rs` at line 892.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Use qualified leverage/residual and disclosed thresholds only. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified regression results and observations
   ↓
Cooks distance scoped evidence
   ↓
Fit diagnostics
~~~

# Scalability

No semantic limit is imposed on legitimate regression/diagnostics data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `fit_ref`, `diagnostic`, `method`, `value`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Use a synthetic regression where one observation far from center strongly changes the fitted slope when removed; report that observation's influence under its exact row ID. A missing residual fit does not qualify a zero influence.
