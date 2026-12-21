# Ownership

This file owns the spline regression contract for Statistics `regression/nonlinear`. Planned Rust target `src/regression/nonlinear/spline_regression.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 873; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Pin knots, boundary behavior and qualified domain. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Maintain the explicit knot order and extrapolation policy with fitted coefficients; fallback outside the approved interval has distinct status.

# Integration

```text
Qualified regression inputs
   ↓
spline regression
   ↓
Bounded model fits
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate regression/nonlinear data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `fit_ref`, `method`, `domain`, `parameters`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For a historical synthetic sales spline on months 1–6 with declared interior knots [2,4], a prediction at month 7 must be rejected when extrapolation is forbidden. Replayed output retains original knot IDs and order.

Shared acceptance context: Apply [D146-D](../../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
