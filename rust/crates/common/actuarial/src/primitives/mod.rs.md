# Ownership

This file owns the primitives module surface contract in Actuarial `primitives`. Planned Rust target: `src/primitives/mod.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at source line 382. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../ACTUARIAL-DESIGN.md) at source line 382; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `actuarial_factor`, `actuarial_period`, `age`, `attained_age`, `benefit_amount`, `duration`, `entry_age`, `event_count`, `exposure`, `hazard_rate`, `life_count`, `probability_reference`, `transition_rate`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Reconciliation rule: Primitive facade distinguishes exact financial factor field, period unit and scope metadata without deriving person-level effects. Direct child contracts: `actuarial_factor.rs`, `actuarial_period.rs`, `age.rs`, `attained_age.rs`, `benefit_amount.rs`, `duration.rs`, `entry_age.rs`, `event_count.rs`, `exposure.rs`, `hazard_rate.rs`, `life_count.rs`, `probability_reference.rs`, `transition_rate.rs`.

# Integration

```text
Common exact values and approved assumptions
   ↓
primitives module surface
   ↓
Actuarial typed inputs
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid primitives records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scope, cohort edition and stable aggregate input identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use only qualified aggregate inputs and bound memory, with no personal data ingestion or vague fitted defaults.

# Errors

Use typed InputMissing / ScopeMismatch / UnsupportedCohort / PrecisionUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `value`, `unit`, `basis`, `time`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Two opaque factor records share decimal value but differ period unit and scope; round-trip retains both typed descriptors.

See [D144-A](../../ACTUARIAL-ACCEPTANCE-144.md#d144-a) (NotRun). Keep equal display labels or values while changing approved scope; reject incompatible result. Include one explicit violation of the file-level invariant and compare scoped outcomes.
