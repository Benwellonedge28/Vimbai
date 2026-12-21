# Ownership

This file owns the cox proportional hazards contract for Statistics `survival`. Planned Rust target `src/survival/cox_proportional_hazards.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1101; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use approved synthetic/business analysis and check proportionality. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

The approved duration model for synthetic invoice resolution requires explicit proportionality assumptions, tied-time policy and known-as-of observations; do not interpret fitted coefficients as causal.

# Integration

```text
Qualified approved synthetic time-to-event or equipment records
   ↓
cox proportional hazards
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

File-specific proposed acceptance (NotRun): Supply five synthetic invoice durations with two same-time resolutions and one right-censored invoice. Preserve the declared tie convention in diagnostics; replacing it by an unsupported convention prevents a qualified fit.

Shared acceptance context: Apply [D146-F](../../STATISTICS-ACCEPTANCE-146.md#d146-f) (NotRun) at this module boundary. Add later information and assert original forecast unchanged, then detect unsupported coverage or evaluation leakage. Compare outcome, coverage and original input references.
