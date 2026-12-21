# Ownership

This file owns the actuarial present value contract in Actuarial `life_contingencies`. Planned Rust target: `src/life_contingencies/actuarial_present_value.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 574. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Discount approved probability-weighted amounts from exact dated basis. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Apply the supplied discount factor associated with each weighted flow's due period and requested valuation date. Preserve factor revision and currency; a factor from another valuation basis cannot substitute even when its numeric value is identical.

# Integration

```text
Approved actuarial table and scheduled amounts
   ↓
actuarial present value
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

File-specific proposed acceptance (NotRun): At approved valuation V1, discount synthetic probability-weighted USD50 and USD20 using exact due-period factors 4/5 and 3/4. Expect USD55 at V1, preserving both factor references. Provide the 3/4 factor for V2 only and expect BasisMismatch, not a qualified combined value.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
