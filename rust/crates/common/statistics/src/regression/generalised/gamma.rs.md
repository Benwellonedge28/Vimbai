# Ownership

This file owns the gamma contract for Statistics `regression/generalised`. Planned Rust target `src/regression/generalised/gamma.rs`. The pinned [Statistics design](../../../STATISTICS-DESIGN.md) declares it at pinned source line 854; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Require positive response and qualified link. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Only strictly positive response observations enter the qualified Gamma fit; zero is an invalid observation value for this model, not a missing value.

# Integration

```text
Authorized statistical fit inputs
   ↓
gamma
   ↓
GLM outputs
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate regression/generalised data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `fit_ref`, `family`, `link`, `features`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For aggregated strictly positive invoice amounts [10,20,30] record three eligible rows; set the second amount to 0 and expect a response-domain error on its row, distinct from missing.

Shared acceptance context: Apply [D146-D](../../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
