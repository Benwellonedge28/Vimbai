# Ownership

This file owns the mortality module surface contract in Actuarial `mortality`. Planned Rust target: `src/mortality/mod.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at source line 468. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../ACTUARIAL-DESIGN.md) at source line 480; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `cause_specific_mortality`, `central_death_rate`, `death_probability`, `excess_mortality`, `expected_deaths`, `force_of_mortality`, `mortality_adjustment`, `mortality_exposure`, `mortality_graduation`, `mortality_improvement`, `mortality_projection`, `mortality_rate`, `mortality_ratio`, `mortality_validation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Reconciliation rule: Aggregate insured-experience metadata facade preserves source category, interval unit and observed coverage independently without person-level prediction. Direct child contracts: `cause_specific_mortality.rs`, `central_death_rate.rs`, `death_probability.rs`, `excess_mortality.rs`, `expected_deaths.rs`, `force_of_mortality.rs`, `mortality_adjustment.rs`, `mortality_exposure.rs`, `mortality_graduation.rs`, `mortality_improvement.rs`, `mortality_projection.rs`, `mortality_rate.rs`, `mortality_ratio.rs`, `mortality_validation.rs`.

# Integration

```text
Approved aggregate actuarial observations
   ↓
mortality module surface
   ↓
Financial mortality table consumers
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid mortality records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `table_ref`, `cohort_ref`, `period`, `measure`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): A toy reference set contains two observed categories and one missing; report coverage incomplete and retain labels without numerical extrapolation.

See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
