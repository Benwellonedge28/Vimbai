# Ownership

This file owns the lu contract for Statistics `linear_algebra/decomposition`. Planned Rust target `src/linear_algebra/decomposition/lu.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 1296; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Delegate compatible real-valued numerical fitting operations, retain pivot/status provenance. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Any row permutation and the convention used to reconstruct a real sales-feature matrix are emitted together; successful decomposition alone does not guarantee invertibility.

# Integration

```text
Approved real statistical covariance/design inputs
   ↓
lu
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

File-specific proposed acceptance (NotRun): For [[0,2],[1,3]], test reconstruction using the declared permutation convention and verify a nonidentity row permutation for partial pivoting. Add an identical-row fixture and assert singular solve status.

Shared acceptance context: Apply [D146-D](../../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
