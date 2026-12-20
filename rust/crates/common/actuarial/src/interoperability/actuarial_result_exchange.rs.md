<!-- Actuarial actuarial result exchange contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the actuarial result exchange contract in Actuarial `interoperability`. Planned Rust target: `src/interoperability/actuarial_result_exchange.rs`. See pinned Actuarial design at source line 1156. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Transfer scoped pure result and qualification without implying approval. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Qualified actuarial representations
   ↓
Actuarial actuarial result exchange contract
   ↓
Versioned imports/exports
~~~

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

**Proposed; NotRun.** **Historical registry and compatibility (NotRun).** Stage a table with equal row counts and sums but one mismatched age band/exposure basis; fail semantic activation. Preserve original applicable dataset, assumptions and version for historic runs even after an approved revision. Suppress unauthorized fields on export; results remain qualified only for explicit allowed aggregate use. Baseline application tests are not certification of Actuarial runtime. Verify the actuarial result exchange result tracks its own scoped evidence; an unavailable owner result stays unresolved.
