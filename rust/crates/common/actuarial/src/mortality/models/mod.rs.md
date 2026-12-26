# Ownership

This file owns the mortality / models module surface contract in Actuarial `mortality/models`. Planned Rust target: `src/mortality/models/mod.rs`. See pinned [Actuarial design](../../../ACTUARIAL-DESIGN.md) at source line 497. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../../ACTUARIAL-DESIGN.md) at source line 497; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `age_period_cohort`, `cairns_blake_dowd`, `custom_mortality_model`, `gompertz`, `gompertz_makeham`, `heligman_pollard`, `lee_carter`, `makeham`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Reconciliation rule: Model-result reference facade imports externally supplied opaque descriptors with explicit source version and coverage, not runnable model definitions. Direct child contracts: `age_period_cohort.rs`, `cairns_blake_dowd.rs`, `custom_mortality_model.rs`, `gompertz.rs`, `gompertz_makeham.rs`, `heligman_pollard.rs`, `lee_carter.rs`, `makeham.rs`.

# Integration

```text
Approved precomputed actuarial model outputs
   ↓
mortality / models module surface
   ↓
Financial model references only
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid mortality/models records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `model_ref`, `edition`, `cohort_ref`, `coverage`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Two fictional model references share display name but distinct source edition; retain both descriptors and no model execution.

See [D144-B](../../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
