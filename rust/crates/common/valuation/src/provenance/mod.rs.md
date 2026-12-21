<!-- Src Provenance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adjustment_evidence.rs`, `assumption_provenance.rs`, `calculation_lineage.rs`, `external_appraisal_evidence.rs`, `input_provenance.rs`, `model_provenance.rs`, `reproducibility_manifest.rs`, `valuation_provenance.rs`, `verification_evidence.rs`. The pinned owner design declares `src/provenance/mod.rs` at line 1076.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Match asset, unit of account, rights and time independently from price availability. Request qualification cannot create holdings or certify evidence. Expose only the mapped local interfaces: `adjustment_evidence.rs`, `assumption_provenance.rs`, `calculation_lineage.rs`, `external_appraisal_evidence.rs`, `input_provenance.rs`, `model_provenance.rs`, `reproducibility_manifest.rs`, `valuation_provenance.rs`, `verification_evidence.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `adjustment_evidence.rs`, `assumption_provenance.rs`, `calculation_lineage.rs`, `external_appraisal_evidence.rs`, `input_provenance.rs`, `model_provenance.rs`, `reproducibility_manifest.rs`, `valuation_provenance.rs`, `verification_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
explicit asset identifier and authorized input set
   ↓
Src Provenance interface composition
   ↓
valuation request qualification
~~~

# Scalability

No semantic limit is imposed on eligible provenance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubjectMismatch`, `MissingEvidence`, `UnqualifiedBasis`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `scope_id`, `input_snapshot`, `evidence_ref`, `basis_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two assets have the same assessed amount but different custodians and evidence; substitution is rejected. For this module, compare closure over `adjustment_evidence.rs`, `assumption_provenance.rs`, `calculation_lineage.rs`, `external_appraisal_evidence.rs`, `input_provenance.rs`, `model_provenance.rs`, `reproducibility_manifest.rs`, `valuation_provenance.rs`, `verification_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
