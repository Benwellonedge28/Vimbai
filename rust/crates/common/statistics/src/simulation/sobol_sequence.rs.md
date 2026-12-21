# Ownership

This file owns the sobol sequence contract for Statistics `simulation`. Planned Rust target `src/simulation/sobol_sequence.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1064; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use established approved simulation library and defined dimension/order. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Use the registered sequence edition and dimension order solely for numerical business scenarios; independently declared output chunks must preserve the single serial stream ordering.

# Integration

```text
Approved statistical scenario and explicit seed
   ↓
sobol sequence
   ↓
Reproducible numeric simulations
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate simulation data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved method/profile, stable sample/run scope and explicit nonsecurity stream edition. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bound chain/replicate states and store only nonsecurity simulation state; no ambient randomness.

# Errors

Use typed UnsupportedSampling / InvalidWeight / ConvergenceUnknown / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `simulation_ref`, `model_ref`, `seed_ref`, `budget`, `status`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For a two-dimensional cost fixture, split the first eight eligible points into [0,4) and [4,8), concatenate, and compare pointwise with the registered unsplit reference. Overlap at index 3 is rejected before aggregation.

Shared acceptance context: Apply [D146-E](../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.
