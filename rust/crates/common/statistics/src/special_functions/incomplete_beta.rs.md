# Ownership

This file owns the incomplete beta contract for Statistics `special_functions`. Planned Rust target `src/special_functions/incomplete_beta.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 618; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Distinguish regularized and unnormalized outputs. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Choose ordinary versus regularized form and the tail convention explicitly; do not label a truncated integral as a qualified probability without the declared normalization.

# Integration

```text
Approved statistical distribution backends
   ↓
incomplete beta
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

File-specific proposed acceptance (NotRun): For regularized lower form with shapes 2 and 1 and proportion 0.5, check 0.25. Submit an out-of-domain proportion 1.1 and require a domain error rather than a probability of 1.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
