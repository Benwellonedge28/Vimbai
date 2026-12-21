# Ownership

This file owns the generalised linear contract for Statistics `regression/generalised`. Planned Rust target `src/regression/generalised/generalised_linear.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 849; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Check family/link compatibility and convergence. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Bind response domain, family and link configuration before fitting and retain numerical convergence status; lack of convergence is not a model fit.

# Integration

```text
Authorized statistical fit inputs
   ↓
generalised linear
   ↓
GLM outputs
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate regression/generalised data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `fit_ref`, `family`, `link`, `features`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): Use a named supported Poisson log-link and nonnegative store order counts. Swap to a family/link pair absent from the supported registry, require UnsupportedMethod and no coefficients.

Shared acceptance context: Apply [D146-D](../../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
