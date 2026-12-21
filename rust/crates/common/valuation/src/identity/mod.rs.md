<!-- Src Identity interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assumption_set_id.rs`, `evidence_id.rs`, `model_id.rs`, `model_version.rs`, `namespace.rs`, `scenario_id.rs`, `snapshot_id.rs`, `subject_reference.rs`, `valuation_id.rs`, `valuation_request_id.rs`, `valuation_result_id.rs`, `valuation_revision_id.rs`. The pinned owner design declares `src/identity/mod.rs` at line 400.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Match asset, unit of account, rights and time independently from price availability. Request qualification cannot create holdings or certify evidence. Expose only the mapped local interfaces: `assumption_set_id.rs`, `evidence_id.rs`, `model_id.rs`, `model_version.rs`, `namespace.rs`, `scenario_id.rs`, `snapshot_id.rs`, `subject_reference.rs`, `valuation_id.rs`, `valuation_request_id.rs`, `valuation_result_id.rs`, `valuation_revision_id.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `assumption_set_id.rs`, `evidence_id.rs`, `model_id.rs`, `model_version.rs`, `namespace.rs`, `scenario_id.rs`, `snapshot_id.rs`, `subject_reference.rs`, `valuation_id.rs`, `valuation_request_id.rs`, `valuation_result_id.rs`, `valuation_revision_id.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
explicit asset identifier and authorized input set
   ↓
Src Identity interface composition
   ↓
valuation request qualification
~~~

# Scalability

No semantic limit is imposed on eligible identity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubjectMismatch`, `MissingEvidence`, `UnqualifiedBasis`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `scope_id`, `input_snapshot`, `evidence_ref`, `basis_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two assets have the same assessed amount but different custodians and evidence; substitution is rejected. For this module, compare closure over `assumption_set_id.rs`, `evidence_id.rs`, `model_id.rs`, `model_version.rs`, `namespace.rs`, `scenario_id.rs`, `snapshot_id.rs`, `subject_reference.rs`, `valuation_id.rs`, `valuation_request_id.rs`, `valuation_result_id.rs`, `valuation_revision_id.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
