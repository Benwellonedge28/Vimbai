<!-- Src Provenance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `calculation_provenance.rs`, `collection_provenance.rs`, `compliance_explanation.rs`, `conclusion_explanation.rs`, `evidence_manifest.rs`, `finding_explanation.rs`, `limitation_explanation.rs`, `materiality_explanation.rs`, `methodology_reference.rs`, `opinion_explanation.rs`, `procedure_explanation.rs`, `provenance_verification.rs`, `sampling_explanation.rs`, `source_reference.rs`, `source_revision.rs`, `transformation_provenance.rs`, `uncertainty_explanation.rs`. The pinned owner design declares `src/provenance/mod.rs` at line 3006.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Identify original evidence and exact revision; custody, origin, accuracy, sufficiency and completeness are independent. Contradictory or partially collected evidence stays visible and cannot silently qualify a conclusion. Expose only the mapped child interfaces from this root: `calculation_provenance.rs`, `collection_provenance.rs`, `compliance_explanation.rs`, `conclusion_explanation.rs`, `evidence_manifest.rs`, `finding_explanation.rs`, `limitation_explanation.rs`, `materiality_explanation.rs`, `methodology_reference.rs`, `opinion_explanation.rs`, `procedure_explanation.rs`, `provenance_verification.rs`, `sampling_explanation.rs`, `source_reference.rs`, `source_revision.rs`, `transformation_provenance.rs`, `uncertainty_explanation.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `calculation_provenance.rs`, `collection_provenance.rs`, `compliance_explanation.rs`, `conclusion_explanation.rs`, `evidence_manifest.rs`, `finding_explanation.rs`, `limitation_explanation.rs`, `materiality_explanation.rs`, `methodology_reference.rs`, `opinion_explanation.rs`, `procedure_explanation.rs`, `provenance_verification.rs`, `sampling_explanation.rs`, `source_reference.rs`, `source_revision.rs`, `transformation_provenance.rs`, `uncertainty_explanation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized evidence providers and auditors
   ↓
Src Provenance interface composition
   ↓
procedure and review workpapers
~~~

# Scalability

No semantic limit is imposed on eligible provenance module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `EvidenceUnavailable`, `CustodyGap`, `SourceUnverified`, `CoverageIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EvidenceId`, `IssuerRef`, `SourceRevision`, `ReceiptRef`, `CustodyLink`, `AssertionRef`, `CoverageStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Collect 8 of 10 expected source references and have valid integrity metadata on all eight. Completeness remains incomplete and neither two missing items nor a custody gap can be ignored. For this module, compare closure over `calculation_provenance.rs`, `collection_provenance.rs`, `compliance_explanation.rs`, `conclusion_explanation.rs`, `evidence_manifest.rs`, `finding_explanation.rs`, `limitation_explanation.rs`, `materiality_explanation.rs`, `methodology_reference.rs`, `opinion_explanation.rs`, `procedure_explanation.rs`, `provenance_verification.rs`, `sampling_explanation.rs`, `source_reference.rs`, `source_revision.rs`, `transformation_provenance.rs`, `uncertainty_explanation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
