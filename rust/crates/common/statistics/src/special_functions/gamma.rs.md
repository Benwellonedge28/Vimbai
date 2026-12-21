# Ownership

This file owns the gamma contract for Statistics `special_functions`. Planned Rust target `src/special_functions/gamma.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 614; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Handle approved supported arguments and undefined poles. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Version the approved real Gamma backend and avoid pretending a pole is a finite normalization constant in synthetic demand models.

# Integration

```text
Approved statistical distribution backends
   ↓
gamma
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

File-specific proposed acceptance (NotRun): On positive inputs 1 and 5 check normalization values 1 and 24. A request at 0 is a pole and cannot produce a qualified finite value.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
