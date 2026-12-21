# Ownership

This file owns the legacy benefit inputs contract in Actuarial `compatibility`. Planned Rust target: `src/compatibility/legacy_benefit_inputs.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 1175. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Retain historic terms without inferring eligibility. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Translate documented legacy field semantics under the exact historical terms revision; do not fill unsupported evidence or treat a historical credited value as proof of eligibility.

# Integration

```text
Legacy financial APIs and wire inputs
   ↓
legacy benefit inputs
   ↓
Actuarial regression adapters
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid compatibility records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by authorized snapshot edition, stable scope and recorded version. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage compatibility and data updates apart from live snapshots and minimize private metadata.

# Errors

Use typed MappingMismatch / PrivacyDenied / ActivationBlocked / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `legacy_ref`, `scope`, `original_repr`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Load two synthetic legacy records with equal USD20 fields but different official terms revisions. Preserve both source references and reject the out-of-scope revision; do not promote the matching record to an eligibility decision.

Shared acceptance context: See [D144-H](../../ACTUARIAL-ACCEPTANCE-144.md#d144-h) (NotRun). Keep row counts constant while altering one qualified cohort reference; block activation. Include one explicit violation of the file-level invariant and compare scoped outcomes.
