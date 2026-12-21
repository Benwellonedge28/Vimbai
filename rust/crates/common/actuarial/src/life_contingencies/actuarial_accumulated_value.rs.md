# Ownership

This file owns the actuarial accumulated value contract in Actuarial `life_contingencies`. Planned Rust target: `src/life_contingencies/actuarial_accumulated_value.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 575. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use stated financial growth factors and qualifying payment assumptions. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Apply the approved growth interval from each weighted flow's dated basis to one common later measurement date, preserving method revision and currency. A factor for the opposite interval or wrong endpoint cannot be reused.

# Integration

```text
Approved actuarial table and scheduled amounts
   ↓
actuarial accumulated value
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

File-specific proposed acceptance (NotRun): Supply exact USD40 weighted at period 1 and USD20 weighted at period 2, with approved factors 5/4 and 1 to period 2. Expect exact USD70 as modeled accumulated value at period 2. Offer a 5/4 factor for period 0 to period 2 instead, and require an unresolved basis rather than that result.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
