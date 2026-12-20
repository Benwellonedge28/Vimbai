<!-- Reproducibility Manifest completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the reproducibility manifest contract in Actuarial `provenance`. The pinned owner design declares `src/provenance/reproducibility_manifest.rs` at line 1119.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Specify exact sources, method and seeded scenario where used. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Qualified externally owned data and model results
   ↓
Reproducibility Manifest completeness evidence
   ↓
Actuarial reproducibility evidence
~~~

# Scalability

No semantic limit is imposed on valid provenance records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by authorized snapshot edition, stable scope and recorded version. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage compatibility and data updates apart from live snapshots and minimize private metadata.

# Errors

Use typed MappingMismatch / PrivacyDenied / ActivationBlocked / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `run_ref`, `source_ref`, `version`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Historical registry and compatibility (NotRun). Stage a table with equal row counts and sums but one mismatched age band/exposure basis; fail semantic activation. Preserve original applicable dataset, assumptions and version for historic runs even after an approved revision. Suppress unauthorized fields on export; results remain qualified only for explicit allowed aggregate use. Baseline application tests are not certification of Actuarial runtime. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `run_ref`, `source_ref`, `version` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
