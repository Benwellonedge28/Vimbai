# Ownership

This file owns the stratified simulation contract for Statistics `simulation/variance_reduction`. Planned Rust target `src/simulation/variance_reduction/stratified_simulation.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 1074; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Keep stratum weights and independent stream scopes. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Use caller-declared eligible stratum weights from the same business scope, and expose missing strata instead of silently renormalizing.

# Integration

```text
Qualified statistical scenarios and exact seeds
   ↓
stratified simulation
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

File-specific proposed acceptance (NotRun): Stratum averages 10 and 30 with weights 0.25 and 0.75 produce 25. Remove the second mean and return the missing stratum explicitly, not a qualified estimate 10.

Shared acceptance context: Apply [D146-E](../../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.
