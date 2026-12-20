<!-- Src Provenance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assumption_provenance.rs`, `calculation_lineage.rs`, `calibration_provenance.rs`, `dataset_provenance.rs`, `model_provenance.rs`, `source_reference.rs`, `table_provenance.rs`, `verification_evidence.rs`. The pinned owner design declares `src/provenance/mod.rs` at line 1111.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `assumption_provenance`, `calculation_lineage`, `calibration_provenance`, `dataset_provenance`, `model_provenance`, `reproducibility_manifest`, `source_reference`, `table_provenance`, `verification_evidence`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `assumption_provenance.rs`, `calculation_lineage.rs`, `calibration_provenance.rs`, `dataset_provenance.rs`, `model_provenance.rs`, `source_reference.rs`, `table_provenance.rs`, `verification_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified externally owned data and model results
   ↓
Src Provenance interface composition
   ↓
Actuarial reproducibility evidence
~~~

# Scalability

No semantic limit is imposed on valid provenance records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by authorized snapshot edition, stable scope and recorded version. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage compatibility and data updates apart from live snapshots and minimize private metadata.

# Errors

Use typed MappingMismatch / PrivacyDenied / ActivationBlocked / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `run_ref`, `source_ref`, `version`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Historical registry and compatibility (NotRun). Stage a table with equal row counts and sums but one mismatched age band/exposure basis; fail semantic activation. Preserve original applicable dataset, assumptions and version for historic runs even after an approved revision. Suppress unauthorized fields on export; results remain qualified only for explicit allowed aggregate use. Baseline application tests are not certification of Actuarial runtime. For this module, compare closure over `assumption_provenance.rs`, `calculation_lineage.rs`, `calibration_provenance.rs`, `dataset_provenance.rs`, `model_provenance.rs`, `source_reference.rs`, `table_provenance.rs`, `verification_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
