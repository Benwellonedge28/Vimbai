# Ownership

This file owns the life tables module surface contract in Actuarial `life_tables`. Planned Rust target: `src/life_tables/mod.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 458. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `abridged_life_table`, `cohort_life_table`, `complete_life_table`, `life_table`, `life_table_basis`, `life_table_metadata`, `life_table_row`, `multiple_decrement_table`, `period_life_table`, `select_life_table`, `select_ultimate_table`, `table_comparison`, `table_conversion`, `table_extrapolation`, `table_interpolation`, `table_lookup`, `table_validation`, `terminal_age_policy`, `ultimate_life_table`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

The module surface may expose only declared owner-qualified aggregate financial table operations together with their distinct coverage and basis outcomes. Any interpolation or extension remains a modeled financial value and cannot backfill historical observations or support individual inference.

# Integration

```text
Approved aggregate actuarial tables
   ↓
life tables module surface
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

File-specific proposed acceptance (NotRun): Request P2 from an approved P1/P3 financial table. A raw lookup returns missing; authorized interpolation separately returns a modeled value with both source references. Repeating the raw lookup still returns missing, and an unauthorized extension never appears as observed or as a qualifying source.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
