# Ownership

This file owns the survival module surface contract for Statistics `survival`. Planned Rust target `src/survival/mod.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at source line 1091; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Expose the declared local contracts (`accelerated_failure_time`, `censoring`, `competing_risks`, `cox_proportional_hazards`, `cumulative_hazard`, `hazard_function`, `kaplan_meier`, `log_rank_test`, `nelson_aalen`, `recurrent_events`, `survival_diagnostics`, `survival_probability`, `time_to_event`, `truncation`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

```text
Qualified approved synthetic time-to-event or equipment records
   ↓
survival module surface
   ↓
Statistical event-time summaries
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate survival data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `series_ref`, `interval`, `status`, `model`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

Apply [D146-F](../../STATISTICS-ACCEPTANCE-146.md#d146-f) (NotRun) at this module boundary. Add later information and assert original forecast unchanged, then detect unsupported coverage or evaluation leakage. Compare outcome, coverage and original input references.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/statistics/STATISTICS-DESIGN.md#L1091) declares this planned module, not an active implementation. Extend [D146-F](../../STATISTICS-ACCEPTANCE-146.md#d146-f) using isolated synthetic fixtures only.

Route synthetic equipment failures, censoring and late entries as distinct typed observations. New observations cannot rewrite an earlier pinned result or fill a missing horizon.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
