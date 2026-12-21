# Ownership

This file owns the ornstein uhlenbeck contract for Statistics `stochastic`. Planned Rust target `src/stochastic/ornstein_uhlenbeck.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1051; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use established numeric financial scenario backend with explicit time units. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Qualify only the registered mean-reverting business simulation with explicit elapsed-time units; degenerate zero-volatility cases retain model provenance.

# Integration

```text
Approved numeric model parameters for economic simulations
   ↓
ornstein uhlenbeck
   ↓
Stochastic statistical outputs
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate stochastic data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved method/profile, stable sample/run scope and explicit nonsecurity stream edition. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bound chain/replicate states and store only nonsecurity simulation state; no ambient randomness.

# Errors

Use typed UnsupportedSampling / InvalidWeight / ConvergenceUnknown / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `model_ref`, `state`, `period`, `seed_ref`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): Starting simulated aggregate workload at its declared long-run mean 8 with zero volatility produces 8 at each supported grid time; invalid time units cannot reuse that result.

Shared acceptance context: Apply [D146-E](../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.
