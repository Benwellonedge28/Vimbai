# Ownership

This file owns the mismatch sensitivity contract in Actuarial `asset_liability_math`. Planned Rust target: `src/asset_liability_math/mismatch_sensitivity.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at source line 1021. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Isolate compatible timed shock versus baseline without implying risk elimination. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

```text
Qualified asset and liability numerical inputs
   ↓
mismatch sensitivity
   ↓
Funding and liquidity projections
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid asset liability math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `scenario_ref`, `asset_ref`, `liability_ref`, `period`, `currency`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D144-C](../../ACTUARIAL-ACCEPTANCE-144.md#d144-c) (related regression evidence; primary module case: [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f)) (NotRun). Compare contractual assumptions and mathematical outcomes independently of actual payment. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md#L1021) declares this planned module, not an active implementation. Extend [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) using isolated synthetic fixtures only.

Under a synthetic approved USD100 baseline and +USD15 scenario, compare asset/liability cuts using exact basis. Match yields USD115 modeled; wrong cutoff gives incomparable and does not assert an actual shortfall.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
