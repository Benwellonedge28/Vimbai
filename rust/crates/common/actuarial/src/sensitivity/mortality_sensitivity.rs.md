# Ownership

This file owns the mortality sensitivity contract in Actuarial `sensitivity`. Planned Rust target: `src/sensitivity/mortality_sensitivity.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 992. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compare supplied aggregate table variants only. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

An aggregate financial valuation comparison relies on two approved model-table variants and a matching scope; do not fit or model underlying events, make person-level predictions, or change recorded amounts.

# Integration

```text
Pinned baseline and qualified assumption deltas
   ↓
mortality sensitivity
   ↓
Financial sensitivity results
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid sensitivity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved model edition, baseline snapshot and declared perturbation identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Only aggregate financial scenarios with bounded approved inputs; no disease mechanism, physical or personalized simulation.

# Errors

Use typed UnreviewedModel / ModelDomainInvalid / IncomparableScenario / UnsupportedUse outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `scenario_ref`, `assumption_ref`, `delta`, `period`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): For matching approved model variants, compare synthetic modeled benefit estimates USD50 and USD60 and report a USD10 model delta. Switch the second amount to an unauthorized table version and retain only the original qualified result.

Shared acceptance context: See [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) (NotRun). Use same reported value with different scope and confirm independent approval remains required. Include one explicit violation of the file-level invariant and compare scoped outcomes.
