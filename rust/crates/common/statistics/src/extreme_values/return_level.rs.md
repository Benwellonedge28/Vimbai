# Ownership

This file owns the return level contract for Statistics `extreme_values`. Planned Rust target `src/extreme_values/return_level.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1112; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use model horizon and uncertainty, not guarantee. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

A business return-level estimate retains observation window, exposure units, forecast issue time and extrapolation status; do not compare periods in unwarranted units.

# Integration

```text
Qualified aggregate financial tails
   ↓
return level
   ↓
Tail statistical results
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate extreme values data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `model_ref`, `threshold`, `horizon`, `tail`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For approved aggregate weekly demand peaks known at t2, flag a scenario requested outside qualified support rather than treating it as exact. Append a later-known peak at t3 and show the historical t2 estimate and basis are unchanged.

Shared acceptance context: Apply [D146-F](../../STATISTICS-ACCEPTANCE-146.md#d146-f) (NotRun) at this module boundary. Add later information and assert original forecast unchanged, then detect unsupported coverage or evaluation leakage. Compare outcome, coverage and original input references.
