<!-- Src Control interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `contractual_control.rs`, `control_change.rs`, `control_evidence.rs`, `control_history.rs`, `indirect_control.rs`, `joint_control_evidence.rs`, `protective_rights.rs`, `significant_influence_inputs.rs`, `substantive_rights.rs`, `variable_returns_inputs.rs`, `voting_control.rs`. The pinned owner design declares `src/control/mod.rs` at line 522.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `contractual_control`, `control_change`, `control_evidence`, `control_history`, `indirect_control`, `joint_control_evidence`, `protective_rights`, `significant_influence_inputs`, `substantive_rights`, `variable_returns_inputs`, `voting_control`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `contractual_control.rs`, `control_change.rs`, `control_evidence.rs`, `control_history.rs`, `indirect_control.rs`, `joint_control_evidence.rs`, `protective_rights.rs`, `significant_influence_inputs.rs`, `substantive_rights.rs`, `variable_returns_inputs.rs`, `voting_control.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified contracts, rights and returns
   ↓
Src Control interface composition
   ↓
Ownership control evidence inputs
~~~

# Scalability

No semantic limit is imposed on eligible control records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned snapshot, approved edge priority and stable scoped node/edge ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound accidental traversal and retained state; return incomplete coverage or continuation instead of an invented complete graph.

# Errors

Use typed CycleUnsupported / IncompleteCoverage / BasisMismatch / ScopeDenied outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `object_ref`, `rights_snapshot`, `measure`, `basis`, `as_of`, `evidence_refs`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Control, graph and incomplete evidence (NotRun). Entity A owns 1/2 of B and B owns 1/2 of C on one compatible complete economic path. The candidate economic interest through that path is exactly 1/4 under approved policy, not control. Add a circular or duplicated path without supporting policy: preserve original graph and return unresolved for affected aggregation; never silently exclude the path to produce a certain result. For this module, compare closure over `contractual_control.rs`, `control_change.rs`, `control_evidence.rs`, `control_history.rs`, `indirect_control.rs`, `joint_control_evidence.rs`, `protective_rights.rs`, `significant_influence_inputs.rs`, `substantive_rights.rs`, `variable_returns_inputs.rs`, `voting_control.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
