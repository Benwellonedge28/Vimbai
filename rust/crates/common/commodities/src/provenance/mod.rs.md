<!-- Src Provenance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `authority_reference.rs`, `classification_evidence.rs`, `definition_evidence.rs`, `licensing.rs`, `publication.rs`, `source_history.rs`, `source_reference.rs`, `verification_status.rs`. The pinned owner design declares `src/provenance/mod.rs` at line 1037.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Claimed origin or label is not independently verified certification, legal permission, value or current supply. Use document identifiers and statuses only. Expose only the applicable mapped interfaces: `authority_reference.rs`, `classification_evidence.rs`, `definition_evidence.rs`, `licensing.rs`, `publication.rs`, `source_history.rs`, `source_reference.rs`, `verification_status.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `authority_reference.rs`, `classification_evidence.rs`, `definition_evidence.rs`, `licensing.rs`, `publication.rs`, `source_history.rs`, `source_reference.rs`, `verification_status.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified commodity document references and authorized observations
   ↓
Src Provenance interface composition
   ↓
purchase, inventory or reporting review
~~~

# Scalability

No semantic limit is imposed on eligible provenance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CertificateUnverified`, `OriginAmbiguous`, `ClaimOutOfScope`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `commodity_id`, `issuer_ref`, `document_revision`, `origin_ref`, `evidence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A supplier claims country of origin without independent evidence. Keep supplier claim tagged, never presenting it as verified certification. For this module, compare closure over `authority_reference.rs`, `classification_evidence.rs`, `definition_evidence.rs`, `licensing.rs`, `publication.rs`, `source_history.rs`, `source_reference.rs`, `verification_status.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
