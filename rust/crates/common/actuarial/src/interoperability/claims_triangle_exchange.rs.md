# Ownership

This file owns the claims triangle exchange contract in Actuarial `interoperability`. Planned Rust target: `src/interoperability/claims_triangle_exchange.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at source line 1165. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Distinguish blank, zero and projection and pin axis definitions. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

```text
Qualified actuarial representations
   ↓
claims triangle exchange
   ↓
Versioned imports/exports
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid interoperability records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by authorized snapshot edition, stable scope and recorded version. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage compatibility and data updates apart from live snapshots and minimize private metadata.

# Errors

Use typed MappingMismatch / PrivacyDenied / ActivationBlocked / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `schema_rev`, `source_ref`, `scope`, `edition`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D144-H](../../ACTUARIAL-ACCEPTANCE-144.md#d144-h) (related regression evidence; primary module case: [D144-D](../../ACTUARIAL-ACCEPTANCE-144.md#d144-d)) (NotRun). Keep row counts constant while altering one qualified cohort reference; block activation. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md#L1165) declares this planned module, not an active implementation. Extend [D144-D](../../ACTUARIAL-ACCEPTANCE-144.md#d144-d) using isolated synthetic fixtures only.

Round-trip older USD100/125 cells and a newer unobserved cell. New cell stays missing, never zero or matured, and ratio 1.25 is preserved under exact basis.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
