# Ownership

This file owns the erf contract for Statistics `special_functions`. Planned Rust target `src/special_functions/erf.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 611; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Pin numeric range and error bound for statistical probabilities. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Register the real error-function backend and tolerance used by business demand diagnostics; approximate output must not be flagged as exact.

# Integration

```text
Approved statistical distribution backends
   ↓
erf
   ↓
Special-function references
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate special functions data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `function_ref`, `input`, `domain`, `exactness`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For x=0 check 0, and for x=1 and -1 check opposite signs and magnitudes agreeing within tolerance. A nonfinite input must not produce a qualified finite result.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
