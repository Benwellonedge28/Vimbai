# Ownership

This file owns the minimum input contract contract in Actuarial `privacy`. Planned Rust target: `src/privacy/minimum_input_contract.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 1124. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Admit only necessary scoped aggregate fields. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

The minimum input contract requires typed aggregate cohort, measurement interval and eligible financial value before intake; extra person-level fields are not required, stored, or reflected in a failure response.

# Integration

```text
Approved aggregate disclosure policies
   ↓
minimum input contract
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

File-specific proposed acceptance (NotRun): Accept accepted synthetic aggregate fields C1, P1 and USD80 with complete approval. Add an unneeded customer identifier and reject it before ingestion without echoing it. Remove the measurement interval independently and expect a named missing-field result without a qualified record.

Shared acceptance context: See [D144-H](../../ACTUARIAL-ACCEPTANCE-144.md#d144-h) (NotRun). Keep row counts constant while altering one qualified cohort reference; block activation. Include one explicit violation of the file-level invariant and compare scoped outcomes.
