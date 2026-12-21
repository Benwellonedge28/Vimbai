# Ownership

This file owns the independent component analysis contract for Statistics `multivariate`. Planned Rust target `src/multivariate/independent_component_analysis.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at source line 993; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

State scale/sign indeterminacy and approved backend. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

```text
Scoped qualified feature matrices
   ↓
independent component analysis
   ↓
Multivariate statistical projections
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate multivariate data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `dataset_ref`, `feature_schema`, `method`, `result`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/statistics/STATISTICS-DESIGN.md#L993) declares this planned module, not an active implementation. Extend [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) using isolated synthetic fixtures only.

Two identical business measurements cannot identify two components. A supported one-component comparison is evaluated under pinned sign and scale, not raw signed scores.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
