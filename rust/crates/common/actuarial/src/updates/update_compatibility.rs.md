<!-- Actuarial update compatibility contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the update compatibility contract in Actuarial `updates`. Planned Rust target: `src/updates/update_compatibility.rs`. See pinned Actuarial design at source line 1179. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Validate previously supported consumers and historical references independently. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Approved versioned Actuarial registry data
   ↓
Actuarial update compatibility contract
   ↓
Verified snapshot activation
~~~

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

**Proposed; NotRun.** **Historical registry and compatibility (NotRun).** Stage a table with equal row counts and sums but one mismatched age band/exposure basis; fail semantic activation. Preserve original applicable dataset, assumptions and version for historic runs even after an approved revision. Suppress unauthorized fields on export; results remain qualified only for explicit allowed aggregate use. Baseline application tests are not certification of Actuarial runtime. Verify the update compatibility result tracks its own scoped evidence; an unavailable owner result stays unresolved.
