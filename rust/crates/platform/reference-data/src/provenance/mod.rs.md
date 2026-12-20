<!-- Src Provenance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acquisition_evidence.rs`, `approval_evidence.rs`, `lineage.rs`, `provenance.rs`, `publication_reference.rs`, `release_evidence.rs`, `source_artifact.rs`, `transformation_evidence.rs`, `validation_evidence.rs`, `verification.rs`. The pinned owner design declares `src/provenance/mod.rs` at line 979.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. Expose the mapped local interfaces: `acquisition_evidence.rs`, `approval_evidence.rs`, `content_digest.rs`, `lineage.rs`, `provenance.rs`, `publication_reference.rs`, `release_evidence.rs`, `source_artifact.rs`, `transformation_evidence.rs`, `validation_evidence.rs`, `verification.rs`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `acquisition_evidence.rs`, `approval_evidence.rs`, `lineage.rs`, `provenance.rs`, `publication_reference.rs`, `release_evidence.rs`, `source_artifact.rs`, `transformation_evidence.rs`, `validation_evidence.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved source and original versioned package
   ↓
Src Provenance interface composition
   ↓
staged normalized candidates and review
~~~

# Scalability

No semantic limit is imposed on eligible provenance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two source codes with equal names refer to different jurisdictions. Keep stable distinct IDs and flag ambiguous lookup instead of conflating them. For this module, compare closure over `acquisition_evidence.rs`, `approval_evidence.rs`, `lineage.rs`, `provenance.rs`, `publication_reference.rs`, `release_evidence.rs`, `source_artifact.rs`, `transformation_evidence.rs`, `validation_evidence.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
