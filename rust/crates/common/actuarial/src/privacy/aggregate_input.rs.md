# Ownership

This file owns the aggregate input contract in Actuarial `privacy`. Planned Rust target: `src/privacy/aggregate_input.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 1125. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Require authorized preaggregated financial cohort inputs. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Accept authorized preaggregated financial cohorts only, with approved source and valuation scope; do not synthesize cohort totals from person-level records or silently accept a same-name scope.

# Integration

```text
Approved aggregate disclosure policies
   ↓
aggregate input
   ↓
Privacy-preserving actuarial inputs
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid privacy records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by authorized snapshot edition, stable scope and recorded version. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage compatibility and data updates apart from live snapshots and minimize private metadata.

# Errors

Use typed MappingMismatch / PrivacyDenied / ActivationBlocked / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `cohort_ref`, `policy_ref`, `scope`, `fields`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Import a synthetic portfolio aggregate of 40 contract-years with approved scope C1. Leave C1 unchanged and reject an otherwise identical input labeled C2 whose approval only covers C1; outputs contain neither person-level data nor a cross-scope total.

Shared acceptance context: See [D144-H](../../ACTUARIAL-ACCEPTANCE-144.md#d144-h) (NotRun). Keep row counts constant while altering one qualified cohort reference; block activation. Include one explicit violation of the file-level invariant and compare scoped outcomes.
