# Ownership

This file owns the contingency validation contract in Actuarial `life_contingencies`. Planned Rust target: `src/life_contingencies/contingency_validation.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 585. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Check only supplied eligible aggregate contingencies and periods. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Validate aggregate model scope, effective period, state identity, explicit coverage and exact row mass before the qualifying calculation. Do not deduplicate repeated state rows or normalize incomplete mass to one. A validation result cannot itself emit a cash-flow record.

# Integration

```text
Approved actuarial table and scheduled amounts
   ↓
contingency validation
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

File-specific proposed acceptance (NotRun): For one approved period, validate three unique financial states with exact probabilities 7/10, 2/10 and 1/10. Duplicate a state under the same identity and require a conflicting row result before qualification. Separately omit the final state and expect an incomplete row with 9/10 observed mass and no downstream estimate.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
