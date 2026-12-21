# Ownership

This file owns the joint life contract in Actuarial `life_contingencies`. Planned Rust target: `src/life_contingencies/joint_life.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 581. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Require explicit joint qualifying event and approved dependency representation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

The compound financial trigger requires the exact two plan legs, specified joint qualifying condition, matching interval, and an approved aggregate joint weight; labels and marginal amounts are insufficient.

# Integration

```text
Approved actuarial table and scheduled amounts
   ↓
joint life
   ↓
Financial contingent payment math
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid life contingencies records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `payment_ref`, `contingency`, `amount_currency`, `period`, `probability`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): For synthetic plan legs A/B, use an externally supplied approved joint-and weight 3/10 and eligible USD100 to obtain USD30 contingent. Supply an approved joint-or weight for the same IDs instead and refuse to present it as the joint-and result.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
