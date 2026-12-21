<!-- Src Uncertainty interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `aleatory_uncertainty.rs`, `epistemic_uncertainty.rs`, `error_propagation.rs`, `local_sensitivity.rs`, `measurement_uncertainty.rs`, `model_uncertainty.rs`, `parameter_uncertainty.rs`, `sensitivity_analysis.rs`, `sobol_indices.rs`, `uncertainty_budget.rs`, `uncertainty_propagation.rs`, `uncertainty_source.rs`. The pinned owner design declares `src/uncertainty/mod.rs` at line 1117.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`aleatory_uncertainty`, `epistemic_uncertainty`, `error_propagation`, `global_sensitivity`, `local_sensitivity`, `measurement_uncertainty`, `model_uncertainty`, `parameter_uncertainty`, `sensitivity_analysis`, `sobol_indices`, `uncertainty_budget`, `uncertainty_propagation`, `uncertainty_source`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `aleatory_uncertainty.rs`, `epistemic_uncertainty.rs`, `error_propagation.rs`, `local_sensitivity.rs`, `measurement_uncertainty.rs`, `model_uncertainty.rs`, `parameter_uncertainty.rs`, `sensitivity_analysis.rs`, `sobol_indices.rs`, `uncertainty_budget.rs`, `uncertainty_propagation.rs`, `uncertainty_source.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified data, estimates and scenario outputs
   ↓
Src Uncertainty interface composition
   ↓
Uncertainty descriptors
~~~

# Scalability

No semantic limit is imposed on legitimate uncertainty data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by snapshot revision, original partition ID and declared stable merge tree. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded streaming/parallel work and make approximation and stopped states visible; maintain original partition outcome identity.

# Errors

Use typed DuplicatePartition / IncompatibleSketch / IncompleteCoverage / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `estimate_ref`, `source`, `bound`, `method`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Streaming, duplicate partitions and approximate accuracy (NotRun). Partition same scoped eligible [1,3,5] into P1 [1,3] and P2 [5]. Recombine once to reproduce mean 3 and declared variance; replay original P1 must not change the result. A conflicting partition reuse or watermark gap remains unresolved and cannot look complete. Sketch approximations include selected accuracy and compatibility bounds. For this module, compare closure over `aleatory_uncertainty.rs`, `epistemic_uncertainty.rs`, `error_propagation.rs`, `local_sensitivity.rs`, `measurement_uncertainty.rs`, `model_uncertainty.rs`, `parameter_uncertainty.rs`, `sensitivity_analysis.rs`, `sobol_indices.rs`, `uncertainty_budget.rs`, `uncertainty_propagation.rs`, `uncertainty_source.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
