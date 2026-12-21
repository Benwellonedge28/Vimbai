# Ownership

This file owns the dataset update contract in Actuarial `updates`. Planned Rust target: `src/updates/dataset_update.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 1184. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Stage aggregate data, verify scope and matching declared vintage. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Compare staged aggregate data against declared scope and source vintage at the cell identity level, not merely row count or arithmetic totals; publishing a validated successor must not rewrite predecessor references.

# Integration

```text
Approved versioned Actuarial registry data
   ↓
dataset update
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

File-specific proposed acceptance (NotRun): Stage aggregate USD100 and USD50 for two declared keys, then stage a candidate with same totals and row count but one key from another scope. Keep the active version unchanged and identify the mismatched key; do not silently map by label.

Shared acceptance context: See [D144-H](../../ACTUARIAL-ACCEPTANCE-144.md#d144-h) (NotRun). Keep row counts constant while altering one qualified cohort reference; block activation. Include one explicit violation of the file-level invariant and compare scoped outcomes.
