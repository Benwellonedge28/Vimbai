<!-- Src Diagnostics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compliance_diagnostic.rs`, `dependency_status.rs`, `diagnostic.rs`, `diagnostic_code.rs`, `diagnostic_redaction.rs`, `engagement_diagnostic.rs`, `evidence_diagnostic.rs`, `execution_profile.rs`, `integrity_diagnostic.rs`, `sampling_diagnostic.rs`, `verification_diagnostic.rs`. The pinned owner design declares `src/diagnostics/mod.rs` at line 3947.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Every disclosure and export requires present permission, purpose, scoped fields and expected record version. A legal hold blocks disposal. Verify data and its access policy separately; never output hidden metadata or quietly restore revoked access. Expose only the mapped child interfaces from this root: `compliance_diagnostic.rs`, `dependency_status.rs`, `diagnostic.rs`, `diagnostic_code.rs`, `diagnostic_redaction.rs`, `engagement_diagnostic.rs`, `evidence_diagnostic.rs`, `execution_profile.rs`, `integrity_diagnostic.rs`, `sampling_diagnostic.rs`, `verification_diagnostic.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `compliance_diagnostic.rs`, `dependency_status.rs`, `diagnostic.rs`, `diagnostic_code.rs`, `diagnostic_redaction.rs`, `engagement_diagnostic.rs`, `evidence_diagnostic.rs`, `execution_profile.rs`, `integrity_diagnostic.rs`, `sampling_diagnostic.rs`, `verification_diagnostic.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
current scoped authorization and protected evidence
   ↓
Src Diagnostics interface composition
   ↓
authorized evidence reader, importer or case reviewer
~~~

# Scalability

No semantic limit is imposed on eligible diagnostics module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `DisclosureDenied`, `AuthorityRevoked`, `RetentionHeld`, `ManifestIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AccessDecisionRef`, `SubjectScope`, `Purpose`, `ManifestRef`, `RecipientRef`, `HoldRef`, `DispositionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A hold prevents disposal despite expiry. A user whose grant was revoked after packaging cannot export that package or learn its protected names/counts. Use synthetic protected records. For this module, compare closure over `compliance_diagnostic.rs`, `dependency_status.rs`, `diagnostic.rs`, `diagnostic_code.rs`, `diagnostic_redaction.rs`, `engagement_diagnostic.rs`, `evidence_diagnostic.rs`, `execution_profile.rs`, `integrity_diagnostic.rs`, `sampling_diagnostic.rs`, `verification_diagnostic.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
