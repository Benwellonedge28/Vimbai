# Ownership

This file owns the simulation / variance reduction module surface contract for Statistics `simulation/variance_reduction`. Planned Rust target `src/simulation/variance_reduction/mod.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 1071; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Expose the declared local contracts (`antithetic_variates`, `control_variates`, `importance_sampling`, `stratified_simulation`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Dispatch an explicitly chosen qualified variance-reduction strategy, preserving its distinct coverage requirements and approximation evidence.

# Integration

```text
Qualified statistical scenarios and exact seeds
   ↓
simulation / variance reduction module surface
   ↓
Reduced-variance estimators
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate simulation/variance reduction data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved method/profile, stable sample/run scope and explicit nonsecurity stream edition. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bound chain/replicate states and store only nonsecurity simulation state; no ambient randomness.

# Errors

Use typed UnsupportedSampling / InvalidWeight / ConvergenceUnknown / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `method_ref`, `seed_ref`, `scenario_ref`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): Apply the named stratified strategy to two fully qualified synthetic warehouse strata and record their explicit weights. Request antithetic strategy on those same inputs without pairs and require an incomplete-input result.

Shared acceptance context: Apply [D146-E](../../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.
