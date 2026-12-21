<!-- Relative Threshold; planned design only, no implementation claimed. -->

# Ownership

This file owns relative threshold scoped evaluation, evidence and result. The pinned owner design declares `src/conditions/threshold/relative_threshold.rs` at line 596.

# Does not own

This file does not own source mutation, outside actions, independent authorization or release readiness.

# Invariants

Keep observed change and reference basis aligned before computing their relation.

# Integration

~~~text
Scoped immutable observations and declared edition
   ↓
Relative Threshold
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

**Proposed; NotRun.** Baseline 100 to observed 125 gives increase 25 percent; baseline missing or zero does not give a qualified relative change.
