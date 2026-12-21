<!-- Src Certification interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assay_reference.rs`, `certificate_evidence.rs`, `certification_reference.rs`, `certification_scheme.rs`, `certification_scope.rs`, `conformity_reference.rs`, `inspection_reference.rs`, `issuer_reference.rs`, `validity_reference.rs`. The pinned owner design declares `src/certification/mod.rs` at line 865.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Claimed origin or label is not independently verified certification, legal permission, value or current supply. Use document identifiers and statuses only. Expose only the applicable mapped interfaces: `assay_reference.rs`, `certificate_evidence.rs`, `certification_reference.rs`, `certification_scheme.rs`, `certification_scope.rs`, `conformity_reference.rs`, `inspection_reference.rs`, `issuer_reference.rs`, `validity_reference.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `assay_reference.rs`, `certificate_evidence.rs`, `certification_reference.rs`, `certification_scheme.rs`, `certification_scope.rs`, `conformity_reference.rs`, `inspection_reference.rs`, `issuer_reference.rs`, `validity_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified commodity document references and authorized observations
   ↓
Src Certification interface composition
   ↓
purchase, inventory or reporting review
~~~

# Scalability

No semantic limit is imposed on eligible certification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CertificateUnverified`, `OriginAmbiguous`, `ClaimOutOfScope`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `commodity_id`, `issuer_ref`, `document_revision`, `origin_ref`, `evidence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A supplier claims country of origin without independent evidence. Keep supplier claim tagged, never presenting it as verified certification. For this module, compare closure over `assay_reference.rs`, `certificate_evidence.rs`, `certification_reference.rs`, `certification_scheme.rs`, `certification_scope.rs`, `conformity_reference.rs`, `inspection_reference.rs`, `issuer_reference.rs`, `validity_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
