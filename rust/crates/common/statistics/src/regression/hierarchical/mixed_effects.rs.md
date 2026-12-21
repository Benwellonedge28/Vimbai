# Ownership

This file owns the mixed effects contract for Statistics `regression/hierarchical`. Planned Rust target `src/regression/hierarchical/mixed_effects.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 878; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Separate fixed/random features, grouped uncertainty and convergence. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Keep fixed and group-dependent random design matrices explicitly separate; group-level output does not substitute for population effects.

# Integration

```text
Qualified nested statistical observations
   ↓
mixed effects
   ↓
Hierarchical model results
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate regression/hierarchical data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `fit_ref`, `levels`, `group_ref`, `assumptions`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For synthetic store demand with an intercept and two named branch effects, request fixed estimates and branch-level estimates separately; unknown branch identifiers reject or produce an explicitly unqualified branch result, never silently bind to the first branch.

Shared acceptance context: Apply [D146-D](../../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
