<!-- Candidate Selection; planned design only, no implementation claimed. -->

# Ownership

This file owns candidate selection scoped evaluation, evidence and result. The pinned owner design declares `src/eviction/execution/candidate_selection.rs` at line 943.

# Does not own

This file does not own source mutation, outside actions, independent authorization or release readiness.

# Invariants

Select candidates only among qualified eligible entries in same pressure scope and freeze the relevant order.

# Integration

~~~text
Scoped immutable observations and declared edition
   ↓
Candidate Selection
   ↓
Qualified platform result and its separate unsupported or missing evidence state
~~~

# Scalability

Use configured byte, memory and cursor limits without changing the meaning of retained output.

# Determinism

Freeze scope, cutoff, source revision, observation identity and any applicable ordering or threshold policy.

# Resource safety

Use safe Rust; release temporary resources at the owner boundary and do not act on unqualified data.

# Errors

Distinguish MissingEvidence, CapacityExceeded, IncompatibleEdition, Conflict and Incomplete when applicable.

# Serialization

Retain scope, owner evidence, version, explicit missing state and exact values or symbolic labels.

# Testing

**Proposed; NotRun.** Entry A is stale but pinned, B older and eligible, C newer and eligible; choose B first without marking any already evicted.
