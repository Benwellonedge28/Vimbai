<!-- Src Groups interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `associate_relationship.rs`, `consolidation_inputs.rs`, `group_ownership_structure.rs`, `group_structure_changes.rs`, `joint_arrangement_reference.rs`, `non_controlling_interest_inputs.rs`, `parent_relationship.rs`, `subsidiary_relationship.rs`. The pinned owner design declares `src/groups/mod.rs` at line 536.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `associate_relationship`, `consolidation_inputs`, `group_ownership_structure`, `group_structure_changes`, `joint_arrangement_reference`, `non_controlling_interest_inputs`, `parent_relationship`, `subsidiary_relationship`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `associate_relationship.rs`, `consolidation_inputs.rs`, `group_ownership_structure.rs`, `group_structure_changes.rs`, `joint_arrangement_reference.rs`, `non_controlling_interest_inputs.rs`, `parent_relationship.rs`, `subsidiary_relationship.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified ownership and independently governed control inputs
   ↓
Src Groups interface composition
   ↓
Accounting consolidation inputs
~~~

# Scalability

No semantic limit is imposed on eligible groups records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned snapshot, approved edge priority and stable scoped node/edge ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound accidental traversal and retained state; return incomplete coverage or continuation instead of an invented complete graph.

# Errors

Use typed CycleUnsupported / IncompleteCoverage / BasisMismatch / ScopeDenied outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `parent_ref`, `investee_ref`, `relationship`, `as_of`, `coverage`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Control, graph and incomplete evidence (NotRun). Entity A owns 1/2 of B and B owns 1/2 of C on one compatible complete economic path. The candidate economic interest through that path is exactly 1/4 under approved policy, not control. Add a circular or duplicated path without supporting policy: preserve original graph and return unresolved for affected aggregation; never silently exclude the path to produce a certain result. For this module, compare closure over `associate_relationship.rs`, `consolidation_inputs.rs`, `group_ownership_structure.rs`, `group_structure_changes.rs`, `joint_arrangement_reference.rs`, `non_controlling_interest_inputs.rs`, `parent_relationship.rs`, `subsidiary_relationship.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
