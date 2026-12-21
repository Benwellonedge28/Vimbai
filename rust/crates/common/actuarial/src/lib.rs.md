# Ownership

This file owns the lib contract in Actuarial `src`. Planned Rust target: `src/lib.rs`. See pinned [Actuarial design](../ACTUARIAL-DESIGN.md) at source line 353. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Expose pure consumer-independent contracts with no medical, underwriting, accounting or operational actions. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

```text
Qualified actuarial numerical inputs
   ↓
lib
   ↓
Safe Actuarial façade
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid src records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scope, cohort edition and stable aggregate input identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use only qualified aggregate inputs and bound memory, with no personal data ingestion or vague fitted defaults.

# Errors

Use typed InputMissing / ScopeMismatch / UnsupportedCohort / PrecisionUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `method_ref`, `assumption_ref`, `scope`, `version`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D144-A](../ACTUARIAL-ACCEPTANCE-144.md#d144-a) (NotRun). Keep equal display labels or values while changing approved scope; reject incompatible result. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md#L353) declares this planned module, not an active implementation. Extend [D144-A](../ACTUARIAL-ACCEPTANCE-144.md#d144-a) using isolated synthetic fixtures only.

Facade returns separate approved synthetic cohort references for two same labels under different scopes. Import makes no owner-service calls or financial writes.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
