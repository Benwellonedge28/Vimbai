# Ownership

This file owns the hypergeometric function contract for Statistics `special_functions`. Planned Rust target `src/special_functions/hypergeometric_function.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 622; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use established statistical backend only under supported parameter region. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Bind the supported function family and parameter-domain edition for the business statistical model; apparent convergence must not mask an unsupported domain.

# Integration

```text
Approved statistical distribution backends
   ↓
hypergeometric function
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

File-specific proposed acceptance (NotRun): For registered real ₂F₁ with finite supported parameters a=1,b=1,c=2 and argument 0, verify normalized result 1. Submit c=0 with nonzero argument and require a domain or unsupported status.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
