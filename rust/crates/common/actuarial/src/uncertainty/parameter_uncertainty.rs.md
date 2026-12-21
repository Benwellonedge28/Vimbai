# Ownership

This file owns the parameter uncertainty contract in Actuarial `uncertainty`. Planned Rust target: `src/uncertainty/parameter_uncertainty.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 979. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Retain fitted input assumptions and version, never implicitly fixed. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Keep approved parameter versions and their stated uncertainty even when estimates share the same point value. Changing parameter precision or bounds is a new model input.

# Integration

```text
Qualified actuary model outputs and coverage
   ↓
parameter uncertainty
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

File-specific proposed acceptance (NotRun): For an approved financial loss-rate parameter 0.10 with bounds [0.08,0.12] at V1, retain all three. Present the same 0.10 in V2 without bounds and refuse to reuse V1 bounds or reinterpret V2 as exact.

Shared acceptance context: See [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) (NotRun). Use same reported value with different scope and confirm independent approval remains required. Include one explicit violation of the file-level invariant and compare scoped outcomes.
