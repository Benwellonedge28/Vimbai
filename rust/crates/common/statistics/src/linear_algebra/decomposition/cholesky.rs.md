# Ownership

This file owns the cholesky contract for Statistics `linear_algebra/decomposition`. Planned Rust target `src/linear_algebra/decomposition/cholesky.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 1294; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Require eligible positive-definite statistical matrix and report tolerance failures. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

A requested positive-definite covariance factor must satisfy the declared reconstruction residual and triangular orientation; a merely semidefinite input cannot masquerade as a supported factorization.

# Integration

```text
Approved real statistical covariance/design inputs
   ↓
cholesky
   ↓
Established factorization results
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate linear algebra/decomposition data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `matrix_ref`, `method`, `rank`, `tolerance`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For diagonal feature covariance [4,9], reconstruct from lower diagonal factor [2,3]. A zero covariance diagonal triggers the named positive-definiteness failure for this path.

Shared acceptance context: Apply [D146-D](../../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
