# Ownership

This file owns the erfc contract for Statistics `special_functions`. Planned Rust target `src/special_functions/erfc.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 612; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use stable tail backend rather than inaccurate complement near extremes. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Preserve the declared complementary tail route and statistical precision status without pretending a tiny positive tail is exact zero.

# Integration

```text
Approved statistical distribution backends
   ↓
erfc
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

File-specific proposed acceptance (NotRun): At x=0 verify 1; at x=1 verify about 0.157299 under declared tolerance. In a far-tail fixture independently compare against the registered reference and report underflow explicitly if needed.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
