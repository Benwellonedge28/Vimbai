<!-- State Evaluation; planned design only, no implementation claimed. -->

# Ownership

This file owns state evaluation scoped evaluation, evidence and result. The pinned owner design declares `src/conditions/state/state_evaluation.rs` at line 627.

# Does not own

This file does not own source mutation, outside actions, independent authorization or release readiness.

# Invariants

Use the owner-observed effective state rather than a draft label or unavailable lookup.

# Integration

~~~text
Scoped immutable observations and declared edition
   ↓
State Evaluation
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

**Proposed; NotRun.** Draft UI shows Complete while owner is Pending, then owner unavailable; neither evaluation qualifies a completed state.
