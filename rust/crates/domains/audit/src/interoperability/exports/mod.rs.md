<!-- Src Interoperability Exports module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named exports module interfaces, including `audit_file.rs`, `audit_report.rs`, `compliance_assessment.rs`, `evidence_package.rs`, `export_manifest.rs`, `finding_register.rs`, `verification_package.rs`. The pinned owner design declares `src/interoperability/exports/mod.rs` at line 3479.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Every disclosure and export requires present permission, purpose, scoped fields and expected record version. A legal hold blocks disposal. Verify data and its access policy separately; never output hidden metadata or quietly restore revoked access. Expose only the mapped child interfaces from this root: `audit_file.rs`, `audit_report.rs`, `compliance_assessment.rs`, `evidence_package.rs`, `export_manifest.rs`, `finding_register.rs`, `verification_package.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `audit_file.rs`, `audit_report.rs`, `compliance_assessment.rs`, `evidence_package.rs`, `export_manifest.rs`, `finding_register.rs`, `verification_package.rs`. Importing the group dispatches no work.

# Integration

~~~text
current scoped authorization and protected evidence
   ↓
Src Interoperability Exports module boundary
   ↓
authorized evidence reader, importer or case reviewer
~~~

# Scalability

No semantic limit is imposed on eligible interoperability / exports module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `DisclosureDenied`, `AuthorityRevoked`, `RetentionHeld`, `ManifestIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AccessDecisionRef`, `SubjectScope`, `Purpose`, `ManifestRef`, `RecipientRef`, `HoldRef`, `DispositionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A hold prevents disposal despite expiry. A user whose grant was revoked after packaging cannot export that package or learn its protected names/counts. Use synthetic protected records. In a synthetic composition fixture, import each previously qualified child (`audit_file.rs`, `audit_report.rs`, `compliance_assessment.rs`, `evidence_package.rs`, `export_manifest.rs`, `finding_register.rs`, `verification_package.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
