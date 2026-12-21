# Ownership

This file owns the jump process contract for Statistics `stochastic`. Planned Rust target `src/stochastic/jump_process.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1052; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use supplied aggregate financial shock assumptions; no attack or biological mechanisms. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Accept explicit synthetic business-event timing and size eligibility; a modeled jump at an equal timestamp follows declared stable tie order.

# Integration

```text
Approved numeric model parameters for economic simulations
   ↓
jump process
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

File-specific proposed acceptance (NotRun): Apply synthetic stock adjustments +3 and -2 at timestamp 4 with ordered event IDs and preserve both IDs and net +1. Reuse one ID with a different value and reject the conflicting replay.

Shared acceptance context: Apply [D146-E](../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.
