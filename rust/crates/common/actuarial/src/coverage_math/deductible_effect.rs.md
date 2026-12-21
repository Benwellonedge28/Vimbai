# Ownership

This file owns the deductible effect contract in Actuarial `coverage_math`. Planned Rust target: `src/coverage_math/deductible_effect.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at source line 705. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Apply eligible declared deductible and preserve residual covered amount. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

```text
Approved policy terms and financial inputs
   ↓
deductible effect
   ↓
Pure eligible coverage arithmetic
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid coverage math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `term_ref`, `amount_currency`, `period`, `layer_ref`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D144-C](../../ACTUARIAL-ACCEPTANCE-144.md#d144-c) (NotRun). Compare contractual assumptions and mathematical outcomes independently of actual payment. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md#L705) declares this planned module, not an active implementation. Extend [D144-C](../../ACTUARIAL-ACCEPTANCE-144.md#d144-c) using isolated synthetic fixtures only.

USD120 eligible less USD20 deductible yields USD100 before limit. Explicit zero and missing deduction remain distinct; no provider claim qualification.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
