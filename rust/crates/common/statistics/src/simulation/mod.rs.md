# Ownership

This file owns the simulation module surface contract for Statistics `simulation`. Planned Rust target `src/simulation/mod.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1056; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Expose the declared local contracts (`convergence_monitor`, `discrete_event_simulation`, `halton_sequence`, `monte_carlo`, `quasi_monte_carlo`, `scenario_simulation`, `simulation_budget`, `simulation_checkpoint`, `simulation_request`, `simulation_result`, `simulation_state`, `sobol_sequence`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Route only registered nonsecurity forecast simulation plans with explicit seed or sequence identity and scope. A checkpoint is never promoted to completed simulation output by the facade.

# Integration

```text
Approved statistical scenario and explicit seed
   ↓
simulation module surface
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

File-specific proposed acceptance (NotRun): Start a synthetic cash-buffer scenario with eight requested draws, interrupt after four, and verify partial coverage survives dispatch and serialization. Reusing the checkpoint under another registered backend must fail qualification.

Shared acceptance context: Apply [D146-E](../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.
