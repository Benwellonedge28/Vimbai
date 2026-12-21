# Ownership

This file owns the process uncertainty contract in Actuarial `uncertainty`. Planned Rust target: `src/uncertainty/process_uncertainty.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 980. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use approved mathematical variance component with context, not clinical process. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Treat approved process variation as an aggregate financial model statistic with expected observation interval and compatible squared units, separate from parameter uncertainty.

# Integration

```text
Qualified actuary model outputs and coverage
   ↓
process uncertainty
   ↓
Uncertainty representation
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid uncertainty records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved model edition, baseline snapshot and declared perturbation identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Only aggregate financial scenarios with bounded approved inputs; no disease mechanism, physical or personalized simulation.

# Errors

Use typed UnreviewedModel / ModelDomainInvalid / IncomparableScenario / UnsupportedUse outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `model_ref`, `interval`, `coverage`, `basis`, `reason`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): At monthly basis accept an approved USD² 25 process-variance term with distinct parameter term USD² 4. Supply process variance in plain USD or for the wrong interval and require a typed basis mismatch, not a total of 29.

Shared acceptance context: See [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) (NotRun). Use same reported value with different scope and confirm independent approval remains required. Include one explicit violation of the file-level invariant and compare scoped outcomes.
