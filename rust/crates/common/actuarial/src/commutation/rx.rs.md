# Ownership

This file owns the rx contract in Actuarial `commutation`. Planned Rust target: `src/commutation/rx.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 596. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use approved weighted M-family recurrence and covered terminal convention. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Use the owner-specified M-family recurrence and explicitly qualified terminal condition; an absent terminal condition cannot be synthesized from the last available factor.

# Integration

```text
Approved aggregate tables and discount factors
   ↓
rx
   ↓
Commutation factors
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid commutation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `table_ref`, `discount_ref`, `component`, `age_basis`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): For a synthetic approved terminal value 0 and supplied unit recurrence weights, use covered M-family values 3 then 2; expect backward accumulated values 5 and 2. Remove the approved terminal value and require a terminal-basis refusal.

Shared acceptance context: See [D144-C](../../ACTUARIAL-ACCEPTANCE-144.md#d144-c) (NotRun). Compare contractual assumptions and mathematical outcomes independently of actual payment. Include one explicit violation of the file-level invariant and compare scoped outcomes.
