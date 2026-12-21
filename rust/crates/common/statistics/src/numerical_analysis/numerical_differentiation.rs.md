# Ownership

This file owns the numerical differentiation contract for Statistics `numerical_analysis`. Planned Rust target `src/numerical_analysis/numerical_differentiation.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1307; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use established backend on approved smooth statistical functions only. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Bind finite-difference step, domain and approximation status to the named real business curve; never evaluate outside the approved domain to conceal a boundary.

# Integration

```text
Qualified real statistical functions and data
   ↓
numerical differentiation
   ↓
Bounded numerical statistical results
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate numerical analysis data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `method_ref`, `input`, `support`, `tolerance`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For synthetic inventory cost x² at x=3 and symmetric eligible step 0.1, expect derivative approximately 6. A centered request at x=0 on x≥0 is rejected unless an explicit one-sided policy was selected.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
