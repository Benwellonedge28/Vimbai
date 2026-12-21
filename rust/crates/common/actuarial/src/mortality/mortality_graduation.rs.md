# Ownership

This file owns the mortality graduation contract in Actuarial `mortality`. Planned Rust target: `src/mortality/mortality_graduation.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 493. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Accept approved smoothed table or financial-model result; preserve raw observations. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Read approved financial model outputs without fitting raw data or extrapolating factors. Keep the original financial observation, approved result and version separate even when numeric values agree.

# Integration

```text
Approved aggregate actuarial observations
   ↓
mortality graduation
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

File-specific proposed acceptance (NotRun): Store original aggregate benefit estimate USD40 and external revised modeled USD40 with independent revision R2. Require both references in a comparison. Replace R2 with an unapproved result and suppress qualified revised output while preserving the original.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
