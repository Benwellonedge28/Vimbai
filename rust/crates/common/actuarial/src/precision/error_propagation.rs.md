# Ownership

This file owns the error propagation contract in Actuarial `precision`. Planned Rust target: `src/precision/error_propagation.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 1029. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use qualified independently approved numeric uncertainty and scope. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Carry approved numerical intervals with units and method revision; propagate uncertainty without converting missing bounds to exact zero or silently merging evidence from another basis.

# Integration

```text
Approved numeric and output policies
   ↓
error propagation
   ↓
Qualified actuarial numeric values
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid precision records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned run version, partition/seed and qualified original input order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Bound calculation work, release partial state as explicit incomplete only; no business effects.

# Errors

Use typed BudgetExhausted / Cancelled / PrecisionLoss / NonConverged outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `policy_ref`, `scale`, `uncertainty`, `working_precision`, `rounding`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): In an explicitly additive USD fixture, combine USD100 ± USD1 and USD20 ± USD2 using a conservative interval rule; require [USD117, USD123] containing USD120. Omit the second bound and expect an unresolved interval rather than [USD119, USD121].

Shared acceptance context: See [D144-G](../../ACTUARIAL-ACCEPTANCE-144.md#d144-g) (NotRun). Compare seeded versions and both complete and interrupted results, preserving original replay identity. Include one explicit violation of the file-level invariant and compare scoped outcomes.
