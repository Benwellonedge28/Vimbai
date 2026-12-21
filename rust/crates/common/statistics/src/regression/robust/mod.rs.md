# Ownership

This file owns the regression / robust module surface contract for Statistics `regression/robust`. Planned Rust target `src/regression/robust/mod.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 864; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Expose the declared local contracts (`huber`, `least_absolute_deviation`, `theil_sen`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Pass explicit outlier policy and robust estimator identity to the registered real business regression; robust estimation is not permission to silently delete the original records.

# Integration

```text
Qualified observations and robustness definitions
   ↓
regression / robust module surface
   ↓
Robust fit outputs
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate regression/robust data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `fit_ref`, `loss`, `tuning`, `uncertainty`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For a synthetic sales fit with observed large residual at row R, use the named robust method and retain R in input coverage and the associated weight evidence. A separate unsupported method emits no fit rather than quietly deleting R.

Shared acceptance context: Apply [D146-D](../../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
