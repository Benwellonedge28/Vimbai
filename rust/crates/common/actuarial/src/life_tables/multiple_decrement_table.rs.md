# Ownership

This file owns the multiple decrement table contract in Actuarial `life_tables`. Planned Rust target: `src/life_tables/multiple_decrement_table.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 470. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Check nonnegative compatible competing states and mass conservation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Retain nonnegative disjoint aggregate financial exit rows and the remaining balance for one approved model interval. Equal row mass does not resolve overlapping scope labels.

# Integration

```text
Approved aggregate actuarial tables
   ↓
multiple decrement table
   ↓
Age-period financial calculations
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid life tables records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `table_ref`, `age_basis`, `period`, `probability`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Supply Open residual 0.7 and two disjoint financial exit categories Repaid 0.2 and Closed 0.1. Accept total 1.0. Relabel the second exit to the same qualified Repaid set without changing mass and reject ambiguous attribution.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
