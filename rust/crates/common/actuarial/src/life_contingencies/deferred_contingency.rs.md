# Ownership

This file owns the deferred contingency contract in Actuarial `life_contingencies`. Planned Rust target: `src/life_contingencies/deferred_contingency.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 580. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Track deferral and qualifying state from supported table. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

A policy-supplied first eligible period controls the modeled candidate schedule. Suppression before the boundary is a schedule exclusion, not evidence of a zero trigger probability; the first eligible period still requires a matching approved aggregate state.

# Integration

```text
Approved actuarial table and scheduled amounts
   ↓
deferred contingency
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

File-specific proposed acceptance (NotRun): With first eligible period 3 and synthetic candidate payments USD25 in periods 2 and 3, exclude period 2 as deferred and present period 3 as contingent with matching cohort evidence. Remove period 3 evidence and require a named gap rather than treating it as paid, disallowed, or observed zero.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
