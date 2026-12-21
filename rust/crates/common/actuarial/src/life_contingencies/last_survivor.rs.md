# Ownership

This file owns the last survivor contract in Actuarial `life_contingencies`. Planned Rust target: `src/life_contingencies/last_survivor.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 582. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use approved aggregate joint distribution, not assumptions about persons. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Consume a separately approved portfolio-level aggregate benefit continuation weight for the declared last-covered-leg condition. Do not replace it by a sum of standalone or first-exit weights.

# Integration

```text
Approved actuarial table and scheduled amounts
   ↓
last survivor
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

File-specific proposed acceptance (NotRun): For a synthetic two-leg benefit bound to last-covered-leg policy L, apply externally approved continuation weight 4/5 to USD25 for modeled USD20. Give the identical 4/5 under first-exit policy F and expect basis mismatch despite numeric equality.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
