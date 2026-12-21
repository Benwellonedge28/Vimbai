# Ownership

This file owns the failure distribution contract for Statistics `reliability`. Planned Rust target `src/reliability/failure_distribution.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at source line 1257; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use approved historical scope and fitted uncertainty, not failure exploitation. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

```text
Qualified civilian administrative component histories
   ↓
failure distribution
   ↓
Reliability descriptive results
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate reliability data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `dataset_ref`, `mode`, `time_basis`, `model`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

Apply [D146-F](../../STATISTICS-ACCEPTANCE-146.md#d146-f) (NotRun) at this module boundary. Add later information and assert original forecast unchanged, then detect unsupported coverage or evaluation leakage. Compare outcome, coverage and original input references.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/statistics/STATISTICS-DESIGN.md#L1257) declares this planned module, not an active implementation. Extend [D146-F](../../STATISTICS-ACCEPTANCE-146.md#d146-f) using isolated synthetic fixtures only.

A forecast fitted at t2 uses only synthetic bench-fan lifetimes observed by that cut. A 99-hour failure learned later may update assessment, not recreate the original fit.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
