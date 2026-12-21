<!-- Src Mappings interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `ambiguity.rs`, `equivalence_evidence.rs`, `mapping.rs`, `mapping_provenance.rs`, `mapping_set.rs`, `mapping_version.rs`, `partial_mapping.rs`, `source_reference.rs`, `supersession.rs`, `target_reference.rs`, `validation.rs`. The pinned owner design declares `src/mappings/mod.rs` at line 1215.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. Expose the mapped local interfaces: `ambiguity.rs`, `equivalence_evidence.rs`, `mapping.rs`, `mapping_provenance.rs`, `mapping_set.rs`, `mapping_version.rs`, `partial_mapping.rs`, `source_reference.rs`, `supersession.rs`, `target_reference.rs`, `validation.rs`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `ambiguity.rs`, `equivalence_evidence.rs`, `mapping.rs`, `mapping_provenance.rs`, `mapping_set.rs`, `mapping_version.rs`, `partial_mapping.rs`, `source_reference.rs`, `supersession.rs`, `target_reference.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved source and original versioned package
   ↓
Src Mappings interface composition
   ↓
staged normalized candidates and review
~~~

# Scalability

No semantic limit is imposed on eligible mappings module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two source codes with equal names refer to different jurisdictions. Keep stable distinct IDs and flag ambiguous lookup instead of conflating them. For this module, compare closure over `ambiguity.rs`, `equivalence_evidence.rs`, `mapping.rs`, `mapping_provenance.rs`, `mapping_set.rs`, `mapping_version.rs`, `partial_mapping.rs`, `source_reference.rs`, `supersession.rs`, `target_reference.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
