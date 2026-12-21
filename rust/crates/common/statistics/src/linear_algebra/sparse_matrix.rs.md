# Ownership

This file owns the sparse matrix contract for Statistics `linear_algebra`. Planned Rust target `src/linear_algebra/sparse_matrix.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1286; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Distinguish absent observations and mathematical zeros, bounds-check indices. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

The declared real sparse format distinguishes absent structural entries from explicitly missing data and refuses unresolved duplicate coordinates.

# Integration

```text
Qualified real-valued statistical matrix inputs
   ↓
sparse matrix
   ↓
Established numerical library results
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate linear algebra data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `matrix_ref`, `dimension`, `basis`, `conditioning`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For a 2×2 warehouse feature matrix with stored coordinates (0,0)=2 and (1,1)=4, omitted structural entries decode as zeros only under declared semantics. Introduce a second incompatible (1,1) value and require a duplicate-coordinate error.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
