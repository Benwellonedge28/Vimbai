# Ownership

This file owns the linear algebra / decomposition module surface contract for Statistics `linear_algebra/decomposition`. Planned Rust target `src/linear_algebra/decomposition/mod.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 1293; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Expose the declared local contracts (`cholesky`, `eigenvalue`, `lu`, `qr`, `singular_value`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Dispatch to a declared real covariance factorization only, retaining method-specific orientation and diagnostics rather than returning an unlabeled factor.

# Integration

```text
Approved real statistical covariance/design inputs
   ↓
linear algebra / decomposition module surface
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

File-specific proposed acceptance (NotRun): For positive-definite store covariance, request Cholesky and verify lower-triangular reconstruction; request the unsupported method tag and require no factor or fallback to QR.

Shared acceptance context: Apply [D146-D](../../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
