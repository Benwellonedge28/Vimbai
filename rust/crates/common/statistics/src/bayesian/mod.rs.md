# Ownership

This file owns the bayesian module surface contract for Statistics `bayesian`. Planned Rust target `src/bayesian/mod.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1010; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Expose the declared local contracts (`bayes_factor`, `conjugate_prior`, `credible_interval`, `empirical_bayes`, `hierarchical_model`, `likelihood`, `posterior`, `posterior_predictive`, `prior`, `variational_inference`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Keep approved synthetic business priors, likelihood plans, sampling outputs and diagnostics distinct. Dataset or model revisions invalidate reuse rather than being silently substituted.

# Integration

```text
Approved prior/likelihood and qualified sample
   ↓
bayesian module surface
   ↓
Posterior statistical evidence
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate bayesian data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved method/profile, stable sample/run scope and explicit nonsecurity stream edition. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bound chain/replicate states and store only nonsecurity simulation state; no ambient randomness.

# Errors

Use typed UnsupportedSampling / InvalidWeight / ConvergenceUnknown / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `model_ref`, `prior_ref`, `likelihood_ref`, `coverage`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): Start a demand-estimation plan with sales snapshot S1 and prior P1, then attempt to replay draws under prior P2. Reject mismatched lineage before exposing a qualified posterior; the S1/P1 replay retains both references.

Shared acceptance context: Apply [D146-E](../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.
