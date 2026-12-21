# Ownership

This file owns the assumption update contract in Actuarial `updates`. Planned Rust target: `src/updates/assumption_update.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 1186. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Create authorized effective successor, preserve historical valuation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

An authorized version becomes applicable only at its effective valuation boundary. Preserve the predecessor as immutable historical input and reject competing active successors without an authorized choice.

# Integration

```text
Approved versioned Actuarial registry data
   ↓
assumption update
   ↓
Verified snapshot activation
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid updates records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by authorized snapshot edition, stable scope and recorded version. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage compatibility and data updates apart from live snapshots and minimize private metadata.

# Errors

Use typed MappingMismatch / PrivacyDenied / ActivationBlocked / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `update_ref`, `base_ref`, `target_ref`, `manifest_ref`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Assumption R1 applies at valuations before 2030-01-01; register approved R2 effective that date. A 2029-12-31 rerun still selects R1 and a 2030-01-01 run selects R2. Offer another overlapping successor and require the currently approved historical lookups to remain unchanged.

Shared acceptance context: See [D144-H](../../ACTUARIAL-ACCEPTANCE-144.md#d144-h) (NotRun). Keep row counts constant while altering one qualified cohort reference; block activation. Include one explicit violation of the file-level invariant and compare scoped outcomes.
