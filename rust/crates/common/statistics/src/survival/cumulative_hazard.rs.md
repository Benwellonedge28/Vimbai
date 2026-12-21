# Ownership

This file owns the cumulative hazard contract for Statistics `survival`. Planned Rust target `src/survival/cumulative_hazard.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1097; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Specify approved risk-set/time basis and uncertainty. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Keep the horizon and observed-event definition attached to the cumulative estimate; only qualified intervals enter the reported coverage.

# Integration

```text
Qualified approved synthetic time-to-event or equipment records
   ↓
cumulative hazard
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

File-specific proposed acceptance (NotRun): For stipulated business event-rate increments 0.1 and 0.2 over two qualified periods, compare cumulative values 0.1 and 0.3 under the declared discrete increment convention. Omit the second increment and show incomplete coverage instead of reporting a confirmed flat extension.

Shared acceptance context: Apply [D146-F](../../STATISTICS-ACCEPTANCE-146.md#d146-f) (NotRun) at this module boundary. Add later information and assert original forecast unchanged, then detect unsupported coverage or evaluation leakage. Compare outcome, coverage and original input references.
