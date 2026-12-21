# Ownership

This file owns the assumptions / economic module surface contract in Actuarial `assumptions/economic`. Planned Rust target: `src/assumptions/economic/mod.rs`. See pinned [Actuarial design](../../../ACTUARIAL-DESIGN.md) at source line 424. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `benefit_indexation`, `discount_rate`, `expense_growth`, `inflation`, `investment_return`, `medical_inflation`, `salary_growth`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

```text
Qualified economic and approved actuarial inputs
   ↓
assumptions / economic module surface
   ↓
Financial actuarial scenarios
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid assumptions/economic records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scope, cohort edition and stable aggregate input identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use only qualified aggregate inputs and bound memory, with no personal data ingestion or vague fitted defaults.

# Errors

Use typed InputMissing / ScopeMismatch / UnsupportedCohort / PrecisionUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `assumption_ref`, `datum`, `period`, `currency`, `basis`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D144-A](../../../ACTUARIAL-ACCEPTANCE-144.md#d144-a) (NotRun). Keep equal display labels or values while changing approved scope; reject incompatible result. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md#L424) declares this planned module, not an active implementation. Extend [D144-A](../../../ACTUARIAL-ACCEPTANCE-144.md#d144-a) using isolated synthetic fixtures only.

Two synthetic approved economic editions reuse label. Exact scoped assumption for A does not qualify a Book B request, and missing rate is not treated as zero.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
