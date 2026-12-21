# Ownership

This file owns the bayesian / mcmc module surface contract for Statistics `bayesian/mcmc`. Planned Rust target `src/bayesian/mcmc/mod.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 1023; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Expose the declared local contracts (`chain_configuration`, `chain_state`, `gibbs_sampling`, `hamiltonian_monte_carlo`, `metropolis_hastings`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Expose only named, approved nonsecurity sampling interfaces. Keep declared chain plan, retained draw indices and interruption status across method dispatch.

# Integration

```text
Approved statistical likelihood and explicit seed streams
   ↓
bayesian / mcmc module surface
   ↓
Sampling-chain numeric outputs
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate bayesian/mcmc data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved method/profile, stable sample/run scope and explicit nonsecurity stream edition. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bound chain/replicate states and store only nonsecurity simulation state; no ambient randomness.

# Errors

Use typed UnsupportedSampling / InvalidWeight / ConvergenceUnknown / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `chain_ref`, `seed_ref`, `backend_rev`, `state`, `status`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For a synthetic restocking model, request two chains of ten retained draws and cancel one at five. Return the preserved 10- and 5-draw coverage and a partial posterior; resume only under the identical recorded plan.

Shared acceptance context: Apply [D146-E](../../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.
