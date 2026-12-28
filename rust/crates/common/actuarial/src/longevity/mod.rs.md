# Ownership

This file owns the longevity module surface contract in Actuarial `longevity`. Planned Rust target: `src/longevity/mod.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at source line 525. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../ACTUARIAL-DESIGN.md) at source line 525; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `complete_expectation`, `curtate_expectation`, `life_expectancy`, `lifetime_distribution`, `longevity_improvement`, `longevity_projection`, `longevity_scenario`, `longevity_stress`, `longevity_validation`, `remaining_lifetime`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Reconciliation rule: Reference facade retains source-provided aggregate time-factor types, units and coverage independently without estimating personal longevity. Direct child contracts: `complete_expectation.rs`, `curtate_expectation.rs`, `life_expectancy.rs`, `lifetime_distribution.rs`, `longevity_improvement.rs`, `longevity_projection.rs`, `longevity_scenario.rs`, `longevity_stress.rs`, `longevity_validation.rs`, `remaining_lifetime.rs`.

# Integration

```text
Approved aggregate actuarial tables
   ↓
longevity module surface
   ↓
Contingent valuation inputs
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid longevity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `table_ref`, `scenario_ref`, `cohort_ref`, `period`, `factor`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Synthetic continuous and whole-period descriptors share source but differ type; read view preserves each and coverage grade.

See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
