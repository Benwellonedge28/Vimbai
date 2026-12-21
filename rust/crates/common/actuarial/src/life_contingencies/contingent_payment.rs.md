# Ownership

This file owns the contingent payment contract in Actuarial `life_contingencies`. Planned Rust target: `src/life_contingencies/contingent_payment.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 571. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Record mathematical expectation, not entitlement or actual payment. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

An approved aggregate trigger probability and amount must bind to the same payment term, currency, cutoff and qualifying state. Emit the expected payment as a calculation with both inputs retained, never as an approved, accrued or paid benefit. An explicit zero probability produces exact zero only with otherwise valid terms.

# Integration

```text
Approved actuarial table and scheduled amounts
   ↓
contingent payment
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

File-specific proposed acceptance (NotRun): Supply a synthetic USD60 payment conditional on an approved aggregate financial trigger of 1/4, matching term and cutoff. Expect exact USD15 and separate term and model references with no settlement evidence. Replace the trigger by approved zero and expect USD0; omit the trigger and require no monetary estimate.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
