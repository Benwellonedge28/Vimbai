# Ownership

This file owns the bisection contract for Statistics `numerical_analysis/root_finding`. Planned Rust target `src/numerical_analysis/root_finding/bisection.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 1319; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use known-support real quantile inversion, bracket and qualified residual. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Use the registered real business objective and a qualified bracket; endpoints and stop criteria are part of result evidence.

# Integration

```text
Approved continuous statistical quantile functions
   ↓
bisection
   ↓
Bounded real root outputs
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate numerical analysis/root finding data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `method_ref`, `domain`, `bracket`, `tolerance`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): A synthetic break-even function x−2 on [0,4] yields 2 within tolerance. Bracket [3,4] fails the sign-change requirement and returns no qualified crossing.

Shared acceptance context: Apply [D146-D](../../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
