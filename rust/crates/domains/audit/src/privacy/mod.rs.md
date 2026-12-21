<!-- Src Privacy interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `confidential_working_paper.rs`, `disclosure_risk.rs`, `evidence_minimisation.rs`, `personal_information.rs`, `privacy_context.rs`, `privacy_evidence.rs`, `privacy_requirement_reference.rs`, `pseudonymisation_reference.rs`, `purpose_limitation.rs`, `redaction_reference.rs`, `restricted_investigation.rs`, `sensitive_evidence.rs`. The pinned owner design declares `src/privacy/mod.rs` at line 3290.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Every disclosure and export requires present permission, purpose, scoped fields and expected record version. A legal hold blocks disposal. Verify data and its access policy separately; never output hidden metadata or quietly restore revoked access. Expose only the mapped child interfaces from this root: `confidential_working_paper.rs`, `disclosure_risk.rs`, `evidence_minimisation.rs`, `personal_information.rs`, `privacy_context.rs`, `privacy_evidence.rs`, `privacy_requirement_reference.rs`, `pseudonymisation_reference.rs`, `purpose_limitation.rs`, `redaction_reference.rs`, `restricted_investigation.rs`, `sensitive_evidence.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `confidential_working_paper.rs`, `disclosure_risk.rs`, `evidence_minimisation.rs`, `personal_information.rs`, `privacy_context.rs`, `privacy_evidence.rs`, `privacy_requirement_reference.rs`, `pseudonymisation_reference.rs`, `purpose_limitation.rs`, `redaction_reference.rs`, `restricted_investigation.rs`, `sensitive_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
current scoped authorization and protected evidence
   ↓
Src Privacy interface composition
   ↓
authorized evidence reader, importer or case reviewer
~~~

# Scalability

No semantic limit is imposed on eligible privacy module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `DisclosureDenied`, `AuthorityRevoked`, `RetentionHeld`, `ManifestIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AccessDecisionRef`, `SubjectScope`, `Purpose`, `ManifestRef`, `RecipientRef`, `HoldRef`, `DispositionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A hold prevents disposal despite expiry. A user whose grant was revoked after packaging cannot export that package or learn its protected names/counts. Use synthetic protected records. For this module, compare closure over `confidential_working_paper.rs`, `disclosure_risk.rs`, `evidence_minimisation.rs`, `personal_information.rs`, `privacy_context.rs`, `privacy_evidence.rs`, `privacy_requirement_reference.rs`, `pseudonymisation_reference.rs`, `purpose_limitation.rs`, `redaction_reference.rs`, `restricted_investigation.rs`, `sensitive_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
