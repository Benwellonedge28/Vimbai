# Ownership

This file owns the log gamma contract for Statistics `special_functions`. Planned Rust target `src/special_functions/log_gamma.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 615; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Keep logarithm and sign conventions explicit under approved domain. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Distinguish a finite log-normalization from overflow in the unlogged scale and pin the backend's domain convention.

# Integration

```text
Approved statistical distribution backends
   ↓
log gamma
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

File-specific proposed acceptance (NotRun): For positive input 5, require approximate ln(24). Independently verify 500 yields a finite qualified log result under the supported backend even if the ordinary Gamma representation overflows; reject a pole.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
