# Ownership

This file owns selecting or refusing a branch from evaluated eligible candidates.

# Does not own

This file does not own predicate evaluation, enqueueing or effects.

# Invariants

Same-rank matches with no approved tie policy produce a conflict, not a default selection.

# Integration

~~~text
conditions facade
   ↓
branch selector
   ↓
execution planner
~~~

# Scalability

A bounded candidate buffer cannot silently truncate and pick the first result.

# Determinism

Use only the approved tie-policy revision and stable sorted conflict IDs.

# Resource safety

Release the working set before return; selection never opens a dispatch handle.

# Errors

BranchConflict is distinct from SelectionIncomplete.

# Serialization

Version revision, considered_cut, and selected_branch_id or conflicting_branch_ids.

# Testing

Proposed; NotRun. Reversing the arrival order of tied A and B produces the same conflict and no enqueue.

Provenance: pinned owner source, line 1166; original design case `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#K`.
