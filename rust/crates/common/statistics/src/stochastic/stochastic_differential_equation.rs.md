# Ownership

This file owns the stochastic differential equation contract for Statistics `stochastic`. Planned Rust target `src/stochastic/stochastic_differential_equation.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1053; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use approved established financial simulation backend, no general symbolic/attack usage. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

The business forecast fixture binds the approved real drift, volatility convention and step grid independently; fixed numerical discretization does not assert exact dynamics.

# Integration

```text
Approved numeric model parameters for economic simulations
   ↓
stochastic differential equation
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

File-specific proposed acceptance (NotRun): For the zero-drift zero-volatility synthetic inventory benchmark, every step retains the starting level 6; omit step width and require MissingDiscretization rather than a default interval.

Shared acceptance context: Apply [D146-E](../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.
